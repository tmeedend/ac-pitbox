import { describe, expect, it, vi } from "vitest";

// DISC§7.5: the round page says, under each session, what counts, what it
// pays and what Pit Box judges in it.
vi.mock("$lib/i18n/index.svelte", () => ({ t: (key: string) => key }));
vi.mock("$lib/weather/plans", () => ({ ISSUE_KEYS: {} }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const { ruleLines } = await import("./sessionRules");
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

  it("counts the stages with the last one", () => {
    const race: SessionRules = { ...none, sanctions: { ...judgedNothing, stages: [0.25, 0.5] } };
    expect(ruleLines(race)).toEqual([{ key: "championship.rules.stages", params: { n: 3 } }]);
  });
});
