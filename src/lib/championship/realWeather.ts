// A round's real weather (CHAMP§5.5): whether one of its launches runs it, and
// whether the reading the round keeps is still the one of its track and date —
// the same rule as `WeatherArchive::is_for` on the Rust side. Pure, for Vitest.
import type { Round, WeatherChoice } from "./championship";

/** Whether a launch of the round runs real weather: its own weather, the
 * round's, else the season's (`season`). */
export function runsRealWeather(season: WeatherChoice, round: Round): boolean {
  return round.launches.some((l) => (l.overrides.weather ?? round.overrides.weather ?? season).type === "real");
}

/** The reading kept, if it is still this round's track and date. */
export function currentReading(round: Round) {
  const a = round.real_weather;
  if (!a) return null;
  const layout = (l: string | null | undefined) => l || null;
  const same =
    a.track_id === round.track_id && layout(a.track_layout) === layout(round.track_layout) && a.date === round.date?.trim();
  return same ? a : null;
}

/** What identifies the reading a round needs — a new one is read when it
 * changes —, or `null` when it needs none or already has it. */
export function readingNeeded(season: WeatherChoice, round: Round): string | null {
  if (!runsRealWeather(season, round) || currentReading(round)) return null;
  return `${round.track_id}|${round.track_layout ?? ""}|${round.date?.trim() ?? ""}`;
}
