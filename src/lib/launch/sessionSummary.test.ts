import { describe, expect, it } from "vitest";
import { sessionSummary, type SummarySettings } from "./sessionSummary";

const base: SummarySettings = { practice_start: "pit", ghost_car: false, laps: 5, qualify_minutes: 10 };

describe("the summary of the session type (SESSION§1.1)", () => {
  it("says where a practice starts from", () => {
    expect(sessionSummary("practice", { ...base, practice_start: "track" })).toEqual([["session.summary.start.track"]]);
  });

  it("says whether a hotlap runs against a ghost", () => {
    expect(sessionSummary("hotlap", base)).toEqual([["session.summary.ghostOff"]]);
    expect(sessionSummary("hotlap", { ...base, ghost_car: true })).toEqual([["session.summary.ghostOn"]]);
  });

  it("says the laps of a race, then its qualifying", () => {
    expect(sessionSummary("race", base)).toEqual([
      ["session.summary.laps", { count: 5 }],
      ["session.summary.qualifying", { minutes: 10 }],
    ]);
  });

  it("leaves out a qualifying of zero minutes, which is none", () => {
    expect(sessionSummary("race", { ...base, laps: 1, qualify_minutes: 0 }), "one lap is singular").toEqual([
      ["session.summary.oneLap"],
    ]);
  });

  it("has nothing to say of a track day, which no lap count ends", () => {
    expect(sessionSummary("trackday", base)).toEqual([]);
  });
});
