// The two states of the opponents grid (SESSION§3.1), and the pure rules
// around them: which rows left the pool, what the pool notice says, what the
// session column flags.
//
// **AUTO**: the grid follows the pool — any change of the pool redraws it.
// **MANUAL**: the user edited a row, so the grid is theirs; a pool change then
// leaves it alone and the rows that no longer match are marked instead.
//
// State and gestures live in `opponentGrid.svelte.ts`; what is here has no
// runes, so that the rules can be tested one by one.
import type { FilterMap } from "$lib/library/filters";
import type { Opponent } from "$lib/launch/opponent";

export type GridMode = "auto" | "manual";

/** What a saved session or a per-type preset carries of the mode.
 *
 * `MANUAL` when the field is absent: a file written before the mode existed
 * holds a grid someone built, and redrawing it on the next pool change would
 * be the one thing it must never do. */
export function gridModeOf(auto: boolean | undefined): GridMode {
  return auto === true ? "auto" : "manual";
}

/** What happens to the mode. Every edit of a row takes the grid over; a draw
 * hands it back to the pool; a change of the pool alone never changes it. */
export type GridEvent = "edit" | "draw" | "poolChange";

export function modeAfter(mode: GridMode, event: GridEvent): GridMode {
  if (event === "edit") return "manual";
  if (event === "draw") return "auto";
  return mode;
}

/** What a change of the pool does to the grid. An AUTO grid is redrawn; a MANUAL
 * one is left alone (its stale rows are marked instead, `outsidePool`). An empty
 * pool draws nothing — the grid stays, and the pool notice says why. */
export function onPoolChange(mode: GridMode, poolCount: number): "redraw" | "keep" {
  return mode === "auto" && poolCount > 0 ? "redraw" : "keep";
}

/** The mode as it is written next to the pool (`grid_auto`, `gridAuto`). */
export function isAuto(mode: GridMode): boolean {
  return mode === "auto";
}

/** Indices of the rows whose car is not in the pool. Only meaningful in
 * MANUAL: in AUTO the grid is the pool's own draw. */
export function outsidePool(opponents: Opponent[], poolCarIds: Set<string>): number[] {
  const out: number[] = [];
  for (const [i, o] of opponents.entries()) if (!poolCarIds.has(o.car_id)) out.push(i);
  return out;
}

/** The grid without the rows that left the pool. */
export function withoutOutside(opponents: Opponent[], poolCarIds: Set<string>): Opponent[] {
  return opponents.filter((o) => poolCarIds.has(o.car_id));
}

/** What the pool notice of the Opponents block says, or `null` for nothing.
 *
 * A pool smaller than the grid is **not** an alert: a one-make race is the
 * point of `Same car`. Only an empty pool is, because nothing can be drawn. */
export type PoolNotice =
  | { kind: "empty" }
  | { kind: "oneMake"; count: number }
  | { kind: "thin"; pool: number };

export function poolNotice(poolCount: number, gridCount: number): PoolNotice | null {
  if (poolCount === 0) return { kind: "empty" };
  if (gridCount < 2 || poolCount >= gridCount) return null;
  return poolCount === 1 ? { kind: "oneMake", count: gridCount } : { kind: "thin", pool: poolCount };
}

/** Whether the `Opponents` entry of the session column carries the ⚠ (L5§1.3):
 * an empty pool, two drivers under one identity, or rows left outside the pool
 * of a grid the user owns. A thin pool is not one (`poolNotice`). */
export function gridAlert(input: {
  hasGrid: boolean;
  poolCount: number;
  duplicateDrivers: boolean;
  mode: GridMode;
  outsideCount: number;
}): boolean {
  if (!input.hasGrid) return false;
  return input.poolCount === 0 || input.duplicateDrivers || (input.mode === "manual" && input.outsideCount > 0);
}

/** What `Undo` brings back after the grid was redrawn: the grid, and the pool
 * that drew it. A copy, never a link: the grid takes it with `$state.snapshot`,
 * which `structuredClone` cannot replace on a reactive proxy. */
export interface GridSnapshot {
  opponents: Opponent[];
  count: number;
  mode: GridMode;
  filters: FilterMap;
  query: string;
  pinned: string[];
}
