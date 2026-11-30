// A past day's real weather in a free session (METEO§14): the hour the session
// starts in, and the last day the archive can give. Pure, for Vitest.
import type { ArchiveHour, WeatherArchive } from "./weather";

/** The hour that contains this clock time (decimal hours from the date's
 * midnight); past the last hour read, the last one — the same rule as
 * `WeatherArchive::hour_at` on the Rust side. `null` for an empty reading. */
export function archiveHourAt(archive: WeatherArchive, clockHours: number): ArchiveHour | null {
  if (archive.hours.length === 0) return null;
  const index = Math.min(Math.max(0, Math.floor(clockHours)), archive.hours.length - 1);
  return archive.hours[index];
}

/** The last day the archive gives, `YYYY-MM-DD`: the day before today, UTC —
 * the archive refuses a day that is not over (`weather/archive.rs`). */
export function lastPastDay(now: Date): string {
  const yesterday = new Date(Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), now.getUTCDate() - 1));
  return yesterday.toISOString().slice(0, 10);
}
