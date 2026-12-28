// The geometry of an engine curve: where its axes end, its points as an SVG
// path.

export type Curve = [number, number][];

/** Where an axis may end: close enough to each other for the curve to fill its
 * box, and each with a round half, which is the middle tick. */
const ENDS = [1, 1.2, 1.6, 2, 2.4, 3, 4, 5, 6, 8, 10];

/** The round number above a maximum: where an axis ends. */
export function niceMax(v: number): number {
  if (v <= 0) return 1;
  const e = Math.floor(Math.log10(v));
  return Math.round((ENDS.find((n) => v / 10 ** e <= n) ?? 10) * 10 ** e);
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

/** What the curve reads at `x`, between its points; `null` past its ends,
 * where nothing was measured. */
export function valueAt(points: Curve, x: number): number | null {
  const i = points.findIndex((p) => p[0] >= x);
  if (i < 0) return null;
  const [bx, by] = points[i];
  if (bx === x) return by;
  if (i === 0) return null;
  const [ax, ay] = points[i - 1];
  return ay + ((x - ax) / (bx - ax)) * (by - ay);
}
