<script lang="ts">
  // The conditions of a season, a round or a day of its weekend (CHAMP§5.3): session
  // lengths, hour, temperatures, track state, time multiplier, and the
  // simulation's rates. The weather has its own block (`WeatherChoiceEditor`).
  //
  // Session lengths are the season's to set: a round sets its own in its
  // weekend, session by session (CHAMP§6), so they show here below the season
  // only to undo an override an older version let a round or a day set.
  //
  // On a round or a day, every value says where it comes from — a mono
  // line under it, "inherited from the season" or "override", with the way
  // back. Without it nobody knows where the value they read comes from, which
  // is precisely what makes Content Manager's screen unreadable.
  import { onMount, type Snippet } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import {
    findTrackState,
    trackStateRefOf,
    trackStates,
    type TrackStateOption,
    type TrackStateRef,
  } from "$lib/launch/launch";
  import type {
    ConditionOverrides,
    Round,
    SeasonConditions,
    WeatherChoice,
  } from "$lib/championship/championship";
  import { originLabelKey, readCondition, timeFactor, type ConditionKey, type ConditionLevel } from "$lib/championship/edit";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import Slider from "$lib/components/ui/Slider.svelte";
  import { RATE_NORMAL, SIMULATION_RATES, rateDisplay } from "$lib/launch/simulationRates";

  let {
    season,
    round = null,
    day = null,
    onchange,
    blanketsOrigin,
    only = null,
  }: {
    /** The keys shown, a settings line's own group; all of them without it. */
    only?: readonly ConditionKey[] | null;
    season: SeasonConditions;
    /** Absent: the season's own conditions are edited. */
    round?: Round | null;
    /** What the day edited overrides; absent: the whole round. */
    day?: ConditionOverrides | null;
    /** `undefined` clears an override (back to what is inherited). */
    onchange: (key: ConditionKey, value: ConditionOverrides[ConditionKey] | undefined) => void;
    /** Where the season's tyre blankets come from, when its ruleset advises
     * them (DISC§3). */
    blanketsOrigin?: Snippet;
  } = $props();

  let states = $state<TrackStateOption[]>([]);
  onMount(() => {
    trackStates()
      .then((s) => (states = s))
      .catch((e) => console.warn("track states not read", e));
  });

  /** An empty temperature field: implied by the weather, as on the session
   * screen (SESSION§3.3). A sentinel, the stepper's way of saying "nothing". */
  const IMPLIED = -999;

  function read<K extends ConditionKey>(key: K): { value: unknown; from: ConditionLevel } {
    return readCondition(season, round, day, key);
  }

  /** The level being edited: an override set here is "override", a value
   * read from above is inherited. */
  const level: ConditionLevel = $derived(day ? "day" : round ? "round" : "season");

  function originKey(from: ConditionLevel): string {
    return originLabelKey(from, level);
  }

  /** Under the real weather the air and the track are the day's (CHAMP§5.5),
   * whatever is fixed above: shown off, as on the session screen. */
  const realWeather = $derived((read("weather").value as WeatherChoice).type === "real");

  const mult = $derived(read("time_multiplier"));
  const follows = $derived(read("wear_follows_time"));
  const ts = $derived(read("track_state"));
  const blankets = $derived(read("tyre_blankets"));

  /** A rate being dragged: shown at once, saved when the hand lets go - every
   * save reloads the championship, and one per step would pull the thumb
   * back mid-drag. */
  let dragged = $state<Partial<Record<string, number>>>({});

  // The simulation's rates (CHAMP§5.3), on the session screen's sliders. An
  // unset rate is the player's own, which this screen does not know: its
  // slider rests on the normal rate and says where the value will come from.
  // Only the time factor is read here: the rates beside it are the sliders'.
  const factor = $derived(timeFactor(season, round, day));

  const current = $derived(findTrackState(states, (ts.value as TrackStateRef | null) ?? null));

  const shows = (key: ConditionKey) => !only || only.includes(key);

  const LENGTHS: ConditionKey[] = ["practice_min", "qualifying_min", "race_laps"];

  const numbers: { key: ConditionKey; label: string; min: number; max: number; step?: number; decimals?: number }[] =
    $derived(
      [
        { key: "practice_min" as const, label: t("championship.cond.practice"), min: 1, max: 600 },
        { key: "qualifying_min" as const, label: t("championship.cond.qualifying"), min: 1, max: 600 },
        { key: "race_laps" as const, label: t("championship.cond.laps"), min: 1, max: 999 },
        { key: "time_hours" as const, label: t("championship.cond.hour"), min: 0, max: 24, step: 0.5, decimals: 1 },
      ].filter((n) => shows(n.key) && (level === "season" || !LENGTHS.includes(n.key) || read(n.key).from === level)),
    );
</script>

