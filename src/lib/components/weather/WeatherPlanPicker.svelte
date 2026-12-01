<script lang="ts">
  // The Plan side of the Conditions block (METEO§9): pick a plan of the
  // library, see it against the launch's sessions, and read what will not play
  // as asked — the same validation the launch applies, so the screen never
  // promises what the launch would refuse (METEO§10).
  import { onMount, untrack } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { t } from "$lib/i18n/index.svelte";
  import type { RaceSetup } from "$lib/launch/launch";
  import PlanBand from "./PlanBand.svelte";
  import WeatherLengthField from "./WeatherLengthField.svelte";
  import WeatherPlanEditor from "./WeatherPlanEditor.svelte";
  import { INTENT_KEYS, INTENT_PROMISE_KEYS, tileOfPlan } from "$lib/weather/plans";
  import { trackPreview } from "$lib/weather/preview.svelte";
  import IssueList from "./IssueList.svelte";
  import {
    listPurePlans,
    listWeatherPlans,
    weatherContext,
    type PurePlanSummary,
    type PureStartOptions,
    type WeatherCondition,
    type WeatherPlan,
  } from "$lib/weather/weather";

  let {
    setup,
    firstCondition,
    openIfEmpty = false,
    onbasis,
    onplan,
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
    /** The chosen plan of the library, `null` for none or a plan of Pure
     * (whose slots are not read, METEO§4.1): the ambience banner draws one
     * column per slot (SESSION§3.3). */
    onplan?: (plan: WeatherPlan | null) => void;
  } = $props();

  let plans = $state<WeatherPlan[]>([]);
  /** Pure's own plans, read in place; the group is absent when there are none
   * (METEO§9). */
  let purePlans = $state<PurePlanSummary[]>([]);
  /** Both lists have arrived: before that, a plan is not "missing", just not
   * read yet. */
  let loaded = $state(false);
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

  // A plan an AI assistant just proposed (MCP§9) joins the list without
  // leaving the screen.
  onMount(() => {
    const stop = listen<{ what: string }>("mcp://saved", async (e) => {
      if (e.payload.what === "plan") plans = await listWeatherPlans().catch(() => plans);
    });
    return () => void stop.then((unlisten) => unlisten());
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
    const plan = current;
    untrack(() => {
      onbasis?.(tile);
      onplan?.(plan);
    });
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

  const preview = trackPreview(() => setup, () => [plans]);

  const issues = $derived(preview.value?.issues ?? []);
  const timeline = $derived(preview.value?.timeline ?? []);

  // Why slots do not play, when it is the controller CSP ships that limits
  // them and Pure is not there to take them (METEO§11): the issues say what
  // is wrong, this says what would lift it.
  const SHAPE_ISSUES = new Set(["unequal_slot_durations", "too_many_slots", "slot_duration_out_of_range"]);
  let pureInstalled = $state(true);
  $effect(() => {
    const track = setup.track_id;
    if (!track) return;
    let stale = false;
    void weatherContext(track)
      .then((ctx) => {
        if (!stale) pureInstalled = ctx.controllers.some((c) => c.known === "pure_ctrl");
      })
      .catch(() => {});
    return () => {
      stale = true;
    };
  });
  const pureWouldPlay = $derived(!pureInstalled && issues.some((i) => SHAPE_ISSUES.has(i.code)));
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
    {#if current.proposed_by}
      <!-- MCP§9: a plan an AI assistant proposed, until the user saves it. -->
      <p class="pure-sum">{t("weatherPlan.proposedBy", { client: current.proposed_by })}</p>
    {/if}
    {#if "fixed" in current.content}
      <PlanBand slots={current.content.fixed} {timeline} />
    {:else}
      {@const intent = current.content.generated.intent}
      <PlanBand
        slots={null}
        intentLabel="{t(INTENT_KEYS[intent])} · {t(INTENT_PROMISE_KEYS[intent])}"
        {timeline}
      />
      {#if preview.value?.open_length}
        <WeatherLengthField value={setup.weather_minutes} onchange={(m) => (setup.weather_minutes = m)} />
      {/if}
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

  <IssueList {issues} />
  {#if pureWouldPlay}
    <p class="note">{t("weatherPlan.withoutPure")}</p>
  {/if}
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
  .note {
    font-size: 10px;
    color: var(--muted);
  }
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
