<script lang="ts">
  // The engine curve on its two axes (§6), as Content Manager draws it: torque
  // on the left in yellow, power on the right in red, revs along the bottom.
  // The plot is as wide as the box it is given and of the height asked for:
  // the drawing follows the box in CSS pixels, so the ticks keep their size
  // instead of growing or shrinking with a stretched picture.
  import { curvePath, niceMax, type Curve } from "$lib/detail/curve";
  import { formatNumber } from "$lib/detail/techSheet";
  import { i18n, t } from "$lib/i18n/index.svelte";

  interface Props {
    power: Curve;
    torque: Curve;
    /** Height of the plot, without its axes. */
    height?: number;
  }
  let { power, torque, height = 150 }: Props = $props();

  // Around the plot: the figures of each axis, its unit above them, the revs.
  const L = 34;
  const R = 34;
  const T = 18;
  const B = 16;
  /** The box's width, measured; a sensible one until it is. */
  let boxWidth = $state(0);
  const PLOT_W = $derived(Math.max(80, (boxWidth || 256) - L - R));
  const W = $derived(L + PLOT_W + R);
  const H = $derived(T + height + B);

  const xMax = $derived(niceMax(Math.max(...power.map((p) => p[0]), ...torque.map((p) => p[0]), 1)));
  const pMax = $derived(niceMax(Math.max(...power.map((p) => p[1]), 1)));
  const tMax = $derived(niceMax(Math.max(...torque.map((p) => p[1]), 1)));

  const box = $derived({ left: L, bottom: T + height, width: PLOT_W, height });
  const powerPath = $derived(curvePath(power, { x: xMax, y: pMax }, box));
  const torquePath = $derived(curvePath(torque, { x: xMax, y: tMax }, box));

  const fracs = [0, 0.5, 1];
  const yAt = (f: number) => T + height - f * height;
  const figure = (v: number) => formatNumber(v, i18n.locale, 0);
</script>

<div bind:clientWidth={boxWidth}>
  <svg viewBox="0 0 {W} {H}">
    {#each fracs as f (f)}
      <line x1={L} y1={yAt(f)} x2={L + PLOT_W} y2={yAt(f)} class="grid" />
      <text x={L - 5} y={yAt(f) + 3} class="tor" text-anchor="end">{figure(f * tMax)}</text>
      <text x={L + PLOT_W + 5} y={yAt(f) + 3} class="pow">{figure(f * pMax)}</text>
    {/each}
    <text x={L - 5} y="8" class="tor" text-anchor="end">Nm</text>
    <text x={L + PLOT_W + 5} y="8" class="pow">bhp</text>
    <text x={L} y={H - 4} class="rpm">0</text>
    <text x={L + PLOT_W / 2} y={H - 4} class="rpm" text-anchor="middle">{figure(xMax / 2)}</text>
    <text x={W} y={H - 4} class="rpm" text-anchor="end">{t("techsheet.rpm", { n: figure(xMax) })}</text>

    <path d={torquePath} class="torque" />
    <path d={powerPath} class="power" />
  </svg>
</div>

<style>
  /* Takes the width it is given, and never asks for any. */
  div {
    width: 100%;
    contain: inline-size;
  }
  svg {
    width: 100%;
    height: auto;
    display: block;
    fill: none;
  }
  .grid {
    stroke: var(--line);
    stroke-width: 1;
  }
  .power {
    stroke: var(--rosso-bright);
    stroke-width: 2;
  }
  .torque {
    stroke: var(--yellow);
    stroke-width: 2;
  }
  text {
    font-size: 9.5px;
    font-family: var(--mono);
  }
  .tor {
    fill: var(--yellow);
  }
  .pow {
    fill: var(--rosso-bright);
  }
  .rpm {
    fill: var(--muted);
  }
</style>
