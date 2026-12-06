// A round's real weather (CHAMP§5.5): whether one of its launches runs it, and
// whether the reading the round keeps is still the one of its track and date —
// the same rule as `WeatherArchive::is_for` on the Rust side. Pure, for Vitest.
import type { WeatherArchive } from "$lib/weather/weather";
import type { Round, WeatherChoice } from "./championship";
import { addDays, daysBeforeRace } from "./edit";

/** Whether a launch of the round runs real weather: its own weather, the
 * round's, else the season's (`season`). */
export function runsRealWeather(season: WeatherChoice, round: Round): boolean {
  return round.launches.some((l) => (l.overrides.weather ?? round.overrides.weather ?? season).type === "real");
}

/** The reading kept, if it is still this round's track and date and goes
 * back to its first launch's day (CHAMP§6.3). */
export function currentReading(round: Round) {
  const a = round.real_weather;
  if (!a) return null;
  const layout = (l: string | null | undefined) => l || null;
  const same =
    a.track_id === round.track_id &&
    layout(a.track_layout) === layout(round.track_layout) &&
    a.date === round.date?.trim() &&
    (a.days_before ?? 0) >= daysBeforeRace(round, 0);
  return same ? a : null;
}

/** The kept reading seen from launch `launch`'s own day: its hours from that
 * day's midnight — the same rule as `Round::launch_real_weather`. */
export function launchReading(round: Round, launch: number): WeatherArchive | null {
  const a = currentReading(round);
  if (!a) return null;
  const back = daysBeforeRace(round, launch);
  const skip = ((a.days_before ?? 0) - back) * 24;
  if (skip < 0 || skip >= a.hours.length) return null;
  return { ...a, date: addDays(a.date, -back), days_before: 0, hours: a.hours.slice(skip) };
}

/** What identifies the reading a round needs — a new one is read when it
 * changes —, or `null` when it needs none or already has it. */
export function readingNeeded(season: WeatherChoice, round: Round): string | null {
  if (!runsRealWeather(season, round) || currentReading(round)) return null;
  return `${round.track_id}|${round.track_layout ?? ""}|${round.date?.trim() ?? ""}|${daysBeforeRace(round, 0)}`;
}
