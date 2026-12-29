// The list of championships put in order (CHAMP§14.1). Pure, for Vitest.
import type { ListItem } from "./championship";
import { cardProblem } from "./missing";

export interface Arranged {
  /** The season in progress, in the banner: the active one last launched or
   * given a result, else the one last changed. */
  current: ListItem | null;
  /** The other active seasons. */
  others: ListItem[];
  drafts: ListItem[];
  finished: ListItem[];
}

export function arrange(list: ListItem[]): Arranged {
  // The backend gives the last changed first; the sort keeps that order.
  const active = list
    .filter((c) => c.state === "active")
    .sort((a, b) => (b.last_run_at ?? 0) - (a.last_run_at ?? 0));
  return {
    current: active[0] ?? null,
    others: active.slice(1),
    drafts: list.filter((c) => c.state === "draft"),
    finished: list.filter((c) => c.state === "finished"),
  };
}

/** What keeps a season from running, in a word; `null` when nothing does.
 * The player's own car comes first: without it, nothing else matters. */
export function seasonProblem(c: Pick<ListItem, "blocking" | "player">): string | null {
  const first = c.blocking[0];
  if (!first) return null;
  if (c.blocking.some((i) => i.code === "car_missing" && i.entry_id === c.player?.entry_id)) {
    return "championship.list.yourCarMissing";
  }
  return cardProblem(c.blocking, first.round_id ?? "");
}
