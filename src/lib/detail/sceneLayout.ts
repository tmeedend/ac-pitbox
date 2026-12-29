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

/** `framed`: the picture has an edge one sees, where a car in 3D stands in the
 * whole scene. */
export type Picture = Omit<Content, "under"> & { framed: boolean };

export interface Layout {
  picture: Rect;
  words: Rect;
  /** The description is at the left of the picture, else centred under it. */
  beside: boolean;
  /** How many lines of it hold: all of it up to `whole`, and past that
   * `lines`, with "Read more" under them. */
  whole: number;
  lines: number;
  /** The height nothing here needs: a scene shorter by as much shows the same,
   * the controls level with the bottom of the picture. */
  slack: number;
}

/** A line of the description, and what goes with a text: the space over it and
 * the line of "Read more". */
const LINE = 20.15;
const AROUND = 36;
/** The width of a character in the column at the left, on the wide side: a
 * scene a line too high is better than a text cut for a line. */
const CHARACTER = 8;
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

/** A room carried on down to what is under it. */
function toBottom(room: Rect | null, within: Rect, taken: Rect[]): Rect | null {
  if (!room) return null;
  const under = taken.filter((t) => t.left < room.right && t.right > room.left && t.top >= room.bottom);
  return { ...room, bottom: Math.min(within.bottom, ...under.map((t) => t.top)) };
}

/** The height a whole text takes in the column, blank lines included. */
function wholeText(text: string, width: number): number {
  const perLine = width / CHARACTER;
  return LINE * text.split("\n").reduce((n, p) => n + Math.max(1, Math.ceil(p.length / perLine)), 0);
}

/**
 * The layout of a scene: the picture in the middle and its description under
 * it, or, where there is the width for it, the description at the left, under
 * the identity, and the picture beside.
 *
 * `text` is the description; `column`, the place it would have at the left.
 */
export function sceneLayout(
  within: Rect,
  taken: Rect[],
  picture: Picture,
  text: string,
  column: Rect,
): Layout {
  const mid = (within.top + within.bottom) / 2;
  const alone = { ...picture, under: 0 };
  const roomy = within.right - within.left >= ROOMY;
  const least = roomy ? 3 : 2;
  const linesIn = (r: Rect) => Math.ceil(text.length / Math.min(75, (r.right - r.left) / 7));
  const caption = { ...picture, under: text ? AROUND + LINE * Math.min(least, linesIn(within)) : 0 };
  const size = (r: Rect | null, content: Content) => (r ? pictureHeight(r, content) : 0);

  const largest = freeArea(within, taken, caption);
  const middle = freeArea(within, taken, caption, true);
  const centred = size(middle, caption) >= FOR_LAYOUT * size(largest, caption) ? middle : largest;

  if (roomy && text.length > CAPTION) {
    const beside = toBottom(freeArea(within, [...taken, column], alone), within, taken);
    if (beside && size(beside, alone) >= FOR_LAYOUT * size(centred, caption)) {
      const high = pictureHeight(beside, alone);
      // A picture's edge is level with the controls; a car has none.
      const at = settled(beside, high, picture.framed ? Infinity : mid);
      const height = column.bottom - column.top;
      const lines = Math.floor((height - AROUND) / LINE);
      // Never higher than under the name, even where a short one leaves room
      // beside it: the band would move from one car to the next.
      const top = Math.max(beside.top, column.top);
      const slack = Math.min(beside.bottom - top - high, height - wholeText(text, column.right - column.left));
      if (lines >= 4)
        return {
          picture: at,
          words: column,
          beside: true,
          whole: Math.floor(height / LINE),
          lines,
          slack: Math.max(0, slack),
        };
    }
  }

  const room = centred ?? within;
  // The height the picture does not use goes to the text.
  const spare = room.bottom - room.top - pictureHeight(room, alone) - AROUND;
  const lines = Math.max(least, Math.min(MOST_UNDER, Math.floor(spare / LINE + 1e-6)));
  const under = text ? AROUND + LINE * Math.min(lines, linesIn(room)) : 0;
  const both = settled(room, pictureHeight(room, { ...picture, under }) + under, mid);
  const edge = both.bottom - under;
  return {
    picture: { ...both, bottom: edge },
    words: { ...both, top: edge },
    beside: false,
    whole: lines + 1,
    lines,
    slack: room.bottom - room.top - (both.bottom - both.top),
  };
}

/** The scene is never lower; the page scrolls instead. */
export const LEAST_HEIGHT = 380;
/** The controls at their widest, in 3D. */
const CONTROLS = 260;
/** The space around a block. */
const GAP = 24;

/** The scene as it is on screen, and the blocks laid over it. */
export interface Measured {
  width: number;
  /** The height it has now, and all there is for it. */
  drawn: number;
  full: number;
  identity: Rect | null;
  commands: Rect | null;
  grid: Rect | null;
}

const around = (r: Rect | null) =>
  r && { left: r.left - GAP, top: r.top - GAP, right: r.right + GAP, bottom: r.bottom + GAP };

/**
 * The height of the scene, no more than its content needs, and its layout at
 * that height. `reference`: the picture the height is that of, the same in 3D
 * and not, or the switch would move under the pointer.
 */
export function fitScene(
  m: Measured,
  shown: { picture: Picture; reference: Picture; text: string; has3d: boolean },
): { size: { width: number; height: number }; layout: Layout } {
  const identity = around(m.identity);
  const commands = around(m.commands);
  const grid = around(m.grid);
  /** In a scene of another height, the controls follow its bottom, and so does
   * a block that reaches it. */
  const layoutAt = (height: number, picture: Picture) => {
    const lower = height - m.drawn;
    const stretched = (r: Rect | null) => (r && r.bottom >= m.drawn - GAP ? { ...r, bottom: height } : r);
    const controls = commands && {
      ...commands,
      top: commands.top + lower,
      bottom: commands.bottom + lower,
      right: shown.has3d ? Math.max(commands.right, commands.left + CONTROLS + 2 * GAP) : commands.right,
    };
    const taken = [stretched(identity), controls, stretched(grid)]
      .filter((r) => r !== null)
      .filter((r) => r.right - r.left > 2 * GAP && r.bottom - r.top > 2 * GAP);
    const left = identity ? identity.left + GAP : GAP;
    const column = {
      left,
      top: identity ? identity.bottom : GAP,
      right: left + Math.min(460, Math.max(280, m.width * 0.24)) + GAP,
      bottom: controls ? controls.top : height - GAP,
    };
    const within = { left: GAP, top: GAP, right: m.width - GAP, bottom: height - GAP };
    return sceneLayout(within, taken, picture, shown.text, column);
  };
  const height = Math.max(LEAST_HEIGHT, Math.ceil(m.full - layoutAt(m.full, shown.reference).slack));
  return { size: { width: m.width, height }, layout: layoutAt(height, shown.picture) };
}
