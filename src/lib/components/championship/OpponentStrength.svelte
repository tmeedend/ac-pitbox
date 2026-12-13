<script lang="ts">
  // The opponents' level and aggression in the wizard (CHAMP§14.1bis), the
  // generator's two settings (CHAMP§7.1), each a slider with its word. With
  // driver categories the level moves every band together, and shows them.
  import { t } from "$lib/i18n/index.svelte";
  import type { DriverCategory } from "$lib/championship/championship";
  import { categoryName } from "$lib/championship/labels";
  import { aggressionWord, levelWord, shiftedBands } from "$lib/championship/wizard";
  import { AGGRESSION_MAX, AGGRESSION_MIN, AI_LEVEL_MAX, AI_LEVEL_MIN } from "$lib/launch/opponent";
  import Slider from "$lib/components/ui/Slider.svelte";

  let {
    level = $bindable(),
    aggression = $bindable(),
    base,
    categories,
  }: {
    level: number;
    aggression: number;
    /** The generator's default centre: no shift of the bands there. */
    base: number;
    categories: DriverCategory[];
  } = $props();

  const bands = $derived(shiftedBands(categories, level - base));
</script>

<div class="strength">
  <div>
    <Slider
      label={t("championship.wizard.level.title")}
      value={level}
      min={AI_LEVEL_MIN}
      max={AI_LEVEL_MAX}
      display="{t(`championship.wizard.level.${levelWord(level)}`)} · {level} %"
      resetTo={base}
      oninput={(v) => (level = v)}
    />
    {#if categories.length}
      <p class="quiet">{t("championship.wizard.level.bands")}</p>
      <p class="mono bands">{bands.map((c) => `${categoryName(c)} ${c.ai_level[0]}–${c.ai_level[1]}`).join(" · ")}</p>
    {/if}
  </div>
  <div>
    <Slider
      label={t("championship.wizard.aggression.title")}
      value={aggression}
      min={AGGRESSION_MIN}
      max={AGGRESSION_MAX}
      display="{t(`championship.wizard.aggression.${aggressionWord(aggression)}`)} · {aggression} %"
      oninput={(v) => (aggression = v)}
    />
  </div>
</div>

<style>
  .strength {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px;
  }
  .quiet {
    color: var(--muted);
    margin: 6px 0 0;
    font-size: 12px;
  }
  .bands {
    margin: 2px 0 0;
    color: var(--txt2);
    font-size: 12px;
  }
</style>
