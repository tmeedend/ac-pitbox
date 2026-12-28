// The points of an engine curve as an SVG path, shared by the curve with its
// axes and its thumbnail in the band (REFONTE§7.2).

export type Curve = [number, number][];

/** The round number above a maximum: where an axis ends. */
export function niceMax(v: number): number {
  if (v <= 0) return 1;
  const e = Math.floor(Math.log10(v));
  const f = v / 10 ** e;
  const nf = f <= 1 ? 1 : f <= 2 ? 2 : f <= 5 ? 5 : 10;
  return nf * 10 ** e;
}

/** `points` in a box whose lower left corner is (`left`, `bottom`), each axis
 * scaled to its maximum. */
export function curvePath(
  points: Curve,
  max: { x: number; y: number },
  box: { left: number; bottom: number; width: number; height: number },
): string {
  if (points.length < 2) return "";
  return points
    .map(([x, y], i) => {
      const px = box.left + (x / max.x) * box.width;
      const py = box.bottom - (y / max.y) * box.height;
      return `${i ? "L" : "M"}${px.toFixed(1)},${py.toFixed(1)}`;
    })
    .join(" ");
}
