import { describe, expect, it } from "vitest";
import { archiveHourAt, lastPastDay } from "./pastDay";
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

  it("ends the day before today, in UTC", () => {
    expect(lastPastDay(new Date(Date.UTC(2026, 10, 30, 23, 30)))).toBe("2026-11-29");
    expect(lastPastDay(new Date(Date.UTC(2026, 0, 1, 0, 5)))).toBe("2025-12-31");
  });
});
