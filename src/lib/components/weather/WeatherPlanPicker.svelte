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
    listWeatherPlans,
    weatherPreview,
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
  let preview = $state<WeatherPreview | null>(null);
  let editing = $state(false);

  onMount(async () => {
    plans = await listWeatherPlans().catch(() => []);
    // Nothing to pick from yet: the editor opens on a new plan, its first slot
    // the weather the screen had.
    if (plans.length === 0 && untrack(() => openIfEmpty)) editing = true;
  });

  const current = $derived(plans.find((p) => p.id === setup.weather_plan?.id) ?? null);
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
    onchange={(e) => {
      const plan = plans.find((p) => p.id === e.currentTarget.value);
      if (plan) use(plan);
    }}
  >
    {#if !setup.weather_plan}
      <option value="" disabled>{t(plans.length ? "weatherPlan.choose" : "weatherPlan.noPlan")}</option>
    {:else if !current}
      <option value={setup.weather_plan.id}>
        {t("weatherPlan.missing", { name: setup.weather_plan.last_known_name })}
      </option>
    {/if}
    {#each plans as plan (plan.id)}
      <option value={plan.id}>{plan.name}</option>
    {/each}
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
  .note {
    font-size: 10px;
    color: var(--muted);
  }
</style>
