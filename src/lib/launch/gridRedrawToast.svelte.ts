// The notification that follows a redraw of the opponents grid, with its way
// back (SESSION§3.1).
//
// A module store rather than a field of `OpponentGrid`: the toast stack is
// rendered by the shell, which has no handle on the session screen's grid. The
// grid hands over what `Undo` does; the stack only shows it.

export type RedrawReason = "pool" | "redraw";

/** A redraw is not a decision waiting for an answer: the toast leaves on its
 * own, long enough to read it and reach for `Undo`. */
const TOAST_MS = 12_000;

export const redrawToast = $state<{ current: { reason: RedrawReason; undo: () => void } | null }>({ current: null });

let timer: ReturnType<typeof setTimeout> | undefined;

export function showRedrawToast(reason: RedrawReason, undo: () => void): void {
  clearTimeout(timer);
  redrawToast.current = { reason, undo };
  timer = setTimeout(dismissRedrawToast, TOAST_MS);
}

export function dismissRedrawToast(): void {
  clearTimeout(timer);
  redrawToast.current = null;
}
