<script lang="ts">
  import { onDestroy, onMount, untrack } from "svelte";
  import {
    getModCspFeatures,
    weatherOptions,
    weatherConditionChoices,
    weatherConditions,
    trackSun,
    trackStates,
    nationalities,
    type RaceSetup,
    type Season,
    type SessionType,
    type Nationality,
    type TrackStateOption,
    type TrackSun,
    type WeatherOption,
    type ConditionChoice,
  } from "$lib/launch/launch";
  import { optionOfCondition } from "$lib/launch/weatherIntents";
  import { tileOfCondition } from "$lib/weather/plans";
  import type { WeatherCondition } from "$lib/weather/weather";
  import { setGridCars } from "$lib/launch/gridMods.svelte";
  import { playerHandicap, setPlayerHandicap } from "$lib/launch/playerHandicap.svelte";
  import { listLibrary, previewSrc, type ModCard } from "$lib/library/library";
  import { isPlayable } from "$lib/library/showcase.svelte";
  import { nav, pickSession, type OpponentsAction } from "$lib/shell/nav.svelte";
  import {
    hasOpponents,
    openGridForOpponents,
    openSetupPage,
    sessionNav,
    sessionNavReady,
  } from "$lib/shell/sessionNav.svelte";
  import { carAssists, setCarAssists } from "$lib/launch/carAssists.svelte";
  import { getPreferredSkin } from "$lib/preferred";
  import { listActiveTrackSkins } from "$lib/inventory/submods";
  import { t } from "$lib/i18n/index.svelte";
  import ConditionsBlock from "./ConditionsBlock.svelte";
  import OpponentsBlock from "./OpponentsBlock.svelte";
  import GridBlock from "./GridBlock.svelte";
  import SessionOptionsBlock from "./SessionOptionsBlock.svelte";
  import SimulationBlock from "./SimulationBlock.svelte";
  import NamedListDialog from "$lib/components/ui/NamedListDialog.svelte";
  import ExportDialog from "$lib/components/share/ExportDialog.svelte";
  import type { ExportRequest } from "$lib/share/share";
  import OpponentPicker from "./OpponentPicker.svelte";
  import LoadingState from "$lib/components/ui/LoadingState.svelte";
  import SteamPrompt from "./SteamPrompt.svelte";
  import type { SavedSession } from "$lib/launch/savedSessions";
  import { savedSessionMeta, savedSessions } from "$lib/launch/savedSessionList.svelte";
  import { dismissRedrawToast } from "$lib/launch/gridRedrawToast.svelte";
  import { gridAlert, isAuto } from "$lib/launch/gridMode";
  import { LaunchSequence, startSession } from "$lib/launch/launchSequence.svelte";
  import { gameSession, markStarting } from "$lib/launch/gameSession.svelte";
  import { deleteSavedGrid, listSavedGrids, saveGrid, type SavedGrid } from "$lib/launch/savedGrids";
  import { OpponentGrid } from "$lib/launch/opponentGrid.svelte";
  import { restoreOpponent } from "$lib/launch/gridRules";
  import { presetFromSetup, readPreset } from "$lib/launch/typePresets";
  import { summarySettings } from "$lib/launch/sessionSummary";
  import { SEASON_MID, defaultSetup } from "$lib/launch/setupRules";
  import { loadedOver, tempsOf, typedBySession, windOf, type TypedTemps, type TypedWind } from "$lib/launch/typedConditions";
  import { loadLaunchState, saveLaunchState, selectionOf, type TypePresets } from "$lib/launch/launchState.svelte";
  import { restoreCar, restoreTrack } from "$lib/launch/sessionRestore";

  import { errorText } from "$lib/errors";
  let libCards = $state<ModCard[]>([]);
  let weathers = $state<WeatherOption[]>([]);
  /** Every condition of CSP, behind the tiles (METEO§9.1); empty without CSP. */
  let conditionChoices = $state<ConditionChoice[]>([]);
  const conditionOptions = $derived(conditionChoices.map(optionOfCondition));
  /** A weather by the id the screen keeps: a tile's, else a condition's. */
  function weatherById(id: string): WeatherOption | undefined {
    return weathers.find((w) => w.id === id) ?? conditionOptions.find((w) => w.id === id);
  }
  // Lus côté Rust dans la table du jeu (SETUP§2.2) : l'écran ne connaît plus la
  // liste, il la reçoit — c'est ce qui permettra d'y ajouter des états d'une
  // autre provenance sans le toucher.
  let trackStateList = $state<TrackStateOption[]>([]);
  // La liste des nationalités du jeu (§4.2), avec leurs drapeaux. Lue à
  // l'ouverture de l'écran comme les états de piste, et vide quand
  // l'installation n'est pas lisible — la cellule retombe alors sur la saisie
  // libre plutôt que d'offrir un menu vide.
  let nationalityList = $state<Nationality[]>([]);
  let selectedIntent = $state("");
  let error = $state("");
  let info = $state("");
  // Ce qui n'a pas pu être rétabli au chargement d'une session enregistrée
  // (SESSION§3.5) : bandeau dans la page, au même endroit que le retour de
  // lancement — pas une popup. Il n'y a rien à décider, juste à savoir que la
  // session ne sera pas exactement celle qui avait été enregistrée.
  let warning = $state("");
  let ready = $state(false);

  let setup = $state<RaceSetup>(defaultSetup());

  // --- Saison optionnelle (SESSION§3.3) : associe une date au preset Quick
  // Drive (udt/dtv), best-effort côté CSP (voir RaceSetup.season_date côté back). ---
  // Mois/jour représentatifs (milieu de saison, hémisphère nord).
  let season = $state<Season>("");
  /** Pose la saison sans effet de bord (utilisé aussi en interne : chargement
   * de preset, correction auto si le circuit ne gère pas la saison). Le reset
   * des températures recommandées est déclenché séparément, uniquement quand
   * l'utilisateur choisit lui-même une saison (voir `selectSeason`). */
  function applySeason(next: Season) {
    season = next;
    if (!next) {
      setup.season = null;
      setup.season_date = null;
    } else {
      const [month, day] = SEASON_MID[next];
      const year = new Date().getFullYear();
      setup.season = next;
      setup.season_date = `${year}-${String(month).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
    }
  }
  /** Choix de saison par l'utilisateur (bouton) : la saison influence la
   * température recommandée (SESSION§3.3) — la changer remet des valeurs
   * cohérentes, comme un changement de météo. */
  function selectSeason(next: Season) {
    applySeason(next);
    void refreshConditions(true);
  }

  // --- Support CSP effectif du circuit courant (§6) : détecté à la
  // volée (config propre au mod + config CSP "chargée" séparément — voir
  // get_mod_csp_features), pas figé à l'import. Sert à griser la saison si le
  // circuit ne sait pas la gérer, et à avertir si la pluie n'a pas de
  // paramétrage identifié pour ce circuit. ---
  let trackCspFeatures = $state<string[]>([]);
  $effect(() => {
    const id = setup.track_id;
    if (!id) {
      trackCspFeatures = [];
      return;
    }
    getModCspFeatures(id)
      .then((f) => {
        trackCspFeatures = f;
        // Le circuit ne gère pas la saison : pas la peine de garder une
        // sélection qui n'aura de toute façon aucun effet ici.
        if (!f.includes("season") && season !== "") applySeason("");
      })
      .catch(() => (trackCspFeatures = []));
  });
  // --- Course du soleil du circuit (SESSION§3.3) : alimente la bande jour/nuit
  // sous le curseur d'heure. Recalculée au changement de circuit, de layout ou
  // de date de saison — les trois entrées dont dépendent lever et coucher. ---
  let sun = $state<TrackSun | null>(null);
  $effect(() => {
    const id = setup.track_id;
    const layout = setup.track_layout;
    const date = setup.season_date;
    if (!id) {
      sun = null;
      return;
    }
    trackSun(id, layout, date)
      .then((s) => {
        // Le circuit a pu changer pendant l'appel : ne pas écraser la course
        // du soleil d'un autre circuit avec une réponse en retard.
        if (setup.track_id === id && setup.track_layout === layout && setup.season_date === date) sun = s;
      })
      .catch(() => (sun = null));
  });

  const trackSupportsSeason = $derived(trackCspFeatures.includes("season"));
  const trackSupportsRain = $derived(trackCspFeatures.includes("rainfx"));

  // A car in the showcase never joins a grid (ESPACE§6): out of the pool,
  // and so out of the picker and of every random draw.
  const carPool = $derived(libCards.filter((c) => c.kind === "Car" && isPlayable(c)));
  /** Carte du circuit choisi — sert à connaître ses catégories (§5). */
  const trackCard = $derived(
    libCards.find((c) => c.kind === "Track" && c.id_interne === setup.track_id) ?? null,
  );
  const player = $derived(carPool.find((c) => c.id_interne === setup.car_id) ?? null);
  const currentWeather = $derived(weatherById(selectedIntent));

  // --- The opponents grid (CIBLE§3.3) -----------------------------------------
  //
  // Its pool, its liveries and every gesture on its rows live in `OpponentGrid`;
  // what stays here is what belongs to the screen: the dialogs and the
  // messages they leave in the banner.
  const grid = new OpponentGrid({
    get setup() {
      return setup;
    },
    get carPool() {
      return carPool;
    },
  });

  // --- Grilles enregistrées (§5) : two buttons and a dialog, as for sessions.
  let gridDialog = $state<"save" | "load" | null>(null);
  /** A saved grid or session on its way to a `.pitbox` (PITBOX§5.5, PITBOX§5.6). */
  let exporting = $state<{ request: ExportRequest; name: string } | null>(null);
  let savedGrids = $state<SavedGrid[]>([]);

  async function openGridDialog(mode: "save" | "load") {
    savedGrids = await listSavedGrids();
    gridDialog = mode;
  }

  async function doSaveGrid(name: string) {
    gridDialog = null;
    try {
      await saveGrid(grid.toSaved(name));
    } catch (e) {
      error = errorText(e);
    }
  }

  /** Une voiture disparue de la bibliothèque depuis l'enregistrement est
   * retirée en le disant, jamais en échouant. */
  async function doLoadGrid(name: string) {
    const saved = savedGrids.find((g) => g.name === name);
    gridDialog = null;
    if (!saved) return;
    const { kept, missing } = grid.loadSaved(saved);
    warning = missing ? t("launch.gridMissingCars", { count: missing }) : "";
    info = t("launch.gridLoaded", { name: saved.name, count: kept });
  }

  async function removeSavedGrid(name: string) {
    await deleteSavedGrid(name);
    savedGrids = await listSavedGrids();
  }

  /** Opponents sent from the car library (§7.4): the grid, on the
   * opponents page, under a type that fields one. `impose` invalidates any
   * draw already in flight, so the chosen cars are never written over by a
   * grid drawn for the occasion. */
  // **Through `sessionNav`, never `setup` alone**: the column's store is the
  // live type, and writing only this screen's copy left the column — and the
  // page shown — on Practice while the grid was being filled (reported). The
  // type is applied before the grid is imposed, so that a preset applied on
  // the way cannot fill it over.
  //
  // A grid empty beforehand is **set**, even on "add": arriving on a Race
  // fills an empty grid on its own (L5§1.5), and adding the chosen cars to
  // opponents nobody asked for would be the opposite of the gesture.
  async function applyOpponentsAction(action: OpponentsAction) {
    const wasEmpty = setup.opponents.length === 0;
    openGridForOpponents();
    if (setup.session_type !== sessionNav.type) await setSessionType(sessionNav.type);
    grid.impose(wasEmpty ? { ...action, mode: "set" } : action);
  }

  // --- Modale de sélection d'adversaire (SESSION§3) ---
  //
  // Elle reçoit **toute** la bibliothèque voitures, et surtout **l'état de
  // filtre du bloc lui-même** (CIBLE§3.3) — elle ne dérive plus rien. C'est plus
  // simple que ce qui était en place : il n'y a qu'un vivier, celui que la
  // barre de filtres montre, et la modale en est la vue détaillée. Retirer un
  // jeton dans la modale élargit donc aussi le vivier du `Fill` — ce sont les
  // deux gestes d'un seul et même ensemble, pas deux ensembles à réconcilier.
  let pickerIndex = $state<number | null>(null);
  let pickerAdding = $state(false);
  const pickerOpen = $derived(pickerAdding || pickerIndex != null);

  function openPicker(index: number) {
    pickerIndex = index;
  }
  function openAddPicker() {
    pickerAdding = true;
  }
  function closePicker() {
    pickerIndex = null;
    pickerAdding = false;
  }

  async function replaceOpponent(carId: string) {
    const i = pickerIndex;
    closePicker();
    if (i == null) return;
    await grid.replace(i, carId);
  }

  async function addOpponentsFromPicker(carIds: string[]) {
    closePicker();
    await grid.add(carIds);
  }

  /** Sur quelle page de l'écran on est (L5§1) — la sous-entrée n'existe
   * que sous un type qui aligne un plateau. */
  const onOpponentsPage = $derived(sessionNav.page === "opponents" && hasOpponents(sessionNav.type));

  /** Le circuit choisi n'est pas catégorisé comme circuit fermé, et le type
   * demandé se chronomètre au tour. Comparé sans le `#` : la catégorie est
   * stockée avec, mais un tag saisi à la main ou une règle personnalisée peut
   * l'écrire sans. */
  const trackNotCircuit = $derived.by(() => {
    const cats = trackCard?.categories ?? [];
    if (!cats.length) return false;
    if (setup.session_type !== "hotlap" && setup.session_type !== "race") return false;
    return !cats.some((c) => c.replace(/^#/, "").toLowerCase() === "circuit");
  });

  // --- Météo (intentions + température/vent, SESSION§3.3/SESSION§3) ---
  // Air, piste et vent sont des valeurs **recommandées** par météo+saison, mais
  // restent modifiables à la main (SESSION§3.3) : `typedTemps`/`typedWind`
  // gardent les valeurs que l'utilisateur a corrigées, pour ne plus
  // les écraser tant que la météo ou la saison ne change pas. Un changement de
  // météo ou de saison remet toujours des valeurs recommandées fraîches (reset
  // explicite) — même logique pour les deux, gardée séparément
  // parce qu'on peut vouloir corriger la température sans toucher au vent.
  // Les valeurs et pas un drapeau : la météo réelle écrit par-dessus, et la
  // quitter doit pouvoir les rendre (METEO§9.1).
  let typedTemps: TypedTemps | null = null;
  let typedWind: TypedWind | null = null;
  async function selectIntent(opt: WeatherOption) {
    if (!opt.available || !opt.weather) return;
    selectedIntent = opt.id;
    setup.weather = opt.weather;
    await refreshConditions(true);
  }
  // With a weather plan, the suggested air and wind come from the tile the plan
  // stands for — its first slot, or its intent (METEO§9.1). A new plan
  // suggests afresh, like a new tile; a correction holds until then.
  let planTile = $state("");
  // Leaving real weather, now or a past day's, gives the air and wind back:
  // the values typed by hand, else the chosen weather's suggestion. What the
  // real weather wrote (LiveWeatherPanel) would otherwise stay under a tile it
  // has nothing to do with (METEO§9.1).
  let lastReal = "";
  const realOf = (s: RaceSetup) => (s.weather_live ? "now" : s.weather_archive ? "past" : "");
  $effect(() => {
    const real = realOf(setup);
    if (lastReal && real !== lastReal && real !== "now") {
      untrack(() => {
        if (real === "") Object.assign(setup, typedTemps, typedWind);
        void refreshConditions(false);
      });
    }
    lastReal = real;
  });
  /** The plan a loaded session came with: read after the load, it is not a new
   * plan, and suggests nothing over the session's own air and wind. */
  let loadedPlan: RaceSetup["weather_plan"] = null;
  /** Sessions loaded: the conditions start afresh on each, the mode clicked and
   * what a mode left aside were of the one before. */
  let loads = $state(0);
  async function selectPlanWeather(tile: string | null) {
    const next = tile ?? "";
    if (next === planTile) return;
    planTile = next;
    await refreshConditions(!loadedPlan || setup.weather_plan !== loadedPlan);
  }
  async function refreshConditions(resetOverride: boolean) {
    if (resetOverride) {
      typedTemps = null;
      typedWind = null;
    }
    // The suggested air and wind are computed per tile: a condition of the full
    // list borrows its nearest tile's (METEO§9.1).
    const simple = weathers.some((w) => w.id === selectedIntent)
      ? selectedIntent
      : selectedIntent && tileOfCondition(selectedIntent as WeatherCondition);
    const intent = setup.weather_plan && planTile ? planTile : simple;
    if (!intent) return;
    const hour = setup.time_hours;
    const c = await weatherConditions(intent, hour, setup.season);
    // Another hour has already asked again: this answer is not the session's.
    if (setup.time_hours !== hour) return;
    // In Live, what the real weather decides comes from the track itself
    // (LiveWeatherPanel, METEO§9.1): a suggestion here would overwrite it. A
    // past day read decides the air and the wind (METEO§14).
    const live = setup.weather_live;
    const pastRead = !live && !!setup.weather_archive;
    if (!typedTemps && !live?.real_temperature) {
      if (!pastRead) setup.ambient_c = c.ambient;
      setup.road_c = c.road;
    } else if (typedTemps && setup.road_c === null) {
      // Held to its air, but its track was never said (a Content Manager
      // preset): the field would show 0.
      setup.road_c = c.road;
    }
    if (!typedWind && !live?.real_wind && !pastRead) {
      setup.wind_speed_kmh = c.wind_speed_kmh;
      setup.wind_direction_deg = c.wind_direction_deg;
    }
  }
  function overrideTemps() {
    typedTemps = tempsOf(setup);
  }
  function overrideWind() {
    typedWind = windOf(setup);
  }
  let lastHour = $state(-1);
  $effect(() => {
    if (setup.time_hours !== lastHour && selectedIntent) {
      lastHour = setup.time_hours;
      refreshConditions(false);
    }
  });
  // --- Mémorisation de la sélection + presets par type (SESSION§3) ---
  // The file and its format live in `launchState.ts` and `typePresets.ts`;
  // the screen only says when to write and applies what it reads back.
  let presets: TypePresets = {};
  let applying = false;

  function persistLaunchState() {
    if (!ready) return;
    saveLaunchState(selectionOf(setup), presets);
  }
  $effect(() => {
    void [setup.car_id, setup.car_skin, setup.track_id, setup.track_layout, setup.session_type, setup.opponents,
      setup.player_ballast, setup.player_restrictor];
    persistLaunchState();
  });

  function savePreset() {
    presets[setup.session_type] = presetFromSetup(
      setup,
      { count: grid.count, pool: grid.serializedPool(), pinned: grid.pinned, auto: isAuto(grid.mode) },
      selectedIntent,
      season,
    );
    persistLaunchState();
  }
  async function applyPreset(type: SessionType) {
    const p = presets[type];
    applying = true;
    if (p) {
      const v = readPreset(p);
      Object.assign(setup, v.setup);
      grid.count = v.opponentCount;
      grid.restorePool(p, player);
      // Par le store, qui est la valeur vivante : les écrire dans `setup` seul
      // laisserait la carte voiture du panneau gauche afficher les anciennes.
      // Pour ce même type, il est déjà à jour, et peut-être plus que le preset.
      if (carAssists.type !== type) setCarAssists(type, v.abs, v.tractionControl);
      applySeason(v.season);
      const opt = weatherById(v.intent);
      if (opt) await selectIntent(opt);
    }
    // Sans preset, les valeurs affichées deviennent celles de ce type.
    else carAssists.type = type;
    // Ne remplit que s'il n'y a vraiment rien à préserver (première visite
    // de l'écran course/trackday, ou aucun adversaire restauré) — jamais en
    // écrasant silencieusement un plateau déjà construit (SESSION§3.3, bug réel).
    //
    // Une course ouverte pour la première fois ne doit pas rester sans
    // adversaire : on doit pouvoir la lancer sans être allé sur la page
    // adversaires (L5§1.5).
    if (hasOpponents(type) && setup.opponents.length === 0) await grid.fill();
    applying = false;
  }
  async function setSessionType(type: SessionType) {
    if (type === setup.session_type) return;
    savePreset();
    setup.session_type = type;
    await applyPreset(type);
  }

  // --- The type comes from outside this screen (SESSION§1.1) ------------
  //
  // `sessionNav` is the live value, this screen copies it: the type is picked
  // in the gallery and shown by the column, while this screen is mounted only
  // as long as one looks at it. One direction only, as for the ballast and the
  // restrictor: the screen writes back to the store on a **load** (its own
  // mount, a saved session), never in reaction.
  $effect(() => {
    const wanted = sessionNav.type;
    if (!ready) return;
    if (untrack(() => setup.session_type) !== wanted) void setSessionType(wanted);
  });
  // Le type décide de ce qui est AFFICHÉ et de ce qui est envoyé au jeu, jamais
  // de ce qui est mémorisé (L5§1.4) : la page adversaires d'un type qui n'en a
  // pas se referme, le plateau reste intact derrière.
  $effect(() => {
    if (!hasOpponents(sessionNav.type) && sessionNav.page === "opponents") openSetupPage();
  });
  // What the session block of the column says (SESSION§1.1). Written from here
  // because it is known here; read there because it must show without changing
  // page. Not before the screen is ready: until then `setup` holds the
  // defaults, and the column would flash them over what it had read right.
  $effect(() => {
    const settings = summarySettings(setup);
    if (ready) sessionNav.settings[setup.session_type] = settings;
  });
  $effect(() => {
    if (!ready) return;
    sessionNav.count = setup.opponents.length;
    sessionNav.center = setup.ai_level;
    sessionNav.spread = setup.ai_spread;
    // What the page flags on its entry (L5§1.3, `gridAlert`): an empty pool, two
    // drivers under one identity, rows left outside the pool of a MANUAL grid.
    // A pool smaller than the grid is not one — a one-make race is a use case.
    sessionNav.alert = gridAlert({
      hasGrid: hasOpponents(setup.session_type),
      poolCount: grid.pool.length,
      duplicateDrivers: grid.duplicateDrivers,
      mode: grid.mode,
      outsideCount: grid.outside.length,
    });
  });

  // ABS et contrôle de traction : même circulation à sens unique que le lest
  // et la bride depuis qu'ils vivent dans la carte voiture (L5§2.2).
  $effect(() => {
    setup.abs = carAssists.abs;
    setup.traction_control = carAssists.tractionControl;
  });
  // Lest et bride : le store est la valeur vivante (il s'édite dans le panneau
  // gauche, toujours à l'écran), `setup` la recopie. **Un seul sens** — un
  // effet en retour ferait s'entre-réveiller les deux. Ce qui écrit dans
  // l'autre sens, c'est un chargement : preset, session enregistrée.
  $effect(() => {
    setup.player_ballast = playerHandicap.ballast;
    setup.player_restrictor = playerHandicap.restrictor;
  });

  // La garde d'activation de la colonne de session lit le plateau courant
  // (SESSION§3) : elle est rendue ailleurs, et n'a pas d'autre moyen de le voir.
  $effect(() => {
    setGridCars(setup.opponents.map((o) => o.car_id));
  });

  $effect(() => {
    void [setup.ai_level, setup.ai_spread, setup.aggression, setup.aggression_spread, setup.start_mode, setup.ghost_advantage,
      grid.count, grid.filters, grid.query, grid.pinned, grid.mode,
      setup.laps,
      setup.time_hours, setup.time_multiplier, setup.wear_follows_time, setup.weather_minutes, setup.penalties, setup.jump_start_penalty, setup.grip, setup.track_state,
      setup.practice_enabled, setup.practice_minutes, setup.qualify_minutes,
      setup.ghost_car, setup.practice_start, setup.damage, setup.fuel_rate, setup.tyre_wear, setup.tyre_blankets,
      selectedIntent, season, setup.weather_plan, setup.weather_pure_start, setup.weather_live,
      setup.abs, setup.traction_control, setup.ideal_line];
    if (ready && !applying && selectedIntent) savePreset();
  });

  // --- Chargement + résolution des défauts (SESSION§3) ---
  onMount(async () => {
    [weathers, conditionChoices, libCards, trackStateList, nationalityList] = await Promise.all([
      weatherOptions(),
      weatherConditionChoices().catch(() => []),
      listLibrary(),
      trackStates(),
      nationalities().catch(() => []),
    ]);

    const state = await loadLaunchState();
    presets = state.presets;
    const saved = state.selection;
    // Le type vient de la colonne de session, qui a hydraté le sien depuis ce
    // même fichier — attendre sa lecture plutôt que de relire la nôtre :
    // les deux se courent sinon après, et un type choisi dans la liste avant
    // que cet écran ne soit monté se ferait écraser par celui du disque.
    await sessionNavReady;
    setup.session_type = sessionNav.type;
    // Forces recalées à la relecture, pas seulement à l'édition : un plateau
    // enregistré quand le plancher était 60 porte des valeurs que Content
    // Manager n'accepte pas.
    //
    // Une force enregistrée avant les cellules `Auto` reste une valeur
    // **explicite**, elle ne devient pas `Auto` : rien ne distingue un nombre
    // tiré au hasard par l'ancienne génération d'un nombre posé à la main, et
    // effacer le second serait pire que garder le premier. Le champ se vide
    // d'un geste pour repasser en `Auto`.
    if (saved.opponents?.length) setup.opponents = saved.opponents.map(restoreOpponent);

    // La bibliothèque EST le sélecteur (SESSION§1) : voiture/circuit viennent du duo
    // de session choisi dans les bibliothèques — rien à choisir ici.
    syncFromSession();
    const first = weathers.find((w) => w.available);
    if (first) await selectIntent(first);
    await applyPreset(setup.session_type);
    if (setup.opponents.length) grid.count = setup.opponents.length;
    ready = true;
    // Migration depuis `localStorage`, ou simplement première écriture :
    // s'assure que `launch_state.json` reflète l'état actuel sans attendre un
    // changement de réglage par l'utilisateur.
    if (!state.fromFile) persistLaunchState();
  });

  // Applique le duo de session (SESSION§1) au setup : voiture, skin piloté, circuit,
  // layout. Repli sur le 1er installé si aucune sélection.
  function syncFromSession() {
    const c = nav.sessionCar;
    const tr = nav.sessionTrack;
    setup.car_id = c?.id ?? carPool[0]?.id_interne ?? "";
    // Skin de session choisi sur la fiche (SESSION§1), repli sur mémorisé.
    setup.car_skin = c?.skin ?? (c ? getPreferredSkin(c.id)?.id ?? null : null);
    setup.track_id = tr?.id ?? "";
    setup.track_layout = tr?.layout ?? null;
  }

  // Resynchronise si le duo change (l'utilisateur ouvre une autre voiture/
  // circuit dans la bibliothèque puis revient à la session).
  //
  // **Le plateau ne se régénère plus tout seul au changement de voiture**, et
  // c'est la disparition des onglets qui l'emporte (§4.1). La règle était
  // « régénérer sauf en mode libre, sauf si le plateau a été touché à la
  // main » — trois conditions pour deviner si le plateau appartenait encore à
  // l'utilisateur ou au vivier. Le vivier est maintenant un filtre, qu'un
  // changement de voiture ne déplace pas (les jetons `Model` et `Category`
  // portent une valeur), donc régénérer jetterait un plateau au profit d'un
  // tirage dans le **même** vivier. Le plateau ne change plus que sur un
  // geste : `Fill`, `Choose`.
  $effect(() => {
    void [nav.sessionCar?.id, nav.sessionCar?.skin, nav.sessionTrack?.id, nav.sessionTrack?.layout];
    if (!ready) return;
    syncFromSession();
  });

  // --- Launch (SESSION§2.3): the Steam gate and the sending live in
  // `launchSequence`; what stays is what the screen owns — the preset saved
  // first, and the banner that reports the outcome.
  const sequence = new LaunchSequence({
    canLaunch: () => !!setup.car_id && !!setup.track_id,
    run: doLaunch,
  });

  async function doLaunch() {
    savePreset();
    // L'avertissement de chargement porte sur ce qui n'a pas pu être rétabli :
    // une fois la session lancée telle qu'elle est, il n'a plus d'objet.
    error = ""; info = ""; warning = "";
    try {
      // The session as `Save session…` would write it, kept with the launch
      // (RESULTAT§2): what "Edit" will load again.
      await startSession(setup, "session", await currentSession(""));
      markStarting();
    } catch (e) {
      error = errorText(e);
    }
  }

  // Lancement immédiat demandé depuis le bouton rouge « Démarrer la session »
  // de la barre latérale (SESSION§3.3) : réactif plutôt que dans onMount, pour
  // couvrir aussi bien l'arrivée fraîche sur cet écran que le cas où il est
  // déjà ouvert (auquel cas onMount ne se redéclenche pas).
  $effect(() => {
    if (nav.autoLaunch && ready) {
      nav.autoLaunch = false;
      void sequence.launch();
    }
  });

  // "Edit" on a session of the history (RESULTAT§8): loaded like a saved
  // session, partial loading and its banner included. Same pattern.
  $effect(() => {
    const pending = nav.loadSession;
    if (pending && ready) {
      nav.loadSession = null;
      untrack(() => void doLoadSession(pending.session, pending.notes));
    }
  });

  // Action « adversaires » posée depuis la bibliothèque voitures (§6.3ter) :
  // même schéma que autoLaunch ci-dessus, consommée une fois l'écran prêt
  // (couvre l'arrivée fraîche sur cet écran comme le cas déjà ouvert).
  $effect(() => {
    if (nav.opponentsAction && ready) {
      const action = nav.opponentsAction;
      nav.opponentsAction = null;
      void applyOpponentsAction(action);
    }
  });

  // --- Saved sessions (SESSION§3.5): the list lives in `savedSessionList`, and
  // its two buttons in the session column, under the launch button. They save
  // the page's whole configuration, not the type or the grid — hence a place of
  // their own, apart from `Saved grids` (which moves only the opponents). The
  // dialog is rendered here because loading rewrites this screen's state.
  const sessions = savedSessions;
  // A toast that outlives the screen would undo into a grid nobody shows.
  onDestroy(dismissRedrawToast);
  $effect(() => {
    const type = setup.session_type;
    // Opening the dialog rereads the presets folder: the real scenario is to
    // compose a preset in Content Manager and come back, and it must show up
    // without restarting the app. Read first, before any exit — a dependency
    // read further down would never be recorded.
    void sessions.dialog;
    void sessions.refresh(type);
  });

  async function removeSavedSession(path: string) {
    try {
      await sessions.remove(path, setup.session_type);
    } catch (e) {
      error = errorText(e);
    }
  }

  /** The whole screen as a saved session: what `Save session…` writes, and
   * what a launch keeps with it. */
  async function currentSession(name: string): Promise<SavedSession> {
    // Skins de circuit actifs : état de déploiement, pas un champ de `setup` —
    // capturé ici pour pouvoir remettre le circuit dans l'apparence qu'il
    // avait quand la session a été enregistrée. Un échec de lecture ne doit
    // pas empêcher la sauvegarde du reste : liste vide plutôt que rien.
    const trackSkins = setup.track_id ? await listActiveTrackSkins(setup.track_id).catch(() => []) : [];
    return {
      name,
      savedAt: new Date().toISOString(),
      setup: $state.snapshot(setup),
      opponentCount: grid.count,
      gridFilters: grid.serializedPool(),
      gridPinned: [...grid.pinned],
      gridAuto: isAuto(grid.mode),
      season,
      intent: selectedIntent,
      trackSkins,
    };
  }

  async function doSaveSession(name: string) {
    error = "";
    try {
      await sessions.save(await currentSession(name), setup.session_type);
    } catch (e) {
      error = errorText(e);
    }
  }

  /** Charge une session enregistrée (SESSION§3.5) : réglages **et** duo de session
   * (voiture + skin piloté, circuit + tracé + skins de circuit).
   *
   * Rien n'est bloquant ici : un mod supprimé depuis la sauvegarde laisse la
   * sélection courante en place et se signale dans le bandeau d'avertissement,
   * plutôt que d'interrompre le chargement du reste. Une session enregistrée
   * survit à des années de bibliothèque remaniée — l'échec partiel est le cas
   * normal, pas l'exception. */
  async function doLoadSession(s: SavedSession, notes: string[] = []) {
    error = ""; info = ""; warning = "";
    // Ce qu'un preset Content Manager n'a pas pu porter (le skin du joueur
    // avant tout) arrive avec l'entrée et rejoint le bandeau : même endroit
    // que les mods disparus, pour la même raison — il n'y a rien à décider.
    const warnings: string[] = notes.map((k) => errorText(k));

    setup = loadedOver(setup, { ...s.setup, opponents: (s.setup.opponents ?? []).map(restoreOpponent) });
    // It runs as it was saved: its hour, its real weather or its plan are not
    // changes that suggest air and wind again.
    ({ temps: typedTemps, wind: typedWind } = typedBySession(setup));
    lastHour = setup.time_hours;
    lastReal = realOf(setup);
    loadedPlan = setup.weather_plan;
    planTile = "";
    loads += 1;
    // Par le store, qui est la valeur vivante : l'écrire dans `setup` seul
    // laisserait la carte du panneau gauche afficher l'ancienne.
    setPlayerHandicap(s.setup.player_ballast ?? 0, s.setup.player_restrictor ?? 0);
    setCarAssists(s.setup.session_type, s.setup.abs ?? "factory", s.setup.traction_control ?? "factory");
    // Le type fait partie de ce qui est rechargé, et il vit désormais dans la
    // colonne de session : sans ça, la liste resterait sur l'ancien.
    sessionNav.type = s.setup.session_type;
    grid.count = s.opponentCount;
    // Même migration que pour un preset par type : une sauvegarde d'avant les
    // jetons retrouve son vivier, elle ne retombe pas sur les défauts.
    grid.restorePool(
      {
        grid_filters: s.gridFilters,
        grid_pinned: s.gridPinned,
        grid_auto: s.gridAuto,
        grid_mode: s.gridMode,
        category_selection: s.categorySelection,
      },
      player,
    );
    season = s.season;
    selectedIntent = s.intent;
    void refreshConditions(false);

    await restoreCar(s.setup.car_id, s.setup.car_skin, libCards, (id) => grid.ensureSkins(id), warnings);
    await restoreTrack(s.setup.track_id, s.setup.track_layout, s.trackSkins, libCards, warnings);

    // Réaligne `setup` sur le duo de session : `pickSession` l'a mis à jour
    // pour ce qui a été retrouvé, et pour ce qui manquait c'est la sélection
    // courante qui fait foi. Sans cet appel, l'id d'un mod disparu resterait
    // dans `setup` et partirait tel quel au lancement quand NI la voiture NI
    // le circuit n'ont pu être rétablis — aucun `pickSession` n'ayant eu lieu,
    // l'effet de resynchronisation ne passe pas de lui-même.
    syncFromSession();

    warning = warnings.join(" ");
  }
</script>

<div class="flow">
  <!-- Le titre suit la navigation (L5§1.6) : le type, puis le type et sa
       page adversaires. Lu dans la navigation et non dans `setup`, qui porte le
       type par défaut tant que l'écran charge.
       Save/Load session… ont quitté cet en-tête pour la colonne, sous le bouton
       de lancement : à côté des boutons de la grille ils se lisaient comme une
       même famille, et on ne savait plus ce qui enregistrait quoi. -->
  <header class="bar">
    <h1 class="lbl-screen">
      {t(`launch.type.${sessionNav.type}`)}{#if onOpponentsPage}<span class="crumb"
          >&nbsp;· {t("launch.opponentsLabel")}</span
        >{/if}
    </h1>
  </header>

  <!-- The game's state, not the request's (SESSION§2.4): it follows the game
       to its end, and says so when CM never started it. -->
  {#if gameSession.phase === "starting"}
    <div class="ok">{t("launch.launchSuccess")}</div>
  {:else if gameSession.phase === "running"}
    <div class="ok">{t("launch.gameRunning")}</div>
  {:else if gameSession.stalled}
    <div class="warnbox banner">⚠ {t("launch.gameNotStarted")}</div>
  {/if}
  {#if info}<div class="ok">{info}</div>{/if}
  {#if error}<div class="errbox">{error}</div>{/if}
  {#if warning}<div class="warnbox banner">⚠ {warning}</div>{/if}

  {#if !ready}
    <LoadingState />
  {:else if onOpponentsPage}
    <!-- LA PAGE ADVERSAIRES (L5§5) : un seul enchaînement, pleine largeur,
         sans césure de carte entre le générateur et sa sortie. Le bloc du haut
         configure un générateur, le plateau en EST la sortie — séparés par une
         gouttière, trois liens réels devenaient invisibles : la bannière de
         vivier explique le contenu du plateau, `Tirer au hasard` et
         `Régénérer` font des choses voisines, et la colonne « Force » réagit à
         un curseur hors de vue. -->
    <div class="body">
      <div class="oppopage">
        <OpponentsBlock
          {setup}
          opponentCount={grid.count}
          defs={grid.defs}
          bind:filters={grid.filters}
          bind:pinned={grid.pinned}
          bind:query={grid.query}
          index={grid.index}
          poolCount={grid.pool.length}
          playerCard={player}
          oncountchange={(n) => grid.setCount(n)}
        />
        <GridBlock
          {setup}
          {carPool}
          skinsByCarId={grid.skinsByCarId}
          index={grid.index}
          poolCount={grid.pool.length}
          {nationalityList}
          duplicateDrivers={grid.duplicateDrivers}
          mode={grid.mode}
          outside={grid.outside}
          onredraw={() => void grid.redraw("redraw")}
          onremoveoutside={() => grid.removeOutside()}
          onchoose={openAddPicker}
          onremove={(i) => grid.remove(i)}
          onduplicate={(i) => grid.duplicate(i)}
          onsetlevel={(i, raw) => grid.setLevel(i, raw)}
          onsetaggression={(i, raw) => grid.setAggression(i, raw)}
          onsetcell={(i, patch) => grid.setCell(i, patch)}
          onsavegrid={() => void openGridDialog("save")}
          onloadgrid={() => void openGridDialog("load")}
          onopenpicker={openPicker}
        />
      </div>
    </div>
  {:else}
    <div class="body">
      <div class="cols">
        <!-- LA SESSION ET SES RÈGLES, puis les conditions dessous.
             Un réglage se range selon sa PORTÉE, jamais selon sa fréquence
             d'usage : ce qui porte sur la voiture est dans le panneau gauche,
             ce qui porte sur les conditions dans leur bloc, ce qui porte sur
             les adversaires a sa page. -->
        <div>
          <!-- Un hotlap et une course supposent un tracé qui boucle et qu'on
               chronomètre ; sur une montée ou un point-à-point, elles partent
               mais ne veulent rien dire. On avertit sans bloquer — l'app
               n'arbitre pas ce que l'utilisateur a le droit de lancer, et la
               catégorie vient de règles que lui-même peut modifier.
               Au niveau de la page depuis que le type n'a plus de bloc : c'est
               le couple type + circuit qui est en cause, pas un réglage. -->
          {#if trackNotCircuit}
            <p class="warnbox banner-warn">⚠ {t("launch.trackNotCircuitWarning")}</p>
          {/if}

          <!-- Side by side: session options hold a handful of short fields and
               need little width. -->
          <div class="pair">
            <SessionOptionsBlock {setup} />
            <SimulationBlock {setup} />
          </div>
        </div>

        <!-- CONDITIONS — en un seul bloc (L5§4), sous la session.
             `Track condition` et `Weather` étaient deux cartes, et la première
             entrée de l'état de piste est « Auto (posé par la météo) » : une
             entrée qui nomme sa voisine ne se lit que si cette voisine est sous
             les yeux. Elles n'étaient pas voisines par commodité de mise en
             page, elles ne faisaient qu'un. -->
        <div>
          {#key loads}
            <ConditionsBlock
              {setup}
              {weathers}
              conditions={conditionChoices}
              {selectedIntent}
              {currentWeather}
              {trackSupportsSeason}
              {sun}
              {trackSupportsRain}
              {season}
              states={trackStateList}
              onselectintent={selectIntent}
              onselectseason={selectSeason}
              onoverridetemps={overrideTemps}
              onoverridewind={overrideWind}
              onplanweather={selectPlanWeather}
            />
          {/key}
        </div>
      </div>
    </div>
  {/if}
</div>

{#if sessions.dialog}
  <NamedListDialog
    mode={sessions.dialog}
    searchable
    title={t(sessions.dialog === "save" ? "launch.saveSessionTitle" : "launch.loadSessionTitle")}
    placeholder={t(sessions.dialog === "save" ? "launch.sessionNamePlaceholder" : "launch.sessionSearchPlaceholder")}
    emptyText={t("launch.noSavedSessions")}
    entries={sessions.entries.map((e) => ({
      id: e.path,
      name: e.name,
      meta: savedSessionMeta(e, libCards),
      badge:
        e.origin === "cm"
          ? t("launch.fromCm")
          : e.session?.proposedBy
            ? t("launch.proposedBy", { client: e.session.proposedBy })
            : undefined,
      deletable: e.origin === "pitbox",
      disabled: !e.session,
    }))}
    onsave={(name) => void doSaveSession(name)}
    onpick={(path) => {
      const e = sessions.entries.find((x) => x.path === path);
      sessions.dialog = null;
      if (e?.session) void doLoadSession(e.session, e.notes);
    }}
    ondelete={(path) => void removeSavedSession(path)}
    onexport={(path) => {
      sessions.dialog = null;
      exporting = { request: { kind: "session", path }, name: sessions.entries.find((x) => x.path === path)?.name ?? "" };
    }}
    onclose={() => (sessions.dialog = null)}
  />
{/if}

{#if gridDialog}
  <NamedListDialog
    mode={gridDialog}
    searchable
    title={t(gridDialog === "save" ? "launch.saveGridTitle" : "launch.loadGridTitle")}
    placeholder={t(gridDialog === "save" ? "launch.gridNamePlaceholder" : "launch.gridSearchPlaceholder")}
    emptyText={t("launch.noSavedGrids")}
    entries={savedGrids.map((g) => ({
      name: g.name,
      meta: t("launch.gridAiCount", { count: g.opponents.length }),
      badge: g.fromCm
        ? t("launch.fromCm")
        : g.proposedBy
          ? t("launch.proposedBy", { client: g.proposedBy })
          : undefined,
    }))}
    onsave={(name) => void doSaveGrid(name)}
    onpick={(name) => void doLoadGrid(name)}
    ondelete={(name) => void removeSavedGrid(name)}
    onexport={(name) => {
      gridDialog = null;
      exporting = { request: { kind: "grid", name }, name };
    }}
    onclose={() => (gridDialog = null)}
  />
{/if}

{#if exporting}
  <ExportDialog request={exporting.request} name={exporting.name} onclose={() => (exporting = null)} />
{/if}

{#if pickerOpen}
  <OpponentPicker
    pool={carPool}
    mode={pickerIndex != null ? "replace" : "add"}
    bind:filters={grid.filters}
    bind:pinned={grid.pinned}
    bind:query={grid.query}
    perfRefId={setup.car_id}
    gridCount={setup.opponents.length}
    gridTarget={grid.count}
    slotNumber={(pickerIndex ?? 0) + 1}
    currentCarId={pickerIndex != null ? setup.opponents[pickerIndex].car_id : null}
    onadd={addOpponentsFromPicker}
    onreplace={replaceOpponent}
    onclose={closePicker}
  />
{/if}

<SteamPrompt {sequence} />

<style>
  /* Écran plein-page (AppShell rend `.content.fixed` pour "race", comme la
     bibliothèque) : .flow gère lui-même son défilement — plus de hack de
     marge négative pour compenser le padding du parent. */
  .flow {
    /* The width of the screen's content, shared by both pages and by the
       title bar that must line up with them (see `.cols`). */
    --session-max: 1400px;
    height: 100%;
    overflow-y: auto;
    position: relative;
  }
  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    /* The bar runs the full width, its title and buttons over the content's
       edges: once the content is capped and centred, a title left at 32px
       would hang far off to its left. Same arithmetic as `.body` (32px of
       padding around a centred `--session-max`). */
    padding: 14px max(32px, calc((100% - var(--session-max)) / 2));
    border-bottom: 1px solid var(--line);
    background: var(--panel2);
    position: sticky;
    top: 0;
    z-index: 10;
  }
  /* Taille/graisse viennent de `.lbl-screen` (global, harmonisation §chantier
     libellés) — même traitement que le h2 de Transversal (« Add-ons
     voiture »). */
  h1 {
    flex: 1;
  }
  /* Le fil d'Ariane du titre : la sous-entrée, dans le gris du sous-titre —
     ce qui est en gras, c'est le type, pas la page. */
  .crumb {
    color: var(--muted);
    font-weight: 400;
  }
  .ok,
  .errbox,
  .banner {
    margin: 14px 32px 0;
  }
  .banner {
    padding: 10px 12px;
    font-size: 12px;
  }
  .ok {
    background: var(--green-dim);
    border: 1px solid var(--green-border);
    color: var(--green);
  }
  /* Le seuil de mise en page est une requête de **conteneur** et non de média :
     ce qui décide, c'est la largeur réellement reçue par le corps de l'écran —
     le rail de navigation et la colonne de session ont déjà pris la leur — et
     le zoom d'interface déplace la largeur de la fenêtre sans rien changer à
     celle-là. */
  .body {
    container: session / inline-size;
    padding: 22px 32px 40px;
  }

  /* Centré et plafonné, jamais collé à un bord.
     Le plafond (`--session-max`, 1400 px) a été abaissé de 1720 px sur retour
     UX : en plein écran sur un grand moniteur, les blocs étirés laissaient de
     grands vides à droite de leurs champs. Il se voit donc désormais sur une
     grande fenêtre — c'est voulu. Ce qui protège les
     curseurs d'une course souris absurde n'est pas lui mais la mise en colonnes
     des blocs eux-mêmes — trois curseurs côte à côte dans Simulation, une
     largeur fixe pour les deux fourchettes. */
  /* La page adversaires : un seul enchaînement vertical, pleine largeur, sans
     cadre entre le générateur et sa sortie (CIBLE§5.1). Le plafond est celui des
     deux colonnes, pour que le passage d'une page à l'autre ne déplace pas les
     bords de l'écran. */
  .oppopage {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: var(--session-max);
    margin-inline: auto;
  }
  /* Le bandeau de type + circuit, au-dessus du premier bloc de la colonne. */
  .banner-warn {
    margin-bottom: 14px;
  }
  /* Session options and simulation side by side, the conditions below on the
     whole width (SESSION§3): the conditions — weather bands, day/night band,
     track state — are the block that needs width most. The blocks' own bottom
     margin spaces the rows; the cap is the opponents page's, so switching
     pages does not move the edges of the screen. */
  .cols {
    display: flex;
    flex-direction: column;
    max-width: var(--session-max);
    margin-inline: auto;
  }
  .pair {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.5fr);
    gap: 0 14px;
    align-items: start;
  }
  /* A container query, not a media query: the width that counts is what the
     screen body receives, after the rail and the session column (CLAUDE.md). */
  @container session (max-width: 860px) {
    .pair {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
