// The list of a sheet's best times (RESULTAT§10), as pure functions: what a
// line is called, which lines a search keeps, and their order and groups.
import type { ComboTimes } from "./results";

export interface TimesGroup {
  /** The layout heading the group, `null` when there is nothing to tell apart. */
  layout: string | null;
  rows: ComboTimes[];
}

/** Layout names by track id, then by layout id. A name not known yet is said
 * by its id. */
export type LayoutNames = Record<string, Record<string, string>>;

/** What a line is about: the track (and its layout) on a car's sheet, the car
 * on a track's. */
export function timeLabel(r: ComboTimes, isCar: boolean, names: LayoutNames): { name: string; layout: string | null } {
  if (!isCar) return { name: r.car_name ?? r.car_id, layout: null };
  return { name: r.track_name ?? r.track_id, layout: layoutName(r, names) };
}

function layoutName(r: ComboTimes, names: LayoutNames): string | null {
  return r.track_layout ? (names[r.track_id]?.[r.track_layout] ?? r.track_layout) : null;
}

/** A car's sheet: one list, the latest driven first. A track's: by layout when
 * several were driven, the fastest first. */
export function timeGroups(rows: ComboTimes[], isCar: boolean, names: LayoutNames, query = ""): TimesGroup[] {
  const wanted = query.trim().toLowerCase();
  const kept = rows.filter((r) => {
    const { name, layout } = timeLabel(r, isCar, names);
    return `${name} ${layout ?? ""}`.toLowerCase().includes(wanted);
  });
  if (isCar) return kept.length ? [{ layout: null, rows: kept.sort((a, b) => b.last_at - a.last_at) }] : [];
  const byLayout = new Map<string, ComboTimes[]>();
  for (const r of kept) byLayout.set(r.track_layout ?? "", [...(byLayout.get(r.track_layout ?? "") ?? []), r]);
  // Several layouts driven, not several left by the search: a heading must not
  // come and go while one types.
  const several = new Set(rows.map((r) => r.track_layout ?? "")).size > 1;
  return [...byLayout.values()].map((list) => ({
    layout: several ? layoutName(list[0], names) : null,
    rows: list.sort((a, b) => (a.best_lap_ms ?? Infinity) - (b.best_lap_ms ?? Infinity)),
  }));
}
