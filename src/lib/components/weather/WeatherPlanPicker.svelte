<script lang="ts">
  // The Plan side of the Conditions block (METEO§9): pick a plan of the
  // library, see it against the launch's sessions, and read what will not play
  // as asked — the same validation the launch applies, so the screen never
  // promises what the launch would refuse (METEO§10).
  import { onMount, untrack } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import type { RaceSetup } from "$lib/launch/launch";
  import PlanBand from "./PlanBand.svelte";
  import WeatherPlanEditor from "./WeatherPlanEditor.svelte";
  import { INTENT_KEYS, INTENT_PROMISE_KEYS, ISSUE_KEYS, tileOfPlan } from "$lib/weather/plans";
  import {
    listPurePlans,
    listWeatherPlans,
    weatherPreview,
    type PurePlanSummary,
    type PureStartOptions,
    type WeatherCondition,
    type WeatherPlan,
    type WeatherPreview,
  } from "$lib/weather/weather";

  let {
    setup,
    firstCondition,
    openIfEmpty = false,
    onbasis,
  }: {
    /** `setup.weather_plan` is what this picker writes. */
    setup: RaceSetup;
    /** First slot of a new plan: the simple weather in place (METEO§9). */
    firstCondition: WeatherCondition;
    /** The user just chose Plan: with no plan to pick, the editor opens. Not
     * on any other mount — a session loaded with a vanished plan must not
     * greet the user with a dialog. */
    openIfEmpty?: boolean;
    /** The simple tile the chosen plan suggests air and wind from
     * (METEO§9.1), `null` while no plan is chosen. */
    onbasis?: (tile: string | null) => void;
  } = $props();

  let plans = $state<WeatherPlan[]>([]);
  /** Pure's own plans, read in place; the group is absent when there are none
   * (METEO§9). */
  let purePlans = $state<PurePlanSummary[]>([]);
  /** Both lists have arrived: before that, a plan is not "missing", just not
   * read yet. */
  let loaded = $state(false);
  let preview = $state<WeatherPreview | null>(null);
  let editing = $state(false);

  onMount(async () => {
    [plans, purePlans] = await Promise.all([
      listWeatherPlans().catch(() => []),
      listPurePlans().catch(() => []),
    ]);
    loaded = true;
    // Nothing to pick from yet: the editor opens on a new plan, its first slot
    // the weather the screen had.
    if (plans.length === 0 && purePlans.length === 0 && untrack(() => openIfEmpty)) editing = true;
  });

  const current = $derived(plans.find((p) => p.id === setup.weather_plan?.id) ?? null);
  const currentPure = $derived(purePlans.find((p) => p.id === setup.weather_plan?.id) ?? null);
  // A Pure plan carries its own temperatures and wind: it suggests nothing,
  // the screen keeps the tile's values.
  const basis = $derived(current ? tileOfPlan(current) : null);
  // Reported on every change of plan, or of its first slot — the screen
  // recomputes air and wind only when the tile actually changes.
  $effect(() => {
    const tile = basis;
    untrack(() => onbasis?.(tile));
  });

  function use(plan: WeatherPlan) {
    setup.weather_plan = { id: plan.id, last_known_name: plan.name, seed: "fresh" };
  }
  function usePure(plan: PurePlanSummary) {
    setup.weather_plan = { id: plan.id, last_known_name: plan.file_stem, seed: "fresh" };
  }
  function pick(id: string) {
    const plan = plans.find((p) => p.id === id);
    if (plan) return use(plan);
    const pure = purePlans.find((p) => p.id === id);
    if (pure) usePure(pure);
  }

  // Start wetness and puddles of a Pure plan (METEO§3.2), `auto` until set.
  const start = $derived<PureStartOptions>(setup.weather_pure_start ?? { wetness: "auto", puddles: "auto" });
  function setStart(patch: Partial<PureStartOptions>) {
    setup.weather_pure_start = { ...start, ...patch };
  }
  const WETNESS: PureStartOptions["wetness"][] = ["auto", "none", "low", "wet", "slippery", "under_water"];
  const PUDDLES: PureStartOptions["puddles"][] = ["auto", "none", "some", "more", "full"];
  const WETNESS_KEYS: Record<PureStartOptions["wetness"], string> = {
    auto: "weatherPlan.startAuto",
    none: "weatherPlan.wetnessNone",
    low: "weatherPlan.wetnessLow",
    wet: "weatherPlan.wetnessWet",
    slippery: "weatherPlan.wetnessSlippery",
    under_water: "weatherPlan.wetnessUnderWater",
  };
  const PUDDLES_KEYS: Record<PureStartOptions["puddles"], string> = {
    auto: "weatherPlan.startAuto",
    none: "weatherPlan.puddlesNone",
    some: "weatherPlan.puddlesSome",
    more: "weatherPlan.puddlesMore",
    full: "weatherPlan.puddlesFull",
  };

  function pureSummary(p: PurePlanSummary): string {
    const hours = Math.round((p.total_min / 60) * 10) / 10;
    return p.time_multiplier && p.time_multiplier !== 1
      ? t("weatherPlan.pureSummaryClock", { count: p.segments, hours, factor: p.time_multiplier })
      : t("weatherPlan.pureSummary", { count: p.segments, hours });
  }

  async function closeEditor() {
    editing = false;
    plans = await listWeatherPlans().catch(() => plans);
    // A plan renamed in the editor keeps its reference up to date.
    const ref = setup.weather_plan;
    const still = plans.find((p) => p.id === ref?.id);
    if (ref && still && still.name !== ref.last_known_name) use(still);
  }

  // The preview follows everything the timeline and the validation read. All
  // of it is read before the first await, or the effect would not re-run on
  // it (CLAUDE.md, `$effect`).
  $effect(() => {
    void [
      setup.weather_plan?.id,
      setup.session_type,
      setup.laps,
      setup.practice_enabled,
      setup.practice_minutes,
      setup.qualify_enabled,
      setup.qualify_minutes,
      setup.car_id,
      setup.track_id,
      setup.track_layout,
      plans,
    ];
    // Untracked: a snapshot reads every field, and would re-run the preview on
    // each step of the time slider.
    const snapshot = untrack(() => $state.snapshot(setup)) as RaceSetup;
    let stale = false;
    weatherPreview(snapshot)
      .then((p) => {
        if (!stale) preview = p;
      })
      .catch(() => {
        if (!stale) preview = null;
      });
    return () => {
      stale = true;
    };
  });

  const issues = $derived(preview?.issues ?? []);
  const timeline = $derived(preview?.timeline ?? []);
