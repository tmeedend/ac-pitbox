<script lang="ts">
  // The engine curve (§6): torque in yellow, power in red, each on its own
  // scale, as Content Manager draws it. It is read by pointing at it: a line at
  // the revs under the pointer, and what both curves say there. At rest, a few
  // faint thresholds; the figures of the axes only in the large one, where they
  // have the room to be read (asked for by the user: glued to the edges of the
  // small one, they were too small to be of use).
  //
  // The drawing follows the box in CSS pixels: a text keeps its size instead of
  // growing or shrinking with a stretched picture.
  import { curvePath, niceMax, valueAt, type Curve } from "$lib/detail/curve";
  import { fieldLabel, formatNumber } from "$lib/detail/techSheet";
  import { i18n, t } from "$lib/i18n/index.svelte";

  interface Props {
    power: Curve;
    torque: Curve;
    /** Height of the plot, without its axes. */
    height: number;
    /** The figures of the axes. */
    axes?: boolean;
    /** With no pointer on it, reads the curve at its peak of power: what the
     * keyboard and the gamepad see. */
    atPeak?: boolean;
  }
  let { power, torque, height, axes = false, atPeak = false }: Props = $props();

  // Around the plot: the figures of the axes, or what a dot at the edge needs.
  const SIDE = $derived(axes ? 44 : 5);
  const TOP = 6;
  const FOOT = $derived(axes ? 24 : 5);
  /** The box's width, measured; a sensible one until it is. */
  let boxWidth = $state(0);
  const W = $derived(boxWidth || 256);
  const plotW = $derived(Math.max(80, W - 2 * SIDE));
  const H = $derived(TOP + height + FOOT);

  const xMax = $derived(niceMax(Math.max(...power.map((p) => p[0]), ...torque.map((p) => p[0]), 1)));
  const box = $derived({ left: SIDE, bottom: TOP + height, width: plotW, height });
  const lines = $derived(
    (
      [
        ["torque", "Nm", torque],
        ["power", "bhp", power],
      ] as const
    ).map(([field, unit, points]) => ({ field, unit, points, max: niceMax(Math.max(...points.map((p) => p[1]), 1)) })),
  );

  const THRESHOLDS = [0, 0.25, 0.5, 0.75, 1];
  const xAt = (rpm: number) => SIDE + (rpm / xMax) * plotW;
  const yAt = (share: number) => TOP + height - share * height;
  const figure = (v: number) => formatNumber(v, i18n.locale, 0);

  /** Revs are read by fifties: closer, the figure flickers and says no more. */
  const STEP = 50;
  let pointed = $state<number | null>(null);
  function point(e: PointerEvent & { currentTarget: SVGSVGElement }) {
    // A share of the drawing, so the interface's zoom does not come in.
    const r = e.currentTarget.getBoundingClientRect();
    const rpm = ((((e.clientX - r.left) / r.width) * W - SIDE) / plotW) * xMax;
    const all = lines.flatMap((l) => l.points.map((p) => p[0]));
    pointed = Math.min(Math.max(...all), Math.max(Math.min(...all), Math.round(rpm / STEP) * STEP));
  }
  const peak = $derived(power.reduce((best, p) => (p[1] > best[1] ? p : best), power[0])?.[0] ?? null);
  const rpm = $derived(pointed ?? (atPeak ? peak : null));
  const read = $derived(rpm === null ? [] : lines.map((l) => ({ ...l, value: valueAt(l.points, rpm) })));
</script>

<div class="curve">
  <div class="legend">
    {#each lines as l (l.field)}<span><i class={l.field}></i>{fieldLabel(l.field)}{#if axes}&nbsp;<small>{l.unit}</small>{/if}</span>{/each}
  </div>
  <div class="plot" bind:clientWidth={boxWidth}>
    <svg viewBox="0 0 {W} {H}" role="presentation" onpointermove={point} onpointerleave={() => (pointed = null)}>
      {#each THRESHOLDS as s (s)}
        <line x1={SIDE} y1={yAt(s)} x2={SIDE + plotW} y2={yAt(s)} class="threshold" class:floor={s === 0} />
        {#if axes}
          <text x={SIDE - 8} y={yAt(s) + 4} text-anchor="end">{figure(s * lines[0].max)}</text>
          <text x={SIDE + plotW + 8} y={yAt(s) + 4}>{figure(s * lines[1].max)}</text>
        {/if}
      {/each}
      {#if axes}
        <text x={SIDE} y={H - 5}>0</text>
        <text x={SIDE + plotW / 2} y={H - 5} text-anchor="middle">{figure(xMax / 2)}</text>
        <text x={SIDE + plotW} y={H - 5} text-anchor="end">{t("techsheet.rpm", { n: figure(xMax) })}</text>
      {/if}
      {#if rpm !== null}<line x1={xAt(rpm)} y1={TOP} x2={xAt(rpm)} y2={TOP + height} class="cursor" />{/if}
      {#each lines as l (l.field)}
        <path d={curvePath(l.points, { x: xMax, y: l.max }, box)} class={l.field} />
      {/each}
      {#each read as l (l.field)}
        {#if rpm !== null && l.value !== null}
          <circle cx={xAt(rpm)} cy={yAt(l.value / l.max)} r="4" class={l.field} />
        {/if}
      {/each}
    </svg>
    {#if rpm !== null}
      <!-- On the side of the pointer where there is more room, never under it. -->
      <div
        class="reading"
        style={xAt(rpm) < W / 2 ? `left:${xAt(rpm) + 12}px` : `right:${W - xAt(rpm) + 12}px`}
      >
        <strong>{t("techsheet.rpm", { n: figure(rpm) })}</strong>
        {#each read as l (l.field)}
          {#if l.value !== null}<span><i class={l.field}></i><b>{figure(l.value)}</b> {l.unit}</span>{/if}
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  /* Takes the width it is given, and never asks for any. */
  .curve {
    width: 100%;
    contain: inline-size;
    text-align: left;
  }
  .legend {
    display: flex;
    gap: 12px;
    height: 18px;
    padding-left: 5px;
    white-space: nowrap;
    font-size: 11px;
    color: var(--txt2);
  }
  small {
    font-size: inherit;
    color: var(--muted);
  }
  /* The colour is the mark's, never the text's. */
  i {
    display: inline-block;
    width: 10px;
    height: 2px;
    margin-right: 6px;
    vertical-align: middle;
    background: var(--series);
  }
  .plot {
    position: relative;
  }
  .torque {
    --series: var(--yellow);
  }
  .power {
    --series: var(--rosso-bright);
  }
  svg {
    width: 100%;
    height: auto;
    display: block;
    fill: none;
  }
  path {
    stroke: var(--series);
    stroke-width: 2;
  }
  .threshold {
    stroke: var(--line);
    stroke-width: 1;
  }
  .floor,
  .cursor {
    stroke: var(--muted2);
  }
  circle {
    fill: var(--series);
    /* Lifts the dot off the curve it is on. */
    stroke: var(--panel2);
    stroke-width: 2;
  }
  text {
    font-size: 12px;
    font-family: var(--mono);
    fill: var(--muted);
  }
  .reading {
    position: absolute;
    top: 0;
    z-index: 5;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 6px 10px;
    background: var(--panel);
    border: 1px solid var(--line);
    box-shadow: 0 6px 18px rgb(0 0 0 / 50%);
    color: var(--txt2);
    font-size: 12px;
    line-height: 1.35;
    white-space: nowrap;
    pointer-events: none;
  }
  .reading strong {
    color: var(--muted);
    font-weight: 400;
  }
  b {
    color: var(--txt);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
</style>
