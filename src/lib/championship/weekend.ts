// The weekend of a round as the agenda shows it (CHAMP§6, CHAMP§14.3): its
// days, each with the starts of the game the backend deduced, and the clock
// hour of every session. The starts themselves are never deduced here — that
// rule lives once, in the championship crate (`weekend::launches`); this only
// lays them out. Pure, for Vitest.
import type { LaunchView, SessionKind } from "./championship";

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

/** When a session of a start runs on the game clock, in hours; \`null\`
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

/** \`hh:mm\` of a clock hour, past midnight wrapped. */
export function clock(hours: number): string {
  const minutes = Math.round((((hours % 24) + 24) % 24) * 60) % (24 * 60);
  return `${String(Math.floor(minutes / 60)).padStart(2, "0")}:${String(minutes % 60).padStart(2, "0")}`;
}

/** \`hh:mm\` back to hours; \`null\` when it is not one. */
export function hoursOf(text: string): number | null {
  const m = /^(\d{1,2}):(\d{2})$/.exec(text.trim());
  if (!m) return null;
  const h = Number(m[1]);
  const min = Number(m[2]);
  return h < 24 && min < 60 ? h + min / 60 : null;
}

const STAGE: Record<SessionKind, number> = {
  practice: 0,
  qualifying: 1,
  qualifying_by_exit: 1,
  race: 2,
  sprint_race: 2,
};

/** What giving a chained session its own start costs (CHAMP§2, CHAMP§8.3):
 * the game restarts — a loading screen, the rubber back to its start —, and
 * a race after a qualifying of the same start has its grid built by Pit Box
 * instead of the game. \`before\` are the kinds chained ahead of it. */
export function splitCost(kind: SessionKind, before: SessionKind[]): "restart" | "restart_grid" {
  const race = STAGE[kind] === 2;
  return race && before.some((k) => STAGE[k] === 1) ? "restart_grid" : "restart";
}
