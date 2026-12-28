<script lang="ts">
  // The liveries of a car or the layouts of a track, at the right of the scene
  // (REFONTE§7.3): a grid of thumbnails that scrolls on its own, under the name
  // of the one pointed at — the active one otherwise — and how many there are.
  //
  // The arrows of the keyboard and the gamepad move the cursor from one to the
  // next, as everywhere in a sheet (`library/sheetNav`); Enter chooses.
  //
  // It shows as many rows as the caller's `--rows` and the height allow. When
  // some are left out, "See all" unfolds it over the scene, with every item.
  //
  // The caller hides it when there is nothing to choose (one item or none).
  import { tick } from "svelte";
  import { t } from "$lib/i18n/index.svelte";

  export interface GridItem {
    id: string;
    name: string;
    /** Written under the thumbnail, which is then an outline shown whole: two
     * layouts can look alike. A livery's photo fills its cell. */
    under?: string;
    image: string | null;
    /** Origin badge: this entry is brought by a layer (REFONTE§7.7). */
    origin?: { label: string; title: string } | null;
    /** A small mark, with what it means as its tooltip (the livery of the
     * grid thumbnails). */
    mark?: string | null;
  }

  interface Props {
    /** Names the grid for screen readers ("Skins", "Layouts"). */
    label: string;
    /** "8 skins". */
    total: string;
    items: GridItem[];
    index: number;
    onpick: (index: number) => void;
    /** Tooltip of a thumbnail. */
    itemTitle: string;
    /** Right click on a thumbnail, for a menu of what else it can be. */
    oncontext?: (index: number, e: MouseEvent) => void;
  }
  let { label, total, items, index, onpick, itemTitle, oncontext }: Props = $props();

  let list = $state<HTMLDivElement | null>(null);
  let pointed = $state<number | null>(null);
  /** Some items are out of view. */
  let more = $state(false);
  let open = $state(false);
  const named = $derived(items[pointed ?? index] ?? items[index]);

  $effect(() => {
    void items.length;
    const el = list;
    if (!el) return;
    const measure = () => (more = el.scrollHeight > el.clientHeight + 1);
    measure();
    const watch = new ResizeObserver(measure);
    watch.observe(el);
    return () => watch.disconnect();
  });

  /** Unfolds the grid over the scene, or folds it back; the focus stays on
   * the item chosen, which both show. */
  async function unfold(whole: boolean) {
    open = whole;
    await tick();
    reveal(index);
    (list?.children[index] as HTMLElement | undefined)?.focus({ preventScroll: true });
  }
  /** Chosen from the whole list, which hides the car: it leaves, to show it. */
  function pick(i: number) {
    onpick(i);
    if (open) void unfold(false);
  }

  /** By hand on `scrollTop`: `scrollIntoView` would also scroll the page and,
   * past it, <html> (frontend.md). */
  function reveal(i: number) {
    const cell = list?.children[i] as HTMLElement | undefined;
    if (!list || !cell) return;
    const margin = 12;
    list.scrollTop = Math.min(
      Math.max(list.scrollTop, cell.offsetTop + cell.offsetHeight + margin - list.clientHeight),
      cell.offsetTop - margin,
    );
  }
  $effect(() => {
    const i = index;
    void items.length;
    void tick().then(() => reveal(i));
  });
</script>

<!-- On the document: that is where the gamepad's Cancel sends its Escape. -->
<svelte:document onkeydown={(e) => open && e.key === "Escape" && void unfold(false)} />

