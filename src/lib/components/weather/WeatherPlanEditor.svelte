<script lang="ts">
  // The weather plans of the library (METEO§4, §9): a list on the left, the
  // chosen plan on the right. A plan is a named entity, not a group of fields of
  // the session screen — what lets a championship round refer to one later —
  // so it is edited here and the session screen only picks.
  //
  // Opened from the Conditions block, over it, rather than as an entry of the
  // navigation: the session screen is where a plan is needed, and closing the
  // editor brings the choice back to it.
  import { onMount } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { weatherConditionChoices } from "$lib/launch/launch";
  import Modal from "$lib/components/ui/Modal.svelte";
  import Seg from "$lib/components/ui/Seg.svelte";
  import Slider from "$lib/components/ui/Slider.svelte";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import PlanBand from "./PlanBand.svelte";
  import {
    CONDITION_CHOICES,
    INTENTS,
    INTENT_KEYS,
    INTENT_PROMISE_KEYS,
    conditionLabelKey,
    equalisedDuration,
    hasUnequalDurations,
    newPlan,
    totalMinutes,
  } from "$lib/weather/plans";
  import {
    deleteWeatherPlan,
    listWeatherPlans,
    saveWeatherPlan,
    type WeatherCondition,
    type WeatherPlan,
    type WeatherSlot,
  } from "$lib/weather/weather";

  let {
    selectedId = null,
    firstCondition,
    onuse,
    onclose,
  }: {
    /** The plan to open on, or `null` to start a new one. */
    selectedId?: string | null;
    /** First slot of a new plan: the session's simple weather (METEO§9). */
    firstCondition: WeatherCondition;
    onuse: (plan: WeatherPlan) => void;
    onclose: () => void;
  } = $props();

  let plans = $state<WeatherPlan[]>([]);
  /** The plan being edited — a copy, written back only by Save. */
  let draft = $state<WeatherPlan | null>(null);
  let error = $state("");
  let confirmingDelete = $state(false);

  onMount(async () => {
    allConditions = (await weatherConditionChoices().catch(() => [])).map((c) => c.condition);
    await reload();
    const start = plans.find((p) => p.id === selectedId);
    draft = start ? structuredClone($state.snapshot(start)) : newPlan(t("weatherPlan.untitled"), firstCondition);
  });

  async function reload() {
    try {
      plans = await listWeatherPlans();
    } catch (e) {
      error = errorText(e);
    }
  }

  function open(plan: WeatherPlan) {
    draft = structuredClone($state.snapshot(plan));
    confirmingDelete = false;
    error = "";
  }

  const slots = $derived(draft && "fixed" in draft.content ? draft.content.fixed : null);

  function setKind(kind: string) {
    if (!draft) return;
    if (kind === "fixed" && !("fixed" in draft.content)) {
      draft.content = { fixed: [{ condition: firstCondition, duration_min: 20 }] };
    } else if (kind === "generated" && !("generated" in draft.content)) {
      draft.content = { generated: { intent: "wet", volatility: 0.5, target_duration_min: null } };
    }
  }

  function addSlot() {
    if (!slots) return;
    const last = slots[slots.length - 1];
    slots.push({ condition: last?.condition ?? firstCondition, duration_min: last?.duration_min ?? 20 });
  }
  function move(i: number, by: number) {
    if (!slots) return;
    const j = i + by;
    if (j < 0 || j >= slots.length) return;
    [slots[i], slots[j]] = [slots[j], slots[i]];
  }
  function remove(i: number) {
    if (!slots || slots.length <= 1) return;
    slots.splice(i, 1);
  }
  /** The one length the field shows: an old plan of unequal slots shows the
   * length equalising would give it. */
  const slotLength = $derived(
    slots && slots.length > 0 ? (hasUnequalDurations(slots) ? equalisedDuration(slots) : slots[0].duration_min) : 20,
  );
  function setSlotLength(minutes: number) {
    if (!slots) return;
    for (const s of slots) s.duration_min = minutes;
  }
  function equalise() {
    if (!slots) return;
    const minutes = equalisedDuration(slots);
    for (const s of slots) s.duration_min = minutes;
  }

  async function save(): Promise<WeatherPlan | null> {
    if (!draft) return null;
    error = "";
    try {
      const stored = await saveWeatherPlan($state.snapshot(draft));
      draft = structuredClone(stored);
      await reload();
      return stored;
    } catch (e) {
      error = errorText(e);
      return null;
    }
  }

  async function saveAndUse() {
    const stored = await save();
    if (stored) onuse(stored);
  }

  async function removePlan() {
    if (!draft?.id) return;
    try {
      await deleteWeatherPlan(draft.id);
      confirmingDelete = false;
      await reload();
      draft = plans[0] ? structuredClone($state.snapshot(plans[0])) : newPlan(t("weatherPlan.untitled"), firstCondition);
    } catch (e) {
      error = errorText(e);
    }
  }

  function summary(plan: WeatherPlan): string {
    if ("generated" in plan.content) return t(INTENT_KEYS[plan.content.generated.intent]);
    const fixed = plan.content.fixed;
    return fixed.length === 1
      ? t("weatherPlan.summaryConstant")
      : t("weatherPlan.summarySlots", { count: fixed.length, minutes: totalMinutes(plan.content) ?? 0 });
  }

  // Every condition of CSP, in the order Simple lists them (METEO§9.1); the
  // short list when CSP says nothing — a plan needs CSP to run anyway.
  let allConditions = $state<WeatherCondition[]>([]);
  const conditionItems = $derived(
    (allConditions.length ? allConditions : CONDITION_CHOICES).map((c) => ({ value: c, key: conditionLabelKey(c) })),
  );
