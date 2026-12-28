<script lang="ts">
  // The picture of the scene in Image mode (REFONTE§7.2): whole, framed by a
  // hairline, as large as its box allows, with a track's layout drawn over it.
  //
  // Its box is the container it is in.
  //
  // Sized by hand rather than with `object-fit`: the frame has to hug the
  // picture, not the box it floats in.
  import { zoomFactor } from "$lib/shell/zoom.svelte";

  interface Props {
    src: string;
    alt: string;
    /** Drawn over the picture: a track's layout. */
    outline: string | null;
    /** Once it is known: `widest` is how wide it may get, in pixels of the
     * window. */
    onsize: (of: { ratio: number; widest: number }) => void;
  }
  let { src, alt, outline, onsize }: Props = $props();

  /** How far a picture is enlarged, in pixels of the window before the
   * interface's zoom. A track's preview is 355 px wide: at three times it is
   * soft but reads, and fills the scene of a full-HD window; past that it is
   * only a blur. A car's, 1022 px wide, never gets there. */
  const MAX_ENLARGE = 3;
  let size = $state<{ w: number; h: number } | null>(null);
  const widest = $derived(size ? (size.w * MAX_ENLARGE) / zoomFactor() : 0);
</script>

<div class="frame" class:ready={size} style:--ratio={size ? size.w / size.h : 1} style:--widest="{widest}px">
  <img
    {src}
    {alt}
    onload={(e) => {
      const { naturalWidth, naturalHeight } = e.currentTarget as HTMLImageElement;
      size = { w: naturalWidth || 1, h: naturalHeight || 1 };
      onsize({ ratio: size.w / size.h, widest: size.w * MAX_ENLARGE });
    }}
  />
  {#if outline}<img class="outline" src={outline} alt="" />{/if}
</div>

<style>
  .frame {
    position: relative;
    flex: none;
    width: min(100cqw, 100cqh * var(--ratio), var(--widest));
    aspect-ratio: var(--ratio);
    visibility: hidden;
  }
  .frame.ready {
    visibility: visible;
  }
  .frame::after {
    content: "";
    position: absolute;
    inset: 0;
    border: 1px solid rgb(255 255 255 / 16%);
    pointer-events: none;
  }
  img {
    display: block;
    width: 100%;
    height: 100%;
  }
  /* The shadow keeps the white line readable over a white sky. */
  .outline {
    position: absolute;
    inset: 0;
    object-fit: contain;
    padding: 5%;
    filter: drop-shadow(0 0 3px rgb(0 0 0 / 70%));
  }
</style>
