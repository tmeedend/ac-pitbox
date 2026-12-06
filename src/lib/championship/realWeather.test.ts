import { describe, expect, it } from "vitest";
import type { Round, WeatherChoice } from "./championship";
import { currentReading, launchReading, readingNeeded } from "./realWeather";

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
    launches: [{ overrides: {}, sessions: [{ kind: "race", duration: null, grid: null }] }],
  };
}

const season: WeatherChoice = { type: "simple", weather: "3_clear" };

const reading = { track_id: "spa", track_layout: "", date: "1998-08-30", hours: [] };

describe("a round's real weather", () => {
  // CHAMP§5.5: only a round that runs real weather needs a reading.
  it("is read only for a round that runs it", () => {
    const r = round();
    expect(readingNeeded(season, r)).toBeNull();
    r.launches[0].overrides.weather = { type: "real" };
    expect(readingNeeded(season, r)).toBe("spa||1998-08-30|0");
  });

  // A reading belongs to its track and date: moved, the round reads again.
  it("is read again when the round moves", () => {
    const r = round();
    r.overrides.weather = { type: "real" };
    r.real_weather = reading;
    expect(currentReading(r)).toBe(reading);
    expect(readingNeeded(season, r)).toBeNull();
    r.date = "1998-08-31";
    expect(currentReading(r)).toBeNull();
    expect(readingNeeded(season, r)).toBe("spa||1998-08-31|0");
  });

  // CHAMP§5.5, CHAMP§6.3: a weekend reads from its first launch's day, and
  // each launch plays its own day from its midnight.
  it("reads the whole weekend and gives each launch its day", () => {
    const r = round();
    r.overrides.weather = { type: "real" };
    r.launches.unshift({ overrides: {}, sessions: [{ kind: "qualifying", duration: null, grid: null }] });
    r.real_weather = reading;
    expect(currentReading(r)).toBeNull();
    expect(readingNeeded(season, r)).toBe("spa||1998-08-30|1");
    const hour = (c: number) => ({ code: c, temperature_c: 10, wind_kmh: 5, wind_direction_deg: 0 });
    r.real_weather = { ...reading, days_before: 1, hours: Array.from({ length: 48 }, (_, h) => hour(Math.floor(h / 24))) };
    expect(readingNeeded(season, r)).toBeNull();
    const saturday = launchReading(r, 0);
    expect(saturday?.date).toBe("1998-08-29");
    expect(saturday?.hours[0].code).toBe(0);
    expect(launchReading(r, 1)?.hours[0].code).toBe(1);
  });
});
