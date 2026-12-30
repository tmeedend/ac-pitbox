// Where a round's weekend stands (CHAMP§14.3, CHAMP§14.4bis): the start to run
// next, what each session shows on the weekend strip, and the one action bar
// under it — next, in the game, interrupted, or all run. Pure: the round's
// view, its results and the launch journal's last line come in, nothing is read.
import type { ChampionshipIssue, LaunchState, LaunchView, RoundView, SessionKind, StoredResult } from "./championship";
import { isRace } from "./edit";

export type SessionMark = "upcoming" | "next" | "live" | "interrupted" | "run" | "simulated" | "passed";

/** Why a start came back without what it was run for (RESULTAT§3.4). */
export type Interruption =
  /** The game closed without writing a session. */
  | "not_recorded"
  /** A session came back, with no result for the round: no lap completed. */
  | "no_result"
  /** A race came back stopped before the flag (CHAMP§14.4ter). */
  | "stopped";

export type Bar =
  /** A start of this round is in the game. */
  | { kind: "live"; launch: LaunchState; sessions: number[] }
  /** A start came back without its result: run again, or its fallback. */
  | { kind: "interrupted"; why: Interruption; sessions: number[] }
  /** The start to run next, from `from` (a session of it). */
  | { kind: "next"; launch: LaunchView; from: number }
  | { kind: "done" }
  /** The starts are not known yet. */
  | { kind: "none" };

/** The first start neither run, passed nor skipped on screen. */
export function nextLaunch(launches: LaunchView[], skipped: readonly number[] = []): LaunchView | null {
  return launches.find((l) => !l.run && !l.passed && !skipped.includes(l.sessions[0])) ?? null;
}

/** A race of the round left before the flag, its laps kept (CHAMP§14.4ter). */
export function stoppedRace(status: RoundView, results: readonly StoredResult[]): number | null {
  return (
    status.left_races.find((rank) =>
      results.some((r) => r.line.round_id === status.round_id && r.line.session === rank && r.line.laps > 0),
    ) ?? null
  );
}

/** The session has lines. A race run and left: simulated, the player retires
 * from it; never run, they are not at its start (CHAMP§14.4ter). */
export const begun = (results: readonly StoredResult[], roundId: string, session: number): boolean =>
  results.some((r) => r.line.round_id === roundId && r.line.session === session);

export interface BarInput {
  status: RoundView | undefined;
  results: readonly StoredResult[];
  /** The season's last start, from the launch journal. */
  last: LaunchState | null;
  /** The game is starting or running. */
  inGame: boolean;
  /** Lone practice starts the player passed on screen. */
  skipped?: readonly number[];
}

export function barOf({ status, results, last, inGame, skipped = [] }: BarInput): Bar {
  if (!status || status.launches.length === 0) return { kind: "none" };
  const ours = last?.round_id === status.round_id ? last : null;
  if (ours && ours.ended_at === null && inGame) return { kind: "live", launch: ours, sessions: ours.sessions };
  const next = nextLaunch(status.launches, skipped);
  // Back without a result, and still to run: what was sent is what to run again.
  if (ours && ours.ended_at !== null && !ours.resulted && next?.sessions.includes(ours.sessions[0] ?? -1)) {
    return { kind: "interrupted", why: ours.recorded ? "no_result" : "not_recorded", sessions: ours.sessions };
  }
  const stopped = stoppedRace(status, results);
  if (stopped !== null) return { kind: "interrupted", why: "stopped", sessions: [stopped] };
  if (next) {
    // Past its qualifying, when the player passed it: the race is what is left.
    const done = next.sessions.findLastIndex((k) => begun(results, status.round_id, k));
    return { kind: "next", launch: next, from: next.sessions[done + 1] };
  }
  return { kind: "done" };
}

