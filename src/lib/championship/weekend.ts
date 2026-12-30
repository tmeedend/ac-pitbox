// The weekend of a round as the agenda shows it (CHAMP§6, CHAMP§14.3): its
// days, each with the starts of the game the backend deduced, and the clock
// hour of every session. The starts themselves are never deduced here — that
// rule lives once, in the championship crate (`weekend::launches`); this only
// lays them out. Pure, for Vitest.
import type { GridRule, KnockoutStage, LaunchView, Placed, Session, SessionKind } from "./championship";

export interface AgendaDay {
  day: number;
  launches: LaunchView[];
}

/** The days the round runs on, earliest first, each with its starts. */
export function agendaDays(launches: LaunchView[]): AgendaDay[] {
  const out: AgendaDay[] = [];
  for (const l of launches) {
    const last = out.at(-1);
    if (last && last.day === l.day) last.launches.push(l);
    else out.push({ day: l.day, launches: [l] });
  }
  return out;
}

/** Where a start nobody typed comes from (CHAMP§6.3), as an i18n key, and
 * whether a round of a real season stars it: an hour without a source, or
 * whose only source does not say it is the scheduled one. */
export function hourSource(placed: Placed | null | undefined, realRound: boolean): { key: string; starred: boolean } | null {
  switch (placed) {
    case "sourced":
      return { key: "championship.agenda.realHour", starred: false };
    case "unconfirmed":
      return { key: "championship.agenda.unconfirmedHour", starred: true };
    case "typical":
      return { key: "championship.agenda.typicalHour", starred: realRound };
    default:
      return null;
  }
}

/** When a session of a start runs on the game clock, in hours; `null`
 * where a length before it is unknown (METEO§2.2). */
export interface SessionClock {
  rank: number;
  start: number | null;
  end: number | null;
}

/** Each session of a start on the game clock: the first at the start's hour,
 * every next one after the previous, at the clock's speed. The timeline's
 * spans follow the start's sessions in order; a lone qualifying's one-lap
 * race, the game's own, comes after them and is not ours. */
export function sessionClocks(l: LaunchView): SessionClock[] {
  const rate = Math.max(1, l.time_multiplier) / 60;
  let known = true;
  return l.sessions.map((rank, i) => {
    const span = l.timeline[i];
    if (!span) return { rank, start: i === 0 ? l.start_hours : null, end: null };
    const start = known ? l.start_hours + span.start_min * rate : null;
    if (span.estimated && span.duration_min <= 0) known = false;
    const end = known ? l.start_hours + (span.start_min + span.duration_min) * rate : null;
    return { rank, start, end };
  });
}

export interface SessionRow {
  rank: number;
  launch: LaunchView;
  /** Its place in the start: past the first, it is chained to the one before. */
  at: number;
  clock: SessionClock;
}

/** What a day shows as one block: a session, or the stages of a knockout the
 * day runs one after the other (DISC§9.4). */
export interface DayBlock {
  rows: SessionRow[];
  knockout: KnockoutStage[] | null;
}

export function dayBlocks(day: AgendaDay, knockouts: readonly KnockoutStage[][]): DayBlock[] {
  const out: DayBlock[] = [];
  for (const launch of day.launches) {
    sessionClocks(launch).forEach((clock, at) => {
      const row = { rank: clock.rank, launch, at, clock };
      const knockout = knockouts.find((k) => k.some((s) => s.session === row.rank)) ?? null;
      const last = out.at(-1);
      if (knockout && last?.knockout === knockout) last.rows.push(row);
      else out.push({ rows: [row], knockout });
    });
  }
  return out;
}

/** Two weekends run the same sessions in the same order: a session's rank
 * names the same one in both. */
export function sameSessions(a: readonly { kind: SessionKind }[], b: readonly { kind: SessionKind }[]): boolean {
  return a.length === b.length && a.every((s, r) => s.kind === b[r].kind);
}

/** Whether a session was moved by hand to a day its start is not read on yet:
 * `read` is the weekend the starts were read with, `days` the day they run
 * each session on. */
export function daysUnread(
  now: readonly Pick<Session, "day" | "placed">[],
  read: readonly Pick<Session, "day">[],
  days: ReadonlyMap<number, number>,
): boolean {
  return now.some((s, rank) => s.day != null && !s.placed && s.day !== read[rank]?.day && s.day !== days.get(rank));
}

/** Which of its kind session `rank` is, from 1; `null` when it is the only
 * one of the round. `apart`: a session that has a name of its own. */
export function sessionNumber(
  sessions: readonly { kind: SessionKind }[],
  rank: number,
  apart: number | null = null,
): number | null {
  const same = sessions.flatMap((s, r) => (s.kind === sessions[rank]?.kind && r !== apart ? [r] : []));
  return same.length > 1 ? same.indexOf(rank) + 1 : null;
}

const isQualifying = (kind: SessionKind) => kind.includes("qualifying");

/** One sprint and a race: a sprint weekend (CHAMP§5.1). */
export function isSprintWeekend(sessions: readonly { kind: SessionKind }[]): boolean {
  return sessions.filter((s) => s.kind === "sprint_race").length === 1 && sessions.some((s) => s.kind === "race");
}

/** The qualifying that makes the sprint's grid (CHAMP§14.3), when the round
 * runs another of its kind to tell it from. `runs`: the rule each race really
 * starts on, by rank. */
export function sprintQualifying(
  sessions: readonly { kind: SessionKind }[],
  runs: readonly (GridRule | null | undefined)[],
): number | null {
  if (!isSprintWeekend(sessions)) return null;
  const sprint = sessions.findIndex((s) => s.kind === "sprint_race");
  const rule = runs[sprint];
  if (!rule) return null;
  const read =
    "session" in rule
      ? rule.session
      : rule.type === "by_class" || rule.type.includes("qualifying")
        ? sessions.slice(0, sprint).findLastIndex((s) => isQualifying(s.kind))
        : -1;
  const kind = sessions[read]?.kind;
  if (!kind || !isQualifying(kind)) return null;
  return sessions.some((s, r) => r !== read && s.kind === kind) ? read : null;
}

/** `hh:mm` of a clock hour, past midnight wrapped. */
export function clock(hours: number): string {
  const minutes = Math.round((((hours % 24) + 24) % 24) * 60) % (24 * 60);
  return `${String(Math.floor(minutes / 60)).padStart(2, "0")}:${String(minutes % 60).padStart(2, "0")}`;
}

/** How many midnights an hour of the round's day is past: 0 the same day. */
export function daysLater(hours: number): number {
  return Math.max(0, Math.floor(hours / 24));
}

/** `hh:mm` back to hours; `null` when it is not one. */
export function hoursOf(text: string): number | null {
  const m = /^(\d{1,2}):(\d{2})$/.exec(text.trim());
  if (!m) return null;
  const h = Number(m[1]);
  const min = Number(m[2]);
  return h < 24 && min < 60 ? h + min / 60 : null;
}

/** What giving session `at` of a start a start of its own costs (CHAMP§2,
 * CHAMP§8.3): the game restarts — a loading screen, the rubber back to its
 * start —, and a race whose grid the game built from the start's qualifying
 * has it built by Pit Box instead. */
export function splitCost(l: LaunchView, at: number): "restart" | "restart_grid" {
  return l.game_grids.includes(l.sessions[at]) ? "restart_grid" : "restart";
}
