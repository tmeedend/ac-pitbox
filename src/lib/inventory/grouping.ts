// The order of the add-ons screen (§7bis), rows and groups alike.
import type { InventoryRow } from "./inventory";

export type SortBy = "name" | "size" | "import";
type Sortable = Pick<InventoryRow, "size_bytes" | "imported_at">;

export function sortRows<T extends Sortable>(rows: T[], by: SortBy, nameOf: (row: T) => string): T[] {
  // Parsed: the offset written with the date changes with the season.
  const at = (r: T) => Date.parse(r.imported_at) || 0;
  const byName = (a: T, b: T) => nameOf(a).localeCompare(nameOf(b), undefined, { sensitivity: "base" });
  return [...rows].sort(
    (a, b) => (by === "size" ? b.size_bytes - a.size_bytes : by === "import" ? at(b) - at(a) : 0) || byName(a, b),
  );
}

export interface RowGroup<T> {
  key: string;
  rows: T[];
  size: number;
}

/** Groups `sorted` (from [`sortRows`], same `by`): the heaviest group first by
 * size, the one with the latest import first by date, A to Z by name. */
export function groupRows<T extends Sortable>(sorted: T[], by: SortBy, keyOf: (row: T) => string): RowGroup<T>[] {
  const map = new Map<string, RowGroup<T>>();
  for (const r of sorted) {
    const key = keyOf(r);
    let group = map.get(key);
    if (!group) map.set(key, (group = { key, rows: [], size: 0 }));
    group.rows.push(r);
    group.size += r.size_bytes;
  }
  const groups = [...map.values()];
  // By date there is nothing to sort: the first row met is the latest one.
  if (by === "size") groups.sort((a, b) => b.size - a.size || a.key.localeCompare(b.key));
  else if (by === "name") groups.sort((a, b) => a.key.localeCompare(b.key));
  return groups;
}