</script>

<Modal title={t("weatherPlan.editorTitle")} {onclose} width="880px">
  <div class="layout">
    <aside class="list">
      {#each plans as plan (plan.id)}
        <button type="button" class="item" class:on={draft?.id === plan.id} onclick={() => open(plan)}>
          <span class="nm">{plan.name}</span>
          <span class="sub">{summary(plan)}</span>
        </button>
      {:else}
        <p class="empty">{t("weatherPlan.empty")}</p>
      {/each}
      <button
        type="button"
        class="btn btn-ghost new"
        onclick={() => open(newPlan(t("weatherPlan.untitled"), firstCondition))}
      >+ {t("weatherPlan.newPlan")}</button>
    </aside>

    {#if draft}
      <section class="edit">
        <label class="row">
          <span class="lbl-key">{t("weatherPlan.name")}</span>
          <input class="input" bind:value={draft.name} />
        </label>
        <Seg
          items={[
            { value: "fixed", label: t("weatherPlan.kindFixed") },
            { value: "generated", label: t("weatherPlan.kindGenerated") },
          ]}
          value={"fixed" in draft.content ? "fixed" : "generated"}
          onselect={setKind}
        />

        {#if slots}
          <PlanBand {slots} timeline={[]} />
          <!-- One length for every slot: base-schedule, the only controller
               that plays a plan of Pit Box, plays equal slots only (METEO§6).
               The model keeps a length per slot for a controller to come; the
               editor no longer lets them part. -->
          <label class="row">
            <span class="lbl-key">{t("weatherPlan.slotLength")}</span>
            <NumberStepper width={70} min={1} max={1440} value={slotLength} onchange={setSlotLength} />
            <span class="unit">{t("weatherPlan.minutes")}</span>
          </label>
          <div class="slots">
            {#each slots as slot, i (i)}
              <div class="slot">
                <span class="idx mono">{i + 1}</span>
                <select class="input cond" bind:value={slot.condition}>
                  {#each conditionItems as c (c.value)}
                    <option value={c.value}>{t(c.key)}</option>
                  {/each}
                </select>
                <button type="button" class="icon" title={t("weatherPlan.moveUp")} disabled={i === 0} onclick={() => move(i, -1)}>↑</button>
                <button type="button" class="icon" title={t("weatherPlan.moveDown")} disabled={i === slots.length - 1} onclick={() => move(i, 1)}>↓</button>
                <button type="button" class="icon" title={t("weatherPlan.remove")} disabled={slots.length <= 1} onclick={() => remove(i)}>✕</button>
              </div>
            {/each}
          </div>
          <button type="button" class="btn btn-ghost add" onclick={addSlot}>+ {t("weatherPlan.addSlot")}</button>
          {#if hasUnequalDurations(slots)}
            <p class="warnbox">
              {t("weatherPlan.unequal")}
              <button type="button" class="btn btn-ghost fix" onclick={equalise}>
                {t("weatherPlan.equalise", { minutes: equalisedDuration(slots) })}
              </button>
            </p>
          {/if}
        {:else if "generated" in draft.content}
          {@const recipe = draft.content.generated}
          <Seg
            items={INTENTS.map((i) => ({ value: i, label: t(INTENT_KEYS[i]) }))}
            value={recipe.intent}
            onselect={(v) => (recipe.intent = v as typeof recipe.intent)}
          />
          <p class="promise">{t(INTENT_PROMISE_KEYS[recipe.intent])}</p>
          <Slider
            label={t("weatherPlan.volatility")}
            value={recipe.volatility}
            min={0}
            max={1}
            step={0.1}
            display={`${Math.round(recipe.volatility * 100)} %`}
            oninput={(v) => (recipe.volatility = v)}
          />
        {/if}

        {#if error}<p class="errbox">{error}</p>{/if}
      </section>
    {/if}
  </div>

  {#snippet footer()}
    {#if draft?.id}
      {#if confirmingDelete}
        <span class="confirm">{t("weatherPlan.confirmDelete", { name: draft.name })}</span>
        <button type="button" class="btn" onclick={removePlan}>{t("weatherPlan.delete")}</button>
      {:else}
        <button type="button" class="btn btn-ghost danger" onclick={() => (confirmingDelete = true)}>
          {t("weatherPlan.delete")}
        </button>
      {/if}
    {/if}
    <span class="spacer"></span>
    <button type="button" class="btn btn-ghost" onclick={onclose}>{t("weatherPlan.close")}</button>
    <button type="button" class="btn" disabled={!draft?.name.trim()} onclick={save}>{t("weatherPlan.save")}</button>
    <button type="button" class="btn btn-primary" disabled={!draft?.name.trim()} onclick={saveAndUse}>{t("weatherPlan.use")}</button>
  {/snippet}
</Modal>

<style>
  .layout {
    display: grid;
    grid-template-columns: 220px 1fr;
    gap: 16px;
    min-height: 320px;
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 4px;
    border-right: 1px solid var(--line);
    padding-right: 12px;
  }
  .item {
    text-align: left;
    padding: 7px 8px;
    border: 1px solid transparent;
    background: transparent;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .item:hover {
    border-color: var(--line);
  }
  .item.on {
    border-color: var(--rosso);
    background: var(--rosso-dim);
  }
  .nm {
    font-size: 12px;
    color: var(--txt2);
  }
  .sub {
    font-size: 10px;
    color: var(--muted);
  }
  .empty {
    font-size: 11px;
    color: var(--muted);
  }
  .new {
    margin-top: 8px;
  }
  .edit {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .slots {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .slot {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .idx {
    width: 16px;
    color: var(--muted);
    font-size: 11px;
  }
  .cond {
    width: 180px;
  }
  .unit {
    font-size: 10px;
    color: var(--muted);
  }
  .icon {
    background: transparent;
    border: 1px solid var(--line);
    color: var(--txt2);
    width: 24px;
    height: 24px;
  }
  .icon:disabled {
    opacity: 0.3;
  }
  .add {
    align-self: flex-start;
  }
  .fix {
    margin-left: 8px;
  }
  .promise {
    font-size: 11px;
    color: var(--muted);
  }
  .confirm {
    font-size: 11px;
    color: var(--txt2);
    align-self: center;
  }
  .danger {
    color: var(--rosso-bright);
  }
  .spacer {
    flex: 1;
  }
</style>
