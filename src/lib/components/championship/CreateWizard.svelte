<script lang="ts">
  // The creation wizard (CHAMP§14.1bis): five steps, each with its default —
  // « Continue » five times makes a season one can run. The steps on the
  // left, the step in the middle, the season taking shape on the right.
  // Nothing is created before « Create » or « Save as draft ».
  import { onDestroy, onMount, untrack } from "svelte";
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { setSectionGuard } from "$lib/shell/nav.svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { i18n, t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { listLibrary, previewSrc, type ModCard } from "$lib/library/library";
  import { CarSkins } from "$lib/launch/carSkins.svelte";
  import {
    advisedSettings,
    roundWeekends,
    type RoundWeekend,
    championshipCarClasses,
    disciplineFits,
    carLiveries,
    trackLayouts,
    listRulesets,
    listTeams,
    teamDisciplines,
    teamSeasons,
    trackAliases,
    type Ruleset,
    type SeasonSettings,
    type Team,
  } from "$lib/championship/championship";
  import {
    disciplineName,
    carClassName,
    durationText,
    lengthText,
    categoryName,
    classCountsText,
    counted,
    realCalendarLabel,
    realFieldLine,
    rulesetName,
  } from "$lib/championship/labels";
  import {
    MINE,
    SHARES,
    fieldPlanOf,
    defaultPlayerCategory,
    installedSuggested as installedSuggestedCars,
    seasonCars,
    disciplinePick,
    carFits,
    chronological,
    liveryOrder,
    ofEra,
    otherCategories,
    shiftedBands,
    type Fits,
    type PoolChoice,
    plannedCalendar,
    refreshRounds,
    calendarCandidates,
    recognizedCircuits,
    acceptedLayout,
    mainLayout,
    roundPlan,
    spreadDefault,
    lengthsRecap,
    type PlannedRound,
    averageRoundMinutes,
    ESTIMATED_LAP_METRES,
    plannedWeekend,
    presetOf,
    realWeekendOf,
    roundCounts,
    roundDate,
    type PracticeChoice,
    type QualifyingChoice,
    type Share,
    type WeekendChoice,
  } from "$lib/championship/wizard";
  import { WizardPool } from "$lib/championship/wizardPool.svelte";
  import { defaultWeather } from "$lib/championship/realWeather";
  import { createFromWizard, teamOfCar, trackFacts, type WeatherKind, type WizardChoice } from "$lib/championship/wizardCreate";
  import { drawField, drawnTeams, placeFor, type FieldInput, type FieldUnit } from "$lib/championship/fieldDraw";
  import { classTotals } from "$lib/championship/generator";
  import { carPerf } from "$lib/detail/carSpecs";
  import { familiesOfTags, familyLookup, familyTagsOf } from "$lib/library/families";
  import { categoryFamilies, loadFamilies } from "$lib/library/familyTable.svelte";
  import type { WeatherIntent } from "$lib/weather/weather";
  import LoadingState from "$lib/components/ui/LoadingState.svelte";
  import Seg from "$lib/components/ui/Seg.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import OpponentPicker from "$lib/components/launch/OpponentPicker.svelte";
  import type { FilterMap } from "$lib/library/filters";
  import WizardSeason from "./WizardSeason.svelte";
  import CategoryExplainer from "./CategoryExplainer.svelte";
  import OpponentStrength from "./OpponentStrength.svelte";
  import Calendar from "@lucide/svelte/icons/calendar";
  import { scrollToTop } from "$lib/shell/shellScroll";
  import { isSprintWeekend } from "$lib/championship/weekend";
  import CarSheet from "$lib/components/launch/CarSheet.svelte";
  import WizardFuel from "./WizardFuel.svelte";
  import WizardGrid from "./WizardGrid.svelte";
  import WizardNumbers from "./WizardNumbers.svelte";
  import WizardDiscipline from "./WizardDiscipline.svelte";
  import WizardOpponents from "./WizardOpponents.svelte";
  import WizardWeekend from "./WizardWeekend.svelte";
  import WizardTeams, { type TeamsMode } from "./WizardTeams.svelte";
  import WizardRounds from "./WizardRounds.svelte";
  import SeasonWeather from "./SeasonWeather.svelte";

  let {
    onclose,
    oncreated,
    onimport,
    start,
  }: {
    onclose: () => void;
    oncreated: (id: string) => void;
    onimport: () => void;
    /** The discipline already picked, from the empty list: on to its seasons. */
    start?: string;
  } = $props();

  const STEPS = ["discipline", "season", "weekend", "field", "calendar"] as const;

  let rulesets = $state<Ruleset[]>([]);
  let cars = $state<ModCard[]>([]);
  let tracks = $state<ModCard[]>([]);
  let teams = $state<Team[]>([]);
  let seasonsOfTeam = $state<Record<string, string[]>>({});
  let disciplinesOfTeam = $state<Record<string, string[]>>({});
  let fits = $state<Fits | null>(null);
  let aliases = $state<Record<string, string[]>>({});
  /** Each installed car's liveries. */
  let liveryIds = $state.raw<Record<string, string[]>>({});
  const liveriesOf = $derived(Object.fromEntries(Object.entries(liveryIds).map(([id, l]) => [id, l.length])));
  let loaded = $state(false);
  let error = $state<string | null>(null);
  let busy = $state(false);

  let step = $state(0);
  let reached = $state(0);
  let discipline = $state(untrack(() => start) ?? "touring");
  let rulesetId = $state("");
  let share = $state<Share>("half");
  let custom = $state(50);
  // Preset by the share, changed at will (CHAMP§14.1bis).
  let practice = $state<PracticeChoice>("short");
  let qualifying = $state<QualifyingChoice>("short");
  let timeFollows = $state(true);
  let wearFollows = $state(true);
  let counts = $state<Record<string, number>>({});
  let perTeam = $state(2);
  let teamsMode = $state<TeamsMode>("create");
  let picked = $state<string[]>([]);
  let playerCar = $state("");
  // `null`: the default, which follows the player's car's class.
  let chosenCategory = $state<string | null>(null);
  let length = $state<"short" | "half" | "full">("full");
  // The player's car picker, the saved teams of every discipline, and the
  // season's weather (CHAMP§14.1bis).
  let picking = $state<"player" | "pool" | "team" | null>(null);
  let filters = $state<FilterMap>({});
  let pinned = $state<string[]>([]);
  let query = $state("");
  /** The next choice starts from the whole list again. */
  function closePicker() {
    picking = null;
    filters = {};
    pinned = [];
    query = "";
  }
  let numbersOpen = $state(false);
  // The cars put in a team by hand, by the team's key, and the team looked at;
  // `null`: the player's (CHAMP§14.1bis).
  let byHand = $state<Record<string, string>>({});
  let looked = $state<string | null>(null);
  let allTeams = $state(false);
  // `null`: the default, which follows the calendar's dates.
  let chosenWeather = $state<WeatherKind | null>(null);
  let intent = $state<WeatherIntent>("dry");
  let name = $state("");
  // The opponents' level and aggression; the season's advice once read.
  let aiLevel = $state(95);
  let aggression = $state(0);
  let fixedSky = $state<string | null>(null);
  let airC = $state(22);
  let hour = $state(14);
  let nameTouched = $state(false);

  /** The library's tracks, each with what its layouts say of themselves. */
  const tracksOf = (lib: ModCard[], facts: Awaited<ReturnType<typeof trackLayouts>>) =>
    lib.filter((m) => m.kind === "Track").map((m) => ({ ...m, layout_facts: facts[m.id_interne] }));

  // « Championships » in the rail, or any other section: the wizard is left,
  // asked first once a step is passed (CHAMP§14.1bis).
  setSectionGuard(async () => {
    if (reached > 0) {
      const ok = await confirm(t("championship.wizard.leaveConfirm"), {
        title: t("championship.list.new"),
        kind: "warning",
      });
      if (!ok) return false;
    }
    onclose();
    return true;
  });
  onDestroy(() => setSectionGuard(null));

  onMount(async () => {
    try {
      const [r, lib, tm, ts, td, f, al, byCar, facts] = await Promise.all([
        listRulesets(),
        listLibrary(),
        listTeams(),
        teamSeasons(),
        teamDisciplines(),
        disciplineFits(),
        trackAliases(),
        carLiveries(),
        trackLayouts(),
        loadFamilies(),
      ]);
      liveryIds = byCar;
      disciplinesOfTeam = td;
      fits = f;
      aliases = al;
      rulesets = r;
      cars = lib.filter((m) => m.kind === "Car");
      tracks = tracksOf(lib, facts);
      teams = tm;
      seasonsOfTeam = ts;
      if (start) openDiscipline(start);
      else pickDiscipline(discipline);
    } catch (e) {
      error = errorText(e);
    } finally {
      loaded = true;
    }
  });

  const nameOf = (id: string) => (id === MINE ? t("disciplines.sheet.mine") : disciplineName(id));
  const ofDiscipline = (id: string) => rulesets.filter((r) => (id === MINE ? !r.builtin : r.builtin && r.discipline === id));

  /** A discipline's default: `disciplinePick`. */
  function pickDiscipline(id: string) {
    discipline = id;
    const pick = disciplinePick(ofDiscipline(id));
    if (pick) pickRuleset(pick.id);
  }

  /** A double click on a discipline: picked, and on to its seasons. */
  function openDiscipline(id: string) {
    pickDiscipline(id);
    if (ruleset) go(step + 1);
  }

  /** A ruleset's defaults: its field, its calendar, its real weather offer. */
  function pickRuleset(id: string) {
    rulesetId = id;
    const r = rulesets.find((x) => x.id === id);
    if (!r) return;
    const plan = fieldPlanOf(r.categories, r.real?.field ?? null, 10);
    counts = plan.counts;
    perTeam = plan.perTeam;
    teamsMode = r.team.no_standings ? "none" : "create";
    playerCar = defaultPlayerCar(r, null);
    chosenCategory = null;
    pickPool(null);
    pool.manual = [];
    edited = null;
    chosenWeather = null;
    chosenSpread = null;
    if (!nameTouched) name = rulesetName(r);
  }

  /** Another choice of opponents: the cars put by hand were of the last one. */
  function pickPool(k: PoolChoice | null, years?: [number, number]) {
    if (years) pool.pickYears(years);
    else pool.pick(k);
    byHand = {};
    looked = null;
  }

  /** The player's car a ruleset starts with: its first suggested car
   * installed, else the car of its discipline closest to its year — among
   * the cars its classes take once `members` are known. */
  function defaultPlayerCar(r: Ruleset, members: Record<string, string> | null): string {
    const ok = (id: string) => !members || id in members;
    const fit = fitOf(r);
    const fitting = fit ? seasonCars(cars, fit, r.season).filter((m) => ok(m.id_interne)) : [];
    return installedSuggested(r).find(ok) ?? fitting[0]?.id_interne ?? cars[0]?.id_interne ?? "";
  }

  const ruleset = $derived(rulesets.find((r) => r.id === rulesetId) ?? null);
  const installedSuggested = (r: Ruleset) => installedSuggestedCars(r.suggested_cars, cars);
  /** What goes with the ruleset's discipline; none for a ruleset of the user's without one. */
  const fitOf = (r: Ruleset | null) => (r?.discipline && fits?.disciplines[r.discipline]) || null;
  const fit = $derived(fitOf(ruleset));

  // Step 3: the weekend at its share.
  // The weekend a new season of the ruleset starts on, as the backend copies
  // its advice in: the advice names a weekend, not always a template.
  let advised = $state<SeasonSettings | null>(null);
  // The real calendar's own weekends, a sprint one for one (CHAMP§6.3).
  let weekends = $state<RoundWeekend[]>([]);
  $effect(() => {
    const id = rulesetId;
    if (!id) return;
    let current = true;
    Promise.all([advisedSettings(id), roundWeekends(id)])
      .then(([s, rounds]) => {
        if (!current) return;
        advised = s;
        weekends = rounds;
        // The generator's defaults (CHAMP§7.1), the season's own advice.
        aiLevel = s.ai_level;
        aggression = s.aggression;
        // The season's default conditions, which « Fixed » sets (CHAMP§5.3).
        const w = s.conditions.weather;
        fixedSky = w.type === "simple" ? w.weather : null;
        airC = s.conditions.ambient_c ?? 22;
        hour = s.conditions.time_hours;
      })
      .catch((e) => (error = errorText(e)));
    return () => (current = false);
  });
  const format = $derived(advised?.format ?? []);
  const baseLengths = $derived(advised?.conditions ?? { practice_min: 0, qualifying_min: 0, race_laps: 0 });
  const shareValue = $derived(share === "custom" ? custom / 100 : SHARES[share]);
  const real = $derived(ruleset ? realWeekendOf(ruleset) : []);
  const choice = $derived<WeekendChoice>({ share: shareValue, practice, qualifying });

  // Step 4: the field.
  const total = $derived(Object.values(counts).reduce((a, b) => a + b, 0));
  const fieldPlan = $derived(ruleset ? fieldPlanOf(ruleset.categories, ruleset.real?.field ?? null, 10) : null);
  const teamed = $derived(fieldPlan?.teamed ?? null);
  // A per-class field: its classes in the ruleset's order, and each installed
  // car's class (CHAMP§14.1bis).
  const classRows = $derived(fieldPlan?.classes ? (ruleset?.car_classes.filter((c) => c.id in counts) ?? []) : []);
  let classOf = $state<Record<string, string>>({});
  // The cars a tag, not only the family, puts in one of the classes.
  let classTagged = $state<Record<string, string>>({});
  // The class of each car the ruleset takes, field per class or not: the
  // player's car is one of them (CHAMP§14.1bis).
  let memberOf = $state<Record<string, string> | null>(null);
  $effect(() => {
    const classes = ruleset?.car_classes.length ? ruleset.car_classes : null;
    const perClass = !!fieldPlan?.classes;
    const all = cars.map((m) => m.id_interne);
    classOf = {};
    classTagged = {};
    memberOf = null;
    if (!classes) return;
    let current = true;
    const asked = $state.snapshot(classes);
    Promise.all([
      championshipCarClasses(all, asked),
      perClass ? championshipCarClasses(all, asked.map((k) => ({ ...k, families: [] }))) : {},
    ])
      .then(([x, tagged]) => {
        if (!current) return;
        memberOf = x;
        if (!perClass) return;
        classOf = x;
        classTagged = tagged;
      })
      .catch((e) => (error = errorText(e)));
    return () => (current = false);
  });
  /** A car the ruleset's classes take; any, for a ruleset without classes. */
  const ofRuleset = (m: ModCard) => !memberOf || m.id_interne in memberOf;
  /** What goes with the discipline and the ruleset's classes. */
  const goesWithSeason = (m: ModCard) => !!fit && (pool.tagged(m) || carFits(m, fit)) && ofRuleset(m);
  // The player's car once the classes are known: the one picked by default
  // may be of none (a GT2 for a GT3 season).
  $effect(() => {
    const members = memberOf;
    const r = ruleset;
    const car = untrack(() => playerCar);
    if (!members || !r || car in members) return;
    playerCar = defaultPlayerCar(r, members);
  });
  const playerCategory = $derived(
    chosenCategory ??
      defaultPlayerCategory(
        ruleset?.categories ?? [],
        fieldPlan,
        classOf[playerCar] ?? classRows.find((c) => counts[c.id] > 0)?.id,
      ),
  );
  /** The class colours, told apart by lightness too (CHAMP§14.1bis). */
  const CLASS_COLORS = ["var(--txt)", "var(--blue)", "var(--orange)", "var(--muted)"];
  const classColor = (id: string) => CLASS_COLORS[Math.min(classRows.findIndex((c) => c.id === id), CLASS_COLORS.length - 1)] ?? "var(--muted)";
  // A changed number offers the real field back.
  const fieldChanged = $derived(
    !!ruleset?.real?.field && !!fieldPlan && (perTeam !== fieldPlan.perTeam || Object.entries(fieldPlan.counts).some(([k, n]) => counts[k] !== n)),
  );
  function resetField() {
    if (!fieldPlan) return;
    counts = { ...fieldPlan.counts };
    perTeam = fieldPlan.perTeam;
  }

  const places = $derived(total - 1);
  const cardOf = $derived(new Map(cars.map((m) => [m.id_interne, m])));
  const pool = new WizardPool(
    () => ({ ruleset, cars, cardOf, fit, playerCar, counts, places, classRows, classOf, classTagged, liveriesOf }),
    (e) => (error = errorText(e)),
  );
  const carName = (id: string) => cardOf.get(id)?.display_name ?? id;
  const playerYear = $derived(cardOf.get(playerCar)?.year);

  // The field itself, drawn as the creation draws it (CHAMP§14.1bis).
  const sameCar = $derived(pool.choice === "same_car");
  const liveryFacts = $derived(pool.liveries.map((l) => ({ id: l.id, team: l.team })));
  const close = $derived(
    Object.fromEntries(cars.map((m) => [m.id_interne, { year: m.year, ratio: carPerf(m.bhp, m.weight).ratio }])),
  );
  /** How far the level moves the categories' bands. */
  const bandShift = $derived(aiLevel - (advised?.ai_level ?? aiLevel));
  const fieldInput = $derived<FieldInput>({
    plan: { counts, perTeam, teamed, classes: fieldPlan?.classes },
    categories: shiftedBands(ruleset?.categories ?? [], bandShift),
    playerCategory,
    inTeams: teamsMode !== "none",
    playerCar,
    playerSkin: sameCar ? pool.playerSkin : null,
    pool: pool.ids,
    sameCar: sameCar ? liveryOrder(pool.liveries, perTeam, pool.playerSkin) : null,
    liveries: liveryIds,
    close,
    classOf,
    byHand,
  });
  const draw = $derived(drawField(fieldInput));
  const teamLabels = $derived.by(() => {
    const made = drawnTeams(draw.units, sameCar ? liveryFacts : null, (id) => teamOfCar(carName(id)));
    if (teamsMode !== "saved") return made;
    return made.map((_, i) => teams.find((x) => x.id === picked[i]) ?? null);
  });
  /** The classes read: before, a per-class field would be drawn without them. */
  const classesRead = $derived(!ruleset?.car_classes.length || memberOf !== null);
  const hasPlayer = (u: FieldUnit) => u.entries.some((e) => e.is_player);
  const shown = $derived(draw.units.find((u) => u.key === looked) ?? draw.units.find(hasPlayer)!);
  const shownTeam = $derived(shown.team ? teamLabels[draw.units.filter((u) => u.team).indexOf(shown)] : null);
  // The drawn cars' liveries as they show, read once per car.
  const skins = new CarSkins();
  $effect(() => {
    if (STEPS[step] === "field") skins.want(draw.entries.map((e) => e.car_id));
  });
  // The cars left out and why: the discipline's families in another category,
  // and the pool's cars no place was left for. One of no class of a per-class
  // field has nowhere to go: not offered.
  const others = $derived.by(() => {
    if (!fit || classRows.length || sameCar || pool.choice === "manual") return [];
    const families = categoryFamilies();
    const lookup = familyLookup(families);
    const seated = new Set(draw.entries.map((e) => e.car_id));
    return otherCategories(
      cars,
      fit,
      ruleset?.season ?? null,
      (c) => familiesOfTags(familyTagsOf(c), lookup, families, c.class_family),
      pool.choice === "family" || pool.choice === "era",
    ).filter(
      (id) =>
        !seated.has(id) &&
        !draw.unused.includes(id) &&
        (pool.choice !== "era" || pool.inEraYears(cardOf.get(id)?.year ?? null)),
    );
  });
  function bringIn(id: string) {
    const key = placeFor(draw, classRows.length ? classOf[id] : "", byHand);
    if (!key) return;
    byHand[key] = id;
    looked = key;
  }
  function drive() {
    playerCar = shown.car;
    delete byHand[shown.key];
    looked = null;
  }

  // Step 5: the calendar.
  const fullLength = $derived(
    ruleset?.real?.calendar.length || (ruleset?.retained.kind === "best" ? ruleset.retained.of : 0) || 10,
  );
  const lengths = $derived(roundCounts(fullLength));
  const recognized = $derived(
    recognizedCircuits(
      rulesets.flatMap((r) => r.real?.calendar.map((c) => c.track) ?? []),
      aliases,
    ),
  );
  const accept = $derived(fit && fits ? { fit, fits, recognized } : undefined);
  const proposed = $derived(
    plannedCalendar(ruleset?.real?.calendar ?? [], tracks, lengths[length], ruleset?.season ?? null, accept, aliases),
  );
  // The rounds changed by hand (CHAMP§14.1bis); `null`: the proposed list.
  let edited = $state<PlannedRound[] | null>(null);
  const rounds = $derived(edited ?? proposed);
  // The rounds the season will hold: one without a track is not created.
  const weatherKind = $derived<WeatherKind>(
    chosenWeather ?? defaultWeather(ruleset?.season ?? null, rounds.filter((r) => r.track).map(roundDate), new Date()),
  );
  // The weekend over its days follows the weather until the player says
  // (CHAMP§14.1bis); nothing to spread when it all runs on one day.
  let chosenSpread = $state<boolean | null>(null);
  const manyDays = $derived([format, ...weekends.map((w) => w.sessions)].some((f) => f.some((s) => (s.day ?? 0) < 0)));
  const spread = $derived(manyDays && (chosenSpread ?? spreadDefault(weatherKind)));
  // The tracks read again each time the calendar shows, and when the window
  // comes back to it: the player looks for the missing ones, installs them,
  // and finds them proposed (CHAMP§14.1bis).
  async function reloadTracks() {
    try {
      const [lib, facts] = await Promise.all([listLibrary(), trackLayouts()]);
      tracks = tracksOf(lib, facts);
      if (edited) edited = refreshRounds(edited, proposed);
    } catch (e) {
      error = errorText(e);
    }
  }
  $effect(() => {
    if (STEPS[step] === "calendar" && loaded) untrack(reloadTracks);
  });
  const candidates = $derived(calendarCandidates(tracks, ruleset?.season ?? null, accept));
  function layoutFor(m: ModCard): string | null {
    const l = fits && accept ? acceptedLayout(m, fits) : mainLayout(m);
    return l === false ? null : l;
  }
  const firstTrack = $derived(rounds.find((r) => r.track)?.track ?? null);

  // The planned rounds' laps, read once per track: short sessions and race
  // distances are counted on them (CHAMP§14.1bis).
  let lapByTrack = $state<Record<string, number>>({});
  let pitsByTrack = $state<Record<string, number | null>>({});
  let layoutNames = $state<Record<string, string | null>>({});
  const trackKey = (r: { track: { id_interne: string } | null; layout: string | null }) => `${r.track?.id_interne}|${r.layout ?? ""}`;
  $effect(() => {
    for (const r of rounds) {
      const key = trackKey(r);
      if (!r.track || key in untrack(() => lapByTrack)) continue;
      lapByTrack[key] = ESTIMATED_LAP_METRES;
      trackFacts(r.track.id_interne, r.layout).then((f) => {
        lapByTrack[key] = f.metres;
        pitsByTrack[key] = f.pitBoxes;
        layoutNames[key] = f.name;
      });
    }
  });
  const roundLaps = $derived(
    rounds.filter((r) => r.track).map((r) => ({ metres: lapByTrack[trackKey(r)] ?? ESTIMATED_LAP_METRES, real: r.real })),
  );
  const typicalLap = $derived(
    roundLaps.length ? roundLaps.reduce((a, b) => a + b.metres, 0) / roundLaps.length : ESTIMATED_LAP_METRES,
  );
  const planned = $derived(plannedWeekend(format, baseLengths, real, choice, typicalLap));
  const atReal = $derived(
    plannedWeekend(format, baseLengths, real, { share: 1, practice: practice === "none" ? "none" : "real", qualifying: "real" }, typicalLap),
  );
  const perRound = $derived(averageRoundMinutes(format, baseLengths, real, choice, roundLaps, weekends));
  // Each round's race length (CHAMP§14.1bis): its own when the real round
  // has one, else the season's at its share, on its track.
  function raceLength(r: PlannedRound): string | null {
    if (!r.track) return null;
    const lap = lapByTrack[trackKey(r)] ?? ESTIMATED_LAP_METRES;
    const plan = roundPlan(format, real, weekends, r.real);
    const race = plannedWeekend(plan.format, baseLengths, plan.real, choice, lap).findLast(
      (p) => p.kind === "race" || p.kind === "sprint_race",
    );
    if (!race) return null;
    if (race.km !== null) return t("championship.wizard.km", { n: race.km.toLocaleString(i18n.locale) });
    if (race.minutes !== null) return lengthText(race.minutes);
    return race.laps !== null ? t("championship.wizard.laps", { n: race.laps }) : null;
  }
  // The main layout says nothing; an unread name is not replaced by its folder.
  function layoutName(r: PlannedRound): string | null {
    if (!r.track || !r.layout || r.layout === mainLayout(r.track)) return null;
    return layoutNames[trackKey(r)] ?? null;
  }
  const isSprint = (r: PlannedRound) =>
    !isSprintWeekend(format) && isSprintWeekend(roundPlan(format, real, weekends, r.real).format);
  const sprintRounds = $derived(rounds.filter(isSprint).length);
  // Rounds of their own lengths are said length by length, not averaged.
  const roundLengths = $derived(rounds.flatMap((r) => raceLength(r) ?? []));
  const ownLengths = $derived(new Set(roundLengths).size > 1);
  function pickShare(k: Share) {
    share = k;
    ({ practice, qualifying } = presetOf(k));
  }
  // Each share says how long a round drives at it.
  const shareItems = $derived<{ value: string; label: string }[]>([
    ...(["real", "half", "quarter", "express"] as const).map((k) => ({
      value: k,
      label: `${t(`championship.wizard.share.${k}`)} · ≈ ${durationText(averageRoundMinutes(format, baseLengths, real, { share: SHARES[k], ...presetOf(k) }, roundLaps, weekends))}`,
    })),
    { value: "custom", label: t("championship.wizard.share.custom") },
  ]);

  // The cars the season's list will hold, against each round's places
  // (CHAMP§14.1bis): the season's check blocks a round that has fewer.
  const classSizes = $derived(classTotals(pool.ids, counts, classOf, playerCar));
  const gridSize = $derived(classRows.length ? Object.values(classSizes).reduce<number>((a, n) => a + (n ?? 0), 0) : total);
  function tooFewPlaces(r: (typeof rounds)[number]): number | null {
    const n = r.track ? pitsByTrack[trackKey(r)] : null;
    return n != null && n < gridSize ? n : null;
  }

  // The steps' summaries on the left, and the recap on the right.
  function summary(i: number): string {
    if (i > reached) return t("championship.wizard.toCome");
    if (!ruleset) return "—";
    switch (STEPS[i]) {
      case "discipline":
        return nameOf(discipline);
      case "season":
        return rulesetName(ruleset);
      case "weekend":
        return ownLengths ? lengthsRecap(roundLengths) : t("championship.wizard.perRound", { time: durationText(perRound) });
      case "field":
        return classRows.length
          ? classCountsText(classSizes, ruleset)
          : t("championship.wizard.cars", { count: total });
      default:
        return t("championship.wizard.rounds", { count: rounds.length });
    }
  }

  let root = $state<HTMLElement>();
  /** A step opens at its top (CHAMP§14.1bis); a car's page closed comes back
   * without going through here, where it was. */
  function go(i: number) {
    if (root && i !== step) scrollToTop(root);
    step = i;
    reached = Math.max(reached, i);
  }

  /** What the wizard would create now. */
  const choices = (ruleset: Ruleset): WizardChoice => ({
    name: name.trim() || rulesetName(ruleset),
    ruleset: $state.snapshot(ruleset),
    weekend: choice,
    roundWeekends: $state.snapshot(weekends),
    spread,
    timeFollows,
    wearFollows,
    field: $state.snapshot(fieldInput) as FieldInput,
    teams: teamsMode,
    savedTeamIds: [...picked],
    poolMode: pool.mode,
    liveryFacts,
    aiLevel,
    aggression,
    fixed: { weather: fixedSky, airC, hour },
    bandShift,
    rounds: $state.snapshot(rounds),
    weather: weatherKind,
    intent,
  });

  async function create() {
    if (!ruleset || busy) return;
    busy = true;
    error = null;
    try {
      const id = await createFromWizard(choices(ruleset), carName);
      oncreated(id);
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

<svelte:window onfocus={() => STEPS[step] === "calendar" && reloadTracks()} />

<div class="wizard" bind:this={root}>
  <header class="head">
    <h1 class="lbl-screen">{t("championship.list.new")}</h1>
    <button class="btn btn-ghost" type="button" onclick={onclose}>{t("championship.wizard.cancel")}</button>
  </header>
  {#if error}<p class="errbox">{error}</p>{/if}

  {#if !loaded}
    <LoadingState />
  {:else}
    <div class="cols">
      <ol class="steps">
        {#each STEPS as s, i (s)}
          <li>
            <button class="stepbtn" class:on={i === step} type="button" disabled={i > reached} onclick={() => go(i)}>
              <span class="num mono">{i + 1}</span>
              <span class="txt">
                <span class="lbl">{t(`championship.wizard.step.${s}`)}</span>
                <span class="choice">{summary(i)}</span>
              </span>
            </button>
          </li>
        {/each}
      </ol>

      <section class="step">
        <h2 class="lbl-sub">{t(`championship.wizard.question.${STEPS[step]}`)}</h2>
        <p class="what">{t(`championship.wizard.decides.${STEPS[step]}`)}</p>
        {#if step >= STEPS.indexOf("weekend") && ruleset && classesRead}<WizardFuel choice={choices(ruleset)} />{/if}

        {#if STEPS[step] === "discipline"}
          <WizardDiscipline picked={discipline} {ofDiscipline} onpick={pickDiscipline} onopen={openDiscipline} {onimport} />
        {:else if STEPS[step] === "season"}
          <WizardSeason rulesets={ofDiscipline(discipline)} mine={discipline === MINE} {rulesetId} onpick={pickRuleset} />
        {:else if STEPS[step] === "weekend"}
          <WizardWeekend
            {ruleset}
            {format}
            {planned}
            {atReal}
            {shareItems}
            {shareValue}
            {perRound}
            rounds={rounds.length}
            {sprintRounds}
            onshare={pickShare}
            {share}
            bind:custom
            bind:practice
            bind:qualifying
            bind:timeFollows
            bind:wearFollows
          />
        {:else if STEPS[step] === "field"}
          <div class="realline">
            {#if ruleset?.real?.field && ruleset.season}
              <Calendar size={14} />
              <span>{t("championship.wizard.realField", { year: ruleset.season, shape: realFieldLine(ruleset.real.field, ruleset) })}</span>
              {#if fieldChanged}<button class="link" type="button" onclick={resetField}>{t("championship.wizard.backToRealField")}</button>{/if}
            {:else}
              <span class="quiet">{t("championship.wizard.noRealField")}</span>
            {/if}
            <button class="btn numbers" type="button" aria-expanded={numbersOpen} onclick={() => (numbersOpen = !numbersOpen)}>{t("championship.wizard.changeNumbers")}</button>
          </div>
          {#if numbersOpen}
            <WizardNumbers
              {ruleset}
              {classRows}
              classes={fieldPlan?.classes ?? {}}
              {teamed}
              inTeams={teamsMode !== "none"}
              {playerCategory}
              playerClass={classOf[playerCar]}
              {classOf}
              {classColor}
              bind:counts
              bind:perTeam
            />
          {/if}
          <div class="lbl">{t("championship.generator.playerCar")}</div>
          <div class="player">
            <button class="btn pick" type="button" onclick={() => (picking = "player")}>{carName(playerCar) || t("championship.wizard.pickCar")}{#if playerYear}{" "}({playerYear}){/if}</button>
            {#if classRows.length && classOf[playerCar]}
              {@const k = classRows.find((c) => c.id === classOf[playerCar])}
              {#if k}<span class="pill"><i class="sw" style:background={classColor(k.id)}></i>{carClassName(k)}</span>{/if}
            {/if}
          </div>
          <WizardOpponents {pool} {classRows} onpick={pickPool} onmanual={() => (picking = "pool")} />
          <WizardGrid
            {draw}
            labels={teamLabels}
            {cardOf}
            skinsOf={skins.byCar}
            {classRows}
            {classColor}
            shown={shown.key}
            unused={draw.unused}
            {others}
            onlook={(key) => (looked = key)}
            onbring={draw.units.length > 1 ? bringIn : undefined}
            onaddteam={teamsMode !== "none" && !classRows.length && total + perTeam <= 40 ? () => (counts[teamed ?? ""] += perTeam) : undefined}
          />
          <WizardTeams
            {teams}
            discipline={ruleset?.discipline ?? null}
            {disciplinesOfTeam}
            {seasonsOfTeam}
            bind:mode={teamsMode}
            bind:picked
            bind:allTeams
          />
          {#if ruleset?.suggested_cars.length}
            <div class="lbl">{t("disciplines.sheet.cars")}</div>
            <div class="chips">
              {#each ruleset.suggested_cars as sc (sc.name)}
                {@const has = sc.ids.some((id) => cars.some((m) => m.id_interne === id))}
                <span class="chip static">
                  {sc.name} · <span class:ok={has}>{has ? t("championship.wizard.installed") : t("championship.wizard.toInstall")}</span>
                  {#if !has && sc.url}<button class="link" type="button" onclick={() => void openUrl(sc.url)}>↗</button>{/if}
                </span>
              {/each}
            </div>
          {/if}
          {#if ruleset && ruleset.categories.length > 1}
            <div class="lbl">{t("championship.wizard.playerCategory")}</div>
            <Seg
              items={ruleset.categories.map((k) => ({ value: k.id, label: categoryName(k) }))}
              value={playerCategory ?? ""}
              onselect={(v) => (chosenCategory = v)}
            />
            <CategoryExplainer categories={ruleset.categories} classes={classRows} player={playerCategory ?? null} />
          {/if}
          <div class="lbl">{t("championship.wizard.opponentsTitle")}</div>
          <OpponentStrength bind:level={aiLevel} bind:aggression base={advised?.ai_level ?? aiLevel} categories={ruleset?.categories ?? []} />
        {:else}
          <WizardRounds
            {rounds}
            edited={edited !== null}
            onchange={(r) => (edited = r)}
            {lengths}
            {length}
            onlength={(l) => {
              length = l;
              edited = null;
            }}
            {candidates}
            season={ruleset?.season ?? null}
            cadence={advised?.cadence_days ?? 14}
            {layoutFor}
            {layoutName}
            raceLength={ownLengths ? raceLength : () => null}
            {isSprint}
            onreduce={() => {
              numbersOpen = true;
              go(STEPS.indexOf("field"));
            }}
            realCalendar={!!ruleset?.real?.calendar.length}
            {gridSize}
            {tooFewPlaces}
          >
            {#snippet weather()}
              <SeasonWeather
                bind:kind={() => weatherKind, (k) => (chosenWeather = k)}
                bind:intent
                bind:sky={fixedSky}
                bind:airC
                bind:hour
                dated={ruleset?.season != null}
                rounds={rounds.filter((r) => r.track).length}
                trackId={firstTrack?.id_interne ?? null}
              />
              {#if manyDays}
                <div class="spread">
                  <Switch on={spread} label={t("championship.season.spread")} onclick={() => (chosenSpread = !spread)} />
                  <span>{t("championship.season.spread")}</span>
                </div>
              {/if}
            {/snippet}
          </WizardRounds>
        {/if}
      </section>

      <aside class="recap">
        {#if STEPS[step] === "field"}
          <CarSheet
            car={cardOf.get(shown.car) ?? null}
            sub={shownTeam?.name ?? null}
            seats={shown.entries.map((e) => ({
              player: e.is_player,
              car: e.car_id === shown.car ? null : carName(e.car_id),
              livery: skins.byCar[e.car_id]?.find((x) => x.id === e.skin) ?? null,
            }))}
          >
            {#snippet actions()}
              {#if hasPlayer(shown)}
                <button class="btn" type="button" onclick={() => (picking = "player")}>{t("launch.carSheet.replace")}</button>
              {:else if !sameCar}
                <button class="btn" type="button" onclick={() => (picking = "team")}>{t("launch.carSheet.replace")}</button>
                <button class="btn" type="button" onclick={drive}>{t(shown.team ? "launch.carSheet.driveTeam" : "launch.carSheet.drive")}</button>
              {/if}
            {/snippet}
          </CarSheet>
        {:else}
          <div class="lbl">{t("championship.wizard.yourSeason")}</div>
          {#if firstTrack?.outline && step >= 4}
            <img class="outline" src={previewSrc(firstTrack.outline)} alt="" />
          {/if}
          <dl>
            {#each STEPS as s, i (s)}
              <dt>{t(`championship.wizard.step.${s}`)}</dt>
              <dd class:quiet={i > reached}>
                {summary(i)}
                {#if s === "season" && i <= reached && ruleset && realCalendarLabel(ruleset)}
                  <span class="pill">{realCalendarLabel(ruleset)}</span>
                {/if}
              </dd>
            {/each}
          </dl>
          {#if step === STEPS.length - 1}
            <label class="count">
              <span class="lbl">{t("championship.wizard.name")}</span>
              <input class="input" bind:value={name} oninput={() => (nameTouched = true)} />
            </label>
          {/if}
          <p class="quiet">{t("championship.wizard.editable")}</p>
        {/if}
      </aside>
    </div>

    <footer class="foot">
      <button class="btn" type="button" disabled={step === 0} onclick={() => (step -= 1)}>{t("championship.wizard.back")}</button>
      <span class="grow"></span>
      <button class="btn" type="button" disabled={!ruleset || !classesRead || busy} onclick={() => void create()}>{t("championship.wizard.saveDraft")}</button>
      {#if step < STEPS.length - 1}
        <button class="btn btn-primary" type="button" disabled={!ruleset} onclick={() => go(step + 1)}>{t("championship.wizard.continue")}</button>
      {:else}
        <button class="btn btn-primary" type="button" disabled={!ruleset || !classesRead || busy || !rounds.some((r) => r.track)} onclick={() => void create()}>
          {t("championship.wizard.create")}
        </button>
      {/if}
    </footer>
  {/if}
</div>

{#if picking && ruleset}
  {@const suggested = installedSuggested(ruleset)}
  <OpponentPicker
    pool={picking === "team" && classRows.length ? cars.filter((m) => classOf[m.id_interne] === shown.classId) : cars}
    mode={picking === "pool" ? "add" : "replace"}
    bind:filters
    bind:pinned
    bind:query
    perfRefId={playerCar}
    currentCarId={picking === "player" ? playerCar || null : shown.car}
    prefilter={fit ? { label: t("championship.wizard.fitsSeason"), test: goesWithSeason } : undefined}
    era={ruleset.season != null
      ? { label: t("championship.wizard.otherEras"), test: (m) => ofEra(m.year, ruleset.season) }
      : undefined}
    choice={{
      title: t(picking === "pool" ? "championship.wizard.pickOpponents" : "championship.wizard.pickCar"),
      order: chronological,
      openOn: fit ? (seasonCars(cars, fit, ruleset.season, pool.tagged).find(ofRuleset)?.id_interne ?? null) : null,
      chosen: pool.manual,
      noteOf: (m) =>
        suggested.includes(m.id_interne)
          ? t("championship.wizard.suggestedCar")
          : m.year === null && ruleset?.season != null
            ? t("championship.wizard.unknownYear")
            : null,
    }}
    onadd={(list) => {
      pool.manual = list;
      closePicker();
    }}
    onreplace={(id) => {
      if (picking === "player") playerCar = id;
      else {
        looked = shown.key;
        byHand[shown.key] = id;
      }
      closePicker();
    }}
    onclose={closePicker}
  />
{/if}

<style>
  .spread {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 12px;
  }
  .wizard {
    max-width: var(--champ-width);
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-height: 100%;
  }
  .head,
  .foot {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .head {
    justify-content: space-between;
  }
  .grow {
    flex: 1;
  }
  .cols {
    display: grid;
    grid-template-columns: 220px minmax(0, 1fr) 280px;
    gap: 18px;
    align-items: start;
  }
  .steps {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .stepbtn {
    display: flex;
    gap: 10px;
    width: 100%;
    text-align: left;
    padding: 8px 10px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: none;
    color: var(--txt);
    cursor: pointer;
  }
  .stepbtn:disabled {
    cursor: default;
    opacity: 0.6;
  }
  .stepbtn.on {
    border-color: var(--rosso-border);
    background: var(--rosso-dim);
  }
  .num {
    color: var(--muted);
  }
  .txt {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .choice {
    color: var(--muted);
    font-size: 12px;
  }
  .step {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-width: 0;
  }
  .step h2 {
    margin: 0;
  }
  .what,
  .quiet {
    color: var(--muted);
    margin: 0;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 10px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--card);
    color: var(--txt);
    cursor: pointer;
  }
  .chip.static {
    cursor: default;
  }
  .ok {
    color: var(--green);
  }
  .sw {
    width: 10px;
    height: 10px;
    border-radius: 2px;
  }
  dl {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: 4px 12px;
    margin: 8px 0;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
  }
  .link {
    background: none;
    border: none;
    padding: 0;
    color: var(--blue);
    cursor: pointer;
    text-align: left;
  }
  .count {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .realline {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--txt2);
  }
  .numbers {
    margin-left: auto;
  }
  .player {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .player .pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .pick {
    align-self: flex-start;
  }
  .recap {
    position: sticky;
    top: 0;
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 12px;
    background: var(--panel);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .outline {
    max-width: 100%;
    max-height: 120px;
    object-fit: contain;
  }
  .recap .quiet {
    font-size: 12px;
  }
  .foot {
    border-top: 1px solid var(--line);
    padding-top: 12px;
  }
</style>