<div class="grid">
  {#each numbers as n (n.key)}
    {@const v = read(n.key)}
    <div class="cell">
      <span class="lbl">{n.label}</span>
      <NumberStepper
        value={v.value as number}
        min={n.min}
        max={n.max}
        step={n.step ?? 1}
        decimals={n.decimals ?? 0}
        onchange={(x: number) => onchange(n.key, x)}
      />
      {#if level !== "season"}
        <span class="origin mono">
          {t(originKey(v.from))}{#if v.from === level}
            <button class="reset" type="button" onclick={() => onchange(n.key, undefined)}>{t("championship.origin.reset")}</button
            >{/if}
        </span>
      {/if}
    </div>
  {/each}

  {#each [{ key: "ambient_c" as const, label: t("championship.cond.air") }, { key: "road_c" as const, label: t("championship.cond.road") }].filter((x) => shows(x.key)) as temp (temp.key)}
    {@const v = read(temp.key)}
    <div class="cell">
      <span class="lbl">{temp.label}</span>
      <NumberStepper
        value={(v.value as number | null) ?? IMPLIED}
        min={-20}
        max={60}
        emptyValue={IMPLIED}
        emptyStart={20}
        disabled={realWeather}
        onchange={(x: number) => onchange(temp.key, x === IMPLIED ? undefined : x)}
      />
      <span class="origin mono">
        {#if realWeather}{t("weatherPlan.liveFollows")}{:else if v.value == null}{t("championship.cond.implied")}{:else if level !== "season"}{t(originKey(v.from))}{/if}
        <!-- Still offered under the real weather: an override kept there would
             come back unseen once the weather is chosen again. -->
        {#if v.from === level && v.value != null}
          <button class="reset" type="button" onclick={() => onchange(temp.key, undefined)}>{t("championship.origin.reset")}</button>
        {/if}
      </span>
    </div>
  {/each}

  {#if shows("time_multiplier")}
  <div class="cell">
    <span class="lbl">{t("championship.cond.timeMultiplier")}</span>
    <NumberStepper
      value={(mult.value as number | null) ?? 1}
      min={1}
      max={60}
      onchange={(x: number) => onchange("time_multiplier", x)}
    />
    {#if level !== "season"}
      <span class="origin mono">
        {t(originKey(mult.from))}{#if mult.from === level}
          <button class="reset" type="button" onclick={() => onchange("time_multiplier", undefined)}
            >{t("championship.origin.reset")}</button
          >{/if}
      </span>
    {/if}
  </div>
  {/if}

  <!-- Wear and fuel following the clock (SESSION§3.3): only meaningful once
       the clock runs faster, so shown with it. The rates it multiplies follow
       it below. -->
  {#if shows("wear_follows_time")}
  <div class="cell" title={t("launch.wearFollowsTimeHint")}>
    <label class="check">
      <input
        type="checkbox"
        checked={(follows.value as boolean | null) ?? false}
        onchange={(e) => onchange("wear_follows_time", e.currentTarget.checked)}
      />
      <span class="lbl">{t("launch.wearFollowsTime")}</span>
    </label>
    {#if level !== "season"}
      <span class="origin mono">
        {t(originKey(follows.from))}{#if follows.from === level}
          <button class="reset" type="button" onclick={() => onchange("wear_follows_time", undefined)}
            >{t("championship.origin.reset")}</button
          >{/if}
      </span>
    {/if}
  </div>
  {/if}

  {#each SIMULATION_RATES.filter((x) => shows(x.key)) as r (r.key)}
    {@const v = read(r.key)}
    {@const set = dragged[r.key] ?? (v.value as number | null)}
    <div class="cell">
      <Slider
        label={t(r.label)}
        value={set ?? RATE_NORMAL}
        min={0}
        max={r.max}
        display={set == null ? "—" : rateDisplay(r, set, factor)}
        oninput={(x) => (dragged[r.key] = x)}
        oncommit={(x) => {
          delete dragged[r.key];
          onchange(r.key, x);
        }}
        resetTo={RATE_NORMAL}
        resetLabel="{RATE_NORMAL}%"
      />
      <span class="origin mono">
        {#if set == null}{t("championship.cond.fromSession")}{:else if level !== "season"}{t(originKey(v.from))}{/if}
        {#if v.from === level && set != null}
          <button class="reset" type="button" onclick={() => onchange(r.key, undefined)}>{t("championship.origin.reset")}</button>
        {/if}
      </span>
    </div>
  {/each}

  <!-- Three states and not a box: unset is the player's own, which may be
       either. -->
  {#if shows("tyre_blankets")}
  <div class="cell">
    <span class="lbl">{t("launch.tyreBlankets")}</span>
    <select
      class="input"
      value={blankets.value == null ? "" : blankets.value ? "on" : "off"}
      onchange={(e) => {
        const raw = e.currentTarget.value;
        onchange("tyre_blankets", raw === "" ? undefined : raw === "on");
      }}
    >
      <option value="">{t("championship.cond.fromSession")}</option>
      <option value="on">{t("championship.cond.on")}</option>
      <option value="off">{t("championship.cond.off")}</option>
    </select>
    {#if level !== "season" && blankets.value != null}
      <span class="origin mono">{t(originKey(blankets.from))}</span>
    {/if}
    {#if level === "season"}{@render blanketsOrigin?.()}{/if}
  </div>
  {/if}

  {#if shows("track_state")}
  <div class="cell wide">
    <span class="lbl">{t("championship.cond.trackState")}</span>
    <select
      class="input"
      value={current ? `${current.origin}:${current.name}` : ""}
      onchange={(e) => {
        const raw = e.currentTarget.value;
        const o = states.find((s) => `${s.origin}:${s.name}` === raw);
        onchange("track_state", o ? trackStateRefOf(o) : undefined);
      }}
    >
      <option value="">{t("championship.cond.trackStateDefault")}</option>
      <!-- Auto is the unset choice above: listed once. -->
      {#each states.filter((s) => !s.weather_defined) as s (`${s.origin}:${s.name}`)}
        <option value="{s.origin}:{s.name}">{s.name}</option>
      {/each}
    </select>
    {#if level !== "season"}
      <span class="origin mono">{t(originKey(ts.from))}</span>
    {/if}
  </div>
  {/if}
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 14px 18px;
  }
  .check {
    display: flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
  }
  .cell {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }
  .cell .lbl {
    margin-bottom: 2px;
  }
  .wide {
    grid-column: span 2;
  }
  .origin {
    font-size: 9px;
    letter-spacing: 0.8px;
    text-transform: uppercase;
    color: var(--muted);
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
</style>
