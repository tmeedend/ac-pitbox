<script lang="ts">
  // A discipline's car in outline (CHAMP§14.1bis): it says « single-seater »
  // or « saloon » faster than a name does. Drawn in the line colour of the
  // tile's text, never filled.
  import type { Shape } from "$lib/championship/wizard";

  let { shape }: { shape: Shape } = $props();

  const BODY: Record<Shape, string> = {
    open_wheel: "M4 34 H20 M14 30 L18 26 L40 24 L52 18 L62 18 L66 22 L84 22 L86 16 L104 14 L106 28 M100 12 H114 V26",
    saloon: "M8 32 V24 Q10 20 20 19 L36 18 L48 9 H78 L92 18 L108 20 Q114 22 114 32 M50 11 L44 18 H86 L76 11 Z",
    gt: "M6 32 V26 Q8 22 22 20 L50 12 Q66 9 80 14 L104 20 Q114 22 114 30 V32 M54 13 L48 19 H86 L78 14",
    prototype: "M4 32 V26 L30 20 Q44 10 60 12 L76 14 Q86 18 100 18 L114 20 V32 M92 18 L96 8 H110 V20",
    stock_car: "M8 32 V22 L26 20 L40 10 H76 L90 20 L112 22 V32 M44 12 L38 20 H86 L74 12",
    kart: "M10 34 H100 M50 34 V22 Q52 16 60 18 L64 34 M36 34 L42 22",
  };
  const WHEELS: Record<Shape, [number, number, number][]> = {
    open_wheel: [[24, 32, 7], [94, 31, 8]],
    saloon: [[28, 32, 7], [92, 32, 7]],
    gt: [[28, 32, 7], [92, 32, 7]],
    prototype: [[26, 32, 7], [94, 32, 7]],
    stock_car: [[28, 32, 7], [94, 32, 7]],
    kart: [[20, 34, 5], [92, 34, 5]],
  };
</script>

<svg class="shape" viewBox="0 0 120 44" aria-hidden="true">
  <path d={BODY[shape]} />
  {#each WHEELS[shape] as [cx, cy, r] (cx)}<circle {cx} {cy} {r} />{/each}
  {#if shape === "kart"}<circle cx="58" cy="12" r="5" />{/if}
</svg>

<style>
  .shape {
    width: 100%;
    height: 44px;
    fill: none;
    stroke: var(--txt2);
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
