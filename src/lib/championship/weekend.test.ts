import { describe, expect, it } from "vitest";
import type { LaunchView } from "./championship";
import { agendaDays, clock, daysLater, hoursOf, sessionClocks, splitCost } from "./weekend";

function launch(day: number, sessions: number[], start: number, spans: [number, number, boolean?][], x = 1): LaunchView {
  return {
    sessions,
    day,
    start_hours: start,
    time_multiplier: x,
    timeline: spans.map(([s, d, e], i) => ({
      kind: i === 0 ? "free_practice" : "race",
      start_min: s,
      duration_min: d,
      estimated: !!e,
    })),
    weather_found: true,
    weather_slots: null,
    open_length: false,
    run: false,
    passed: false,
    game_grids: [],
  };
}

describe("the agenda of a weekend", () => {
  // CHAMP§6: two starts may share a day; days come in order.
  it("groups the starts by day", () => {
    const days = agendaDays([launch(-1, [0], 11, []), launch(0, [1], 13, []), launch(0, [2], 16, [])]);
    expect(days.map((d) => [d.day, d.launches.length])).toEqual([
      [-1, 1],
      [0, 2],
    ]);
  });

  // CHAMP§6: a chained session starts when the one before ends, at the
  // clock's speed; after a length unknown, the hour is unknown.
  it("computes each session's hour from the start and the clock", () => {
    const l = launch(0, [0, 1, 2], 13, [
      [0, 60],
      [60, 30],
      [90, 0, true],
    ], 2);
    expect(sessionClocks(l)).toEqual([
      { rank: 0, start: 13, end: 15 },
      { rank: 1, start: 15, end: 16 },
      { rank: 2, start: 16, end: null },
    ]);
    const after = launch(0, [0, 1], 13, [
      [0, 0, true],
      [60, 20],
    ]);
    expect(sessionClocks(after)[1].start).toBeNull();
  });

  it("writes and reads clock hours", () => {
    expect(clock(13.5)).toBe("13:30");
    expect(clock(25.25)).toBe("01:15");
    expect(hoursOf("09:45")).toBe(9.75);
    expect(hoursOf("24:00")).toBeNull();
  });

  // CHAMP§8.3: a race whose grid the game built has it built by Pit Box once
  // cut from its qualifying; any other session only restarts the game.
  it("says what a start of its own costs", () => {
    const l = { ...launch(0, [0, 1, 2], 12, []), game_grids: [2] };
    expect(splitCost(l, 2)).toBe("restart_grid");
    expect(splitCost(l, 1)).toBe("restart");
    expect(splitCost({ ...l, game_grids: [] }, 2), "a grid Pit Box already builds").toBe("restart");
  });
});

describe("daysLater", () => {
  // CHAMP§6: a race that ends past midnight says so — « 13:50 » the next day
  // read as fifty minutes after a 13:00 start.
  it("counts the midnights a clock hour of the race day has passed", () => {
    expect(daysLater(23.9), "the same day").toBe(0);
    expect(daysLater(37.8), "the next day").toBe(1);
    expect(daysLater(49), "two days later").toBe(2);
  });
});
