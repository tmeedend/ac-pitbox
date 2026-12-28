<script lang="ts">
  // A car's tech sheet, in the band under the scene (FICHE§7.1, REFONTE§7.2):
  // Performance, Mechanics, Electronics. What nobody knows is left out, a
  // group with nothing left with it (R4).
  //
  // Everything shown comes from the base (`techsheet::effective`), never from a
  // file — which is what keeps the sheet whole for a mod whose files are gone.
  // Two signs, and no colour, say where a value comes from (R5): `SourceMark`.
  //
  // One pencil for the three groups: it opens the whole sheet (FICHE§8).
  import type { ModDetail } from "$lib/library/library";
  import { errorText } from "$lib/errors";
  import { i18n, t } from "$lib/i18n/index.svelte";
  import type { Curve } from "$lib/detail/curve";
  import { chassis, pictogram } from "$lib/detail/pictograms";
  import {
    aidChips,
    aidLabel,
    choiceLabel,
    fieldLabel,
    mechanicsRows,
    performance,
    saveTechSheet,
    type Figure,
    type TechEdit,
  } from "$lib/detail/techSheet";
  import Modal from "$lib/components/ui/Modal.svelte";
  import Pencil from "$lib/components/ui/Pencil.svelte";
  import BandGroup from "./BandGroup.svelte";
  import CurveThumb from "./CurveThumb.svelte";
  import Pictogram from "./Pictogram.svelte";
  import SourceMark from "./SourceMark.svelte";
  import TechSheetEdit from "./TechSheetEdit.svelte";

  interface Props {
    detail: ModDetail;
    /** The sheet was saved: the page reloads the car, whose columns, year and
     * country may have changed with it. */
    onchanged: () => void | Promise<void>;
  }
  let { detail, onchanged }: Props = $props();

  const sheet = $derived(detail.tech ?? { values: {}, edited: [], fallback: {} });
  const figures = $derived(performance(sheet, i18n.locale));
  const rows = $derived(mechanicsRows(sheet, i18n.locale));
  const aids = $derived(aidChips(sheet));
  const drivetrain = $derived(sheet.values.drivetrain);
  const position = $derived(sheet.values.engine_pos);
  const plan = $derived(chassis(drivetrain?.value, position?.value));

  /** A curve as stored in the sheet: pairs of `[rpm, value]`. */
  function curve(field: string): Curve {
    const v = sheet.values[field]?.value;
    return Array.isArray(v) ? (v as Curve) : [];
  }
  const power = $derived(curve("power_curve"));
  const torque = $derived(curve("torque_curve"));

  const hasFigures = $derived(figures.main.length + figures.more.length > 0 || power.length > 1);
  const hasMechanics = $derived(!!drivetrain || !!position || rows.length > 0);
  /** The group that carries the pencil: the first one there is. */
  const first = $derived(hasFigures ? "performance" : hasMechanics ? "mechanics" : aids.length ? "electronics" : null);

  /** The values are worded for a sentence ("rear-wheel drive"): here each one
   * starts a line. */
  const capital = (s: string) => s.charAt(0).toLocaleUpperCase(i18n.locale) + s.slice(1);

  let editing = $state(false);
  let busy = $state(false);
  let error = $state<string | null>(null);

  async function save(edits: TechEdit[]) {
    if (!edits.length) {
      editing = false;
      return;
    }
    busy = true;
    error = null;
    try {
      await saveTechSheet(detail.id_interne, edits);
      editing = false;
      await onchanged();
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
</script>

{#snippet pencil()}<Pencil label={t("techsheet.edit")} onclick={() => (editing = true)} />{/snippet}

{#snippet figure(f: Figure)}
  <div class="fig" title={f.author}>
    <div class="lbl-key">{fieldLabel(f.field)}</div>
    {#if f.num}
      <div class="v"><SourceMark source={f.source} text={f.num} />{#if f.unit}<small>{f.unit}</small>{/if}</div>
    {:else}
      <!-- The author's own words, when no number can be read in them. -->
      <div class="v words"><SourceMark source={f.source} text={f.author ?? ""} /></div>
    {/if}
  </div>
{/snippet}

<div class="groups">
  {#if hasFigures}
    <BandGroup title={t("techsheet.performance")} aside={pencil}>
      <div class="perf">
        <div class="figs">
          {#if figures.main.length}
            <div class="line main">{#each figures.main as f (f.field)}{@render figure(f)}{/each}</div>
          {/if}
          {#if figures.more.length}
            <div class="line">{#each figures.more as f (f.field)}{@render figure(f)}{/each}</div>
          {/if}
        </div>
        {#if power.length > 1}<CurveThumb {power} {torque} />{/if}
      </div>
    </BandGroup>
  {/if}

  {#if hasMechanics}
    <BandGroup title={t("techsheet.mechanics")} aside={first === "mechanics" ? pencil : undefined}>
      <div class="mech">
        {#if drivetrain || position}
          <div class="chassis">
            {#if plan}<Pictogram markup={plan} grid={76} />{/if}
            {#if drivetrain}
              <SourceMark source={drivetrain.source} text={capital(choiceLabel("drivetrain", String(drivetrain.value)))} />
            {/if}
            {#if position}
              <span class="where">
                <SourceMark source={position.source} text={capital(choiceLabel("engine_pos", String(position.value)))} />
              </span>
            {/if}
          </div>
        {/if}
        {#if rows.length}
          <ul>
            {#each rows as r (r.key)}
              {@const picto = pictogram(r.picto)}
              <li>
                <span class="ico">{#if picto}<Pictogram markup={picto} />{/if}</span>
                <span><SourceMark source={r.label.source} text={capital(r.label.text)} /></span>
                {#if r.figure}<span class="n"><SourceMark source={r.figure.source} text={r.figure.text} /></span>{/if}
              </li>
            {/each}
          </ul>
        {/if}
      </div>
    </BandGroup>
  {/if}

  {#if aids.length}
    <BandGroup title={t("techsheet.electronics")} aside={first === "electronics" ? pencil : undefined}>
      <ul class="aids">
        {#each aids as a (a.field)}
          {@const picto = pictogram(a.field)}
          <li class:off={!a.present}>
            {#if picto}<Pictogram markup={picto} off={!a.present} />{/if}
            <span><SourceMark source={a.source} text={aidLabel(a)} />{#if a.sub}<small>{a.sub}</small>{/if}</span>
          </li>
        {/each}
      </ul>
    </BandGroup>
  {/if}

  {#if !first}
    <p class="empty">{t("techsheet.empty")} {@render pencil()}</p>
  {/if}
</div>

{#if editing}
  <!-- Keyed by its caller on the car: another car opened under the form closes
       it, rather than carrying one car's draft onto the next. -->
  <Modal title={t("detail.techSheet")} width="820px" trapFocus onclose={busy ? undefined : () => (editing = false)}>
    {#if error}<div class="errbox">{error}</div>{/if}
    <TechSheetEdit {sheet} {busy} onsave={save} oncancel={() => (editing = false)} />
  </Modal>
{/if}

<style>
  .groups {
    display: flex;
    flex-wrap: wrap;
    gap: var(--between);
  }
  ul {
    list-style: none;
  }
  .lbl-key {
    text-transform: uppercase;
    margin-bottom: 3px;
    white-space: nowrap;
  }

  .perf {
    display: flex;
    gap: 20px;
    justify-content: space-between;
  }
  .figs {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-width: 0;
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 26px;
  }
  .v {
    font-family: var(--mono);
    font-size: 14px;
    color: var(--txt);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .main .v:not(.words) {
    font-size: 25px;
    line-height: 1.1;
  }
  .v small {
    font-size: 11px;
    color: var(--muted);
    margin-left: 5px;
  }
  .v.words {
    max-width: 22ch;
    overflow: hidden;
    text-overflow: ellipsis;
    font-size: 12px;
    color: var(--txt2);
  }

  .mech {
    display: flex;
    gap: 26px;
  }
  .chassis {
    --size: 60px;
    flex: none;
    max-width: 120px;
    font-size: 12px;
    line-height: 1.35;
  }
  .chassis :global(svg) {
    margin-bottom: 6px;
  }
  .where {
    display: block;
    color: var(--muted);
  }
  .mech ul {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .mech li {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 13px;
    white-space: nowrap;
  }
  .ico {
    flex: none;
    width: 28px;
  }
  .n {
    white-space: nowrap;
    font-family: var(--mono);
    font-size: 12px;
    color: var(--txt2);
  }

  .aids {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 16px;
    max-width: 420px;
  }
  .aids li {
    --size: 34px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    width: 84px;
    font-size: 11.5px;
    line-height: 1.25;
    text-align: center;
  }
  .aids li.off {
    color: var(--muted);
  }
  .aids small {
    display: block;
    color: var(--muted);
    font-size: 10px;
  }
  .empty {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 32px;
    font-size: 12px;
    color: var(--muted);
  }

  /* The aids in a list, each picture beside its words: narrower, and no
     higher than the other groups. */
  @container detail (max-width: 1300px) {
    .main .v:not(.words) {
      font-size: 21px;
    }
    .line {
      gap: 8px 18px;
    }
    .mech {
      gap: 18px;
    }
    .aids {
      display: grid;
      grid-auto-flow: column;
      grid-template-rows: repeat(4, auto);
      gap: 5px 14px;
      max-width: none;
    }
    .aids li {
      --size: 24px;
      flex-direction: row;
      width: auto;
      max-width: 160px;
      gap: 8px;
      text-align: left;
    }
  }
  /* Narrow (the fourth mockup): one column of aids, everything tighter, the
     curve under the figures, so that the three groups hold on one row. */
  @container detail (max-width: 1180px) {
    .perf {
      flex-direction: column;
      gap: 6px;
    }
    .perf > :global(.thumb) {
      flex: none;
      width: 100%;
      min-width: 0;
      padding: 0;
    }
    .figs {
      gap: 8px;
    }
    .line {
      gap: 8px 14px;
    }
    .mech {
      gap: 12px;
    }
    .chassis {
      --size: 44px;
      max-width: 84px;
    }
    .mech li {
      gap: 7px;
      font-size: 12px;
    }
    .aids {
      grid-auto-flow: row;
      grid-template-rows: none;
      gap: 3px 14px;
    }
    .aids li {
      --size: 18px;
    }
    .aids small {
      display: none;
    }
  }
  /* Down to there the words fold rather than a group going to a second row;
     the figures, which cannot fold, keep their width. */
  @container detail (min-width: 800px) and (max-width: 1180px) {
    .groups {
      flex-wrap: nowrap;
    }
    .groups > :global(:first-child) {
      flex-shrink: 0;
    }
    .mech li {
      white-space: normal;
      line-height: 1.25;
    }
  }
  /* Narrower still, the aids do go to a second row: across, not down. */
  @container detail (max-width: 799px) {
    .perf {
      flex-direction: row;
      gap: 20px;
    }
    .figs {
      flex: none;
    }
    .perf > :global(.thumb) {
      flex: 1 1 200px;
      min-width: 180px;
    }
    .aids {
      grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    }
  }
</style>
