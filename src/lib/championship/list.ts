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

/** What keeps a season from running, in a word; `null` when nothing does. A
 * season under way answers for its next round alone, the one it is shown on.
 * The player's own car comes first: without it, nothing else matters. */
export function seasonProblem(c: Pick<ListItem, "blocking" | "player" | "state" | "round">): string | null {
  if (c.blocking.some((i) => i.code === "car_missing" && i.entry_id === c.player?.entry_id)) {
    return "championship.list.yourCarMissing";
  }
  // A real weather not read yet reads itself: what needs a hand goes first.
  const first = c.blocking.find((i) => i.code !== "real_weather_missing") ?? c.blocking[0];
  const round = c.state === "active" ? c.round?.round.id : first?.round_id;
  return cardProblem(c.blocking, round ?? "");
}
