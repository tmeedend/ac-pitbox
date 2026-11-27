// Where the YouTube mini-player sits on the screen (§16.11) — pure, in CSS
// pixels (already divided by the zoom: see `zoomFactor`).
//
// The player can be dragged away from its place in the corner, over which it
// covered what was underneath. A free position anywhere would be fiddly to
// keep tidy, so a drop near an edge sticks to it — a magnet — and a drop back
// in the corner where it starts is its place again (`null`), where the stack
// of notifications sits above it.
//
// A place is kept by the edges it is nearest to, not as an absolute point: a
// player stuck to the right edge stays stuck to it when the window grows.

/** Distance to an edge, CSS px, under which a drop sticks to it. */
export const SNAP = 40;
/** Distance to the edge of a stuck player: the stack's own margin. */
export const MARGIN = 22;

export interface Place {
  x: "left" | "right";
  /** CSS px from that edge. */
  dx: number;
  y: "top" | "bottom";
  dy: number;
}

export interface Box {
  left: number;
  top: number;
  width: number;
  height: number;
}

/** Keeps a box inside the viewport. */
export function clampBox(b: Box, vw: number, vh: number): Box {
  return {
    ...b,
    left: Math.min(Math.max(0, b.left), Math.max(0, vw - b.width)),
    top: Math.min(Math.max(0, b.top), Math.max(0, vh - b.height)),
  };
}

/** Where a drop leaves the player: kept on screen, stuck to an edge near
 * enough, by the edges it is nearest to — or `null`, its place in the
 * corner, when it ends stuck to the bottom and right edges. */
export function placeAfterDrop(drop: Box, vw: number, vh: number): Place | null {
  const b = clampBox(drop, vw, vh);
  const left = b.left;
  const right = vw - b.left - b.width;
  const top = b.top;
  const bottom = vh - b.top - b.height;
  const stick = (d: number) => (d < SNAP ? MARGIN : Math.round(d));
  const x = left + b.width / 2 < vw / 2 ? "left" : "right";
  const y = top + b.height / 2 < vh / 2 ? "top" : "bottom";
  const dx = stick(x === "left" ? left : right);
  const dy = stick(y === "top" ? top : bottom);
  if (x === "right" && y === "bottom" && dx === MARGIN && dy === MARGIN) return null;
  return { x, dx, y, dy };
}

/** The place as `style` declarations. */
export function placeStyle(p: Place): string {
  return `${p.x}: ${p.dx}px; ${p.y}: ${p.dy}px;`;
}

/** A place read back from `ui_prefs.json`; `null` for anything else. */
export function parsePlace(raw: string | null): Place | null {
  if (!raw) return null;
  try {
    const p = JSON.parse(raw) as Partial<Place>;
    const ok =
      (p.x === "left" || p.x === "right") &&
      (p.y === "top" || p.y === "bottom") &&
      Number.isFinite(p.dx) &&
      Number.isFinite(p.dy) &&
      (p.dx as number) >= 0 &&
      (p.dy as number) >= 0;
    return ok ? { x: p.x!, dx: p.dx!, y: p.y!, dy: p.dy! } : null;
  } catch {
    return null;
  }
}
