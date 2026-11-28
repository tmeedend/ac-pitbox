<script lang="ts">
  // The conditions of a season, a round or a launch (CHAMP§5.3): session
  // lengths, weather, hour, temperatures, track state, time multiplier.
  //
  // On a round or a launch, every value says where it comes from — a mono
  // line under it, "inherited from the season" or "override", with the way
  // back. Without it nobody knows where the value they read comes from, which
  // is precisely what makes Content Manager's screen unreadable.
  import { onMount } from "svelte";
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
    Launch,
    Round,
    SeasonConditions,
    WeatherChoice,
  } from "$lib/championship/championship";
  import type { ConditionKey } from "$lib/championship/edit";
  import { optionName, weatherName, weathers } from "$lib/championship/weatherNames.svelte";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";

  let {
    season,
    round = null,
    launch = null,
    onchange,
  }: {
    season: SeasonConditions;
    /** Absent: the season's own conditions are edited. */
    round?: Round | null;
    launch?: Launch | null;
    /** `undefined` clears an override (back to what is inherited). */
    onchange: (key: ConditionKey, value: ConditionOverrides[ConditionKey] | undefined) => void;
  } = $props();

  let states = $state<TrackStateOption[]>([]);
  onMount(() => {
    trackStates()
      .then((s) => (states = s))
      .catch((e) => console.warn("track states not read", e));
  });

  type Origin = "season" | "round" | "launch";

  /** An empty temperature field: implied by the weather, as on the session
   * screen (SESSION§3.3). A sentinel, the stepper's way of saying "nothing". */
  const IMPLIED = -999;

  function read<K extends ConditionKey>(key: K): { value: unknown; from: Origin } {
    if (launch && launch.overrides[key] !== undefined) return { value: launch.overrides[key], from: "launch" };
    if (round && round.overrides[key] !== undefined) return { value: round.overrides[key], from: "round" };
    return { value: season[key] ?? null, from: "season" };
  }

  /** The level being edited: an override set here is "override", a value
   * read from above is inherited. */
  const level: Origin = $derived(launch ? "launch" : round ? "round" : "season");

  function originKey(from: Origin): string {
    if (from === level) return "championship.origin.override";
    return from === "season" ? "championship.origin.season" : "championship.origin.round";
  }

  function weatherValue(w: WeatherChoice): string {
    if (w.type === "real") return "real";
    return w.type === "plan" ? `plan:${w.id}` : `simple:${w.weather}`;
  }

  function pickWeather(raw: string) {
    if (raw === "real") {
      onchange("weather", { type: "real" });
    } else if (raw.startsWith("plan:")) {
      const id = raw.slice(5);
      const plan = weathers.plans.find((p) => p.id === id);
      onchange("weather", { type: "plan", id, name: plan?.name ?? id });
    } else {
      onchange("weather", { type: "simple", weather: raw.slice(7) });
    }
  }

  const mult = $derived(read("time_multiplier"));
  const w = $derived(read("weather"));
  const ts = $derived(read("track_state"));
  const current = $derived(findTrackState(states, (ts.value as TrackStateRef | null) ?? null));

  const numbers: { key: ConditionKey; label: string; min: number; max: number; step?: number; decimals?: number }[] =
    $derived([
      { key: "practice_min", label: t("championship.cond.practice"), min: 1, max: 600 },
      { key: "qualifying_min", label: t("championship.cond.qualifying"), min: 1, max: 600 },
      { key: "race_laps", label: t("championship.cond.laps"), min: 1, max: 999 },
      { key: "time_hours", label: t("championship.cond.hour"), min: 0, max: 24, step: 0.5, decimals: 1 },
    ]);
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

  {#each [{ key: "ambient_c" as const, label: t("championship.cond.air") }, { key: "road_c" as const, label: t("championship.cond.road") }] as temp (temp.key)}
    {@const v = read(temp.key)}
    <div class="cell">
      <span class="lbl">{temp.label}</span>
      <NumberStepper
        value={(v.value as number | null) ?? IMPLIED}
        min={-20}
        max={60}
        emptyValue={IMPLIED}
        emptyStart={20}
        onchange={(x: number) => onchange(temp.key, x === IMPLIED ? undefined : x)}
      />
      <span class="origin mono">
        {#if v.value == null}{t("championship.cond.implied")}{:else if level !== "season"}{t(originKey(v.from))}{/if}
        {#if v.from === level && v.value != null}
          <button class="reset" type="button" onclick={() => onchange(temp.key, undefined)}>{t("championship.origin.reset")}</button>
        {/if}
      </span>
    </div>
  {/each}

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

  <div class="cell wide">
    <span class="lbl">{t("championship.cond.weather")}</span>
    <select class="input" value={weatherValue(w.value as WeatherChoice)} onchange={(e) => pickWeather(e.currentTarget.value)}>
      {#if (w.value as WeatherChoice).type === "simple" && !weathers.options.some((o) => o.weather === (w.value as { weather: string }).weather)}
        <option value={weatherValue(w.value as WeatherChoice)}>{weatherName(w.value as WeatherChoice)}</option>
      {/if}
      <optgroup label={t("championship.cond.simpleWeathers")}>
        {#each weathers.options as o (o.id)}
          <option value="simple:{o.weather}">{optionName(o)}</option>
        {/each}
      </optgroup>
      {#if weathers.plans.length}
        <optgroup label={t("championship.cond.plans")}>
          {#each weathers.plans as p (p.id)}
            <option value="plan:{p.id}">{p.name}</option>
          {/each}
        </optgroup>
      {/if}
      <option value="real">{t("championship.cond.realWeather")}</option>
    </select>
    {#if level !== "season"}
      <span class="origin mono">
        {t(originKey(w.from))}{#if w.from === level}
          <button class="reset" type="button" onclick={() => onchange("weather", undefined)}>{t("championship.origin.reset")}</button
          >{/if}
      </span>
    {/if}
  </div>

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
      {#each states as s (`${s.origin}:${s.name}`)}
        <option value="{s.origin}:{s.name}">{s.name}</option>
      {/each}
    </select>
    {#if level !== "season"}
      <span class="origin mono">{t(originKey(ts.from))}</span>
    {/if}
  </div>
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 14px 18px;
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
