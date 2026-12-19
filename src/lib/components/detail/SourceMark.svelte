<script lang="ts">
  // A value of the tech sheet with the sign of where it comes from (R5): "≈"
  // before what the tags deduced, "✎" after what the user corrected, no
  // colour. Each sign names its meaning on hover rather than in a legend
  // line. A native `title`, not `Tooltip`: the key figures clip their overflow
  // (ellipsis), which would cut the bubble. Shared by the sheet and the key
  // figures row of the detail page, which show the same values.
  import { t } from "$lib/i18n/index.svelte";
  import { isDerived, isEdited, type TechSource } from "$lib/detail/techSheet";

  let { source, text }: { source: TechSource; text: string } = $props();
</script>

{#if isDerived(source)}<span class="sign" title={t("techsheet.source.rules")}>≈</span>{/if}{text}{#if isEdited(source)}<span
    class="sign after"
    title={t("techsheet.source.user")}>✎</span
  >{/if}

<style>
  /* R5: the signs are grey, the value keeps its colour. */
  .sign {
    color: var(--muted);
    font-family: var(--mono);
    margin-right: 4px;
    cursor: help;
  }
  .sign.after {
    margin: 0 0 0 4px;
    font-size: 0.8em;
  }
</style>
