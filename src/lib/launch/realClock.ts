// What real weather does to the session's clock (METEO§9.1), and what it gives
// back. "Now" writes the track's real time and date into the session every
// minute; a past day writes its date. Neither is a choice of the player, so
// leaving one gives the player's own back. Pure, for Vitest.

/** Whose clock the session runs on: its own, the track's real one now, or a
 * past day's date with an hour of the player's (METEO§14). */
export type ClockMoment = "own" | "now" | "past";

export interface SessionClock {
  time_hours: number;
  season_date: string | null;
}

/** What the player had chosen, for as long as real weather covers it. */
export type ClockAside = Partial<SessionClock>;

/** The clock and what stays aside once the session goes from one moment to
 * another. The hour is covered by "now" only; the date by both. */
export function changeMoment(
  from: ClockMoment,
  to: ClockMoment,
  clock: SessionClock,
  aside: ClockAside,
): { clock: SessionClock; aside: ClockAside } {
  if (from === to) return { clock, aside };
  const date = from === "own" ? clock.season_date : aside.season_date;
  const hour = from === "now" ? (aside.time_hours ?? clock.time_hours) : clock.time_hours;
  if (to === "own") {
    return { clock: { time_hours: hour, season_date: date === undefined ? clock.season_date : date }, aside: {} };
  }
  return {
    clock: { time_hours: hour, season_date: clock.season_date },
    aside: to === "now" ? { time_hours: hour, season_date: date } : { season_date: date },
  };
}
