<script lang="ts">
  // A car's key figures under the scene (REFONTE§7.2): power, torque, weight,
  // top speed — the head of the tech sheet, lifted out of it. Same values and
  // same formats as the sheet (`keyFigures`), same provenance signs, and the
  // same edit: the sheet's pencil, whose form covers them. The sheet leaves
  // them out (`HEADLINE_FIGURES`), so they appear once on the tab.
  import { i18n } from "$lib/i18n/index.svelte";
  import { fieldLabel, HEADLINE_FIGURES, keyFigures, type TechSheet } from "$lib/detail/techSheet";
  import FigureRow from "./FigureRow.svelte";
  import SourceMark from "./SourceMark.svelte";

  let { sheet }: { sheet: TechSheet } = $props();

  const byField = $derived(new Map(keyFigures(sheet, i18n.locale).map((f) => [f.field, f])));
</script>

<FigureRow>
  {#each HEADLINE_FIGURES as field (field)}
    {@const f = byField.get(field)}
    <div>
      <div class="lbl-key">{fieldLabel(field)}</div>
      {#if !f}
        <div class="fig-v absent">—</div>
      {:else if f.text}
        <!-- The author's own words, when they were not a number: smaller, so
             a long one does not fight the figures beside it. -->
        <div class="fig-v text"><SourceMark source={f.source} text={f.text} /></div>
      {:else}
        <div class="fig-v">
          <SourceMark source={f.source} text={f.num ?? ""} />{#if f.unit}<small>{f.unit}</small>{/if}
        </div>
      {/if}
    </div>
  {/each}
</FigureRow>

<style>
  .fig-v.text {
    font-size: 12px;
    color: var(--txt2);
    max-width: 24ch;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