</script>

<div class="picker">
  <div class="head">
    <span class="lbl-key">{t("weatherPlan.planLabel")}</span>
    <button type="button" class="btn btn-ghost manage" onclick={() => (editing = true)}>{t("weatherPlan.manage")}</button>
  </div>
  <select
    class="input"
    value={setup.weather_plan?.id ?? ""}
    onchange={(e) => pick(e.currentTarget.value)}
  >
    {#if !setup.weather_plan}
      <option value="" disabled>
        {t(plans.length || purePlans.length ? "weatherPlan.choose" : "weatherPlan.noPlan")}
      </option>
    {:else if loaded && !current && !currentPure}
      <option value={setup.weather_plan.id}>
        {t("weatherPlan.missing", { name: setup.weather_plan.last_known_name })}
      </option>
    {/if}
    {#if purePlans.length > 0}
      <optgroup label={t("weatherPlan.groupMine")}>
        {#each plans as plan (plan.id)}
          <option value={plan.id}>{plan.name}</option>
        {/each}
      </optgroup>
      <optgroup label={t("weatherPlan.groupPure")}>
        {#each purePlans as plan (plan.id)}
          <option value={plan.id}>{plan.file_stem}</option>
        {/each}
      </optgroup>
    {:else}
      {#each plans as plan (plan.id)}
        <option value={plan.id}>{plan.name}</option>
      {/each}
    {/if}
  </select>

  {#if current}
    {#if "fixed" in current.content}
      <PlanBand slots={current.content.fixed} {timeline} />
    {:else}
      {@const intent = current.content.generated.intent}
      <PlanBand
        slots={null}
        intentLabel="{t(INTENT_KEYS[intent])} · {t(INTENT_PROMISE_KEYS[intent])}"
        {timeline}
      />
    {/if}
  {:else if currentPure}
    <!-- A Pure plan is played by Pure, never shown slot by slot (METEO§4.1):
         its outline, then the two settings of its start (METEO§3.2). -->
    <p class="pure-sum">{pureSummary(currentPure)}</p>
    <div class="start">
      <label class="start-field">
        <span class="lbl-key">{t("weatherPlan.startWetness")}</span>
        <select
          class="input"
          value={start.wetness}
          onchange={(e) => setStart({ wetness: e.currentTarget.value as PureStartOptions["wetness"] })}
        >
          {#each WETNESS as w (w)}<option value={w}>{t(WETNESS_KEYS[w])}</option>{/each}
        </select>
      </label>
      <label class="start-field">
        <span class="lbl-key">{t("weatherPlan.startPuddles")}</span>
        <select
          class="input"
          value={start.puddles}
          onchange={(e) => setStart({ puddles: e.currentTarget.value as PureStartOptions["puddles"] })}
        >
          {#each PUDDLES as w (w)}<option value={w}>{t(PUDDLES_KEYS[w])}</option>{/each}
        </select>
      </label>
    </div>
  {/if}

  {#each issues as issue, i (i)}
    <p class={issue.severity === "blocking" ? "errbox" : issue.severity === "warning" ? "warnbox" : "note"}>
      {t(ISSUE_KEYS[issue.code])}
    </p>
  {/each}
</div>

{#if editing}
  <WeatherPlanEditor
    selectedId={untrack(() => setup.weather_plan?.id ?? null)}
    {firstCondition}
    onuse={(plan) => {
      use(plan);
      void closeEditor();
    }}
    onclose={() => void closeEditor()}
  />
{/if}

<style>
  .picker {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .manage {
    padding: 2px 8px;
    font-size: 11px;
  }
  .note,
  .pure-sum {
    font-size: 10px;
    color: var(--muted);
  }
  .start {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 10px;
  }
  .start-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
</style>
