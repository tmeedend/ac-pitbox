import { describe, expect, it, vi } from "vitest";

// DISC§7.5: the round page says, under each session, what counts, what it
// pays and what Pit Box judges in it.
vi.mock("$lib/i18n/index.svelte", () => ({ t: (key: string) => key }));
vi.mock("$lib/weather/plans", () => ({ ISSUE_KEYS: {} }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const { localParams, ruleLines } = await import("./sessionRules");
import type { RaceSanctions, SessionRules } from "./championship";

const none: SessionRules = {
  counts: null,
  pay: { places: [], lap_led: 0 },
  fastest_lap: 0,
  fastest_lap_within: null,
  sanctions: null,
  fuel_allocation: false,
};
const judgedNothing: RaceSanctions = {
  rolling_start: false,
  pit_lane_speed: false,
  refuelling_banned: false,
  tyre_change_banned: false,
  two_dry_compounds: false,
};
const keys = (r: SessionRules) => ruleLines(r).map((l) => l.key.replace("championship.rules.", ""));

describe("ruleLines", () => {
  it("says nothing of a practice", () => {
    expect(ruleLines(none)).toEqual([]);
    expect(ruleLines(undefined)).toEqual([]);
  });

  it("says what counts in a qualifying, and the pole's point", () => {
    const one = { ...none, counts: "one_flying_lap" as const, pay: { places: [1], lap_led: 0 } };
    expect(ruleLines(one)).toEqual([
      { key: "championship.rules.oneFlyingLap" },
      { key: "championship.rules.pole", params: { points: 1 } },
    ]);
    const scale = { ...none, counts: "best_lap" as const, pay: { places: [3, 2, 1], lap_led: 0 } };
    expect(keys(scale)).toEqual(["bestLap", "qualifyingPoints"]);
  });

  // DISC§9.5: the player's place is said once known, the fuel as a reminder.
  it("says the running order and the race fuel of a one-lap qualifying", () => {
    const one = { ...none, counts: "one_flying_lap" as const };
    const last = { order: "reversed_first" as const, place: [7, 20] as [number, number], race_fuel: true };
    expect(ruleLines({ ...one, one_lap: last }).slice(1)).toEqual([
      { key: "championship.rules.oneLapReversedFirst" },
      { key: "championship.rules.oneLapPlace", params: { n: 7, of: 20 } },
      { key: "championship.rules.oneLapRaceFuel" },
    ]);
    expect(keys({ ...one, one_lap: { order: "standings", race_fuel: false } })).toEqual(["oneFlyingLap", "oneLapStandings"]);
  });

  it("says how far a race pays, the winner's points and the bonuses", () => {
    const race: SessionRules = {
      ...none,
      pay: { places: [15, 12, 10, 0, 0], lap_led: 1 },
      fastest_lap: 1,
      fastest_lap_within: 10,
      sanctions: judgedNothing,
    };
    const lines = ruleLines(race);
    expect(lines[0]).toEqual({ key: "championship.rules.points", params: { n: 3, first: 15 } });
    expect(keys(race)).toEqual(["points", "lapLed", "fastestLapWithin"]);
  });

  it("says the 1998 stop as a share of the race, with its tyres", () => {
    const race: SessionRules = {
      ...none,
      sanctions: {
        ...judgedNothing,
        mandatory_stop: { from_ms: 0, to_ms: 0, min_ms: 0, from_percent: 15, to_percent: 70, min_tyres: 2 },
        track_limits: { warnings: 3, seconds: 5 },
      },
    };
    expect(ruleLines(race)).toEqual([
      { key: "championship.rules.stopPercentTyres", params: { from: 15, to: 70, tyres: 2 } },
      { key: "championship.rules.trackLimits", params: { warnings: 3, seconds: 5 } },
    ]);
  });

  it("says a stop window in minutes when the rules give minutes", () => {
    const race: SessionRules = {
      ...none,
      sanctions: {
        ...judgedNothing,
        mandatory_stop: { from_ms: 20 * 60000, to_ms: 30 * 60000, min_ms: 60000, min_tyres: 0 },
      },
    };
    expect(ruleLines(race)).toEqual([{ key: "championship.rules.stopMinutes", params: { from: 20, to: 30, seconds: 60 } }]);
  });

  it("says the season's DRS gap and lap, not a fixed one second", () => {
    const race: SessionRules = { ...none, sanctions: { ...judgedNothing, drs: { gap_ms: 800, from_lap: 2 } } };
    expect(ruleLines(race)).toEqual([{ key: "championship.rules.drs", params: { seconds: 0.8, lap: 2 } }]);
  });

  it("says how a jump start is punished", () => {
    const race = (j: RaceSanctions["jump_start"]) => ({ ...none, sanctions: { ...judgedNothing, jump_start: j } });
    expect(keys(race("drive_through"))).toEqual(["jumpStartDriveThrough"]);
    expect(keys(race("graduated"))).toEqual(["jumpStartGraduated"]);
    expect(keys(race("drive_through_or_stop_and_go"))).toEqual(["jumpStartDriveThroughOrStopAndGo"]);
    expect(keys(race("minute_added"))).toEqual(["jumpStartMinuteAdded"]);
    expect(keys(race("stop_and_go"))).toEqual(["jumpStartStopAndGo"]);
  });

  it("says what becomes of the lapped cars under the safety car", () => {
    const race: SessionRules = {
      ...none,
      sanctions: { ...judgedNothing, safety_car: { pits_closed: true, lapped: "lucky_dog" } },
    };
    expect(keys(race)).toEqual(["safetyCarPitsClosed", "lappedLuckyDog"]);
    race.sanctions!.safety_car!.virtual = true;
    expect(keys(race), "and the virtual one, where the season has it").toContain("virtualSafetyCar");
    race.sanctions!.safety_car!.virtual_kmh = 80;
    expect(ruleLines(race), "at a fixed speed, a full course yellow").toContainEqual({
      key: "championship.rules.fullCourseYellow",
      params: { kmh: 80 },
    });
    expect(keys(race), "its pits open unless said").not.toContain("virtualPitsClosed");
    race.sanctions!.safety_car!.virtual_pits_closed = true;
    expect(keys(race)).toContain("virtualPitsClosed");
  });

  it("says several stops and the driver change they require", () => {
    const race: SessionRules = {
      ...none,
      sanctions: {
        ...judgedNothing,
        mandatory_stop: { from_ms: 0, to_ms: 60000, min_ms: 0, min_tyres: 0, count: 2, driver_change: true },
      },
    };
    expect(keys(race)).toEqual(["stopMinutes", "stopCount", "stopDriverChange"]);
    expect(ruleLines(race)[1].params, "the number of stops").toEqual({ n: 2 });
  });

  it("says each driving time the season sets, in minutes", () => {
    const race: SessionRules = {
      ...none,
      sanctions: { ...judgedNothing, driving: { max_stint_ms: 65 * 60000, min_driver_ms: null, max_driver_ms: 240 * 60000 } },
    };
    expect(ruleLines(race)).toEqual([
      { key: "championship.rules.maxStint", params: { minutes: 65 } },
      { key: "championship.rules.maxDriver", params: { minutes: 240 } },
    ]);
    const unset = { ...none, sanctions: { ...judgedNothing, driving: {} } };
    expect(keys(unset), "no limit set: the rule's name alone").toEqual(["disciplines.judged.drivingTimes"]);
  });

  it("writes a line's numbers as the player's language does", () => {
    expect(localParams({ seconds: 0.8, lap: 1440 }, "fr"), "a decimal comma, no grouping").toEqual({
      seconds: "0,8",
      lap: "1440",
    });
    expect(localParams({ seconds: 0.8 }, "en")).toEqual({ seconds: "0.8" });
    expect(localParams(undefined, "fr")).toBeUndefined();
  });

  it("rounds a stop window brought to a shortened race to the minute", () => {
    const race: SessionRules = {
      ...none,
      sanctions: { ...judgedNothing, mandatory_stop: { from_ms: 9.6 * 60000, to_ms: 19.2 * 60000, min_ms: 60000, min_tyres: 0 } },
    };
    expect(ruleLines(race)[0].params).toEqual({ from: 10, to: 19, seconds: 60 });
  });

  it("counts the stages with the last one", () => {
    const race: SessionRules = { ...none, sanctions: { ...judgedNothing, stages: [0.25, 0.5] } };
    expect(ruleLines(race)).toEqual([{ key: "championship.rules.stages", params: { n: 3 } }]);
  });
});
