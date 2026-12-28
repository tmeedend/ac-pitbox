<script lang="ts">
  // One pictogram of the tech sheet (`pictograms.ts`), at the size its parent
  // gives with `--size`. Never alone: its words are always written beside it,
  // hence hidden from a screen reader.
  interface Props {
    markup: string;
    /** The width of its grid, 48 high: the chassis is wider than it is high. */
    grid?: number;
    /** What it shows is absent: greyed and struck through. */
    off?: boolean;
  }
  let { markup, grid = 48, off = false }: Props = $props();
</script>

<svg viewBox="0 0 {grid} 48" class:off style:--grid={grid} aria-hidden="true">
  {@html markup}
  {#if off}<path class="strike" d="M4 44L44 4" />{/if}
</svg>

<style>
  svg {
    flex: none;
    display: block;
    height: var(--size, 28px);
    width: calc(var(--size, 28px) * var(--grid) / 48);
    fill: none;
    stroke: var(--txt2);
    stroke-width: 2.2;
  }
  .off :global(*) {
    stroke: var(--muted2);
    fill: none;
  }
  .off :global(text) {
    display: none;
  }
  .off .strike {
    stroke: var(--muted);
  }
</style>
