<script lang="ts">
  // The tech sheet of a car, read mode (FICHE§7.1): the key figures in a strip,
  // the mechanics in short sentences, the electronics as chips.
  //
  // Everything shown comes from the base (`techsheet::effective`), never from a
  // file — which is what keeps the sheet whole for a mod whose files are gone.
  // Two signs, and no colour, say where a value comes from (R5): `SourceMark`.
  import { countryLabel, flagFor, loadFlags } from "$lib/flags.svelte";
  import { i18n, t } from "$lib/i18n/index.svelte";
  import { aidChips, fieldLabel, keyFigures, mechanicsRows, type TechSheet } from "$lib/detail/techSheet";
  import AidChip from "./AidChip.svelte";
  import FigureGrid from "./FigureGrid.svelte";
  import SheetRow from "./SheetRow.svelte";
  import SourceMark from "./SourceMark.svelte";

  interface Props {
    sheet: TechSheet;
    /** Key figures the page shows elsewhere (its row under the scene). */
    omit?: readonly string[];
  }
  let { sheet, omit = [] }: Props = $props();

  // Idempotent: the filter bar may already have loaded the flags.
  $effect(() => {
    void loadFlags();
  });

  const allFigures = $derived(keyFigures(sheet, i18n.locale));
  const figures = $derived(allFigures.filter((f) => !omit.includes(f.field)));
  const rows = $derived(mechanicsRows(sheet, { locale: i18n.locale, countryLabel, flagFor }));
  const chips = $derived(aidChips(sheet));
</script>

{#if figures.length}
  <FigureGrid>
    {#each figures as f (f.field)}
      <div>
        <div class="lbl-key cap">{fieldLabel(f.field)}</div>
        <div class="fig-v">
          {#if f.text}
            <span class="fig-text"><SourceMark source={f.source} text={f.text} /></span>
          {:else}
            <SourceMark source={f.source} text={f.num ?? ""} />{#if f.unit}<small>{f.unit}</small>{/if}
          {/if}
        </div>
      </div>
    {/each}
  </FigureGrid>
{/if}

{#if rows.length}
  <div class="section">
    <div class="blk-sub">{t("techsheet.mechanics")}</div>
    {#each rows as r (r.key)}
      <SheetRow label={t(`techsheet.row.${r.key}`)}>
        <div class="parts">
          {#each r.parts as p, i (i)}
            <span class="part">{#if p.flag}<img class="flag" src={p.flag} alt="" />{/if}<SourceMark source={p.source} text={p.text} /></span>
          {/each}
        </div>
      </SheetRow>
    {/each}
  </div>
{/if}

{#if chips.length}
  <div class="section">
    <div class="blk-sub">{t("techsheet.electronics")}</div>
    <div class="chips">
      {#each chips as c (c.field)}
        <AidChip state={c.present} sub={c.sub}><SourceMark source={c.source} text={fieldLabel(c.field)} /></AidChip>
      {/each}
    </div>
  </div>
{/if}

{#if !allFigures.length && !rows.length && !chips.length}
  <p class="empty">{t("techsheet.empty")}</p>
{/if}

<style>
  .cap {
    text-transform: uppercase;
    margin-bottom: 4px;
  }
  .fig-v {
    font-family: var(--mono);
    font-size: 17px;
    color: var(--txt);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .fig-v small {
    font-size: 10.5px;
    color: var(--muted);
    margin-left: 3px;
  }
  /* The author's own words, when they were not a number: smaller, so a long
     one does not fight the figures beside it. */
  .fig-text {
    font-size: 11.5px;
    color: var(--txt2);
  }

  .section {
    padding: 12px 14px 6px;
  }
  .section + .section {
    border-top: 1px solid var(--line);
  }
  .parts {
    display: flex;
    flex-wrap: wrap;
    font-size: 12px;
    color: var(--txt2);
    line-height: 1.5;
  }
  .part {
    white-space: nowrap;
  }
  /* The separator ends a part rather than starting the next: when the sentence
     wraps in a narrow sheet, a line then never opens on a "·". */
  .part:not(:last-child)::after {
    content: "·";
    color: var(--faint);
    margin: 0 7px;
  }
  /* Same flag size as the rest of the app (filters, grid nationality). */
  .flag {
    width: 16px;
    height: 12px;
    object-fit: cover;
    border: 1px solid var(--line);
    vertical-align: -1px;
    margin-right: 5px;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    padding: 2px 0 6px;
  }
  .empty {
    padding: 14px;
    font-size: 11.5px;
    color: var(--muted);
  }
</style>
