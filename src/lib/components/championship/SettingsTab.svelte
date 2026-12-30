<script lang="ts">
  // The settings tab (CHAMP§5.3, CHAMP§14.2): what the championship is and what
  // every round starts from, in three sections — the season, every round, the
  // music — and one line per setting. A round inherits the « every round » ones
  // until it sets its own, and the line says how many did.
  import { onMount } from "svelte";
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { currentReading } from "$lib/championship/realWeather";
  import { i18n, t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import type {
    ChampionshipView,
    DriverCategory,
    TeammateQualifying,
    Template,
  } from "$lib/championship/championship";
  import { listRulesets, templateSessions } from "$lib/championship/championship";
  import { shiftedBands } from "$lib/championship/wizard";
  import Slider from "$lib/components/ui/Slider.svelte";
  import { weekendTemplates } from "$lib/championship/templates.svelte";
  import {
    applySeasonFormat,
    onRealDates,
    realDates,
    restorableDates,
    restoreRealDates,
    spaceDates,
    setCategoryShift,
    setSeasonCondition,
    templateOf,
    wearAt,
    WEAR_KEYS,
  } from "$lib/championship/edit";
  import DateInput from "$lib/components/ui/DateInput.svelte";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import { RULESETS_SCREEN, applyAdvice, edit } from "$lib/championship/open.svelte";
  import { nav } from "$lib/shell/nav.svelte";
  import {
    GRID_KEYS,
    SESSION_KEYS,
    TEMPLATE_KEYS,
    TEMPLATES,
    calendarDate,
    categoryName,
    counted,
    rulesetName,
    transposedText,
  } from "$lib/championship/labels";
  import { loadWeathers, weatherName, weathers } from "$lib/championship/weatherNames.svelte";
  import { knockoutStages } from "$lib/championship/wizard";
  import { calendarYears, ownWeekends, reachedByLengths, roundsWithOwn, type OwnKey } from "$lib/championship/settingsSummary";
  import { pickChampionshipImage } from "$lib/championship/picture";
  import { AGGRESSION_MAX, AGGRESSION_MIN, AI_LEVEL_MAX, AI_LEVEL_MIN } from "$lib/launch/launch";
  import { SIMULATION_RATES } from "$lib/launch/simulationRates";
  import { FEATURE_MUSIC_ASSIGNMENTS } from "$lib/features";
  import { ownMusicOn } from "$lib/music/context.svelte";
  import CenterSpread from "$lib/components/launch/CenterSpread.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import ConditionsEditor from "./ConditionsEditor.svelte";
  import WeatherChoiceEditor from "./WeatherChoiceEditor.svelte";
  import GridRulePicker from "./GridRulePicker.svelte";
  import AdviceOrigin from "./AdviceOrigin.svelte";
  import ChampionshipMusic from "./ChampionshipMusic.svelte";
  import SettingRow from "./SettingRow.svelte";
  import Frozen from "./Frozen.svelte";

  let { view }: { view: ChampionshipView } = $props();
  const c = $derived(view.championship);
  const conditions = $derived(c.settings.conditions);
  const day = (iso: string) => (iso ? new Date(iso).toLocaleDateString(i18n.locale, { dateStyle: "medium" }) : "—");
  const roundDay = (iso: string | null) => (iso ? calendarDate(iso) : "—");
  const pair = (label: string, value: string) => t("championship.settings.pair", { label, value });
  const onOff = (on: boolean) => t(on ? "championship.cond.on" : "championship.cond.off");

  type Section = "season" | "rounds" | "music";
  let picked = $state<Section>("season");
  const sections = $derived<Section[]>([
    "season",
    "rounds",
    ...(FEATURE_MUSIC_ASSIGNMENTS && ownMusicOn() ? (["music"] as const) : []),
  ]);
  const section = $derived(sections.includes(picked) ? picked : "season");

  onMount(() => {
    if (!weathers.loaded) void loadWeathers();
  });

  /** DISC§4.1: which results count on this calendar, transposed from the
   * real season when the lengths differ. */
  const transposed = $derived(transposedText(view.ruleset, view.retained, c.rounds.length));

  /** CHAMP§5.6: two weeks between rounds unless the season says otherwise. */
  const DEFAULT_CADENCE = 14;
  const cadence = $derived(c.settings.cadence_days ?? DEFAULT_CADENCE);
  const calendar = $derived(view.ruleset.real?.calendar.map((r) => r.date) ?? []);
  const run = $derived(view.locks.started_rounds);
  const real = $derived(realDates(c, calendar));
  const isReal = $derived(onRealDates(c, calendar));
  const offReal = $derived(restorableDates(c, run, calendar).size > 0);
  const realName = $derived(t("championship.settings.realCalendar", { year: calendarYears(real.values()) }).trim());
  const first = $derived(c.settings.first_date ?? view.calendar_start);
  const datesRange = $derived(
    c.rounds.length
      ? t("championship.settings.datesRange", {
          rounds: counted("rounds", c.rounds.length),
          first: roundDay(c.rounds[0].date),
          last: roundDay(c.rounds.at(-1)!.date),
        })
      : "",
  );

  /** Every date not run is rewritten: what is lost is said first. */
  async function space() {
    // Tried on a copy first: a round with no room keeps its date, and loses nothing.
    const blocked = spaceDates($state.snapshot(c), first, cadence, run, calendar);
    const unrun = c.rounds.filter((r) => !run.includes(r.id) && !blocked.includes(r.id));
    const realLost = unrun.filter((r) => real.get(r.id) === r.date).length;
    const weatherLost = unrun.filter((r) => currentReading(r, 0)).length;
    const lines = [
      t("championship.settings.spaceAsk", { days: counted("days", cadence), date: roundDay(first) }),
      realLost ? t("championship.settings.spaceLosesReal", { rounds: counted("rounds", realLost) }) : t("championship.settings.spaceLosesDates"),
      ...(weatherLost ? [t("championship.settings.spaceLosesWeather", { rounds: counted("rounds", weatherLost) })] : []),
      ...(run.length ? [t("championship.settings.spaceKeepsRun")] : []),
      ...(blocked.length ? [t("championship.settings.spaceBlocked", { rounds: counted("rounds", blocked.length) })] : []),
      ...(realLost ? [t("championship.settings.spaceUndo")] : []),
    ];
    const ok = await confirm(lines.join("\n\n"), { title: t("championship.season.space"), kind: "warning" });
    if (!ok) return;
    await edit((x) => spaceDates(x, first, cadence, $state.snapshot(run), calendar));
  }
  const backToReal = () => edit((x) => restoreRealDates(x, $state.snapshot(run), calendar));

  /** A launched season keeps its ruleset and its weekend format (CHAMP§3.2):
   * both stay shown, read-only, with the reason. */
  const frozen = $derived(view.locks.season ? t("championship.frozen.season") : null);
  /** Restoring every advised setting would rewrite the frozen format. */
  const restoreFrozen = $derived(frozen && view.drift.includes("format") ? frozen : null);

  let imageError = $state<string | null>(null);
  async function pickImage() {
    imageError = null;
    try {
      await pickChampionshipImage(c.id);
    } catch (e) {
      imageError = errorText(e);
    }
  }

  /** CHAMP§14.1bis: the ruleset's own category bands — the view carries them
   * already moved by the season's shift, which the slider sets again. */
  let ownBands = $state<DriverCategory[]>([]);
  $effect(() => {
    const id = c.ruleset_id;
    listRulesets()
      .then((all) => (ownBands = all.find((r) => r.id === id)?.categories ?? []))
      .catch(() => (ownBands = []));
  });
  const shift = $derived(c.settings.category_shift ?? 0);
  /** The value while the hand drags; the season is saved once it lets go. */
  let shiftDraft = $state<number | null>(null);
  const shown = $derived(shiftDraft ?? shift);
  /** The top band reaches the game's bounds at either end. */
  const topLower = $derived(Math.max(...ownBands.map((k) => k.ai_level[0])));
  const signed = (n: number) => (n > 0 ? `+${n}` : String(n));

  /** The template the season's weekend is, shown in the picker. */
  const currentTemplate = $derived(templateOf(view.championship.settings.format, weekendTemplates()));
  const stages = $derived(knockoutStages(c.settings.format));
  const sessionsValue = $derived(
    currentTemplate
      ? t(TEMPLATE_KEYS[currentTemplate])
      : c.settings.format.map((s, i) => (stages.has(i) ? `Q${stages.get(i)}` : t(SESSION_KEYS[s.kind]))).join(", "),
  );
  const own = $derived(ownWeekends(c.rounds, c.settings.format));

  async function applyTemplate(template: Template) {
    // The season keeps the template's days and times: its spread decides
    // whether they apply (CHAMP§6.3).
    const sessions = await templateSessions(template, true);
    await edit((x) => applySeasonFormat(x, sessions));
  }

  const level = (n: number, spread: number) =>
    spread ? t("championship.settings.levelSpread", { n, spread }) : t("championship.settings.levelAlike", { n });

  const clock = (h: number) => `${String(Math.floor(h)).padStart(2, "0")}:${String(Math.round((h % 1) * 60)).padStart(2, "0")}`;
  const realWeather = $derived(conditions.weather.type === "real");
  const lengthsValue = $derived(
    t("championship.settings.lengthsValue", {
      practice: conditions.practice_min,
      qualifying: conditions.qualifying_min,
      laps: counted("laps", conditions.race_laps),
    }),
  );
  const timeValue = $derived(
    [
      clock(conditions.time_hours),
      (conditions.time_multiplier ?? 1) > 1
        ? t("championship.settings.clockFaster", { n: conditions.time_multiplier ?? 1 })
        : t("championship.settings.clockReal"),
    ].join(" · "),
  );
  const degrees = (v: number | null) => (v === null ? t("championship.cond.implied") : String(v));
  const trackValue = $derived(
    [
      ...(realWeather
        ? [t("weatherPlan.liveFollows").replace(/\.$/, "")]
        : [
            pair(t("championship.cond.air"), degrees(conditions.ambient_c)),
            pair(t("championship.cond.road"), degrees(conditions.road_c)),
          ]),
      (conditions.track_state as { name?: string } | null)?.name ?? t("championship.cond.trackStateDefault"),
    ].join(" · "),
  );
  const wear = $derived(wearAt(conditions, null, null));
  /** What the game gets, time multiplier included (CHAMP§14.2). */
  const ratesValue = $derived.by(() => {
    const rates = { damage: conditions.damage ?? null, fuel_rate: wear.fuel_rate, tyre_wear: wear.tyre_wear };
    const fromSession = t("championship.cond.fromSession");
    if (Object.values(rates).every((n) => n === null)) return fromSession;
    return [
      ...SIMULATION_RATES.map((r) => pair(t(r.label), rates[r.key] === null ? fromSession : `${rates[r.key]}%`)),
      ...(wear.source === "time" ? [t("launch.wearFollowsTime")] : []),
    ].join(" · ");
  });

  /** The groups of conditions, a line each. */
  const groups: { id: string; keys: OwnKey[] }[] = [
    { id: "lengths", keys: ["practice_min", "qualifying_min", "race_laps"] },
    { id: "time", keys: ["time_hours", "time_multiplier"] },
    { id: "track", keys: ["ambient_c", "road_c", "track_state"] },
    { id: "rates", keys: ["damage", ...WEAR_KEYS] },
    { id: "blankets", keys: ["tyre_blankets"] },
  ];
  const groupValue = $derived<Record<string, string>>({
    lengths: lengthsValue,
    time: timeValue,
    track: trackValue,
    rates: ratesValue,
    blankets:
      conditions.tyre_blankets == null ? t("championship.cond.fromSession") : onOff(conditions.tyre_blankets),
  });
  const ownRounds = (keys: OwnKey[]) => roundsWithOwn(c.rounds, keys);
  /** Every round left to run carrying its own lengths, the season's are read
   * by none. */
  const done = $derived(view.rounds.filter((r) => r.state === "run").map((r) => r.round_id));
  const left = $derived(c.rounds.filter((r) => !done.includes(r.id)).length);
  const reached = $derived(reachedByLengths(c.rounds, done));
  const lengthsFrozen = $derived(left && !reached ? t("championship.settings.ownLengths") : null);
</script>

{#snippet ownNote(count: number)}
  {#if count}<span>{counted("ownRounds", count)}</span>{/if}
{/snippet}

<div class="settings">
  <nav class="nav" aria-label={t("championship.settings.sections")}>
    {#each sections as s (s)}
      <button type="button" class:on={section === s} aria-current={section === s} onclick={() => (picked = s)}>
        <b>{t(`championship.settings.section.${s}`)}</b>
        <span>{t(`championship.settings.about.${s}`)}</span>
      </button>
    {/each}
  </nav>

  <div class="body">
    {#if section === "season"}
      <h2 class="lbl-sub">{t("championship.settings.identity")}</h2>
      <SettingRow label={t("championship.season.name")} value={c.name}>
        {#snippet note()}<span
            >{t("championship.season.dates", { created: day(view.created_at), updated: day(view.updated_at) })}</span
          >{/snippet}
        {#snippet editor()}
          <input class="input wide" value={c.name} onchange={(e) => void edit((x) => (x.name = e.currentTarget.value))} />
        {/snippet}
      </SettingRow>
      <SettingRow
        label={t("championship.settings.picture")}
        value={t(view.has_image ? "championship.settings.pictureOwn" : "championship.settings.pictureDiscipline")}
      >
        {#snippet note()}{#if imageError}<span class="errbox">{imageError}</span>{/if}{/snippet}
        {#snippet control()}
          <button class="btn" type="button" onclick={() => void pickImage()}>{t("championship.season.image")}</button>
        {/snippet}
      </SettingRow>
      <SettingRow
        label={t("championship.settings.authorDescription")}
        value={[c.author, c.description].filter(Boolean).join(" · ") || t("championship.settings.none")}
      >
        {#snippet note()}{#if c.notes}<span>{pair(t("championship.season.notes"), c.notes)}</span>{/if}{/snippet}
        {#snippet editor()}
          <div class="stack">
            <label
              ><span class="lbl">{t("championship.season.author")}</span>
              <input class="input wide" value={c.author} onchange={(e) => void edit((x) => (x.author = e.currentTarget.value))} /></label
            >
            <label
              ><span class="lbl">{t("championship.season.description")}</span>
              <textarea
                class="input wide"
                value={c.description}
                onchange={(e) => void edit((x) => (x.description = e.currentTarget.value))}
              ></textarea></label
            >
            <!-- Where the season comes from (MCP§5): written by the AI
                 connector, edited like the description, hidden when empty. -->
            {#if c.notes}
              <label
                ><span class="lbl">{t("championship.season.notes")}</span>
                <textarea class="input wide" value={c.notes} onchange={(e) => void edit((x) => (x.notes = e.currentTarget.value))}
                ></textarea></label
              >
            {/if}
          </div>
        {/snippet}
      </SettingRow>

      <h2 class="lbl-sub">{t("championship.settings.rules")}</h2>
      <SettingRow label={t("championship.season.ruleset")} value={rulesetName(view.ruleset)}>
        {#snippet note()}
          {#if frozen}<span>{frozen}</span>{/if}
          {#if transposed}<span>{transposed}</span>{/if}
          <!-- DISC§3: how many advised settings the season moved away from,
               and the way back for all of them at once. -->
          {#if view.drift.length}
            <span>
              {t("championship.advice.changedCount", { count: view.drift.length })}<Frozen reason={restoreFrozen}
                ><button
                  class="reset"
                  type="button"
                  disabled={!!restoreFrozen}
                  onclick={() => void applyAdvice(view.ruleset.id)}>{t("championship.advice.restoreAll")}</button
                ></Frozen
              >
            </span>
          {/if}
        {/snippet}
        {#snippet control()}
          <!-- Launched, the sheets still open; none is taken (RulesetsScreen). -->
          <button class="btn" type="button" onclick={() => (nav.openPack = RULESETS_SCREEN)}>
            {t("championship.settings.readSheet")}
          </button>
        {/snippet}
      </SettingRow>
      <SettingRow
        label={t("championship.season.carryGridPenalties")}
        value={onOff(c.settings.carry_grid_penalties)}
      >
        {#snippet control()}
          <Switch
            on={c.settings.carry_grid_penalties}
            label={t("championship.season.carryGridPenalties")}
            onclick={() => void edit((x) => (x.settings.carry_grid_penalties = !x.settings.carry_grid_penalties))}
          />
        {/snippet}
      </SettingRow>

      <h2 class="lbl-sub">{t("championship.season.calendar")}</h2>
      <SettingRow label={t("championship.settings.dates")} value={isReal ? realName : t("championship.settings.chosenDates")}>
        {#snippet note()}<span>{datesRange}</span>{/snippet}
        {#snippet control()}
          {#if offReal}
            <button class="btn" type="button" onclick={() => void backToReal()}>{t("championship.season.backToReal")}</button>
          {/if}
          <button class="btn" type="button" disabled={c.rounds.every((r) => run.includes(r.id))} onclick={() => void space()}>
            {t("championship.season.space")}
          </button>
        {/snippet}
        {#snippet editor()}
          <div class="row">
            <label
              ><span class="lbl">{t("championship.season.firstDate")}</span>
              <DateInput value={first} onchange={(d) => void edit((x) => (x.settings.first_date = d))} /></label
            >
            <div>
              <span class="lbl">{t("championship.season.cadence")}</span>
              <NumberStepper
                value={cadence}
                min={1}
                max={90}
                onchange={(n: number) => void edit((x) => (x.settings.cadence_days = n))}
              />
            </div>
          </div>
        {/snippet}
      </SettingRow>

      <h2 class="lbl-sub">{t("championship.season.ai")}</h2>
      <SettingRow label={t("launch.aiRangeLabel")} value={level(c.settings.ai_level, c.settings.ai_spread)}>
        {#snippet editor()}
          <CenterSpread
            label={t("launch.aiRangeLabel")}
            center={c.settings.ai_level}
            spread={c.settings.ai_spread}
            min={AI_LEVEL_MIN}
            max={AI_LEVEL_MAX}
            onchange={(l, spread) =>
              void edit((x) => {
                x.settings.ai_level = l;
                x.settings.ai_spread = spread;
              })}
          />
        {/snippet}
      </SettingRow>
      <SettingRow label={t("launch.aggressionLabel")} value={level(c.settings.aggression, c.settings.aggression_spread)}>
        {#snippet editor()}
          <CenterSpread
            label={t("launch.aggressionLabel")}
            center={c.settings.aggression}
            spread={c.settings.aggression_spread}
            min={AGGRESSION_MIN}
            max={AGGRESSION_MAX}
            onchange={(l, spread) =>
              void edit((x) => {
                x.settings.aggression = l;
                x.settings.aggression_spread = spread;
              })}
          />
        {/snippet}
      </SettingRow>
      {#if ownBands.length}
        <SettingRow label={t("championship.season.categoryShift")} value={shift ? signed(shift) : t("championship.settings.bandsUnchanged")}>
          {#snippet note()}<span class="mono"
              >{shiftedBands(ownBands, shown)
                .map((k) => `${categoryName(k)} ${k.ai_level[0]}–${k.ai_level[1]}`)
                .join(" · ")}</span
            >{/snippet}
          {#snippet editor()}
            <Slider
              label={t("championship.season.categoryShift")}
              value={shown}
              min={AI_LEVEL_MIN - topLower}
              max={AI_LEVEL_MAX - topLower}
              display={signed(shown)}
              resetTo={0}
              oninput={(v) => (shiftDraft = v)}
              oncommit={(v) => void edit((x) => setCategoryShift(x, v)).finally(() => (shiftDraft = null))}
            />
          {/snippet}
        </SettingRow>
      {/if}
    {:else if section === "rounds"}
      <h2 class="lbl-sub">{t("championship.season.weekend")}</h2>
      <SettingRow label={t("championship.settings.sessions")} value={sessionsValue} reason={frozen}>
        {#snippet note()}
          {#if frozen}<span>{frozen}</span>{/if}
          <AdviceOrigin {view} setting="format" />
          {#if own.count}<span>{counted(own.sprint ? "sprintRounds" : "ownRounds", own.count)}</span>{/if}
        {/snippet}
        {#snippet editor()}
          <select
            class="input"
            value={currentTemplate ?? ""}
            onchange={(e) => void applyTemplate(e.currentTarget.value as Template)}
          >
            <option value="" disabled>{t("championship.season.applyTemplate")}</option>
            {#each TEMPLATES as tpl (tpl)}
              <option value={tpl}>{t(TEMPLATE_KEYS[tpl])}</option>
            {/each}
          </select>
        {/snippet}
      </SettingRow>
      <SettingRow label={t("championship.season.spread")} value={onOff(c.settings.spread)}>
        {#snippet control()}
          <Switch
            on={c.settings.spread}
            label={t("championship.season.spread")}
            onclick={() => void edit((x) => (x.settings.spread = !x.settings.spread))}
          />
        {/snippet}
      </SettingRow>
      <SettingRow label={t("championship.season.grid")} value={t(GRID_KEYS[c.settings.grid.type])}>
        {#snippet note()}<AdviceOrigin {view} setting="grid" />{/snippet}
        {#snippet editor()}
          <GridRulePicker
            rule={c.settings.grid}
            onchange={(rule) => void edit((x) => (x.settings.grid = rule ?? { type: "qualifying" }))}
          />
        {/snippet}
      </SettingRow>
      {#if view.ruleset.qualifying_by_driver}
        {@const mate = c.settings.teammate_qualifying ?? "simulated"}
        <SettingRow label={t("championship.crew.teammateQualifying")} value={t(`championship.crew.${mate}`)}>
          {#snippet control()}
            <select
              class="input"
              value={mate}
              onchange={(e) =>
                void edit((x) => (x.settings.teammate_qualifying = e.currentTarget.value as TeammateQualifying))}
            >
              <option value="simulated">{t("championship.crew.simulated")}</option>
              <option value="driven">{t("championship.crew.driven")}</option>
            </select>
          {/snippet}
        </SettingRow>
      {/if}
      <SettingRow label={t("championship.season.reverseSecondOnly")} value={onOff(c.settings.reverse_second_race_only)}>
        {#snippet control()}
          <Switch
            on={c.settings.reverse_second_race_only}
            label={t("championship.season.reverseSecondOnly")}
            onclick={() => void edit((x) => (x.settings.reverse_second_race_only = !x.settings.reverse_second_race_only))}
          />
        {/snippet}
      </SettingRow>
      {@const rule107 = t("championship.season.rule107", { percent: view.ruleset.recommended?.qualifying_percent ?? 107 })}
      <SettingRow label={rule107} value={onOff(c.settings.rule_107)}>
        {#snippet note()}<AdviceOrigin {view} setting="rule_107" />{/snippet}
        {#snippet control()}
          <Switch
            on={c.settings.rule_107}
            label={rule107}
            onclick={() => void edit((x) => (x.settings.rule_107 = !x.settings.rule_107))}
          />
        {/snippet}
      </SettingRow>

      <h2 class="lbl-sub">{t("championship.cond.weather")}</h2>
      <SettingRow label={t("championship.cond.weather")} value={weatherName(conditions.weather)}>
        {#snippet note()}
          {#if realWeather}<span>{t("championship.cond.realEachRound")}</span>{/if}
          {@render ownNote(ownRounds(["weather"]))}
        {/snippet}
        {#snippet editor()}
          <WeatherChoiceEditor
            value={conditions.weather}
            onchange={(w) => void edit((x) => setSeasonCondition(x.settings.conditions, "weather", w))}
          />
        {/snippet}
      </SettingRow>

      <h2 class="lbl-sub">{t("championship.settings.conditions")}</h2>
      {#each groups as g (g.id)}
        <SettingRow
          label={t(`championship.settings.group.${g.id}`)}
          value={groupValue[g.id]}
          reason={g.id === "lengths" ? lengthsFrozen : null}
        >
          {#snippet note()}
            {#if g.id === "blankets"}<AdviceOrigin {view} setting="tyre_blankets" />{/if}
            {#if g.id !== "lengths"}
              {@render ownNote(ownRounds(g.keys))}
            {:else if lengthsFrozen}
              <span>{lengthsFrozen}</span>
            {:else if left && reached < c.rounds.length}
              <span>{counted("reachedRounds", reached)}</span>
            {/if}
          {/snippet}
          {#snippet editor()}
            <ConditionsEditor
              season={conditions}
              only={g.keys}
              onchange={(key, value) => void edit((x) => setSeasonCondition(x.settings.conditions, key, value))}
            />
          {/snippet}
        </SettingRow>
      {/each}
    {:else}
      <ChampionshipMusic championship={c} />
    {/if}
  </div>
</div>

<style>
  .settings {
    display: grid;
    grid-template-columns: 220px minmax(0, 1fr);
    gap: 32px;
    align-items: start;
  }
  .nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .nav button {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 10px 14px;
    background: none;
    border: none;
    border-left: 2px solid var(--line);
    color: var(--txt2);
    text-align: left;
    cursor: pointer;
  }
  .nav button.on {
    border-left-color: var(--rosso);
    background: var(--rosso-dim);
    color: var(--txt);
  }
  .nav span {
    font-size: 11px;
    color: var(--muted);
  }
  .body {
    min-width: 0;
    max-width: 880px;
    container-type: inline-size;
  }
  h2 {
    margin: 24px 0 2px;
  }
  h2:first-child {
    margin-top: 0;
  }
  .reset {
    background: none;
    border: none;
    padding: 0 0 0 6px;
    font: inherit;
    color: var(--txt2);
    text-decoration: underline;
    cursor: pointer;
  }
  .reset:disabled {
    color: var(--faint);
    cursor: not-allowed;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 14px 18px;
    align-items: flex-end;
  }
  .stack {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .wide {
    width: 100%;
    max-width: 560px;
  }
  textarea {
    min-height: 100px;
    font: inherit;
  }
  @container (max-width: 720px) {
    .settings {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
