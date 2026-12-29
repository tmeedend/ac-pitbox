// A round's real weather (CHAMP§5.5): whether a day of its weekend runs it,
// and whether the reading the round keeps is still the one of its track and
// date, going back to its first day — the same rule as
// `Round::current_real_weather` on the Rust side —, and which round of a
// season is read next. Pure, for Vitest.
import { archiveHourAt, lastPastDay } from "$lib/weather/pastDay";
import type { WeatherArchive, WeatherCondition } from "$lib/weather/weather";
import type { Championship, Round, RoundView, WeatherChoice } from "./championship";
import { addDays, isRace } from "./edit";
import { sessionClocks } from "./weekend";

/** Whether a day of the round runs real weather: its own weather, the
 * round's, else the season's (`season`). `days` are the days it runs. */
export function runsRealWeather(season: WeatherChoice, round: Round, days: number[]): boolean {
  return days.some((d) => (round.days[String(d)]?.weather ?? round.overrides.weather ?? season).type === "real");
}

/** The reading kept, if it is still this round's track and date and goes
 * back to its first day, `firstDay` (0 or less, CHAMP§6.3). */
export function currentReading(round: Round, firstDay: number) {
  const a = round.real_weather;
  if (!a) return null;
  const layout = (l: string | null | undefined) => l || null;
  const same =
    a.track_id === round.track_id &&
    layout(a.track_layout) === layout(round.track_layout) &&
    a.date === round.date?.trim() &&
    (a.days_before ?? 0) >= -firstDay;
  return same ? a : null;
}

/** The kept reading seen from day `day` of the weekend: its hours from that
 * day's midnight — the same rule as `Round::day_real_weather`. */
export function dayReading(round: Round, firstDay: number, day: number): WeatherArchive | null {
  const a = currentReading(round, firstDay);
  if (!a) return null;
  const back = -day;
  const skip = ((a.days_before ?? 0) - back) * 24;
  if (back < 0 || skip < 0 || skip >= a.hours.length) return null;
  return { ...a, date: addDays(a.date, -back), days_before: 0, hours: a.hours.slice(skip) };
}

/** What identifies the reading a round needs — a new one is read when it
 * changes —, or `null` when it needs none or already has it. */
export function readingNeeded(season: WeatherChoice, round: Round, days: number[]): string | null {
  const first = Math.min(0, ...days);
  if (!runsRealWeather(season, round, days) || currentReading(round, first)) return null;
  return `${round.track_id}|${round.track_layout ?? ""}|${round.date?.trim() ?? ""}|${-first}`;
}

export interface RaceSky {
  condition: WeatherCondition;
  temperature_c: number | null;
}

/** The sky and the air a round's race starts under (CHAMP§5.1), its last race
 * when it runs several; `null` while its weather is not read, or not made from
 * its reading yet. */
export function raceSky(round: Round, status: Pick<RoundView, "launches"> | undefined): RaceSky | null {
  const first = Math.min(0, ...runDaysOf(status));
  if (!currentReading(round, first)) return null;
  const isRaceRank = (rank: number) => round.sessions[rank] !== undefined && isRace(round.sessions[rank].kind);
  const launch = status?.launches.findLast((l) => l.sessions.some(isRaceRank));
  if (!launch?.weather_slots?.length) return null;
  const at = launch.sessions.findLastIndex(isRaceRank);
  const reading = dayReading(round, first, launch.day);
  const hour = sessionClocks(launch)[at]?.start ?? launch.start_hours;
  // The slots last in the sessions' own minutes (`PlanBand` sets them side by side).
  let left = launch.timeline[at]?.start_min ?? 0;
  const slots = launch.weather_slots;
  const slot = slots.find((s) => (left -= s.duration_min) < 0) ?? slots[slots.length - 1];
  return {
    condition: slot.condition,
    temperature_c: (reading && archiveHourAt(reading, hour)?.temperature_c) ?? null,
  };
}

/** Whether reading a round's real weather failed. Until then a weather said
 * missing is only on its way: being read, or read and the season not judged
 * again since. */
export function readingFailed(
  season: WeatherChoice,
  round: Round,
  status: Pick<RoundView, "launches"> | undefined,
  failed: Readonly<Record<string, unknown>>,
): boolean {
  const key = readingNeeded(season, round, runDaysOf(status));
  return key !== null && key in failed;
}

/** The days a round runs on, as the backend deduced its starts (CHAMP§6);
 * race day alone until it has answered. */
export function runDaysOf(view: Pick<RoundView, "launches"> | undefined): number[] {
  const days = [...new Set((view?.launches ?? []).map((l) => l.day))];
  return days.length ? days : [0];
}

/** A round of the season that runs real weather. */
export interface RealReading {
  round_id: string;
  /** The reading it still needs (`readingNeeded`); `null` once read. */
  key: string | null;
  /** Nothing left to run: read only when its own screen asks for it. */
  over: boolean;
}

export function realReadings(c: Championship, views: RoundView[]): RealReading[] {
  const season = c.settings.conditions.weather;
  return c.rounds.flatMap((round) => {
    const view = views.find((v) => v.round_id === round.id);
    const days = runDaysOf(view);
    if (!runsRealWeather(season, round, days)) return [];
    const over = c.state === "finished" || view?.state === "run";
    return [{ round_id: round.id, key: readingNeeded(season, round, days), over }];
  });
}

/** The reading to make now: the round on screen's first, then the season's in
 * order. A reading that failed waits for a gesture. */
export function nextReading(
  list: RealReading[],
  failed: Readonly<Record<string, unknown>>,
  onScreen: string | null,
): { round_id: string; key: string } | null {
  const open = (r: RealReading): r is RealReading & { key: string } => r.key !== null && !(r.key in failed);
  return list.filter(open).find((r) => r.round_id === onScreen) ?? list.filter(open).find((r) => !r.over) ?? null;
}

/** The archive starts on 1 January 1940 (`weather/archive.rs`), and a round
 * is read from the first day of its weekend. */
const FIRST_RACE_DAY = "1940-01-08";

/** The weather a new season starts on (CHAMP§14.1bis): real when it has a
 * year and every round is over, a day the archive can give; else fixed. */
export function defaultWeather(season: number | null, dates: (string | null)[], now: Date): "real" | "fixed" {
  const last = lastPastDay(now);
  const past = dates.length > 0 && dates.every((d) => d !== null && d >= FIRST_RACE_DAY && d <= last);
  return season !== null && past ? "real" : "fixed";
}
