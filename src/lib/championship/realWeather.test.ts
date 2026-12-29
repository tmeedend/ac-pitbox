import { describe, expect, it } from "vitest";
import type { Championship, Round, RoundView, WeatherChoice } from "./championship";
import { currentReading, dayReading, defaultWeather, nextReading, raceSky, readingFailed, readingNeeded, realReadings } from "./realWeather";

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

describe("the sky a round's card shows", () => {
  // CHAMP§5.1: what the race starts under, not what Friday did.
  it("is the race's, at the hour it starts, on its day", () => {
    const r = round();
    r.sessions = [
      { kind: "qualifying", duration: 60, grid: null },
      { kind: "race", duration: null, grid: null },
    ];
    r.overrides.weather = { type: "real" };
    const hour = (temperature_c: number) => ({ code: 0, temperature_c, wind_kmh: 0, wind_direction_deg: 0 });
    // Two days: 100 and more on the race's, the hour in the figure.
    r.real_weather = { ...reading, days_before: 1, hours: Array.from({ length: 48 }, (_, h) => hour(h < 24 ? h : 76 + h)) };
    const span = (start_min: number, duration_min: number) => ({ start_min, duration_min, estimated: false });
    const launch = {
      sessions: [0, 1],
      day: 0,
      start_hours: 14,
      time_multiplier: 1,
      timeline: [span(0, 60), span(60, 90)],
      weather_slots: [
        { condition: "clear", duration_min: 60 },
        { condition: "rain", duration_min: 90 },
      ],
    };
    const status = { launches: [{ ...launch, sessions: [0], day: -1 }, launch] } as unknown as RoundView;
    expect(raceSky(r, status)).toEqual({ condition: "rain", temperature_c: 115 });
    const early = { launches: [{ ...launch, weather_slots: null }] } as unknown as RoundView;
    expect(raceSky(r, early), "read, its slots not made yet").toBeNull();
    r.real_weather = null;
    expect(raceSky(r, status), "not read").toBeNull();
  });

  // Seen in the app: just read, the season not judged again, « Weather to fix ».
  it("is a failure only once its reading failed", () => {
    const r = round();
    const real: WeatherChoice = { type: "real" };
    const failed = { [readingNeeded(real, r, [0])!]: {} };
    expect(readingFailed(real, r, undefined, {}), "being read").toBe(false);
    expect(readingFailed(real, r, undefined, failed)).toBe(true);
    r.real_weather = reading;
    expect(readingFailed(real, r, undefined, failed), "read since").toBe(false);
  });
});

describe("the season's readings, in the background", () => {
  const real: WeatherChoice = { type: "real" };
  const season = (state: string, rounds: Round[]) =>
    ({ state, rounds, settings: { conditions: { weather: real } } }) as unknown as Championship;
  const view = (id: string, state: string, days = [0]) =>
    ({ round_id: id, state, launches: days.map((day) => ({ day })) }) as unknown as RoundView;
  const at = (id: string, date: string): Round => ({ ...round(), id, date });

  // CHAMP§5.5: what is left is deduced from the season, so an interrupted
  // reading goes on where it stopped; a failed one waits for a gesture.
  it("are made one after the other, the read and the failed ones passed", () => {
    const r1 = { ...at("r1", "1998-08-30"), real_weather: reading };
    const list = realReadings(season("draft", [r1, at("r2", "1998-09-13"), at("r3", "1998-09-27")]), [
      view("r1", "to_run"),
      view("r2", "to_run", [-1, 0]),
      view("r3", "to_run"),
    ]);
    expect(list.map((r) => r.key), "the whole weekend of R2").toEqual([null, "spa||1998-09-13|1", "spa||1998-09-27|0"]);
    expect(nextReading(list, {}, null)?.round_id).toBe("r2");
    expect(nextReading(list, {}, "r3")?.round_id, "the round on screen first").toBe("r3");
    expect(nextReading(list, { "spa||1998-09-13|1": "unreachable" }, null)?.round_id).toBe("r3");
    expect(nextReading(list, { "spa||1998-09-13|1": 1, "spa||1998-09-27|0": 1 }, null)).toBeNull();
  });

  it("leave alone a round already run and a finished season", () => {
    const rounds = [at("r1", "1998-08-30")];
    const run = realReadings(season("active", rounds), [view("r1", "run")]);
    expect(nextReading(run, {}, null)).toBeNull();
    expect(nextReading(run, {}, "r1")?.round_id, "its own screen asks for it").toBe("r1");
    expect(nextReading(realReadings(season("finished", rounds), [view("r1", "to_run")]), {}, null)).toBeNull();
  });
});

describe("the weather a new season starts on (CHAMP§14.1bis)", () => {
  const now = new Date("2026-12-29T10:00:00Z");
  it("is real once every round of a dated season is over", () => {
    expect(defaultWeather(2026, ["2026-03-08", "2026-12-06"], now)).toBe("real");
    expect(defaultWeather(2026, ["2026-03-08", "2026-12-28"], now), "yesterday is over").toBe("real");
    expect(defaultWeather(2026, ["2026-03-08", "2026-12-29"], now), "today is not").toBe("fixed");
  });
  it("is fixed without a year, a date or a round, and before the archives", () => {
    expect(defaultWeather(null, ["2026-03-08"], now)).toBe("fixed");
    expect(defaultWeather(2026, ["2026-03-08", null], now)).toBe("fixed");
    expect(defaultWeather(2026, [], now)).toBe("fixed");
    expect(defaultWeather(1939, ["1939-05-07"], now)).toBe("fixed");
  });
});
