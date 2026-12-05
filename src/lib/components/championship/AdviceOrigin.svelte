<script lang="ts">
  // Under a season setting its ruleset advises (DISC§3, DISC§7.2): where the
  // value comes from — the ruleset, or changed, with the advised value and
  // the way back. Nothing when the ruleset advises nothing.
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView, RecommendedSetting } from "$lib/championship/championship";
  import { advisedValue, rulesetName } from "$lib/championship/labels";
  import { applyAdvice } from "$lib/championship/open.svelte";

  let { view, setting }: { view: ChampionshipView; setting: RecommendedSetting } = $props();

  const advice = $derived(view.ruleset.recommended);
  const changed = $derived(view.drift.includes(setting));
  const name = $derived(rulesetName(view.ruleset));
</script>

{#if advice}
  <span class="origin mono">
    {#if changed}
      {t("championship.advice.changed", { name, value: advisedValue(advice, setting) })}<button
        class="reset"
        type="button"
        onclick={() => void applyAdvice(view.ruleset.id, setting)}>{t("championship.origin.reset")}</button
      >
    {:else}
      {t("championship.advice.fromRuleset", { name })}
    {/if}
  </span>
{/if}

<style>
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
