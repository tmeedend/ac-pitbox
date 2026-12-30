// What the return from the game reads for one launch (CHAMP§14.4), in order:
// the launch's view, then its season, then the screen. The same screen stays
// up from one launch to the next, the season it holds with it: read again for
// each launch, or it would still offer the session just run.
import type { ReturnView } from "./championship";

/** The result reaches the round a moment after the screen opens: the game's
 * file is read when the game closes, CM's copy a little later. */
const RETRY_MS = 2000;
const RETRIES = 5;

/** `sessions` hold a result of the launch `v` returns from. */
export const resulted = (
  v: Pick<ReturnView, "round_id" | "sessions">,
  sessions: readonly { round_id: string; session: number }[],
): boolean => sessions.some((s) => s.round_id === v.round_id && v.sessions.includes(s.session));

/** What a launch without a result shows in the place of its table: the
 * sessions it ran, by rank; `null` once it has one, or while it may still
 * come. Another session of the round may well have been run. */
export const without = (v: Pick<ReturnView, "round_id" | "sessions" | "after">, waiting: boolean): number[] | null =>
  waiting || resulted(v, v.after.sessions) ? null : v.sessions;

export interface ReturnFeed {
  read: () => Promise<ReturnView | null>;
  /** Opens the launch's season, or reads it again; rejects when it could not. */
  season: (championshipId: string) => Promise<void>;
  /** `v`: the last view read. `waiting`: no result yet, one may still come.
   * `error`: why the last try could not read; `null` when it did. */
  show: (v: ReturnView | null, waiting: boolean, error: unknown) => void;
}

/** Feeds the screen of one launch until its result is in; returns what stops it. */
export function followReturn({ read, season, show }: ReturnFeed): () => void {
  let stopped = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let v: ReturnView | null = null;
  let seasonRead = false;
  const turn = async (left: number) => {
    let missing: boolean;
    let error: unknown = null;
    try {
      v = await read();
      if (stopped) return;
      missing = v !== null && !resulted(v, v.after.sessions);
      // The season before the view: the action bar is the season's.
      if (v && (!seasonRead || !missing)) {
        await season(v.championship_id);
        seasonRead = true;
      }
    } catch (e) {
      // A try like any other: the wait must end, or the bar stays shut.
      console.warn("championship return not read", e);
      missing = true;
      error = e;
    }
    if (stopped) return;
    const again = missing && left > 0;
    show(v, again, error);
    if (again) timer = setTimeout(() => void turn(left - 1), RETRY_MS);
  };
  void turn(RETRIES);
  return () => {
    stopped = true;
    clearTimeout(timer);
  };
}
