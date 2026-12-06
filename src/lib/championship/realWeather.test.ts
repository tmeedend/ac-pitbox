import { describe, expect, it } from "vitest";
import type { Round, WeatherChoice } from "./championship";
import { currentReading, dayReading, readingNeeded } from "./realWeather";

function round(): Round {
  return {
    id: "r1",
    track_id: "spa",
    track_layout: null,
    date: "1998-08-30",
    name: null,
    overrides: {},
    weather_seed: "1",
    real_weather: null,
    format_overridden: false,
    days: {},
    sessions: [{ kind: "race", duration: null, grid: null }],
  };
}

const season: WeatherChoice = { type: "simple", weather: "3_clear" };

const reading = { track_id: "spa", track_layout: "", date: "1998-08-30", hours: [] };

describe("a round's real weather", () => {
  // CHAMP§5.5: only a round that runs real weather needs a reading.
  it("is read only for a round that runs it", () => {
    const r = round();
    expect(readingNeeded(season, r, [0])).toBeNull();
    r.days["0"] = { weather: { type: "real" } };
    expect(readingNeeded(season, r, [0])).toBe("spa||1998-08-30|0");
  });

  // A reading belongs to its track and date: moved, the round reads again.
  it("is read again when the round moves", () => {
    const r = round();
    r.overrides.weather = { type: "real" };
    r.real_weather = reading;
    expect(currentReading(r, 0)).toBe(reading);
    expect(readingNeeded(season, r, [0])).toBeNull();
    r.date = "1998-08-31";
    expect(currentReading(r, 0)).toBeNull();
    expect(readingNeeded(season, r, [0])).toBe("spa||1998-08-31|0");
  });

  // CHAMP§5.5, CHAMP§6.3: a weekend reads from its first day, and each day
  // plays its own hours from its midnight.
  it("reads the whole weekend and gives each day its hours", () => {
    const r = round();
    r.overrides.weather = { type: "real" };
    r.real_weather = reading;
    expect(currentReading(r, -1)).toBeNull();
    expect(readingNeeded(season, r, [-1, 0])).toBe("spa||1998-08-30|1");
    const hour = (c: number) => ({ code: c, temperature_c: 10, wind_kmh: 5, wind_direction_deg: 0 });
    r.real_weather = { ...reading, days_before: 1, hours: Array.from({ length: 48 }, (_, h) => hour(Math.floor(h / 24))) };
    expect(readingNeeded(season, r, [-1, 0])).toBeNull();
    const saturday = dayReading(r, -1, -1);
    expect(saturday?.date).toBe("1998-08-29");
    expect(saturday?.hours[0].code).toBe(0);
    expect(dayReading(r, -1, 0)?.hours[0].code).toBe(1);
  });
});
