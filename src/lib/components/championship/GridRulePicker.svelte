<script lang="ts">
  // A race's grid rule (CHAMP§8.1): the qualifying (the default, and the
  // game's own grid), the standings, reversed, the previous race's order or
  // its first N reversed, a draw.
  import { t } from "$lib/i18n/index.svelte";
  import type { GridRule } from "$lib/championship/championship";
  import { GRID_KEYS, GRID_TYPES } from "$lib/championship/labels";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";

  let {
    rule,
    inheritLabel = null,
    onchange,
  }: {
    /** `null`: the season's rule, inherited. */
    rule: GridRule | null;
    /** Offered as the first choice when the rule can be inherited. */
    inheritLabel?: string | null;
    onchange: (rule: GridRule | null) => void;
  } = $props();

  function pick(raw: string) {
    if (raw === "") return onchange(null);
    const type = raw as GridRule["type"];
    if (type === "reverse_top_of_previous_race") onchange({ type, n: 8 });
    else if (type === "fixed") onchange({ type, entry_ids: [] });
    else onchange({ type } as GridRule);
  }
</script>

<div class="rule">
  <select class="input" value={rule?.type ?? ""} onchange={(e) => pick(e.currentTarget.value)}>
    {#if inheritLabel}<option value="">{inheritLabel}</option>{/if}
    {#each GRID_TYPES as type (type)}
      <option value={type}>{t(GRID_KEYS[type])}</option>
    {/each}
  </select>
  {#if rule?.type === "reverse_top_of_previous_race"}
    <NumberStepper
      value={rule.n}
      min={1}
      max={40}
      variant="compact"
      width={60}
      onchange={(n: number) => onchange({ type: "reverse_top_of_previous_race", n })}
    />
  {/if}
</div>

<style>
  .rule {
    display: flex;
    gap: 8px;
    align-items: center;
  }
</style>
