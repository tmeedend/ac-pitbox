import { describe, expect, it } from "vitest";
import { archiveHourAt, lastPastDay, pastSeasonDay } from "./pastDay";
import type { WeatherArchive } from "./weather";

const hour = (temperature_c: number) => ({ code: 0, temperature_c, wind_kmh: 10, wind_direction_deg: 200 });

const day: WeatherArchive = {
  track_id: "spa",
  track_layout: null,
  date: "1998-08-30",
  hours: [hour(10), hour(11), hour(12)],
};

describe("a past day (METEO§14)", () => {
  it("takes the hour the clock falls in, and the last one past the end", () => {
    expect(archiveHourAt(day, 1.75)?.temperature_c).toBe(11);
    expect(archiveHourAt(day, 0)?.temperature_c).toBe(10);
    expect(archiveHourAt(day, 30)?.temperature_c).toBe(12);
    expect(archiveHourAt({ ...day, hours: [] }, 1)).toBeNull();
  });

  it("a season tile picks the middle of that season, never a day to come", () => {
    expect(pastSeasonDay("summer", "1991-08-25", "2026-11-29")).toBe("1991-07-15");
    expect(pastSeasonDay("winter", null, "2026-11-29")).toBe("2026-01-15");
    expect(pastSeasonDay("winter", "2026-03-01", "2026-01-10")).toBe("2025-01-15");
  });

  it("ends the day before today, in UTC", () => {
    expect(lastPastDay(new Date(Date.UTC(2026, 10, 30, 23, 30)))).toBe("2026-11-29");
    expect(lastPastDay(new Date(Date.UTC(2026, 0, 1, 0, 5)))).toBe("2025-12-31");
  });
});
