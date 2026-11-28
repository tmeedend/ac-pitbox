import { describe, expect, it } from "vitest";
import type { Round, WeatherChoice } from "./championship";
import { currentReading, readingNeeded } from "./realWeather";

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
    expect(readingNeeded(season, r)).toBe("spa||1998-08-30");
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
    expect(readingNeeded(season, r)).toBe("spa||1998-08-31");
  });
});
