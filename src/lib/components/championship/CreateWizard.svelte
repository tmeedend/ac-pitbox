<script lang="ts">
  // The creation wizard (CHAMP§14.1bis): five steps, each with its default —
  // « Continue » five times makes a season one can run. The steps on the
  // left, the step in the middle, the season taking shape on the right.
  // Nothing is created before « Create » or « Save as draft ».
  import { onMount, untrack } from "svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { webSearchUrl } from "$lib/online/outside";
  import Calendar from "@lucide/svelte/icons/calendar";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { listLibrary, previewSrc, type ModCard } from "$lib/library/library";
  import { listModSkins, type SkinItem } from "$lib/launch/launch";
  import ImageSelectDropdown from "$lib/components/ui/ImageSelectDropdown.svelte";
  import {
    advisedSettings,
    championshipCarClasses,
    disciplineFits,
    generatorPool,
    listRulesets,
    listTeams,
    teamDisciplines,
    teamSeasons,
    trackAliases,
    type PoolMode,
    type Ruleset,
    type SeasonSettings,
    type Team,
  } from "$lib/championship/championship";
  import {
    FORMAT_DISCIPLINES,
    JUDGED_KEYS,
    SESSION_KEYS,
    TEMPLATE_KEYS,
    UNJUDGED_KEYS,
    bonusOf,
    carClassName,
    categoryName,
    classCountsText,
    eraTextKey,
    retainedText,
    realCalendarLabel,
    rulesetName,
    seasonNoteKey,
    teamScoringText,
    type JudgedRule,
  } from "$lib/championship/labels";
  import { savedTeams, teamsOfDiscipline } from "$lib/championship/field";
  import { categoryFamilies, loadFamilies } from "$lib/library/familyTable.svelte";
  import {
    DISCIPLINES,
    SHARES,
    eraCars,
    fieldPlanOf,
    defaultPlayerCategory,
    fieldShortfall,
    seasonCars,
    POOL_CHOICES,
    defaultPool,
    liveryOrder,
    repairPool,
    type Fits,
    type PoolChoice,
    plannedCalendar,
    averageRoundMinutes,
    ESTIMATED_LAP_METRES,
    plannedWeekend,
    presetOf,
    realWeekendOf,
    roundCounts,
    seasonBands,
    sessionMinutes,
    teamChunks,
    timeMultiplier,
    type PracticeChoice,
    type QualifyingChoice,
    type Share,
    type WeekendChoice,
  } from "$lib/championship/wizard";
  import { createFromWizard, trackFacts, type WeatherKind } from "$lib/championship/wizardCreate";
  import { classRepeats, classTotals } from "$lib/championship/generator";
  import type { WeatherIntent } from "$lib/weather/weather";
  import LoadingState from "$lib/components/ui/LoadingState.svelte";
  import Seg from "$lib/components/ui/Seg.svelte";
  import Slider from "$lib/components/ui/Slider.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import DisciplineCar from "./DisciplineCar.svelte";
  import CarPicker from "./CarPicker.svelte";

  let {
    onclose,
    oncreated,
    onimport,
  }: { onclose: () => void; oncreated: (id: string) => void; onimport: () => void } = $props();

  const STEPS = ["discipline", "season", "weekend", "field", "calendar"] as const;
  const MINE = "mine";

  let rulesets = $state<Ruleset[]>([]);
  let cars = $state<ModCard[]>([]);
  let tracks = $state<ModCard[]>([]);
  let teams = $state<Team[]>([]);
  let seasonsOfTeam = $state<Record<string, string[]>>({});
  let disciplinesOfTeam = $state<Record<string, string[]>>({});
  let fits = $state<Fits | null>(null);
  let aliases = $state<Record<string, string[]>>({});
  let loaded = $state(false);
  let error = $state<string | null>(null);
  let busy = $state(false);

  let step = $state(0);
  let reached = $state(0);
  let discipline = $state("touring");
  let rulesetId = $state("");
  let fullSheet = $state(false);
  let showSources = $state(false);
  let share = $state<Share>("half");
  let custom = $state(50);
  // Preset by the share, changed at will (CHAMP§14.1bis).
  let practice = $state<PracticeChoice>("short");
  let qualifying = $state<QualifyingChoice>("short");
  let timeFollows = $state(true);
  let wearFollows = $state(true);
  let counts = $state<Record<string, number>>({});
  let perTeam = $state(2);
  let teamsMode = $state<"create" | "saved" | "none">("create");
  let picked = $state<string[]>([]);
  let playerCar = $state("");
  // `null`: the default, which follows the player's car's class.
  let chosenCategory = $state<string | null>(null);
  let length = $state<"short" | "half" | "full">("full");
  // The opponents' pool, the player's car picker, the saved teams of every
  // discipline, and the season's weather (CHAMP§14.1bis).
  // `null`: the default, the first choice that fills the field.
  let chosenPool = $state<PoolChoice | null>(null);
  let manualPool = $state<string[]>([]);
  let picking = $state<"player" | "pool" | null>(null);
  let allTeams = $state(false);
  let weatherKind = $state<WeatherKind>("fixed");
  let intent = $state<WeatherIntent>("dry");
  let name = $state("");
  let nameTouched = $state(false);

  onMount(async () => {
    try {
      const [r, lib, tm, ts, td, f, al] = await Promise.all([
        listRulesets(),
        listLibrary(),
        listTeams(),
        teamSeasons(),
        teamDisciplines(),
        disciplineFits(),
        trackAliases(),
        loadFamilies(),
      ]);
      disciplinesOfTeam = td;
      fits = f;
      aliases = al;
      rulesets = r;
      cars = lib.filter((m) => m.kind === "Car");
      tracks = lib.filter((m) => m.kind === "Track");
      teams = tm;
      seasonsOfTeam = ts;
      pickDiscipline(discipline);
    } catch (e) {
      error = errorText(e);
    } finally {
      loaded = true;
    }
  });

  const disciplineName = (id: string) =>
    id === MINE ? t("disciplines.sheet.mine") : id === "grand_prix" ? t("disciplines.grandPrix.name") : t(`${FORMAT_DISCIPLINES[id]}name`);
  const ofDiscipline = (id: string) => rulesets.filter((r) => (id === MINE ? !r.builtin : r.builtin && r.discipline === id));
  function shipped(id: string): string {
    const all = ofDiscipline(id);
    const seasons = all.filter((r) => r.season != null).length;
    const formats = all.length - seasons;
    const real = all.filter((r) => r.real).length;
    return [
      seasons ? t("championship.wizard.seasons", { count: seasons }) : null,
      real === 1 ? t("championship.wizard.realSeason") : real ? t("championship.wizard.realSeasons", { count: real }) : null,
      formats ? t("championship.wizard.formats", { count: formats }) : null,
    ]
      .filter(Boolean)
      .join(" · ");
  }

  /** A shipped season that carries its real calendar, field or lengths (CHAMP§7). */
  const isReal = (id: string) => !!rulesets.find((r) => r.id === id)?.real;

  /** A discipline's default: its most recent season, else its first format. */
  function pickDiscipline(id: string) {
    discipline = id;
    const all = ofDiscipline(id);
    const latest = [...all].sort((a, b) => (b.season ?? -1) - (a.season ?? -1))[0];
    if (latest) pickRuleset(latest.id);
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
    const suggested = installedSuggested(r);
    const fit = fitOf(r);
    const fitting = fit ? seasonCars(cars, fit, categoryFamilies(), r.season) : [];
    playerCar = suggested[0] ?? fitting[0]?.id_interne ?? cars[0]?.id_interne ?? "";
    chosenCategory = null;
    chosenPool = null;
    manualPool = [];
    weatherKind = "fixed";
    if (!nameTouched) name = rulesetName(r);
  }

  const ruleset = $derived(rulesets.find((r) => r.id === rulesetId) ?? null);
  const installedSuggested = (r: Ruleset) =>
    r.suggested_cars.flatMap((s) => s.ids).filter((id) => cars.some((m) => m.id_interne === id));
  /** What goes with the ruleset's discipline; none for a ruleset of the user's without one. */
  const fitOf = (r: Ruleset | null) => (r?.discipline && fits?.disciplines[r.discipline]) || null;
  const fit = $derived(fitOf(ruleset));

  // Step 2: the frieze of the discipline's seasons.
  const bands = $derived(seasonBands(ofDiscipline(discipline)));
  const span = $derived(bands.length ? { from: Math.min(...bands.map((b) => b.from)), to: Math.max(...bands.map((b) => b.to)) } : null);
  const at = (year: number) => (span ? ((year - span.from) / Math.max(1, span.to - span.from)) * 100 : 0);
  const chosenBand = $derived(bands.find((b) => b.seasons.some((s) => s.id === rulesetId)) ?? null);
  const formats = $derived(ofDiscipline(discipline).filter((r) => r.season == null));
  const judged = $derived(ruleset ? (Object.keys(JUDGED_KEYS) as JudgedRule[]).filter((k) => ruleset!.judged[k]) : []);

  // Step 3: the weekend at its share.
  // The weekend a new season of the ruleset starts on, as the backend copies
  // its advice in: the advice names a weekend, not always a template.
  let advised = $state<SeasonSettings | null>(null);
  $effect(() => {
    const id = rulesetId;
    if (!id) return;
    let current = true;
    advisedSettings(id)
      .then((s) => current && (advised = s))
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
  $effect(() => {
    const classes = fieldPlan?.classes ? ruleset?.car_classes : null;
    const all = cars.map((m) => m.id_interne);
    classOf = {};
    classTagged = {};
    if (!classes) return;
    let current = true;
    const asked = $state.snapshot(classes);
    Promise.all([
      championshipCarClasses(all, asked),
      championshipCarClasses(all, asked.map((k) => ({ ...k, families: [] }))),
    ])
      .then(([x, tagged]) => {
        if (!current) return;
        classOf = x;
        classTagged = tagged;
      })
      .catch((e) => (error = errorText(e)));
    return () => (current = false);
  });
  const playerCategory = $derived(
    chosenCategory ??
      defaultPlayerCategory(
        ruleset?.categories ?? [],
        fieldPlan,
        classOf[playerCar] ?? classRows.find((c) => counts[c.id] > 0)?.id,
      ),
  );
  const bars = $derived.by(() => {
    if (fieldPlan?.classes) {
      const chunks = classRows.flatMap((k) => {
        const c = fieldPlan.classes![k.id];
        const ids = Array.from({ length: Math.min(counts[k.id], c.teams * c.cars_per_team) }, (_, i) => String(i));
        return teamsMode === "none" ? [] : teamChunks(ids, null, c.cars_per_team || 1).map((x) => x.length);
      });
      return { chunks, alone: total - chunks.reduce((a, b) => a + b, 0) };
    }
    const teamedCount = teamed === null ? total : (counts[teamed] ?? 0);
    const ids = Array.from({ length: teamedCount }, (_, i) => String(i));
    const chunks = teamsMode === "none" ? [] : teamChunks(ids, null, perTeam).map((c) => c.length);
    return { chunks, alone: total - chunks.reduce((a, b) => a + b, 0) };
  });
  const saved = $derived(savedTeams(teamsOfDiscipline(teams, ruleset?.discipline ?? null, disciplinesOfTeam, allTeams), [], seasonsOfTeam));

  // The opponents' pool, every choice counted before anything is created
  // (CHAMP§14.1bis): the lists the wizard draws itself are a hand-picked
  // pool; « same car » counts the player's car's liveries, « same category »
  // is the generator's own, asked of the backend.
  const ids = (list: ModCard[]) => list.map((m) => m.id_interne);
  let categoryPool = $state<string[]>([]);
  let liveries = $state<SkinItem[]>([]);
  // The player's livery in the same car; `null`: the first.
  let playerSkin = $state<string | null>(null);
  $effect(() => {
    const car = playerCar;
    categoryPool = [];
    liveries = [];
    playerSkin = null;
    if (!car) return;
    let current = true;
    generatorPool({ mode: { type: "same_category" }, opponents: 0, player_car: car, player_skin: null })
      .then((p) => current && (categoryPool = p))
      .catch((e) => (error = errorText(e)));
    listModSkins(car)
      .then((sk) => current && (liveries = sk))
      .catch((e) => (error = errorText(e)));
    return () => (current = false);
  });
  // In a per-class season, a car of no class is never drawn: not counted either.
  const tagged = (m: ModCard) => m.id_interne in classTagged;
  const inClass = (id: string) => !classRows.length || id in classOf;
  const lists = $derived.by(() => {
    const season = ruleset?.season ?? null;
    return {
      suggested: ruleset ? installedSuggested(ruleset) : [],
      era: fit ? ids(eraCars(cars, fit, categoryFamilies(), season, tagged)).filter(inClass) : [],
      family: fit ? ids(seasonCars(cars, fit, categoryFamilies(), season, tagged)).filter(inClass) : [],
      manual: manualPool,
    };
  });
  const poolCounts = $derived<Record<PoolChoice, number>>({
    ...Object.fromEntries(Object.entries(lists).map(([k, v]) => [k, v.length])),
    same_car: Math.max(0, liveries.length - 1),
    category: categoryPool.filter(inClass).length,
  } as Record<PoolChoice, number>);
  const places = $derived(total - 1);
  const poolIds = (k: PoolChoice) => (k === "same_car" ? [playerCar] : k === "category" ? categoryPool : lists[k]);
  const lacks = (pool: string[], classId: string) => !pool.some((id) => classOf[id] === classId);
  const installed = $derived(Object.keys(classOf));
  // The default never leaves empty a class another choice would fill.
  const defaultCounts = $derived<Record<PoolChoice, number>>(
    Object.fromEntries(
      POOL_CHOICES.map((k) => [
        k,
        classRows.some((c) => !lacks(installed, c.id) && lacks(poolIds(k), c.id)) ? 0 : poolCounts[k],
      ]),
    ) as Record<PoolChoice, number>,
  );
  // When every choice leaves a class empty, the one that finds the most.
  const poolChoice = $derived(
    chosenPool ?? defaultPool(Object.values(defaultCounts).some(Boolean) ? defaultCounts : poolCounts, places),
  );
  const emptyClasses = $derived(classRows.filter((c) => counts[c.id] > 0 && lacks(poolIds(poolChoice), c.id)));
  const repeatingClasses = $derived(
    classRepeats(poolIds(poolChoice), counts, classOf, playerCar, poolChoice === "same_car" ? poolCounts.same_car : undefined),
  );
  const poolMode = $derived<PoolMode>(
    poolChoice === "same_car"
      ? { type: "same_car" }
      : poolChoice === "category"
        ? { type: "same_category" }
        : { type: "manual", car_ids: lists[poolChoice] },
  );
  const found = $derived(poolCounts[poolChoice]);
  const shortfall = $derived(fieldShortfall(found, places));
  const repair = $derived(repairPool(poolChoice, poolCounts, places));
  const poolName = (k: PoolChoice) => t(`championship.wizard.pool.${k}`);
  const poolItems = $derived(
    POOL_CHOICES.map((k) => ({
      value: k,
      label: `${poolName(k)} · ${k === "same_car" ? t("championship.wizard.liveryCount", { count: poolCounts[k] }) : poolCounts[k]}`,
    })),
  );
  const carName = (id: string) => cars.find((m) => m.id_interne === id)?.display_name ?? id;

  // Step 5: the calendar.
  const fullLength = $derived(
    ruleset?.real?.calendar.length || (ruleset?.retained.kind === "best" ? ruleset.retained.of : 0) || 10,
  );
  const lengths = $derived(roundCounts(fullLength));
  const rounds = $derived(
    plannedCalendar(ruleset?.real?.calendar ?? [], tracks, lengths[length], ruleset?.season ?? null, fit && fits ? { fit, fits } : undefined, aliases),
  );
  const placed = $derived(rounds.filter((r) => r.track).length);
  const firstTrack = $derived(rounds.find((r) => r.track)?.track ?? null);

  // The planned rounds' laps, read once per track: short sessions and race
  // distances are counted on them (CHAMP§14.1bis).
  let lapByTrack = $state<Record<string, number>>({});
  let pitsByTrack = $state<Record<string, number | null>>({});
  const trackKey = (r: { track: { id_interne: string } | null; layout: string | null }) => `${r.track?.id_interne}|${r.layout ?? ""}`;
  $effect(() => {
    for (const r of rounds) {
      const key = trackKey(r);
      if (!r.track || key in untrack(() => lapByTrack)) continue;
      lapByTrack[key] = ESTIMATED_LAP_METRES;
      trackFacts(r.track.id_interne, r.layout).then((f) => {
        lapByTrack[key] = f.metres;
        pitsByTrack[key] = f.pitBoxes;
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
  const perRound = $derived(averageRoundMinutes(format, baseLengths, real, choice, roundLaps));
  const hasPractice = $derived(format.some((x) => x.kind === "practice"));
  const hasQualifying = $derived(format.some((x) => x.kind === "qualifying" || x.kind === "qualifying_by_exit"));
  function pickShare(k: Share) {
    share = k;
    ({ practice, qualifying } = presetOf(k));
  }
  const longest = $derived(Math.max(1, ...atReal.map(sessionMinutes)));
  function durationText(minutes: number): string {
    const m = Math.round(minutes);
    return m < 60 ? t("championship.wizard.minutes", { n: m }) : t("championship.wizard.hours", { h: Math.floor(m / 60), m: String(m % 60).padStart(2, "0") });
  }
  // Each share says how long a round drives at it.
  const shareItems = $derived<{ value: string; label: string }[]>([
    ...(["real", "half", "quarter", "express"] as const).map((k) => ({
      value: k,
      label: `${t(`championship.wizard.share.${k}`)} · ≈ ${durationText(averageRoundMinutes(format, baseLengths, real, { share: SHARES[k], ...presetOf(k) }, roundLaps))}`,
    })),
    { value: "custom", label: t("championship.wizard.share.custom") },
  ]);

  // The cars the season's list will hold, against each round's places
  // (CHAMP§14.1bis): the season's check blocks a round that has fewer.
  const classSizes = $derived(classTotals(poolIds(poolChoice), counts, classOf, playerCar));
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
        return disciplineName(discipline);
      case "season":
        return rulesetName(ruleset);
      case "weekend":
        return t("championship.wizard.perRound", { time: durationText(perRound) });
      case "field":
        return classRows.length
          ? classCountsText(classSizes, ruleset)
          : t("championship.wizard.cars", { count: total });
      default:
        return t("championship.wizard.rounds", { count: rounds.length });
    }
  }

  function go(i: number) {
    step = i;
    reached = Math.max(reached, i);
  }

  async function create() {
    if (!ruleset || busy) return;
    busy = true;
    error = null;
    try {
      const id = await createFromWizard(
        {
          name: name.trim() || rulesetName(ruleset),
          ruleset: $state.snapshot(ruleset),
          weekend: choice,
          timeFollows,
          wearFollows,
          field: { counts: $state.snapshot(counts), perTeam, teamed, classes: $state.snapshot(fieldPlan?.classes) },
          teams: teamsMode,
          savedTeamIds: [...picked],
          playerCar,
          playerCategory,
          poolMode,
          liveries: liveryOrder(liveries, perTeam, playerSkin),
          liveryFacts: liveries.map((l) => ({ id: l.id, team: l.team })),
          rounds: $state.snapshot(rounds),
          weather: weatherKind,
          intent,
        },
        carName,
      );
      oncreated(id);
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

<div class="wizard">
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

        {#if STEPS[step] === "discipline"}
          <div class="tiles">
            {#each DISCIPLINES as d (d)}
              <button class="tile" class:on={discipline === d} type="button" onclick={() => pickDiscipline(d)}>
                <DisciplineCar discipline={d} />
                <span class="tname">{disciplineName(d)}</span>
                <span class="tline">{t(`championship.wizard.about.${d}`)}</span>
                <span class="tcount mono">{shipped(d)}</span>
              </button>
            {/each}
            <button class="tile dashed" class:on={discipline === MINE} type="button" disabled={!ofDiscipline(MINE).length} onclick={() => pickDiscipline(MINE)}>
              <span class="tname">{t("disciplines.sheet.mine")}</span>
              <span class="tcount mono">{t("championship.wizard.formats", { count: ofDiscipline(MINE).length })}</span>
            </button>
            <button class="tile dashed" type="button" onclick={onimport}>
              <span class="tname">{t("championship.wizard.importChamp")}</span>
            </button>
          </div>
        {:else if STEPS[step] === "season"}
          {#if span && discipline !== MINE}
            <div class="frieze" style:height="{(Math.max(...bands.map((b) => b.lane)) + 1) * 30 + 18}px">
              {#each bands as b (b.key)}
                <button
                  class="band"
                  class:on={chosenBand?.key === b.key}
                  type="button"
                  style:left="{at(b.from)}%"
                  style:width="max({at(b.to) - at(b.from)}%, 14px)"
                  style:top="{b.lane * 30}px"
                  title="{b.from}–{b.to}"
                  onclick={() => pickRuleset(b.seasons[b.seasons.length - 1].id)}
                >
                  {#each b.seasons as s (s.id)}
                    <i class:on={s.id === rulesetId} class:real={isReal(s.id)} style:left="{b.to === b.from ? 50 : ((s.year - b.from) / (b.to - b.from)) * 100}%"></i>
                  {/each}
                </button>
              {/each}
              <span class="axis mono"><span>{span.from}</span><span>{span.to}</span></span>
            </div>
            {#if bands.some((b) => b.seasons.some((s) => isReal(s.id)))}
              <p class="legend"><i class="real"></i>{t("championship.wizard.realLegend")}</p>
            {/if}
          {/if}
          <div class="chips">
            {#each chosenBand ? chosenBand.seasons.map((s) => rulesets.find((r) => r.id === s.id)!) : discipline === MINE ? ofDiscipline(MINE) : formats as r (r.id)}
              <button class="chip" class:on={r.id === rulesetId} type="button" onclick={() => pickRuleset(r.id)}>
                {#if r.real}<Calendar size={12} />{/if}
                {r.season ?? rulesetName(r)}
              </button>
            {/each}
            {#if chosenBand && formats.length}
              {#each formats as r (r.id)}
                <button class="chip" class:on={r.id === rulesetId} type="button" onclick={() => pickRuleset(r.id)}>{rulesetName(r)}</button>
              {/each}
            {/if}
          </div>
          {#if ruleset}
            {@const era = eraTextKey(ruleset)}
            {@const note = seasonNoteKey(ruleset)}
            <div class="sheet">
              <div class="sname">
                {rulesetName(ruleset)}
                {#if realCalendarLabel(ruleset)}<span class="pill">{realCalendarLabel(ruleset)}</span>{/if}
              </div>
              {#if era}<p>{t(era)}</p>{/if}
              {#if note}<p>{t(note)}</p>{/if}
              <dl>
                <dt>{t("disciplines.sheet.points")}</dt>
                <dd class="mono">{ruleset.points.join(" · ")}</dd>
                {#if bonusOf(ruleset, "pole") || bonusOf(ruleset, "fastest_lap")}
                  <dt>{t("championship.wizard.bonuses")}</dt>
                  <dd>{t("disciplines.sheet.raceBonus", { pole: bonusOf(ruleset, "pole"), fastestLap: bonusOf(ruleset, "fastest_lap") })}</dd>
                {/if}
                {#if ruleset.categories.length}
                  <dt>{t("championship.wizard.categories")}</dt>
                  <dd>{ruleset.categories.map(categoryName).join(" · ")}</dd>
                {/if}
                <dt>{t("disciplines.sheet.teams")}</dt>
                <dd>{teamScoringText(ruleset)}</dd>
                {#if judged.length}
                  <dt>{t("disciplines.sheet.judged")}</dt>
                  <dd>{judged.map((k) => t(JUDGED_KEYS[k])).join(" · ")}</dd>
                {/if}
                {#if fullSheet}
                  <dt>{t("disciplines.sheet.retained")}</dt>
                  <dd>{retainedText(ruleset.retained)}</dd>
                  {#if ruleset.unjudged.length}
                    <dt>{t("disciplines.sheet.unjudged")}</dt>
                    <dd>{ruleset.unjudged.map((u) => t(UNJUDGED_KEYS[u] ?? u)).join(" · ")}</dd>
                  {/if}
                  {#if ruleset.sources.length}
                    <dt>{t("disciplines.sheet.sources")}</dt>
                    <dd class="sources">
                      {#if showSources}
                        {#each ruleset.sources as src (src)}<button class="link" type="button" onclick={() => void openUrl(src)}>{src}</button>{/each}
                      {:else}
                        <button class="link" type="button" onclick={() => (showSources = true)}>{t("championship.wizard.showSources", { count: ruleset.sources.length })}</button>
                      {/if}
                    </dd>
                  {/if}
                {/if}
              </dl>
              {#if !fullSheet}
                <button class="link" type="button" onclick={() => (fullSheet = true)}>{t("championship.wizard.fullSheet")}</button>
              {/if}
            </div>
          {/if}
        {:else if STEPS[step] === "weekend"}
          {#if !ruleset?.real?.weekend.length}<p class="quiet">{t("championship.wizard.noRealWeekend")}</p>{/if}
          <div class="sessions">
            {#each planned as p, i (i)}
              {@const whole = atReal[i] ?? p}
              <div class="srow">
                <span class="sk">{t(SESSION_KEYS[p.kind])}</span>
                <span class="track">
                  <i class="whole" style:width="{(sessionMinutes(whole) / longest) * 100}%"></i>
                  <i class="part" style:width="{(sessionMinutes(p) / longest) * 100}%"></i>
                </span>
                <span class="sv mono">
                  {#if p.kind === "one_lap_qualifying"}{t("championship.wizard.oneLap")}
                  {:else if p.km !== null}≈ {durationText(sessionMinutes(p))} · {t("championship.wizard.km", { n: p.km })}
                  {:else if p.laps !== null}{t("championship.wizard.laps", { n: p.laps })}
                  {:else}{durationText(p.minutes ?? 0)}{/if}
                </span>
              </div>
            {/each}
          </div>
          {#if ruleset?.real?.weekend.length && ruleset?.sources.length}
            <p class="source">{t("championship.wizard.source", { source: ruleset.sources.map((s) => s.replace(/^https?:\/\/(www\.)?/, "").split("/")[0]).filter((v, i, a) => a.indexOf(v) === i).join(", ") })}</p>
          {/if}
          <div class="lbl">{t("championship.wizard.shareTitle")}</div>
          <Seg items={shareItems} value={share} onselect={(v) => pickShare(v as Share)} />
          {#if hasPractice}
            <div class="lbl">{t("championship.wizard.practice.title")}</div>
            <Seg
              items={(["real", "short", "none"] as const).map((k) => ({ value: k, label: t(`championship.wizard.practice.${k}`) }))}
              value={practice}
              onselect={(v) => (practice = v as PracticeChoice)}
            />
          {/if}
          {#if hasQualifying}
            <div class="lbl">{t("championship.wizard.qualifying.title")}</div>
            <Seg
              items={(["real", "short"] as const).map((k) => ({ value: k, label: t(`championship.wizard.qualifying.${k}`) }))}
              value={qualifying}
              onselect={(v) => (qualifying = v as QualifyingChoice)}
            />
          {/if}
          <p class="quiet">{t("championship.wizard.perRound", { time: durationText(perRound) })}</p>
          {#if share === "custom"}
            <Slider label={t("championship.wizard.share.custom")} value={custom} min={10} max={100} step={5} display="{custom} %" oninput={(v) => (custom = v)} />
          {/if}
          <div class="follows">
            <span class="lbl">{t("championship.wizard.timeFollows", { n: timeMultiplier(shareValue) })}</span>
            <Switch on={timeFollows} label={t("championship.wizard.timeFollows", { n: timeMultiplier(shareValue) })} onclick={() => (timeFollows = !timeFollows)} />
            <span class="lbl">{t("championship.wizard.wearFollows")}</span>
            <Switch on={timeFollows && wearFollows} disabled={!timeFollows} label={t("championship.wizard.wearFollows")} onclick={() => (wearFollows = !wearFollows)} />
          </div>
        {:else if STEPS[step] === "field"}
          {#if !ruleset?.real?.field}<p class="quiet">{t("championship.wizard.noRealField")}</p>{/if}
          <div class="counts">
            {#each classRows as c (c.id)}
              <label class="count">
                <span class="lbl">{carClassName(c)}</span>
                <NumberStepper value={counts[c.id]} min={classOf[playerCar] === c.id ? 1 : 0} max={60} onchange={(v) => (counts[c.id] = v)} />
              </label>
            {/each}
            {#each classRows.length ? [] : Object.keys(counts) as k (k)}
              {@const cat = ruleset?.categories.find((x) => x.id === k)}
              <label class="count">
                <span class="lbl">{cat ? categoryName(cat) : k ? categoryName({ id: k }) : t("championship.wizard.carsLabel")}</span>
                <NumberStepper value={counts[k]} min={k === playerCategory || !cat ? 1 : 0} max={40} onchange={(v) => (counts[k] = v)} />
              </label>
            {/each}
            {#if teamsMode !== "none" && !classRows.length}
              <label class="count">
                <span class="lbl">{t("championship.wizard.perTeam")}</span>
                <NumberStepper value={perTeam} min={1} max={6} onchange={(v) => (perTeam = v)} />
              </label>
            {/if}
          </div>
          <div class="bars" aria-hidden="true">
            {#each bars.chunks as n, i (i)}<span class="tgroup">{#each Array(n) as _, j (j)}<i></i>{/each}</span>{/each}
            {#if bars.alone}<span class="tgroup alone">{#each Array(bars.alone) as _, j (j)}<i></i>{/each}</span>{/if}
          </div>
          <div class="lbl">{t("championship.wizard.teamsTitle")}</div>
          <Seg
            items={[
              { value: "create", label: t("championship.wizard.teams.create") },
              { value: "saved", label: t("championship.wizard.teams.saved"), disabled: !teams.length },
              { value: "none", label: t("championship.wizard.teams.none") },
            ]}
            value={teamsMode}
            onselect={(v) => (teamsMode = v as typeof teamsMode)}
          />
          {#if teamsMode === "saved"}
            <div class="follows">
              <span class="lbl">{t("championship.wizard.allTeams")}</span>
              <Switch on={allTeams} label={t("championship.wizard.allTeams")} onclick={() => (allTeams = !allTeams)} />
            </div>
            <div class="saved">
              {#each saved as g (g.season ?? "")}
                <div class="lbl-key">{g.season ?? t("championship.field.noSeason")}</div>
                <div class="chips">
                  {#each g.teams as tm (tm.id)}
                    <button
                      class="chip"
                      class:on={picked.includes(tm.id)}
                      type="button"
                      onclick={() => (picked = picked.includes(tm.id) ? picked.filter((x) => x !== tm.id) : [...picked, tm.id])}
                    ><i class="sw" style:background={tm.color}></i>{tm.name}</button>
                  {/each}
                </div>
              {/each}
            </div>
          {/if}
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
          <div class="lbl">{t("championship.generator.playerCar")}</div>
          <button class="btn pick" type="button" onclick={() => (picking = "player")}>{carName(playerCar) || t("championship.wizard.pickCar")}</button>
          <div class="lbl">{t("championship.wizard.poolTitle")}</div>
          <Seg items={poolItems} value={poolChoice} onselect={(v) => (chosenPool = v as PoolChoice)} />
          {#if poolChoice === "same_car" && liveries.length}
            <ImageSelectDropdown
              label={t("championship.wizard.playerLivery")}
              options={liveries.map((l) => ({ id: l.id, name: l.name, image: previewSrc(l.livery ?? l.preview) }))}
              selectedId={playerSkin ?? liveries[0].id}
              placeholder={t("championship.wizard.playerLivery")}
              emptyText={t("session.noSkinsAvailable")}
              onselect={(id) => (playerSkin = id)}
            />
          {/if}
          {#if poolChoice === "manual"}
            <button class="btn pick" type="button" onclick={() => (picking = "pool")}>{t("championship.wizard.pickOpponents")}</button>
          {/if}
          {#if classRows.length}
            {#each emptyClasses as c (c.id)}
              <p class="warnbox">{t(lacks(installed, c.id) ? "championship.wizard.noClassCar" : "championship.wizard.noClassCarInPool", { name: carClassName(c) })}</p>
            {/each}
            {#each classRows as c (c.id)}
              {@const short = repeatingClasses.find((x) => x.id === c.id)}
              {#if short}
                <p class="warnbox">{t("championship.wizard.classRepeats", { name: carClassName(c), found: short.found, places: short.places })}</p>
              {/if}
            {/each}
          {:else if shortfall}
            <div class="warnbox short">
              <span>{t(shortfall.kind === "empty" ? "championship.wizard.poolEmpty" : "championship.wizard.poolRepeats", { found: shortfall.found, places: shortfall.places })}</span>
              {#if repair}
                <button class="btn" type="button" onclick={() => (chosenPool = repair.choice)}>
                  {t("championship.wizard.takePool", { choice: poolName(repair.choice), count: repair.found })}
                </button>
              {/if}
            </div>
          {:else}
            <p class="quiet">{t("championship.wizard.poolFound", { found, places: total - 1 })}</p>
          {/if}
          {#if ruleset && ruleset.categories.length > 1}
            <div class="lbl">{t("championship.wizard.playerCategory")}</div>
            <Seg
              items={ruleset.categories.map((k) => ({ value: k.id, label: categoryName(k) }))}
              value={playerCategory ?? ""}
              onselect={(v) => (chosenCategory = v)}
            />
          {/if}
        {:else}
          {#if !ruleset?.real?.calendar.length}<p class="quiet">{t("championship.wizard.noRealCalendar")}</p>{/if}
          <Seg
            items={(["short", "half", "full"] as const).map((k) => ({ value: k, label: t(`championship.wizard.length.${k}`, { count: lengths[k] }) }))}
            value={length}
            onselect={(v) => (length = v as typeof length)}
          />
          {#if placed < lengths[length]}
            <p class="warnbox">{t("championship.wizard.tracksShort", { found: placed, rounds: lengths[length] })}</p>
          {/if}
          {#if rounds.some((r) => tooFewPlaces(r) !== null)}
            <p class="warnbox">{t("championship.wizard.gridTooBig", { cars: gridSize })}</p>
          {/if}
          <ol class="rounds">
            {#each rounds as r, i (i)}
              <li>
                <span class="mono">R{i + 1}</span>
                <span class="rt">{r.track?.display_name ?? r.track?.id_interne ?? "—"}{#if r.layout} · {r.layout}{/if}</span>
                {#if r.status === "missing" && r.real}
                  <span class="pill warn">{t("championship.wizard.noTrackFor", { track: r.real.track })}</span>
                {:else if r.status === "replacement" && r.real}
                  <span class="pill warn">{t("championship.wizard.inPlaceOf", { track: r.real.track })}</span>
                {:else}
                  <span class="pill ok">{t("championship.wizard.installed")}</span>
                {/if}
                {#if tooFewPlaces(r) !== null}
                  <span class="pill warn">{t("championship.wizard.roundPlaces", { places: tooFewPlaces(r) ?? 0 })}</span>
                {/if}
                {#if r.real && r.status !== "installed"}
                  <!-- No hand-kept link: a web search, as for missing content (CHAMP§5.2). -->
                  <button class="btn" type="button" onclick={() => void openUrl(webSearchUrl(r.real!.track)).catch((e) => console.error("openUrl", e))}>{t("championship.missing.search")}</button>
                {/if}
                {#if r.real}<span class="mono date">{r.real.date}</span>{/if}
              </li>
            {/each}
          </ol>
          <div class="lbl">{t("championship.wizard.weather")}</div>
          <Seg
            items={[
              { value: "fixed", label: t("championship.wizard.weatherKind.fixed") },
              { value: "drawn", label: t("championship.wizard.weatherKind.drawn") },
              { value: "real", label: t("championship.wizard.weatherKind.real"), disabled: ruleset?.season == null },
            ]}
            value={weatherKind}
            onselect={(v) => (weatherKind = v as WeatherKind)}
          />
          {#if weatherKind === "drawn"}
            <Seg
              items={(["dry", "overcast", "wet"] as const).map((k) => ({ value: k, label: t(`championship.wizard.intent.${k}`) }))}
              value={intent}
              onselect={(v) => (intent = v as WeatherIntent)}
            />
          {/if}
        {/if}
      </section>

      <aside class="recap">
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
      </aside>
    </div>

    <footer class="foot">
      <button class="btn" type="button" disabled={step === 0} onclick={() => (step -= 1)}>{t("championship.wizard.back")}</button>
      <span class="grow"></span>
      <button class="btn" type="button" disabled={!ruleset || busy} onclick={() => void create()}>{t("championship.wizard.saveDraft")}</button>
      {#if step < STEPS.length - 1}
        <button class="btn btn-primary" type="button" disabled={!ruleset} onclick={() => go(step + 1)}>{t("championship.wizard.continue")}</button>
      {:else}
        <button class="btn btn-primary" type="button" disabled={!ruleset || busy || !rounds.some((r) => r.track)} onclick={() => void create()}>
          {t("championship.wizard.create")}
        </button>
      {/if}
    </footer>
  {/if}
</div>

{#if picking && ruleset}
  <CarPicker
    {cars}
    {fit}
    families={categoryFamilies()}
    season={ruleset.season}
    also={tagged}
    suggested={installedSuggested(ruleset)}
    selected={picking === "player" ? [playerCar] : manualPool}
    multiple={picking === "pool"}
    onpick={(ids) => {
      if (picking === "player") playerCar = ids[0];
      else manualPool = ids;
      picking = null;
    }}
    onclose={() => (picking = null)}
  />
{/if}

<style>
  .wizard {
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
  .quiet,
  .source {
    color: var(--muted);
    margin: 0;
  }
  .source {
    font-size: 12px;
  }
  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
    gap: 10px;
  }
  .tile {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--card);
    color: var(--txt);
    text-align: left;
    cursor: pointer;
  }
  .tile.dashed {
    border-style: dashed;
    background: none;
    justify-content: center;
  }
  .tile.on {
    border-color: var(--rosso-border);
    background: var(--rosso-dim);
  }
  .tile:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .tname {
    font-weight: 600;
  }
  .tline {
    color: var(--muted);
    font-size: 12px;
  }
  .tcount {
    color: var(--faint);
    font-size: 11px;
  }
  .frieze {
    position: relative;
    margin: 4px 0 6px;
  }
  .band {
    position: absolute;
    height: 22px;
    border: 1px solid var(--line);
    border-radius: 11px;
    background: var(--raised);
    cursor: pointer;
    padding: 0;
  }
  .band.on {
    border-color: var(--rosso-border);
    background: var(--rosso-dim);
  }
  .band i {
    position: absolute;
    top: 8px;
    width: 4px;
    height: 4px;
    margin-left: -2px;
    border-radius: 50%;
    background: var(--muted);
  }
  .legend {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0 0 6px;
    color: var(--faint);
    font-size: 11px;
  }
  .legend i {
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: var(--muted);
  }
  .band i.on {
    background: var(--rosso);
    width: 8px;
    height: 8px;
    top: 6px;
    margin-left: -4px;
  }
  /* A season without its real data: a hollow dot (CHAMP§14.1bis). */
  .band i:not(.real) {
    background: none;
    box-shadow: inset 0 0 0 1px var(--muted);
  }
  .band i.on:not(.real) {
    box-shadow: inset 0 0 0 1.5px var(--rosso);
  }
  .axis {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    display: flex;
    justify-content: space-between;
    color: var(--faint);
    font-size: 11px;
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
  .chip.on {
    border-color: var(--rosso-border);
    background: var(--rosso-dim);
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
  .sheet {
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 10px 12px;
    background: var(--panel);
  }
  .sheet p {
    color: var(--txt2);
    margin: 6px 0;
  }
  .sname {
    font-weight: 600;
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
  .sources {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
  }
  .link {
    background: none;
    border: none;
    padding: 0;
    color: var(--blue);
    cursor: pointer;
    text-align: left;
  }
  .sessions {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .srow {
    display: grid;
    grid-template-columns: 170px minmax(0, 1fr) 170px;
    align-items: center;
    gap: 10px;
  }
  .track {
    position: relative;
    height: 12px;
  }
  .track i {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    border-radius: 3px;
  }
  .whole {
    border: 1px dashed var(--faint);
  }
  .part {
    background: var(--rosso);
    transition: width 0.2s;
  }
  .sv {
    color: var(--txt2);
    text-align: right;
  }
  .follows {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 8px 12px;
    align-items: center;
  }
  .counts {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
  }
  .count {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .bars {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .tgroup {
    display: flex;
    gap: 2px;
  }
  .tgroup i {
    width: 8px;
    height: 22px;
    border-radius: 2px;
    background: var(--txt2);
  }
  .tgroup.alone i {
    background: var(--muted);
  }
  .pick {
    align-self: flex-start;
  }
  .short {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  .saved {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .rounds {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .rounds li {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .rt {
    flex: 1;
    min-width: 0;
  }
  .pill.warn {
    color: var(--yellow);
  }
  .pill.ok {
    color: var(--green);
  }
  .date {
    color: var(--muted);
  }
  .recap {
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
