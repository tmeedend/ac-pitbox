// Where the car or the track goes in the scene, and its description with it
// (REFONTE§7.2): in the room left by what is laid over the scene — the
// identity, the grid of skins, the controls. In pixels before the interface's
// zoom.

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

export interface Layout {
  picture: Rect;
  words: Rect;
  /** The description is at the left of the picture, else centred under it. */
  beside: boolean;
  /** How many lines of it hold: all of it up to `whole`, and past that
   * `lines`, with "Read more" under them. */
  whole: number;
  lines: number;
}

/** A line of the description, and what goes with a text: the space over it and
 * the line of "Read more". */
const LINE = 20.15;
const AROUND = 36;
/** Up to this many characters, a description is a caption: beside the picture
 * it would leave a hole under itself. */
const CAPTION = 200;
/** Under a picture, a longer block no longer reads as its caption. */
const MOST_UNDER = 6;

/** From this width the scene may hold a column of text. */
const ROOMY = 1030;

/** How much smaller a picture may be to stand at mid-height rather than low
 * under the name, where it looks fallen (reported on screen). */
const FOR_MIDDLE = 0.9;
/** And to stand in the middle of the scene rather than of the room left, or
 * to have its description beside it. */
const FOR_LAYOUT = 0.8;

/** How high the picture gets in a rectangle. */
export function pictureHeight(r: Rect, content: Content): number {
  return Math.min(Math.min(r.right - r.left, content.widest) / content.ratio, r.bottom - r.top - content.under);
}

/**
 * The part of `within` clear of every `taken` rectangle where the picture is
 * the largest; among those nearly as good, the one closest to mid-height, then
 * the widest. `centred`: only those as wide on each side of the middle.
 *
 * Every edge of such a rectangle is an edge of the scene or of a block, and
 * there are four blocks: trying them all is a few hundred cases.
 */
export function freeArea(within: Rect, taken: Rect[], content: Content, centred = false): Rect | null {
  const found: { r: Rect; size: number; off: number }[] = [];
  const middle = { x: (within.left + within.right) / 2, y: (within.top + within.bottom) / 2 };
  for (const left of [within.left, ...taken.map((t) => t.right)]) {
    for (const top of [within.top, ...taken.map((t) => t.bottom)]) {
      for (const right of [within.right, ...taken.map((t) => t.left)]) {
        for (const bottom of [within.bottom, ...taken.map((t) => t.top)]) {
          if (left < within.left || top < within.top || right > within.right || bottom > within.bottom) continue;
          if (taken.some((t) => t.left < right && t.right > left && t.top < bottom && t.bottom > top)) continue;
          const half = Math.min(middle.x - left, right - middle.x);
          const r = centred ? { left: middle.x - half, top, right: middle.x + half, bottom } : { left, top, right, bottom };
          const size = pictureHeight(r, content);
          if (size > 0) found.push({ r, size, off: Math.abs((top + bottom) / 2 - middle.y) });
        }
      }
    }
  }
  const enough = FOR_MIDDLE * Math.max(...found.map((f) => f.size));
  const best = found
    .filter((f) => f.size >= enough)
    .sort((a, b) => a.off - b.off || b.size - a.size || b.r.right - b.r.left - (a.r.right - a.r.left))[0];
  return best?.r ?? null;
}

/** A block of this height brought to mid-height, as near as the room allows. */
function settled(room: Rect, height: number, middle: number): Rect {
  const h = Math.min(room.bottom - room.top, height);
  const top = Math.min(Math.max(middle - h / 2, room.top), room.bottom - h);
  return { ...room, top, bottom: top + h };
}

/**
 * The layout of a scene: the picture in the middle and its description under
 * it, or, where there is the width for it, the description at the left, under
 * the identity, and the picture beside.
 *
 * `framed`: the picture has an edge one sees, where a car in 3D stands in the
 * whole scene. `text` is the description's length; `column`, the place it would have at the
 * left.
 */
export function sceneLayout(
  within: Rect,
  taken: Rect[],
  picture: Omit<Content, "under"> & { framed: boolean },
  text: number,
  column: Rect,
): Layout {
  const mid = (within.top + within.bottom) / 2;
  const alone = { ...picture, under: 0 };
  const roomy = within.right - within.left >= ROOMY;
  const least = roomy ? 3 : 2;
  const linesIn = (r: Rect) => Math.ceil(text / Math.min(75, (r.right - r.left) / 7));
  const caption = { ...picture, under: text ? AROUND + LINE * Math.min(least, linesIn(within)) : 0 };
  const size = (r: Rect | null, content: Content) => (r ? pictureHeight(r, content) : 0);

  const largest = freeArea(within, taken, caption);
  const middle = freeArea(within, taken, caption, true);
  const centred = size(middle, caption) >= FOR_LAYOUT * size(largest, caption) ? middle : largest;

  if (roomy && text > CAPTION) {
    const beside = freeArea(within, [...taken, column], alone);
    if (beside && size(beside, alone) >= FOR_LAYOUT * size(centred, caption)) {
      const at = settled(beside, pictureHeight(beside, alone), mid);
      // No lower than the picture: past it, the text is the longer of the two.
      const words = picture.framed ? { ...column, bottom: Math.min(column.bottom, at.bottom) } : column;
      const height = words.bottom - words.top;
      const lines = Math.floor((height - AROUND) / LINE);
      if (lines >= 4) return { picture: at, words, beside: true, whole: Math.floor(height / LINE), lines };
    }
  }

  const room = centred ?? within;
  // The height the picture does not use goes to the text.
  const spare = room.bottom - room.top - pictureHeight(room, alone) - AROUND;
  const lines = Math.max(least, Math.min(MOST_UNDER, Math.floor(spare / LINE)));
  const under = text ? AROUND + LINE * Math.min(lines, linesIn(room)) : 0;
  const both = settled(room, pictureHeight(room, { ...picture, under }) + under, mid);
  const edge = both.bottom - under;
  return { picture: { ...both, bottom: edge }, words: { ...both, top: edge }, beside: false, whole: lines + 1, lines };
}
