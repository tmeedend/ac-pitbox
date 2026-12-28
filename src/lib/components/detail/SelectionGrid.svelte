<script lang="ts">
  // The liveries of a car or the layouts of a track, at the right of the scene
  // (REFONTE§7.3): a grid of thumbnails that scrolls on its own, under the name
  // of the one pointed at — the active one otherwise — and how many there are.
  //
  // The arrows of the keyboard and the gamepad move the cursor from one to the
  // next, as everywhere in a sheet (`library/sheetNav`); Enter chooses.
  //
  // The caller hides it when there is nothing to choose (one item or none).
  import { tick } from "svelte";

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
  const named = $derived(items[pointed ?? index] ?? items[index]);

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

<div class="sel-grid">
  <div class="head">
    <span class="name" title={named?.name}>{named?.name ?? ""}</span>
    <span class="total">{total}</span>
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
        onclick={() => onpick(i)}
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
</div>

<style>
  .sel-grid {
    display: flex;
    flex-direction: column;
    max-height: 100%;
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
    overflow-y: auto;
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
