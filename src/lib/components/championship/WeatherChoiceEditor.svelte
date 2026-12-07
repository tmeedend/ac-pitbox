<script lang="ts">
  // The weather of a season, a round or a launch (CHAMP§5.3, CHAMP§5.5), in
  // the session screen's three modes (SESSION§3.3): a simple weather, a plan
  // of the library, or the real weather of the round's date. What the real
  // weather read is the caller's to show, under the modes (`real`).
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import type { WeatherChoice } from "$lib/championship/championship";
  import { optionName, weatherName, weathers } from "$lib/championship/weatherNames.svelte";
  import Seg from "$lib/components/ui/Seg.svelte";

  let {
    value,
    origin = null,
    onreset,
    onchange,
    real,
  }: {
    value: WeatherChoice;
    /** Where the value comes from, on a round or a launch; `null` on the season. */
    origin?: string | null;
    /** Present when the value is an override of this level. */
    onreset?: () => void;
    onchange: (w: WeatherChoice) => void;
    real?: Snippet;
  } = $props();

  type Mode = WeatherChoice["type"];

  /** Plan picked while no plan is chosen yet: the mode shows before the value
   * changes, which waits for an actual plan. Forgotten when the value moves —
   * compared by value: a `$state` object is a proxy, never the same twice. */
  let picked = $state<{ mode: Mode; for: string } | null>(null);
  const valueKey = $derived(JSON.stringify(value));
  const mode = $derived<Mode>(picked && picked.for === valueKey ? picked.mode : value.type);

  /** The weather of each mode left when switching away, given back on return
   * — a plan only while the library still has it. A copy: the value is a
   * proxy of the caller's state. */
  let left = $state<Partial<Record<Mode, WeatherChoice>>>({});

  function select(next: string) {
    const m = next as Mode;
    if (m === mode) return;
    // Back to the mode of the value itself: forget the mode only picked. The
    // value does not move, so nothing else would make the screen follow.
    picked = null;
    if (m === value.type) return;
    left[value.type] = $state.snapshot(value);
    const back = left[m];
    if (m === "real") {
      onchange({ type: "real" });
    } else if (back && (back.type !== "plan" || weathers.plans.some((p) => p.id === back.id))) {
      onchange(back);
    } else if (m === "simple") {
      const folder =
        weathers.options.find((o) => o.id === "few_clouds")?.weather ??
        weathers.options[0]?.weather ??
        null;
      if (folder) onchange({ type: "simple", weather: folder });
      else picked = { mode: m, for: valueKey };
    } else {
      picked = { mode: m, for: valueKey };
    }
  }

  function pickPlan(id: string) {
    const plan = weathers.plans.find((p) => p.id === id);
    if (plan) onchange({ type: "plan", id, name: plan.name });
  }

  /** A simple weather this installation does not have (an imported season)
   * stays listed under its own name rather than vanishing from the field. */
  const foreignSimple = $derived(
    value.type === "simple" && !weathers.options.some((o) => o.weather === value.weather) ? value.weather : null,
  );
</script>

<div class="wx">
  <Seg
    items={[
      { value: "simple", label: t("weatherPlan.modeSimple") },
      { value: "plan", label: t("weatherPlan.modePlan") },
      { value: "real", label: t("weatherPlan.modeReal") },
    ]}
    value={mode}
    onselect={select}
  />

  {#if mode === "simple"}
    <select
      class="input"
      value={value.type === "simple" ? value.weather : ""}
      onchange={(e) => onchange({ type: "simple", weather: e.currentTarget.value })}
    >
      {#if foreignSimple}<option value={foreignSimple}>{weatherName(value)}</option>{/if}
      {#each weathers.options as o (o.id)}
        <option value={o.weather}>{optionName(o)}</option>
      {/each}
    </select>
  {:else if mode === "plan"}
    {#if weathers.plans.length}
      <select class="input" value={value.type === "plan" ? value.id : ""} onchange={(e) => pickPlan(e.currentTarget.value)}>
        {#if value.type !== "plan"}<option value="" disabled>{t("championship.cond.pickPlan")}</option>{/if}
        {#each weathers.plans as p (p.id)}
          <option value={p.id}>{p.name}</option>
        {/each}
      </select>
    {:else}
      <p class="note">{t("championship.cond.noPlans")}</p>
    {/if}
  {:else if real}
    {@render real()}
  {/if}

  {#if origin}
    <span class="origin mono">
      {origin}{#if onreset}<button class="reset" type="button" onclick={onreset}>{t("championship.origin.reset")}</button>{/if}
    </span>
  {/if}
</div>

<style>
  .wx {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
  }
  .wx > select {
    min-width: 260px;
  }
  .note {
    margin: 0;
    font-size: 11px;
    color: var(--muted);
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
