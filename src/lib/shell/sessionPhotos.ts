// The track and car photos of the session column share the height its other
// lines leave (SPEC SESSION§1).

/** Under this height a photo is a strip nobody can read: it becomes the
 * backdrop of its block instead. */
export const PHOTO_MIN = 64;

/**
 * What the two photos become with `free` pixels between them. `wasLow` is the
 * current layout: the two differ by a few pixels of margin, and without a gap
 * between the two thresholds a height in between would flicker.
 */
export function photoLayout(free: number, wasLow: boolean): { low: boolean; height: number } {
  // 2 px: the frame, and the rounding of a zoomed interface.
  const share = Math.floor(free / 2) - 2;
  return { low: share < (wasLow ? PHOTO_MIN + 8 : PHOTO_MIN), height: Math.max(share, PHOTO_MIN) };
}