<div class="sel-grid" class:open data-gp-overlay={open ? "" : undefined}>
  <div class="head">
    <span class="name" title={named?.name}>{named?.name ?? ""}</span>
    {#if open || !more}<span class="total">{total}</span>{/if}
    {#if open}
      <button class="close" type="button" onclick={() => unfold(false)} title={t("common.close")} aria-label={t("common.close")}
        >×</button
      >
    {/if}
  </div>
  <div class="cells" bind:this={list} role="listbox" aria-label={label}>
    {#each items as it, i (it.id)}
      <button
        type="button"
        class="cell"
        class:active={i === index}
        class:outline={it.under}
        role="option"
        aria-selected={i === index}
        tabindex={i === index ? 0 : -1}
        title={it.mark ? `${it.name}\n${itemTitle}\n${it.mark}` : `${it.name}\n${itemTitle}`}
        onclick={() => pick(i)}
        onmouseenter={() => (pointed = i)}
        onmouseleave={() => (pointed = null)}
        onfocus={() => (pointed = i)}
        onblur={() => (pointed = null)}
        oncontextmenu={oncontext
          ? (e) => {
              e.preventDefault();
              oncontext(i, e);
            }
          : undefined}
      >
        {#if it.image}<img src={it.image} alt={it.name} loading="lazy" />{:else}<span class="noimg">▦</span>{/if}
        {#if it.under}<span class="under">{it.under}</span>{/if}
        {#if it.origin}<span class="from mono" title={it.origin.title}>{it.origin.label}</span>{/if}
        {#if it.mark}
          <span class="mark" title={it.mark} aria-label={it.mark}>
            <svg viewBox="0 0 12 12" aria-hidden="true">
              <rect x="1" y="1" width="4" height="4" />
              <rect x="7" y="1" width="4" height="4" />
              <rect x="1" y="7" width="4" height="4" />
              <rect x="7" y="7" width="4" height="4" />
            </svg>
          </span>
        {/if}
      </button>
    {/each}
  </div>
  {#if more && !open}
    <button class="all" type="button" onclick={() => unfold(true)}
      >{t("detail.seeAll", { count: items.length })}</button
    >
  {/if}
</div>

<style>
  .sel-grid {
    display: flex;
    flex-direction: column;
    max-height: 100%;
  }
  /* Over the scene, from the corner it was in. */
  .sel-grid.open {
    position: absolute;
    z-index: 6;
    top: 0;
    right: 0;
    width: min(760px, 100cqw - 48px);
    padding: 12px 16px 16px;
    background: var(--panel);
    border: 1px solid var(--line);
  }
  .head {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    padding-bottom: 8px;
    font-size: 12px;
    text-shadow: 0 1px 3px rgb(0 0 0 / 70%);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .total {
    flex: none;
    color: var(--txt2);
  }
  .cells {
    position: relative;
    min-height: 0;
    display: grid;
    grid-template-columns: repeat(var(--columns, 2), minmax(0, 1fr));
    /* Rows as tall as their cells' ratio asks: stretched to the height left,
       they were crushed when the thumbnails had no picture to hold them. */
    grid-auto-rows: max-content;
    gap: 8px;
    scrollbar-gutter: stable;
    /* A cell and its gap, `--rows` times, less the last gap: beside the
       scrollbar, a skin's cell is 54 px high and a layout's, which carries its
       name, 77. */
    max-height: calc(var(--rows, 99) * var(--row, 62px) - 8px);
    overflow-y: auto;
  }
  .cells:has(.outline) {
    --row: 85px;
  }
  /* One column is wider than each of two. */
  @container detail (max-width: 620px) {
    .cells {
      --row: 66px;
    }
    .cells:has(.outline) {
      --row: 91px;
    }
  }
  .open .cells {
    grid-template-columns: repeat(auto-fill, minmax(116px, 1fr));
    max-height: none;
  }
  .all {
    flex: none;
    margin-top: 8px;
    padding: 5px 8px;
    background: rgb(6 6 9 / 82%);
    border: 1px solid var(--line);
    color: var(--txt);
    font-size: 12px;
  }
  .all:hover {
    background: var(--raised);
  }
  .close {
    padding: 0 6px;
    background: none;
    color: var(--muted);
    font-size: 18px;
    line-height: 1;
  }
  .close:hover {
    color: var(--txt);
  }
  .cell {
    position: relative;
    aspect-ratio: 16 / 9;
    padding: 0;
    background: var(--bg);
    border: 1px solid var(--line);
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
  }
  .cell.outline {
    aspect-ratio: 5 / 4;
    flex-direction: column;
  }
  .cell:hover {
    border-color: var(--muted2);
  }
  /* The session's frame, as a layer over the thumbnail: an outline or a
     border on the button is painted under the picture that fills it. */
  .cell.active::after {
    content: "";
    position: absolute;
    inset: 0;
    border: 2px solid var(--rosso);
    pointer-events: none;
  }
  .cell img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .outline img {
    flex: 1;
    min-height: 0;
    object-fit: contain;
    padding: 6px 6px 0;
  }
  .under {
    width: 100%;
    padding: 2px 6px 5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--txt);
    font-size: 11px;
    text-align: left;
  }
  .noimg {
    color: var(--faint);
    font-size: 16px;
  }
  .outline .noimg {
    margin: auto;
  }
  /* The blue of the mod's own files (§7.2ter): it informs, it does not warn. */
  .from {
    position: absolute;
    top: 3px;
    right: 3px;
    background: var(--blue-dim);
    border: 1px solid var(--blue-border);
    color: var(--blue);
    font-size: 7px;
    padding: 0 3px;
  }
  /* The thumbnails' livery: a little grid, as the library's grid view. */
  .mark {
    position: absolute;
    top: 3px;
    left: 3px;
    display: flex;
    padding: 2px;
    background: rgba(6, 6, 9, 0.82);
    border: 1px solid var(--muted2);
  }
  .mark svg {
    width: 9px;
    height: 9px;
    fill: var(--txt);
  }
</style>
