<script lang="ts">
  // The selection strip under the scene (REFONTE§7.3): the liveries of a car
  // or the layouts of a track, as one row of thumbnails that scrolls sideways,
  // with the name, "n / N" and the arrows on its right. It replaces a picker
  // card in the data column and its unfolding grid: a control that acts on
  // the picture above sits against it, and a row that scrolls in its own box
  // never widens the page, however many layouts there are.
  //
  // The caller hides it when there is nothing to choose (one item or none).
  import { tick } from "svelte";
  import { t } from "$lib/i18n/index.svelte";

  export interface StripItem {
    id: string;
    name: string;
    image: string | null;
    /** Origin badge: this entry is brought by a layer (REFONTE§7.7). */
    origin?: { label: string; title: string } | null;
    /** A small mark, with what it means as its tooltip (the livery of the
     * grid thumbnails). */
    mark?: string | null;
  }

  interface Props {
    /** Names the row for screen readers ("Skins", "Layouts"). */
    label: string;
    items: StripItem[];
    index: number;
    onpick: (index: number) => void;
    /** Tooltip of a thumbnail. */
    itemTitle: string;
    /** "contain" for a layout outline (whole shape), "cover" for a photo. */
    fit?: "cover" | "contain";
    /** Right click on a thumbnail, for a menu of what else it can be. */
    oncontext?: (index: number, e: MouseEvent) => void;
  }
  let { label, items, index, onpick, itemTitle, fit = "cover", oncontext }: Props = $props();

  let row = $state<HTMLDivElement | null>(null);

  /** Wraps around rather than stopping, like the tab strip: with two
   * liveries, a stop would leave one arrow dead half of the time. */
  function step(delta: number) {
    onpick((index + delta + items.length) % items.length);
  }

  // The active thumbnail is brought into the row's view when the arrows move
  // past its edge. By hand on `scrollLeft`: `scrollIntoView` would also scroll
  // the screen and, past it, <html> (frontend.md). `offsetLeft` and
  // `scrollLeft` are both layout lengths of the row, untouched by the UI zoom.
  $effect(() => {
    const i = index;
    const el = row;
    if (!el) return;
    void tick().then(() => {
      const cell = el.children[i] as HTMLElement | undefined;
      if (!cell) return;
      const margin = 24;
      if (cell.offsetLeft - margin < el.scrollLeft) {
        el.scrollTo({ left: cell.offsetLeft - margin, behavior: "smooth" });
      } else if (cell.offsetLeft + cell.offsetWidth + margin > el.scrollLeft + el.clientWidth) {
        el.scrollTo({ left: cell.offsetLeft + cell.offsetWidth + margin - el.clientWidth, behavior: "smooth" });
      }
    });
  });
</script>

<div class="sel-strip">
  <div class="row" bind:this={row} role="listbox" aria-label={label}>
    {#each items as it, i (it.id)}
      <button
        type="button"
        class="cell"
        class:active={i === index}
        class:contain={fit === "contain"}
        role="option"
        aria-selected={i === index}
        title={it.mark ? `${it.name}\n${itemTitle}\n${it.mark}` : `${it.name}\n${itemTitle}`}
        onclick={() => onpick(i)}
        oncontextmenu={oncontext
          ? (e) => {
              e.preventDefault();
              oncontext(i, e);
            }
          : undefined}
      >
        {#if it.image}<img src={it.image} alt={it.name} loading="lazy" />{:else}<span class="noimg">▦</span>{/if}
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
  <div class="meta">
    <span class="name" title={items[index]?.name}>{items[index]?.name ?? ""}</span>
    <span class="pos mono">{index + 1} / {items.length}</span>
    <span class="arrows">
      <button type="button" onclick={() => step(-1)} title={t("detail.pickerPrev")} aria-label={t("detail.pickerPrev")}
        >‹</button
      >
      <button type="button" onclick={() => step(1)} title={t("detail.pickerNext")} aria-label={t("detail.pickerNext")}
        >›</button
      >
    </span>
  </div>
</div>

<style>
  .sel-strip {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 10px 32px;
    min-width: 0;
  }
  /* The row takes what the name and the arrows leave, and scrolls inside it:
     this is what keeps the page itself from ever scrolling sideways. */
  .row {
    flex: 1;
    min-width: 0;
    position: relative;
    display: flex;
    gap: 6px;
    overflow-x: auto;
    overflow-y: hidden;
    /* No `scrollbar-width` here: Chromium then drops the app's
       `::-webkit-scrollbar` styling (global.css) for a white native bar. */
    padding: 2px 0 4px;
  }
  .cell {
    flex: none;
    position: relative;
    width: 96px;
    aspect-ratio: 16 / 9;
    padding: 0;
    background: var(--bg);
    border: 1px solid var(--line);
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    opacity: 0.72;
    transition: opacity 0.12s;
  }
  .cell:hover,
  .cell:focus-visible,
  .cell.active {
    opacity: 1;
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
  .cell.contain img {
    object-fit: contain;
    padding: 4px;
  }
  .noimg {
    color: var(--faint);
    font-size: 16px;
  }
  /* Same badge as the former grid: the blue of the mod's own files (§7.2ter),
     it informs, it does not warn. */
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
  .meta {
    flex: none;
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .name {
    max-width: 22ch;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12px;
    color: var(--txt);
  }
  .pos {
    color: var(--muted);
    font-size: 10.5px;
  }
  .arrows {
    display: flex;
    border: 1px solid var(--line);
  }
  .arrows button {
    background: var(--panel2);
    color: var(--muted);
    font-size: 14px;
    line-height: 1;
    padding: 5px 9px;
  }
  .arrows button:first-child {
    border-right: 1px solid var(--line);
  }
  .arrows button:hover {
    color: var(--txt);
  }
</style>
