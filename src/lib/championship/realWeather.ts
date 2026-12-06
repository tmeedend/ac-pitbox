// A round's real weather (CHAMP§5.5): whether a day of its weekend runs it,
// and whether the reading the round keeps is still the one of its track and
// date, going back to its first day — the same rule as
// `Round::current_real_weather` on the Rust side. Pure, for Vitest.
import type { WeatherArchive } from "$lib/weather/weather";
import type { Round, WeatherChoice } from "./championship";
import { addDays } from "./edit";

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
