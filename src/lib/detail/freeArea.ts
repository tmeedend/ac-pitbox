// Where the car or the track goes in the scene (REFONTE§7.2): the room left
// by what is laid over it — the identity, the grid of skins, the controls.

export interface Rect {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

/** What goes in the room: a picture of this ratio, no wider than `widest`,
 * over a text `under` high. */
export interface Content {
  ratio: number;
  widest: number;
  under: number;
}

/** How high the picture gets in a rectangle. */
export function pictureHeight(r: Rect, content: Content): number {
  return Math.min(Math.min(r.right - r.left, content.widest) / content.ratio, r.bottom - r.top - content.under);
}

/** How much smaller a picture may be to stand at mid-height rather than low
 * under the name, where it looks fallen (reported on screen). */
const CENTRED_FROM = 0.9;

/**
 * The part of `within` clear of every `taken` rectangle where the picture is
 * the largest; among those nearly as good, the one closest to mid-height, then
 * the widest.
 *
 * Every edge of such a rectangle is an edge of the scene or of a block, and
 * there are three blocks: trying them all is a few hundred cases.
 */
export function freeArea(within: Rect, taken: Rect[], content: Content): Rect {
  const found: { r: Rect; size: number; off: number }[] = [];
  const middle = (within.top + within.bottom) / 2;
  for (const left of [within.left, ...taken.map((t) => t.right)]) {
    for (const top of [within.top, ...taken.map((t) => t.bottom)]) {
      for (const right of [within.right, ...taken.map((t) => t.left)]) {
        for (const bottom of [within.bottom, ...taken.map((t) => t.top)]) {
          if (left < within.left || top < within.top || right > within.right || bottom > within.bottom) continue;
          if (taken.some((t) => t.left < right && t.right > left && t.top < bottom && t.bottom > top)) continue;
          const r = { left, top, right, bottom };
          const size = pictureHeight(r, content);
          if (size <= 0) continue;
          found.push({ r, size, off: Math.abs((top + bottom) / 2 - middle) });
        }
      }
    }
  }
  const enough = CENTRED_FROM * Math.max(...found.map((f) => f.size));
  const best = found
    .filter((f) => f.size >= enough)
    .sort((a, b) => a.off - b.off || b.size - a.size || b.r.right - b.r.left - (a.r.right - a.r.left))[0];
  return best?.r ?? within;
}
