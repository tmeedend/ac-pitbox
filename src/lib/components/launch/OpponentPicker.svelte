<script lang="ts">
  // Opponent picker (SESSION§3) — the same filter bar the car library uses, over
  // the same library, in a modal.
  //
  // It used to offer a search box and nothing else, so picking an opponent out
  // of ~300 mods was harder than picking the car one drives — the inverse of
  // what one would expect. It now consumes `FilterBar` and the shared search
  // index, which is why this file carries no filtering logic of its own.
  //
  // **It shares the block's filter state, it no longer derives anything**
  // (CIBLE§3.3). There used to be two sets to reconcile — the tab said what the `+`
  // drew from, the modal said what one took by hand — and the rules that kept
  // them apart ("removing a chip does not change the tab") were the cost of
  // that duplication. There is one pool now, and this modal is its detailed
  // view: narrowing here narrows the draw too, which is what one means.
  //
  // The championship wizard picks its cars here too: `choice` is what its
  // pick adds to the list (CHAMP§14.1bis).
  //
  // One component, two modes. "Replace" is not a second modal: it drops the
  // tick column, selects one row, and opens scrolled to the car already there.
  import { onMount, tick, untrack } from "svelte";
  import { matchesQuery } from "$lib/library/cardSearch";
  import { idsBetween } from "$lib/library/selection";
  import { scrollIntoContainer } from "$lib/shell/shellScroll";
  import { hasOwnDriver } from "$lib/driver/driverOverride.svelte";
  import { buildCardIndex, buildPredicate, filterDefs, type FilterMap } from "$lib/library/filters";
  import { withCountryLabels } from "$lib/flags.svelte";
  import { shownClass, withClassLabels } from "$lib/library/carClasses.svelte";
  import { previewSrc, type ModCard } from "$lib/library/library";
  import { t } from "$lib/i18n/index.svelte";
  import FilterBar from "$lib/components/filters/FilterBar.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import StateBadge from "$lib/components/ui/StateBadge.svelte";

  interface Props {
    /** The whole car library — see the header. */
    pool: ModCard[];
    mode: "add" | "replace";
    /** The block's own filter state, shared rather than copied (CIBLE§3.3). */
    filters: FilterMap;
    pinned: string[];
    query: string;
    /** Car the performance band is measured against (CIBLE§3.4) — the one being
     * driven. The modal offers the same catalogue as the library, so the same
     * reference has to reach it, or a `Performance` chip posed here would say
     * it has nothing to compare to. */
    perfRefId?: string | null;
    /** "add": how many opponents the grid holds, and how many are asked for. */
    gridCount?: number;
    gridTarget?: number;
    /** "replace": which row, and what sits in it today. */
    slotNumber?: number;
    /** "replace" for several rows at once: how many. */
    slotCount?: number;
    currentCarId?: string | null;
    /** A narrowing the grid's own screen brings, on when the picker opens. */
    prefilter?: { label: string; test: (car: ModCard) => boolean };
    /** Within `prefilter`, the cars it keeps unless a second switch asks for
     * the others: a season's era (CHAMP§14.1bis). */
    era?: { label: string; test: (car: ModCard) => boolean };
    /** A choice made for a season being created rather than for a grid: its
     * title, the cars in its order with their pictures, those already chosen
     * ticked, and the car the list opens on when none is. */
    choice?: {
      title: string;
      order: (cars: ModCard[]) => ModCard[];
      openOn: string | null;
      chosen: string[];
      /** Said beside a car's name. */
      noteOf: (car: ModCard) => string | null;
    };
    onadd: (carIds: string[]) => void;
    onreplace: (carId: string) => void;
    onclose: () => void;
  }
  let {
    pool,
    mode,
    filters = $bindable(),
    pinned = $bindable(),
    query = $bindable(),
    perfRefId = null,
    gridCount = 0,
    gridTarget = 0,
    slotNumber = 1,
    slotCount = 1,
    currentCarId = null,
    prefilter,
    era,
    choice,
    onadd,
    onreplace,
    onclose,
  }: Props = $props();

  let narrowed = $state(true);
  let otherEras = $state(false);
  const kept = (c: ModCard) => !prefilter || !narrowed || (prefilter.test(c) && (!era || otherEras || era.test(c)));

  const defs = untrack(() => withClassLabels(withCountryLabels(filterDefs("Car"))));

  const index = $derived(buildCardIndex(pool, defs, true, hasOwnDriver, perfRefId));
  const matchesFilters = $derived(buildPredicate(defs, filters, index.ctx));
  const byBrand = (cars: ModCard[]) =>
    cars.sort((a, b) =>
      `${a.brand ?? ""} ${a.display_name ?? a.id_interne}`.localeCompare(
        `${b.brand ?? ""} ${b.display_name ?? b.id_interne}`,
      ),
    );
  const results = $derived(
    (choice?.order ?? byBrand)(
      pool.filter((c) => matchesFilters(c) && matchesQuery(c, query) && kept(c)),
    ),
  );
  const title = $derived(
    choice?.title ?? (mode === "add"
        ? t("launch.pickerAddTitle")
        : slotCount > 1
          ? t("launch.pickerReplaceMany", { count: slotCount })
          : t("launch.pickerReplaceTitle", { n: slotNumber })),
  );

  // --- Selection ---
  let selected = $state<Set<string>>(new Set(untrack(() => choice?.chosen)));
  let single = $state<string | null>(untrack(() => currentCarId));
  /** Anchor of a Shift+click range — the last row toggled on its own. */
  let anchor: string | null = null;

  function toggle(id: string) {
    const next = new Set(selected);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    selected = next;
    anchor = id;
  }
  /** Shift+click extends from the last row toggled, in the order displayed. */
  function extendTo(id: string) {
    const range = idsBetween(results.map((c) => c.id_interne), anchor, id);
    if (range) selected = new Set([...selected, ...range]);
    else toggle(id);
  }
  function onRowClick(c: ModCard, e: MouseEvent) {
    if (mode === "replace") {
      single = c.id_interne;
      return;
    }
    if (e.shiftKey) extendTo(c.id_interne);
    else toggle(c.id_interne);
  }

  const canConfirm = $derived(mode === "add" ? selected.size > 0 : single != null);
  function confirm() {
    if (mode === "replace") {
      if (single) onreplace(single);
      return;
    }
    // A choice is given back whole, in the order it was made: a car a filter
    // hides now is still chosen.
    if (choice) return onadd([...selected]);
    // In the order displayed, which is the order they were read in.
    const chosen = results.filter((c) => selected.has(c.id_interne)).map((c) => c.id_interne);
    if (chosen.length) onadd(chosen);
  }

  // --- Focus: trapped while open, handed back to whatever opened it ---
  let root: HTMLDivElement | null = null;
  const opener = untrack(() => (typeof document !== "undefined" ? (document.activeElement as HTMLElement | null) : null));

  onMount(() => {
    // The row already in the slot, scrolled into view — "replace" opens on
    // what it is about to replace, never at the top of a list of 300.
    void tick().then(() => {
      // `scrollIntoContainer` and never `scrollIntoView`: the latter scrolls
      // every scrollable ancestor up to the document, which is deliberately
      // `overflow: hidden` — an offset landed there cannot be scrolled back.
      const on =
        root?.querySelector<HTMLElement>(".row.on") ??
        (choice?.openOn ? root?.querySelector<HTMLElement>(`[data-car="${CSS.escape(choice.openOn)}"]`) : null);
      if (on) scrollIntoContainer(on, "center");
      root?.querySelector<HTMLElement>("input, button")?.focus();
    });
    return () => opener?.focus();
  });

  function onKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      onclose();
      return;
    }
    if (e.key === "Enter" && canConfirm) {
      // Not while typing in the search box or a filter editor: Enter belongs
      // to the field that has the caret.
      const tag = (e.target as HTMLElement)?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA") return;
      e.preventDefault();
      confirm();
      return;
    }
    if (e.key !== "Tab" || !root) return;
    // Focus trap: a modal one can tab out of leaves the caret on an element
    // hidden behind the scrim.
    const focusable = [...root.querySelectorAll<HTMLElement>("a[href], button:not([disabled]), input, select, [tabindex]")].filter(
      (el) => el.offsetParent !== null,
    );
    if (!focusable.length) return;
    const first = focusable[0];
    const last = focusable[focusable.length - 1];
    if (e.shiftKey && document.activeElement === first) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault();
      first.focus();
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="backdrop">
  <div class="modal" bind:this={root} role="dialog" aria-modal="true" aria-label={choice?.title ?? t("launch.opponentPickTitle")}>
    <header>
      <span class="title">{title}</span>
      <span class="ctx">
        {#if mode === "add"}
          {#if !choice}{t("launch.pickerGridCount", { count: gridCount, target: gridTarget })}{/if}
        {:else if currentCarId}
          {t("launch.pickerCurrently", { car: pool.find((c) => c.id_interne === currentCarId)?.display_name ?? "—" })}
        {/if}
      </span>
      <button class="x" type="button" aria-label={t("common.close")} onclick={onclose}>✕</button>
    </header>

    <div class="filters">
      <FilterBar
        {defs}
        bind:filters
        bind:pinned
        bind:query
        optionsFor={index.optionsFor}
        presets={index.yearPresets}
        resultCount={results.length}
        perfRef={index.ctx.perfRef}
        perfUnreadable={index.perfUnreadable}
      />
      {#if prefilter}
        <div class="pre">
          <Switch on={narrowed} label={prefilter.label} onclick={() => (narrowed = !narrowed)} />
          <span>{prefilter.label}</span>
          {#if era && narrowed}
            <Switch on={otherEras} label={era.label} onclick={() => (otherEras = !otherEras)} />
            <span>{era.label}</span>
          {/if}
        </div>
      {/if}
    </div>

    <div class="list">
      <div class="head">
        {#if mode === "add"}<span class="c-tick"></span>{/if}
        {#if choice}<span class="c-thumb"></span>{/if}
        <span class="lbl-key c-brand">{t("columns.brand")}</span>
        <span class="lbl-key c-model">{t("columns.name")}</span>
        <span class="lbl-key c-cat">{t("columns.class")}</span>
        <span class="lbl-key c-year">{t("columns.year")}</span>
        <span class="lbl-key c-state">{t("columns.active")}</span>
      </div>
      {#each results as c (c.id_interne)}
        {@const on = mode === "add" ? selected.has(c.id_interne) : single === c.id_interne}
        {@const note = choice?.noteOf(c)}
        <div
          class="row"
          class:on
          class:tall={choice}
          data-car={c.id_interne}
          role="button"
          tabindex="0"
          onclick={(e) => onRowClick(c, e)}
          ondblclick={() => mode === "replace" && onreplace(c.id_interne)}
          onkeydown={(e) => {
            if (e.key === " ") {
              e.preventDefault();
              onRowClick(c, e as unknown as MouseEvent);
            }
          }}
        >
          {#if mode === "add"}
            <span class="c-tick"><input type="checkbox" checked={on} tabindex="-1" /></span>
          {/if}
          {#if choice}
            <span class="c-thumb">{#if c.preview}<img src={previewSrc(c.preview)} alt="" loading="lazy" />{/if}</span>
          {/if}
          <span class="c-brand">{c.brand ?? "—"}</span>
          <span class="c-model">{c.display_name ?? c.id_interne}{#if note}<span class="note">{note}</span>{/if}</span>
          <span class="c-cat mono">{shownClass(c) ?? "—"}</span>
          <span class="c-year mono">{c.year ?? "—"}</span>
          <span class="c-state"><StateBadge active={c.active} stock={c.is_stock} unmanaged={c.is_unmanaged} /></span>
        </div>
      {/each}
      {#if !results.length}<div class="empty">{t("launch.opponentPickEmpty")}</div>{/if}
    </div>

    <footer>
      {#if mode === "add"}
        <span class="count mono">{t("launch.pickerSelected", { count: selected.size })}</span>
        {#if selected.size}
          <button class="clear" type="button" onclick={() => (selected = new Set())}
            >{t("launch.pickerClearSelection")}</button
          >
        {/if}
      {/if}
      <span class="sp"></span>
      <button class="btn" type="button" onclick={onclose}>{t("common.cancel")}</button>
      <button class="btn go" type="button" disabled={!canConfirm} onclick={confirm}>
        {#if mode === "add"}
          {t(choice ? "championship.wizard.pickCount" : "launch.pickerAddN", { count: selected.size })}
        {:else}
          {t(choice ? "championship.wizard.pickThis" : "launch.pickerReplace")}
        {/if}
      </button>
    </footer>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 60%);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 100;
  }
  /* Neutral frame: a modal is not "retained for the session", so it has no
     claim on the red scale (§7.2ter). It carried a full red border. */
  .modal {
    width: 880px;
    max-width: calc(92 * var(--vw));
    height: 620px;
    max-height: calc(86 * var(--vh));
    display: flex;
    flex-direction: column;
    background: var(--panel);
    border: 1px solid var(--line);
  }
  header {
    display: flex;
    align-items: baseline;
    gap: 10px;
    padding: 12px 14px 10px;
    border-bottom: 1px solid var(--line);
  }
  .title {
    font-size: 13px;
    font-weight: 600;
  }
  .ctx {
    flex: 1;
    font-size: 11px;
    color: var(--muted);
  }
  .x {
    background: transparent;
    border: none;
    color: var(--muted2);
    font-size: 13px;
    line-height: 1;
    padding: 2px 4px;
  }
  .x:hover {
    background: transparent;
    color: var(--txt);
  }
  .filters {
    padding: 9px 14px;
    border-bottom: 1px solid var(--line);
  }
  .pre {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 8px;
    font-size: 12px;
    color: var(--txt2);
  }
  .list {
    flex: 1;
    overflow: auto;
    border-bottom: 1px solid var(--line);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 5px 14px;
    background: var(--raised);
    border-bottom: 1px solid var(--line);
    position: sticky;
    top: 0;
    z-index: 1;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 14px;
    height: 26px;
    font-size: 11.5px;
    border-bottom: 1px solid var(--panel2);
    cursor: pointer;
  }
  .row.tall {
    height: 42px;
  }
  .c-thumb {
    width: 64px;
    flex: none;
  }
  .row .c-thumb {
    height: 36px;
    background: var(--raised);
    overflow: hidden;
  }
  .c-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .note {
    margin-left: 8px;
    color: var(--muted);
  }
  .row:hover:not(.on) {
    background: var(--raised);
  }
  /* Level 2 of the red scale — what is retained, never a full fill (§7.2ter). */
  .row.on {
    background: var(--rosso-dim);
    box-shadow: inset 2px 0 0 var(--rosso);
  }
  .c-tick {
    width: 14px;
    flex: none;
  }
  .c-tick input {
    appearance: none;
    width: 12px;
    height: 12px;
    border: 1px solid var(--faint);
    background: transparent;
    display: block;
    position: relative;
  }
  .c-tick input:checked {
    background: var(--rosso);
    border-color: var(--rosso);
  }
  .c-tick input:checked::after {
    content: "";
    position: absolute;
    left: 3.5px;
    top: 0.5px;
    width: 3px;
    height: 7px;
    border: solid #fff;
    border-width: 0 1.3px 1.3px 0;
    transform: rotate(42deg);
  }
  .c-brand {
    width: 92px;
    flex: none;
    color: var(--muted);
  }
  .c-model {
    flex: 1;
    min-width: 0;
  }
  .c-brand,
  .c-model {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .c-cat {
    width: 104px;
    flex: none;
    font-size: 10px;
    color: var(--muted);
  }
  .c-year {
    width: 40px;
    flex: none;
    font-size: 10px;
    color: var(--muted);
    text-align: right;
  }
  .c-state {
    width: 74px;
    flex: none;
    display: flex;
    justify-content: flex-end;
  }
  .empty {
    padding: 18px 14px;
    color: var(--muted);
    font-size: 11px;
  }
  footer {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 14px;
  }
  .count {
    font-size: 11px;
  }
  .clear {
    background: transparent;
    border: none;
    color: var(--muted);
    font-size: 11px;
  }
  .clear:hover {
    background: transparent;
    color: var(--txt);
  }
  .sp {
    flex: 1;
  }
  /* Level 3 — active but secondary: this confirms a selection, it does not
     start the session. */
  .go:not(:disabled) {
    color: var(--rosso-bright);
    border-color: var(--rosso-border);
    background: var(--rosso-dim);
  }
</style>