/** What session `rank` shows on the weekend strip. */
export function sessionMark(rank: number, status: RoundView, results: readonly StoredResult[], bar: Bar): SessionMark {
  if (bar.kind === "live" && bar.sessions.includes(rank)) return "live";
  if (bar.kind === "interrupted" && bar.sessions.includes(rank)) return "interrupted";
  const own = results.filter((r) => r.line.round_id === status.round_id && r.line.session === rank);
  if (own.length) return own.some((r) => r.simulated) ? "simulated" : "run";
  const launch = status.launches.find((l) => l.sessions.includes(rank));
  if (launch?.passed) return "passed";
  if (bar.kind === "next" && bar.launch.sessions.includes(rank)) return "next";
  return "upcoming";
}

const isPractice = (k: SessionKind) => k === "practice";
const isQualifying = (k: SessionKind) => !isPractice(k) && !isRace(k);

/** The start ends on a qualifying (DISC§9.2): the game then runs a race of its
 * own, which the player leaves. */
export function endsOnQualifying(sessions: readonly number[], kinds: readonly SessionKind[]): boolean {
  return sessions.some((r) => isQualifying(kinds[r])) && !sessions.some((r) => isRace(kinds[r]));
}

/** The qualifying sessions the player may pass from the next start, whose
 * sessions left are `sessions` (CHAMP§14.4bis): its own, and the later stages
 * of the same knockout. */
export function passable(
  sessions: readonly number[],
  kinds: readonly SessionKind[],
  knockouts: RoundView["knockouts"],
): number[] {
  const first = sessions.find((r) => isQualifying(kinds[r]));
  if (first === undefined) return [];
  const stages = knockouts.find((k) => k.some((s) => s.session === first))?.map((s) => s.session) ?? [first];
  return stages.filter((r) => r >= first);
}

/** The second gesture of the next start (CHAMP§14.4bis): past its practice —
 * to the next session of the start, or, a lone practice, to the next start —,
 * or, a race first, simulated without the player. */
export type Skip = { kind: "practice"; from: number | null } | { kind: "simulate"; race: number } | null;

export function skipOf(sessions: readonly number[], kinds: readonly SessionKind[], launches: LaunchView[]): Skip {
  const first = sessions[0];
  if (isPractice(kinds[first])) {
    const after = sessions.find((r) => !isPractice(kinds[r]));
    if (after !== undefined) return { kind: "practice", from: after };
    // A lone practice is passed only when a start follows it.
    return launches.some((l) => l.sessions[0] > first) ? { kind: "practice", from: null } : null;
  }
  return isRace(kinds[first]) ? { kind: "simulate", race: first } : null;
}

/** Whether a round may be skipped (CHAMP§14.4bis): only what keeps the whole
 * season from running, its entries, refuses it — not a track too small. */
export const canSkip = (issues: readonly Pick<ChampionshipIssue, "severity" | "round_id">[]): boolean =>
  !issues.some((i) => i.severity === "blocking" && i.round_id === null);

/** What skipping `races` is confirmed with: the player retires from those they
 * `left`, and is not at the start of the others (CHAMP§14.4ter). */
export function skipConfirm(results: readonly StoredResult[], roundId: string, races: readonly number[]) {
  const left = races.filter((r) => begun(results, roundId, r));
  return { key: left.length ? "championship.skip.confirmLeft" : "championship.skip.confirm", left };
}

/** The fallback of an interrupted session (CHAMP§14.4bis): a qualifying
 * leaves the race to start from the standings, a race is simulated. */
export type Fallback = { kind: "standings_grid"; race: number } | { kind: "simulate"; race: number } | null;

export function fallbackOf(sessions: readonly number[], kinds: readonly SessionKind[]): Fallback {
  const first = sessions[0];
  if (first === undefined) return null;
  if (isRace(kinds[first])) return { kind: "simulate", race: first };
  if (!isQualifying(kinds[first])) return null;
  const race = kinds.findIndex((k, r) => r > first && isRace(k));
  return race >= 0 ? { kind: "standings_grid", race } : null;
}
