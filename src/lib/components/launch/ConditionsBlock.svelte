<script lang="ts">
  // Bloc « Conditions » de l'écran de session (SESSION§3.3, L5§4) : tout ce
  // qui décrit le jour et la piste sur lesquels on roule — météo, températures,
  // vent, état de piste, heure, saison.
  //
  // **Un seul bloc, et ce n'était pas un regroupement de confort.** L'état de
  // piste avait sa carte et la météo la sienne, alors que la première entrée de
  // l'état de piste est « Auto (posé par la météo) » : une entrée qui nomme sa
  // voisine ne se lit que si cette voisine est sous les yeux. Les deux n'ont
  // jamais été deux objets — un seul en-tête, et rien ne s'intercale.
  //
  // Vue de présentation : le déclenchement des calculs (weatherConditions,
  // mémorisation de l'override) reste dans Launch.svelte, qui pilote aussi ce
  // même état depuis d'autres sources (presets, sessions sauvegardées) — ce
  // bloc ne fait qu'afficher et notifier.
  import { untrack } from "svelte";
  import WeatherIcon from "$lib/components/weather/WeatherIcon.svelte";
  import {
    trackNow,
    type ConditionChoice,
    type RaceSetup,
    type Season,
    type TrackStateOption,
    type TrackSun,
    type WeatherOption,
  } from "$lib/launch/launch";
  import TrackConditionBlock from "./TrackConditionBlock.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import {
    CONDITION_FAMILIES,
    FAMILY_KEYS,
    WEATHER_IDS,
    WEATHER_LABEL_KEYS,
    optionOfCondition,
  } from "$lib/launch/weatherIntents";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import Seg from "$lib/components/ui/Seg.svelte";
  import DateInput from "$lib/components/ui/DateInput.svelte";
  import Slider from "$lib/components/ui/Slider.svelte";
  import Tooltip from "$lib/components/ui/Tooltip.svelte";
  import WeatherPlanPicker from "$lib/components/weather/WeatherPlanPicker.svelte";
  import LiveWeatherPanel from "$lib/components/weather/LiveWeatherPanel.svelte";
  import { lastPastDay, pastSeasonDay } from "$lib/weather/pastDay";
  import { LIVE_DEFAULTS } from "$lib/weather/weather";
  import { seasonOfDate } from "$lib/launch/setupRules";
  import { changeMoment, type ClockAside, type ClockMoment } from "$lib/launch/realClock";
  import { conditionLabelKey, conditionOfTile } from "$lib/weather/plans";
  import { scenesFor, type AmbienceScene, type AmbienceWeather } from "$lib/weather/ambience";
  import type { WeatherPlan } from "$lib/weather/weather";
  import WeatherAmbience from "$lib/components/weather/WeatherAmbience.svelte";
  import CircleDashed from "@lucide/svelte/icons/circle-dashed";
  import Flower2 from "@lucide/svelte/icons/flower-2";
  import Sun from "@lucide/svelte/icons/sun";
  import Leaf from "@lucide/svelte/icons/leaf";
  import Snowflake from "@lucide/svelte/icons/snowflake";

  let {
    setup,
    weathers,
    conditions,
    selectedIntent,
    currentWeather,
    trackSupportsSeason,
    trackSupportsRain,
    season,
    sun,
    states,
    onselectintent,
    onselectseason,
    onoverridetemps,
    onoverridewind,
    onplanweather,
  }: {
    setup: RaceSetup;
    weathers: WeatherOption[];
    /** Every condition of CSP, behind the tiles (METEO§9.1); empty without CSP. */
    conditions: ConditionChoice[];
    selectedIntent: string;
    currentWeather: WeatherOption | undefined;
    trackSupportsSeason: boolean;
    trackSupportsRain: boolean;
    season: Season;
    /** Course du soleil du circuit (SESSION§3.3), ou `null` si sa position est
     * inconnue — la bande jour/nuit ne s'affiche alors pas du tout. */
    sun: TrackSun | null;
    /** Les états de piste offerts (SETUP§2.2) : natifs du jeu puis presets de
     * Content Manager. Traversent ce bloc jusqu'à `TrackConditionBlock`, qui
     * n'est plus une carte mais une rubrique de celle-ci. */
    states: TrackStateOption[];
    onselectintent: (opt: WeatherOption) => void;
    onselectseason: (id: Season) => void;
    onoverridetemps: () => void;
    onoverridewind: () => void;
    /** The tile a chosen plan suggests air and wind from; `null` back in
     * Simple, where the tiles decide again (METEO§9.1). */
    onplanweather: (tile: string | null) => void;
  } = $props();

  const SEASONS: { id: Season; labelKey: string; icon: typeof Sun; color: string }[] = [
    { id: "", labelKey: "launch.seasonNone", icon: CircleDashed, color: "var(--muted2)" },
    { id: "spring", labelKey: "launch.seasonSpring", icon: Flower2, color: "var(--green)" },
    { id: "summer", labelKey: "launch.seasonSummer", icon: Sun, color: "var(--yellow)" },
    { id: "autumn", labelKey: "launch.seasonAutumn", icon: Leaf, color: "var(--yellow)" },
    { id: "winter", labelKey: "launch.seasonWinter", icon: Snowflake, color: "var(--blue)" },
  ];

  // Arrondi sur les minutes totales, pas sur les minutes seules : un lever à
  // 4,999 h donnait « 04:60 » (heure tronquée d'un côté, minutes arrondies de
  // l'autre). Invisible tant que le curseur ne produisait que des demi-heures,
  // pas depuis que les repères de lever/coucher affichent l'heure réelle.
  function fmtTime(h: number): string {
    const total = Math.round(h * 60);
    const hh = Math.floor(total / 60) % 24, mm = total % 60;
    return `${String(hh).padStart(2, "0")}:${String(mm).padStart(2, "0")}`;
  }

  // --- Curseur d'heure (SESSION§3.3) ---
  // Pas de 10 minutes : une demi-heure passe à côté de la lumière qu'on vient
  // chercher — au bord d'un coucher, le ciel change complètement en dix
  // minutes. `time_hours` reste une heure décimale (le preset Quick Drive
  // l'écrit en secondes), donc un tiers d'heure ne se note pas rond.
  const TIME_STEP = 1 / 6;
  // Journée entière : une session de nuit est légitime (CSP/Sol gèrent
  // l'éclairage), rien dans le lancement ne dépend du jour. Un cran sous 24 h
  // pour que le dernier pas affiche 23:50 et non un 24:00 qui n'existe pas.
  const TIME_MAX = 24 - TIME_STEP;
  // La bande couvre exactement la course du pouce du curseur, sinon un repère
  // de coucher tombe à côté de l'heure qu'il désigne.
  const BAND_MAX = TIME_MAX;
  const NIGHT = "var(--sky-night)";
  const TWILIGHT = "var(--sky-twilight)";
  const DAY = "var(--sky-day)";
  /** Position d'une heure sur la bande, en pourcentage de la course du pouce. */
  function bandPct(h: number): number {
    return Math.max(0, Math.min(100, (h / BAND_MAX) * 100));
  }
  /** Dégradé du ciel : nuit, crépuscule civil, plein jour, et retour. Le
   * crépuscule civil (soleil à -6°) est ce qui rend la bande lisible — entre
   * lui et le lever, il y a la demi-heure où l'on voit sans phares, qu'une
   * simple coupure nuit/jour ferait disparaître. */
  function skyGradient(s: TrackSun): string {
    if (s.sunrise === null || s.sunset === null) {
      // Nuit polaire ou soleil de minuit : une seule couleur, et aucun repère.
      return s.polarNight ? NIGHT : DAY;
    }
    const dawn = s.dawn ?? s.sunrise - 0.5;
    const dusk = s.dusk ?? s.sunset + 0.5;
    const at = (color: string, h: number) => `${color} ${bandPct(h)}%`;
    // Le jour peut enjamber minuit très au nord (lever à 01:30, coucher à
    // 23:40) : la bande commence alors en plein jour et la nuit est au milieu.
    const stops =
      s.sunset < s.sunrise
        ? [
            `${DAY} 0%`,
            at(DAY, s.sunset - 0.7),
            at(TWILIGHT, s.sunset),
            at(NIGHT, dusk),
            at(NIGHT, dawn),
            at(TWILIGHT, s.sunrise),
            at(DAY, s.sunrise + 0.7),
            `${DAY} 100%`,
          ]
        : [
            `${NIGHT} 0%`,
            at(NIGHT, dawn),
            at(TWILIGHT, s.sunrise),
            at(DAY, Math.min(s.sunrise + 0.7, s.solarNoon)),
            at(DAY, Math.max(s.sunset - 0.7, s.solarNoon)),
            at(TWILIGHT, s.sunset),
            at(NIGHT, dusk),
            `${NIGHT} 100%`,
          ];
    return `linear-gradient(to right, ${stops.join(", ")})`;
  }

  // 8 directions cardinales, dans l'ordre de `compassKey` — le champ n'accepte
  // que ces valeurs canoniques (0/45/90…) : le degré exact renvoyé par la météo
  // n'a pas de sens à retaper à la main, seul le secteur compte pour le jeu.
  const COMPASS_DEGREES = [0, 45, 90, 135, 180, 225, 270, 315];
  function compassKey(deg: number): string {
    const keys = [
      "launch.compassN", "launch.compassNE", "launch.compassE", "launch.compassSE",
      "launch.compassS", "launch.compassSW", "launch.compassW", "launch.compassNW",
    ];
    return keys[Math.round(deg / 45) % 8];
  }
  // With CSP, its whole list is on screen, by family (METEO§9.1): the eight
  // tiles are a subset of it, so they are not shown twice. A tile picked
  // before (a saved session, a preset) lights the condition it stands for —
  // `storm` is CSP's `thunderstorm`. Without CSP, the eight tiles alone.
  const selectedCondition = $derived(
    (WEATHER_IDS as readonly string[]).includes(selectedIntent) ? conditionOfTile(selectedIntent) : selectedIntent,
  );

  // Secteur affiché dans le sélecteur : la valeur recommandée par la météo
  // tombe rarement pile sur un multiple de 45°, on l'arrondit au plus proche
  // pour que le menu ait toujours une option correspondante sélectionnée.
  const windDirBucket = $derived(Math.round((setup.wind_direction_deg ?? 0) / 45) * 45 % 360);

  // Simple, Plan or Live (METEO§9). A session that names a plan or real
  // weather is in that mode whatever was clicked — a saved session or a preset
  // brings it back with it; leaving a mode drops its setting from the session,
  // and the tiles decide again in Simple.
  type Mode = "simple" | "plan" | "live";
  let chosenMode = $state<Mode>("simple");
  /** Plan was chosen by a click, not brought back by a session. */
  let planClicked = $state(false);
  /** What a mode left behind: a round trip gives it back, for as long as this
   * screen stays open. */
  let planAside = $state<RaceSetup["weather_plan"]>(null);
  let liveAside = $state<RaceSetup["weather_live"]>(null);
  let archiveAside = $state<RaceSetup["weather_archive"]>(null);
  const mode = $derived<Mode>(
    setup.weather_live || setup.weather_archive ? "live" : setup.weather_plan ? "plan" : chosenMode,
  );
  /** Live on a past day (METEO§14): the session carries no base-live setting. */
  const pastDay = $derived(mode === "live" && !setup.weather_live);
  const moment = $derived<ClockMoment>(mode !== "live" ? "own" : pastDay ? "past" : "now");
  /** The hour and date real weather covers, given back when it is left. */
  let clockAside: ClockAside = {};
  function changeClock(from: ClockMoment, to: ClockMoment) {
    const next = changeMoment(from, to, { time_hours: setup.time_hours, season_date: setup.season_date ?? null }, clockAside);
    clockAside = next.aside;
    setup.time_hours = next.clock.time_hours;
    setup.season_date = next.clock.season_date;
  }
  // Another type or a loaded session brings its own clock: what was aside
  // belonged to the previous one. One that arrives in real weather is taken
  // as it comes, before the track's clock is first written over it.
  $effect(() => {
    void setup.session_type;
    untrack(() => {
      clockAside = {};
      if (moment !== "own") changeClock("own", moment);
    });
  });
  function selectMode(value: string) {
    const next: Mode = value === "plan" || value === "live" ? value : "simple";
    const from = moment;
    chosenMode = next;
    planClicked = next === "plan";
    if (next !== "plan" && setup.weather_plan) {
      planAside = setup.weather_plan;
      setup.weather_plan = null;
    }
    if (next !== "live" && (setup.weather_live || setup.weather_archive)) {
      liveAside = setup.weather_live ?? null;
      archiveAside = setup.weather_archive ?? null;
      setup.weather_live = null;
      setup.weather_archive = null;
    }
    if (next === "plan" && !setup.weather_plan && planAside) setup.weather_plan = planAside;
    if (next === "live" && !setup.weather_live && !setup.weather_archive) {
      if (archiveAside) setup.weather_archive = archiveAside;
      else setup.weather_live = liveAside ?? { ...LIVE_DEFAULTS };
    }
    changeClock(from, moment);
    // A past day found again is the session's date (METEO§14).
    if (next === "live" && setup.weather_archive) setup.season_date = setup.weather_archive.date;
    // Only a plan suggests air and wind of its own (METEO§9.1).
    if (next !== "plan") onPlanBasis(null);
  }

  // What the session's own values still decide. With a plan, the track
  // temperature set here is overwritten: base-schedule recomputes it from the
  // air, the weather and the time of day (`weatherUtils.setRoadTemperature`),
  // and pureCtrl resets it to the air × 1.4 then follows the Pure plan. With
  // real weather, base-live overwrites it only when real temperature (road =
  // the real air) or real rain (it recomputes it) is on, and replaces the air
  // and the wind when asked to (REAL_TEMPERATURE / REAL_WIND).
  // (METEO§3.3, METEO§9.1)
  // A past day read is a plan as well, and its day sets the air and the wind
  // (METEO§14); without a reading the session runs its simple weather, under
  // its own values.
  const pastRead = $derived(pastDay && !!setup.weather_archive);
  const roadOff = $derived(
    mode === "plan" ||
      pastRead ||
      (mode === "live" && (!!setup.weather_live?.real_temperature || !!setup.weather_live?.real_rain)),
  );
  const airOff = $derived(pastRead || (mode === "live" && !!setup.weather_live?.real_temperature));
  const windOff = $derived(pastRead || (mode === "live" && !!setup.weather_live?.real_wind));
  const offTitle = $derived(t(mode === "live" ? "weatherPlan.liveFollows" : "weatherPlan.trackFollowsWeather"));

  // Live runs on the track's real clock (METEO§9.1): time, date and season are
  // set from it, every minute, and switched off. The launch takes the clock
  // again at its own moment; this only shows it. On a past day the date field
  // picks the day to replay, up to yesterday, and the hour stays free
  // (METEO§14).
  const clockOff = $derived(mode === "live" && !pastDay);
  const dateOff = $derived(mode === "live" && !pastDay);
  const latestPast = lastPastDay(new Date());
  // The season lit in Live is the one of the date; the session's own choice
  // comes back when Live is left. On a past day a season tile picks a day —
  // the middle of that season, never one to come — and "no season" has no
  // meaning there.
  const seasonOff = $derived(mode === "live" && !pastDay);
  function pickSeason(id: Season) {
    if (!pastDay) {
      onselectseason(id);
    } else if (id) {
      setup.season_date = pastSeasonDay(id, setup.season_date, latestPast);
    }
  }
  const shownSeason = $derived(mode === "live" ? seasonOfDate(setup.season_date) : season);
  $effect(() => {
    const live = mode === "live" && !pastDay;
    const track = setup.track_id;
    const layout = setup.track_layout;
    if (!live || !track) return;
    let stale = false;
    const tick = () =>
      void trackNow(track, layout ?? null).then((now) => {
        // `clockOff` too: an answer can land between the click that leaves
        // "now" and this effect's cleanup.
        if (stale || !now || !clockOff) return;
        setup.time_hours = now.time_hours;
        setup.season_date = now.date;
      });
    tick();
    // Every minute, so the clock shown follows the real one.
    const timer = setInterval(tick, 60_000);
    return () => {
      stale = true;
      clearInterval(timer);
    };
  });

  // The banner's sky (SESSION§3.3). Simple: the tile or condition picked. Plan:
  // the tile the plan suggests air and wind from — its opening weather —, the
  // tile still picked until the plan says. Real: the sky read now, or the
  // start of a past day — its whole plan once shown —, else a neutral,
  // lightly clouded one while nothing is read.
  let liveSky = $state<AmbienceWeather | null>(null);
  let planBasis = $state<string | null>(null);
  function onPlanBasis(tile: string | null) {
    planBasis = tile;
    onplanweather(tile);
  }
  // A plan of the library with fixed slots is drawn slot by slot, each column
  // at the hour it starts. A generated plan (drawn at launch) or one of Pure
  // (not read) has no slots to show: its opening weather, as above.
  let planOfLibrary = $state<WeatherPlan | null>(null);
  const scenes = $derived.by((): AmbienceScene[] => {
    const content = planOfLibrary?.content;
    const condition = mode === "live" ? "few_clouds" : mode === "plan" ? (planBasis ?? selectedIntent) : selectedIntent;
    const weather: AmbienceWeather =
      mode === "live" && liveSky
        ? liveSky
        : mode === "plan" && content && "fixed" in content
          ? { slots: content.fixed }
          : { condition };
    return scenesFor(weather, setup.time_hours, {
      sun,
      windKmh: setup.wind_speed_kmh,
      windDeg: setup.wind_direction_deg,
      season,
      airC: setup.ambient_c,
      // The date CSP will use (the day band shows it), for the moon.
      date: sun?.date ?? setup.season_date,
    });
  });
