import { describe, expect, it } from "vitest";
import type { Round, Session } from "./championship";
import { calendarYears, ownWeekends, reachedByLengths, roundsWithOwn } from "./settingsSummary";

const s = (kind: Session["kind"]): Session => ({ kind, duration: null, grid: null });
const round = (part: Partial<Round>): Round =>
  ({ overrides: {}, days: {}, format_overridden: false, sessions: [], ...part }) as Round;

describe("what the rounds keep of their own (CHAMP§5.3)", () => {
  it("counts a round once, whether the value is the round's or a day's", () => {
    const rounds = [
      round({ overrides: { time_hours: 15 }, days: { [-1]: { time_hours: 11 } } }),
      round({ days: { [-1]: { road_c: 30 } } }),
      round({}),
    ];
    expect(roundsWithOwn(rounds, ["time_hours", "road_c"]), "two of three").toBe(2);
    expect(roundsWithOwn(rounds, ["weather"]), "none has its own sky").toBe(0);
  });

  it("reaches with the season's lengths only the rounds that have none of their own", () => {
    const own = round({ sessions: [{ ...s("race"), duration: 168 }] });
    const bare = round({ sessions: [s("race")] });
    const overridden = round({ sessions: [s("race")], overrides: { race_laps: 8 } });
    const byDay = round({ sessions: [{ ...s("qualifying"), day: -1 }], days: { [-1]: { qualifying_min: 12 } } });
    const oneLap = round({ sessions: [s("one_lap_qualifying")] });
    expect(reachedByLengths([own, bare, overridden, byDay, oneLap]), "the bare one").toBe(1);
    expect(reachedByLengths([{ ...bare, id: "run" }], ["run"]), "a round run is out of reach").toBe(0);
  });

  it("names the calendar by the years of its real dates", () => {
    expect(calendarYears(["2024-03-02", "2024-11-02"])).toBe("2024");
    expect(calendarYears(["2025-01-10", "2024-12-01"]), "a winter season").toBe("2024–2025");
    expect(calendarYears([])).toBe("");
  });

  it("says sprint rounds when every own weekend is one", () => {
    const gp = [s("qualifying"), s("race")];
    const sprint = [s("qualifying"), s("sprint_race"), s("race")];
    const two = [round({ format_overridden: true, sessions: sprint }), round({ sessions: gp })];
    expect(ownWeekends(two, gp)).toEqual({ count: 1, sprint: true });
    expect(ownWeekends(two, sprint).sprint, "a sprint season says no such thing").toBe(false);
  });
});
