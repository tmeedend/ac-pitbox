/** The ids from `anchor` to `id`, both included, in the order displayed: what
 * Shift+click selects. `null` when either is not displayed. */
export function idsBetween(ids: readonly string[], anchor: string | null, id: string): string[] | null {
  const from = anchor === null ? -1 : ids.indexOf(anchor);
  const to = ids.indexOf(id);
  if (from < 0 || to < 0) return null;
  return ids.slice(Math.min(from, to), Math.max(from, to) + 1);
}