</script>


<!-- Les conditions, dans l'ordre où on les règle : la météo, ce qu'elle
     implique, la piste qu'elle laisse, l'heure, puis la saison. -->
<section class="blk ambient">
  <WeatherAmbience {scenes} />
  <header class="blk-h"><span class="blk-t">{t("launch.conditionsLabel")}</span></header>
  <div class="blk-b cond">
  <!-- Two columns, as long as the block is wide enough (SESSION§3.3): what
       the sky does on the left, what follows from it on the right — air,
       track, wind, then the track state that "Auto" ties to the weather. -->
  <div class="split">
  <div class="col">
  <div class="mode glass">
    <Seg
      items={[
        { value: "simple", label: t("weatherPlan.modeSimple") },
        { value: "plan", label: t("weatherPlan.modePlan") },
        { value: "live", label: t("weatherPlan.modeReal") },
      ]}
      value={mode}
      onselect={selectMode}
    />
  </div>
  {#if mode === "plan"}
    <WeatherPlanPicker {setup} firstCondition={conditionOfTile(selectedIntent)} openIfEmpty={planClicked}
      onbasis={onPlanBasis}
      onplan={(p) => (planOfLibrary = p)}
    />
  {:else if mode === "live"}
    <div class="glass"><LiveWeatherPanel {setup} onsky={(s) => (liveSky = s)} onwhen={changeClock} /></div>
  {:else if conditions.length > 0}
    <div class="all glass">
      {#each CONDITION_FAMILIES as family (family)}
        <div class="fam">
          <span class="lbl-key">{t(FAMILY_KEYS[family])}</span>
          <div class="chips">
            {#each conditions.filter((c) => c.family === family) as c (c.condition)}
              <button
                type="button"
                class="chip"
                class:on={selectedCondition === c.condition}
                onclick={() => onselectintent(optionOfCondition(c))}
              >
                <WeatherIcon id={c.condition} size={16} />
                <span>{t(conditionLabelKey(c.condition))}</span>
              </button>
            {/each}
          </div>
        </div>
      {/each}
    </div>
  {:else}
    <div class="chips glass">
      {#each WEATHER_IDS as id}
        {@const opt = weathers.find((w) => w.id === id)}
        <button
          class="chip"
          class:on={selectedIntent === id}
          type="button"
          disabled={!opt?.available}
          title={opt?.reason ?? opt?.backend ?? ""}
          onclick={() => opt && onselectintent(opt)}
        >
          <WeatherIcon {id} size={16} />
          <span>{t(WEATHER_LABEL_KEYS[id])}</span>
        </button>
      {/each}
    </div>
  {/if}
  {#if mode === "simple" && currentWeather?.wet && !trackSupportsRain}
    <p class="warnbox spaced">
      ⚠ {t("launch.rainUnsupportedWarning")}
      <Tooltip text={t("launch.cspFirstLaunchHint")}><button type="button" class="info-i">ⓘ</button></Tooltip>
    </p>
  {/if}
  </div>
  <div class="col">
  {#if currentWeather}
    <div class="implicit glass">
      <div class="imp temp-imp" title={airOff ? offTitle : undefined}>
        <div class="ik lbl-key">{t("launch.tempAirLabel")}</div>
        <NumberStepper
          width={68}
          min={-20}
          max={45}
          disabled={airOff}
          value={setup.ambient_c ?? 0}
          onchange={(v) => { setup.ambient_c = v; onoverridetemps(); }}
        />
      </div>
      <div class="imp temp-imp" title={roadOff ? offTitle : undefined}>
        <div class="ik lbl-key">{t("launch.tempRoadLabel")}</div>
        <NumberStepper
          width={68}
          min={-20}
          max={65}
          disabled={roadOff}
          value={setup.road_c ?? 0}
          onchange={(v) => { setup.road_c = v; onoverridetemps(); }}
        />
      </div>
      <div class="imp wind-imp" title={windOff ? offTitle : undefined}>
        <div class="ik lbl-key">{t("launch.windImplicit")}</div>
        <div class="wind-fields">
          <NumberStepper
            width={58}
            min={0}
            max={120}
            disabled={windOff}
            value={setup.wind_speed_kmh ?? 0}
            onchange={(v) => { setup.wind_speed_kmh = v; onoverridewind(); }}
          />
          <select
            class="input mono wind-dir"
            disabled={windOff}
            value={windDirBucket}
            onchange={(e) => { setup.wind_direction_deg = Number(e.currentTarget.value); onoverridewind(); }}
          >
            {#each COMPASS_DEGREES as deg}
              <option value={deg}>{t(compassKey(deg))}</option>
            {/each}
          </select>
        </div>
      </div>
    </div>
    {#if !(airOff && roadOff && windOff)}<p class="implicit-note">{t("launch.implicitNote")}</p>{/if}
  {/if}

  <!-- ÉTAT DE PISTE (L5§4) : une rubrique de ce bloc et non une carte à
       elle, juste sous la météo qui pilote son entrée « Auto ». -->
  <div class="lbl section">{t("launch.trackConditionLabel")}</div>
  <div class="glass"><TrackConditionBlock {setup} {states} bare /></div>
  </div>
  </div>

  <!-- The day: time on the left, season on the right. -->
  <div class="split day">
  <div class="col">
  <!-- HEURE. Rubrique au niveau de la donnée (`.lbl-key`, porté par le
       curseur lui-même) et non au niveau du titre : c'est un champ, comme l'air
       et le vent, pas un groupe de réglages — l'état de piste et la saison, eux,
       en sont. La bande jour/nuit lui est directement accolée : les deux ne font
       qu'un contrôle, la bande est la légende du curseur. -->
  <div class="time-group glass" title={clockOff ? offTitle : undefined}>
      <Slider
        label={t("launch.timeLabelShort")}
        value={setup.time_hours}
        min={0}
        max={TIME_MAX}
        step={TIME_STEP}
        display={fmtTime(setup.time_hours)}
        disabled={clockOff}
        oninput={(v) => (setup.time_hours = v)}
      />
      {#if sun}
        <!-- Bande jour/nuit (SESSION§3.3) : la course du soleil sur ce circuit,
             à la date que CSP utilisera. Alignée sur la course du pouce du
             curseur (marges de 5px = demi-largeur du pouce), pour qu'un
             repère de coucher désigne bien l'heure qu'il affiche. Les deux
             repères sont cliquables : c'est le geste utile — se poser pile
             au lever ou au coucher, ce qu'un curseur au pas d'une demi-heure
             ne permet pas d'atteindre.
             La date est affichée, pas seulement en infobulle : sans saison
             choisie, le champ date reste vide alors que le jeu, lui, prend
             la date du jour — un champ vide laisserait croire qu'aucune date
             ne s'applique. C'est la journée qu'on regarde, donc elle se lit. -->
        <div
          class="sky-wrap"
          title={t("launch.sunBandTitle", { date: sun.date }) +
            (sun.source === "geotags"
              ? ` — ${t("launch.sunApprox")}`
              : sun.source === "user"
                ? ` — ${t("launch.sunApproxUser")}`
                : "")}
        >
          <div class="sky">
            <div
              class="sky-band"
              class:approx={sun.source === "geotags" || sun.source === "user"}
              style:background-image={skyGradient(sun)}
            ></div>
            {#if sun.sunrise !== null && sun.sunset !== null}
              {@const rise = sun.sunrise}
              {@const fall = sun.sunset}
              <button
                class="sun-mark"
                type="button"
                style:left="{bandPct(rise)}%"
                title={t("launch.sunrise")}
                disabled={clockOff}
                onclick={() => (setup.time_hours = rise)}
              >
                <span class="sun-tick"></span>
                <span class="sun-time mono">↑{fmtTime(rise)}</span>
              </button>
              <button
                class="sun-mark"
                type="button"
                style:left="{bandPct(fall)}%"
                title={t("launch.sunset")}
                disabled={clockOff}
                onclick={() => (setup.time_hours = fall)}
              >
                <span class="sun-tick"></span>
                <span class="sun-time mono">↓{fmtTime(fall)}</span>
              </button>
            {/if}
          </div>
        </div>
      {/if}
      <!-- How fast the day goes by (SESSION§3.3): the clock's speed, so it
           sits with the clock. Off with base-live, which keeps the real one. -->
      <div class="mult" title={clockOff ? offTitle : t("launch.timeMultiplierHint")}>
        <span class="lbl-key">{t("launch.timeMultiplier")}</span>
        <NumberStepper
          value={setup.time_multiplier ?? 1}
          min={1}
          max={60}
          variant="compact"
          width={60}
          disabled={clockOff}
          onchange={(x) => (setup.time_multiplier = x === 1 ? null : x)}
        />
      </div>
  </div>
  </div>
  <div class="col">

  <!-- Saison optionnelle (SESSION§3.3) : associe une date, best-effort côté
       CSP (couleur des arbres en automne, piste blanche en hiver).
       Reste cliquable même sans config CSP identifiée pour les
       ajustements saisonniers (§6) — juste signalée (pas de
       garantie de rendu), jamais bloquée : une config CSP absente ici
       ne veut pas dire absente pour de bon, seulement pas encore
       téléchargée par Content Manager (mod tout juste importé,
       premier lancement…). -->
  <div class="season-wrap glass" title={clockOff ? offTitle : undefined}>
    <div class="lbl section">{t("launch.seasonLabel")}</div>
    <!-- Date manuelle (SESSION§3.3) : sélectionner une saison ci-contre pose déjà
         cette date (SEASON_MID, calculée côté Launch.svelte) — ce champ permet
         de la voir et, si besoin, de la corriger précisément sans passer par
         une saison. Ne remet pas `season` à "" : une date tapée à la main
         reste compatible avec la saison affichée tant qu'on ne touche pas aux
         tuiles.

         **Sa propre ligne, au-dessus de la rangée** : ce n'est pas une
         bascule, et lui donner le gabarit d'une tuile le faisait lire comme
         une sixième saison. -->
    <label class="date-row">
      <span class="fk lbl-key">{t("launch.seasonDateLabel")}</span>
      <DateInput
        size="compact"
        value={setup.season_date}
        min={pastDay ? "1940-01-01" : undefined}
        max={pastDay ? latestPast : undefined}
        disabled={dateOff}
        onchange={(d) => (setup.season_date = d)}
      />
    </label>
    <div class="season-grid">
      {#each SEASONS as s}
        {@const unsupported = s.id !== "" && !trackSupportsSeason}
        <button
          class="wcard"
          class:on={shownSeason === s.id}
          class:unsupported
          type="button"
          disabled={seasonOff || (pastDay && !s.id)}
          onclick={() => pickSeason(s.id)}
        >
          <s.icon size={26} color={s.color} strokeWidth={1.6} aria-hidden="true" />
          <div class="wn">{t(s.labelKey)}</div>
        </button>
      {/each}
    </div>
    {#if !trackSupportsSeason}
      <!-- Alerte, pas note de bas de page : elle prévient que le réglage
           qu'on vient de choisir n'aura aucun effet ici. Elle s'affichait en
           8px gris, la même taille que la note d'information voisine, donc
           illisible et indistinguable de ce qui n'est qu'un commentaire. -->
      <p class="warnbox spaced">
        {t("launch.seasonUnsupportedNote")}
        <Tooltip text={t("launch.cspFirstLaunchHint")}><button type="button" class="info-i">ⓘ</button></Tooltip>
      </p>
    {/if}
  </div>
  </div>
  </div>
  </div>
</section>

<style>
  /* The ambience banner sits behind the content (SESSION§3.3): its own
     stacking context, so its `z-index: -1` stays above the block's background
     and below every control. No `overflow: hidden` here — the banner clips
     itself, and a tooltip of the block must still be free to overflow. */
  /* The text shadow under the loose text (labels, notes, sunrise times) keeps
     it legible over the brightest sky. Inherited, so it reaches the labels of
     the child components too; the controls have their own opaque grounds. */
  .blk.ambient {
    position: relative;
    isolation: isolate;
    text-shadow:
      0 1px 2px rgb(0 0 0 / 0.85),
      0 0 6px rgb(0 0 0 / 0.5);
  }

  /* Two columns while the block is wide enough, one below the other when it
     is not. A container query: the width that counts is the block's own. */
  /* Over the ambience, the greys of loose text are lifted: `--muted` on the
     app's black reads fine, on a noon sky it nearly vanished. Redefined here,
     the token reaches every label of the block, child components included. */
  .cond {
    container: conditions / inline-size;
    --muted: #b3b7c2;
    --muted2: #8a909c;
  }
  /* Glass: the controls let the scene through (SESSION§3.3). Their grounds
     are the app's tokens, so redefining the tokens on the groups that hold
     them turns every field, segment and card translucent — the shared bricks
     (NumberStepper, Seg, `.input`) stay untouched. Dark enough that light text
     stays legible over a noon sky, light enough to see the sun and the rain.
     Borders turn to a faint white line, which a bright sky does not swallow.
     Not on the plan picker: its editor opens in a modal, which would inherit
     a ground made to be seen through. */
  .glass {
    --panel2: rgb(10 10 15 / 0.5);
    --bg: rgb(8 8 12 / 0.55);
    --raised: rgb(30 30 38 / 0.55);
    --line: rgb(255 255 255 / 0.12);
    --rosso-dim: rgb(60 8 8 / 0.6);
  }
  /* A native list opens with its select's ground: translucent, it would show
     the page behind the options. */
  .glass :global(option) {
    background: var(--panel);
    color: var(--txt);
  }
  .split {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 16px 28px;
    align-items: start;
  }
  /* The day row under the sky row, set apart by a rule: two groups of the
     same block, not two blocks. */
  .split.day {
    margin-top: 18px;
    padding-top: 16px;
    border-top: 1px solid var(--line);
  }
  /* Each column starts flush: the spacing between groups is the grid's. */
  .col > :first-child,
  .split.day .time-group,
  .split.day .season-wrap {
    margin-top: 0;
  }
  @container conditions (max-width: 680px) {
    .split {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  .mode {
    margin-bottom: 10px;
  }
  .all {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .fam {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  /* A weather: its icon, then its name — the same states as the season cards
     (.wcard): a choice among others, on a glass ground (`.glass`). */
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    border: 1px solid var(--line);
    background: var(--panel2);
    color: var(--txt2);
    font-size: 11px;
    padding: 4px 9px 4px 6px;
  }
  .chip:hover {
    border-color: var(--muted2);
  }
  .chip.on {
    border-color: var(--rosso);
    background: var(--rosso-dim);
    color: var(--rosso-bright);
  }
  .chip:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }
  /* The season cards: icon above, name below. */
  .wcard {
    display: flex;
    flex-direction: column;
    align-items: center;
    border: 1px solid var(--line);
    background: var(--panel2);
    padding: 10px 4px;
    text-align: center;
  }
  .wcard:hover:not(:disabled) {
    border-color: var(--muted2);
  }
  /* Switched off (Live's season, an unavailable weather): no hover, dimmed;
     a lit one stays lit, so what is in force still reads. */
  .wcard:disabled {
    cursor: default;
    opacity: 0.5;
  }
  .wcard.on {
    border-color: var(--rosso);
    background: var(--rosso-dim);
  }
  /* Même rôle que .mt/.seg button/.seg-v button dans Launch.svelte : le
     libellé d'une option cliquable, même taille partout. Un libellé long
     peut passer sur deux lignes dans une carte étroite — la grille
     l'absorbe (pas de hauteur fixe). */
  .wn {
    font-size: 11px;
    margin-top: 5px;
    color: var(--txt2);
  }
  .wcard.on .wn {
    color: var(--rosso-bright);
  }
  .implicit {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    margin-top: 12px;
    padding: 9px 12px;
    border: 1px solid var(--line);
    background: var(--panel2);
    /* The one glass panel large enough to frame text over the moving scene:
       a light blur keeps rain from running through its labels. A single
       element, so the cost of the filter stays small. */
    backdrop-filter: blur(3px);
  }
  /* Rôle différent de .mt/.wn (clé de champ, pas une option cliquable) : couleur
     et interlettrage viennent de `.lbl-key` (global, harmonisation §chantier
     libellés) — sans majuscules, contrairement à `.lbl`, ce qui correspond
     déjà à ce qu'on voulait ici (les majuscules ajoutaient une lourdeur
     inutile sur un texte aussi petit). Ne reste que l'espacement propre à ce
     bloc dense. */
  .imp .ik {
    margin-bottom: 5px;
  }
  .wind-fields {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  /* `.input` (global) part de width:100% pour un champ de formulaire pleine
     largeur ; ici il doit tenir à côté du stepper de vitesse, dans une
     cellule de la même famille que les steppers de température. */
  .wind-dir {
    width: auto;
    padding: 5px 6px;
    font-size: 10.5px;
  }
  /* Note d'information — ce qui explique, sans rien signaler. Passée de 8 à
     10px puis 11px : à 8 elle n'était pas discrète, elle était illisible, et
     à 10 encore fine sur un grand écran. */
  .implicit-note {
    color: var(--muted);
    font-size: 11px;
    margin-top: 6px;
  }
  /* L'encadré vient de `.warnbox` (global.css) ; seule la marge est locale. */
  .spaced {
    margin-top: 10px;
  }
  /* Signale sans bloquer (SESSION§3.3) : une config CSP absente ici ne veut pas
     dire absente pour de bon (voir le commentaire sur .season-wrap), donc
     jamais un simple `:disabled` — juste un repère visuel discret. */
  .wcard.unsupported {
    border-style: dashed;
    border-color: var(--yellow);
  }
  .info-i {
    background: transparent;
    border: none;
    color: var(--muted);
    font-size: inherit;
    margin-left: 4px;
    padding: 0;
    cursor: help;
  }
  .info-i:hover,
  .info-i:focus-visible {
    color: var(--txt2);
  }

  /* L'heure a quitté `.implicit` : l'état de piste s'intercale désormais entre
     le vent et elle (L5§4), et elle demandait de toute façon la largeur du
     bloc — la bande jour/nuit porte deux heures lisibles et des repères à
     placer au pixel. */
  .time-group {
    margin-top: 14px;
  }
  .mult {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 8px;
  }
  /* Marges de 5px = demi-largeur du pouce du curseur (voir Slider.svelte) :
     un `input[type=range]` réserve cette moitié à chaque bout, donc une bande
     posée bord à bord désignerait des heures décalées aux extrémités. */
  /* Marge basse : les libellés des repères sont en position absolue et ne
     poussent donc rien — sans elle, ils viendraient se poser sur la note
     d'information qui suit le bloc. */
  .sky-wrap {
    margin: 6px 5px 0;
    padding-bottom: 15px;
  }
  .sky {
    position: relative;
    /* Couleurs du ciel, pas des couleurs d'interface : elles ne sortent pas
       d'ici et n'ont donc rien à faire dans la palette globale. */
    --sky-night: #0a0f1e;
    --sky-twilight: #b5622c;
    --sky-day: #5f8fb8;
  }
  .sky-band {
    height: 14px;
    border: 1px solid var(--line);
  }
  /* Même code visuel que `.wcard.unsupported` juste au-dessus : pointillé
     jaune = ce n'est pas garanti. Ici, la position vient du mod et non de la
     table de CSP, donc le fuseau n'est qu'approché — l'infobulle le dit, mais
     une infobulle ne se survole que si quelque chose invite à le faire. */
  .sky-band.approx {
    border-style: dashed;
    border-color: var(--yellow);
  }
  /* Repère cliquable : un trait sur la bande, l'heure dessous. Le bouton
     lui-même est transparent — seul le trait et le texte se voient. */
  .sun-mark {
    position: absolute;
    top: 0;
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 0;
    background: transparent;
    border: none;
    cursor: pointer;
  }
  .sun-tick {
    width: 1px;
    height: 16px;
    background: rgba(255, 255, 255, 0.75);
  }
  .sun-time {
    margin-top: 2px;
    font-size: 9.5px;
    color: var(--muted);
    white-space: nowrap;
  }
  .sun-mark:hover .sun-time,
  .sun-mark:focus-visible .sun-time {
    color: var(--txt2);
  }
  .sun-mark:hover .sun-tick,
  .sun-mark:focus-visible .sun-tick {
    background: var(--rosso-bright);
  }
  .season-wrap {
    margin-top: 16px;
  }
  /* Five columns: None and the four seasons (the date has its own line). */
  .season-grid {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 8px;
  }
  /* Date manuelle (SESSION§3.3), sur sa propre ligne : libellé à gauche, champ à
     droite (DateInput, qui le passe en sombre). */
  .date-row {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 8px;
  }
</style>
