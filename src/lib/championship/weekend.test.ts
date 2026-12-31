import { describe, expect, it } from "vitest";
import type { LaunchView, Placed, SessionKind } from "./championship";
import { agendaDays, clock, dayBlocks, daysLater, daysUnread, hourSource, hoursOf, sameSessions, sessionClocks, sessionNumber, splitCost, sprintQualifying } from "./weekend";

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

  // CHAMP§14.3: Q1, Q2 and Q3 read as one block, though each is a start.
  it("puts the stages of a knockout in one block", () => {
    const [day] = agendaDays([launch(0, [0], 11, [[0, 60]]), launch(0, [1], 15, [[0, 18]]), launch(0, [2], 15.5, [[0, 15]]), launch(0, [3], 16, [[0, 90]])]);
    const knockout = [
      { session: 1, cars: 20 },
      { session: 2, cars: 10 },
    ];
    expect(dayBlocks(day, [knockout]).map((b) => [b.rows.map((r) => r.rank), b.knockout !== null])).toEqual([
      [[0], false],
      [[1, 2], true],
      [[3], false],
    ]);
  });

  it("numbers the sessions of a kind the round runs several times", () => {
    const sessions = (["practice", "qualifying", "race", "race"] as const).map((kind) => ({ kind }));
    expect(sessions.map((_, r) => sessionNumber(sessions, r))).toEqual([null, null, 1, 2]);
  });

  // CHAMP§14.3: the qualifying the sprint starts from is not « Qualifying 1 ».
  it("tells the sprint's qualifying from the race's", () => {
    const of = (...kinds: SessionKind[]) => kinds.map((kind) => ({ kind }));
    const modern = of("practice", "qualifying", "sprint_race", "qualifying", "race");
    const latest = [null, null, { type: "qualifying" }, null, { type: "qualifying" }] as const;
    expect(sprintQualifying(modern, latest)).toBe(1);
    expect(modern.map((_, r) => sessionNumber(modern, r, 1)), "the other loses its number").toEqual([null, null, null, null, null]);
    // 2023: Friday's makes the race's grid, Saturday's the sprint's.
    const y2023 = of("qualifying", "qualifying", "sprint_race", "race");
    expect(sprintQualifying(y2023, [null, null, { type: "qualifying" }, { type: "session_result", session: 0 }])).toBe(1);
    expect(sprintQualifying(y2023, [null, null, { type: "session_result", session: 0 }, null]), "named by the rule").toBe(0);
  });

  it("leaves a lone qualifying, or one of another kind, its name", () => {
    const of = (...kinds: SessionKind[]) => kinds.map((kind) => ({ kind }));
    expect(sprintQualifying(of("qualifying", "sprint_race", "race"), [null, { type: "qualifying" }, null]), "2021").toBeNull();
    const touring = of("qualifying", "sprint_race", "one_lap_qualifying", "race");
    expect(sprintQualifying(touring, [null, { type: "qualifying" }, null, null])).toBeNull();
    expect(sprintQualifying(of("qualifying", "race", "qualifying", "race"), [null, { type: "qualifying" }, null, null]), "no sprint").toBeNull();
  });

  // A rank read on the starts of one weekend must not name a session of another.
  it("tells a weekend whose ranks moved from one whose hours did", () => {
    const [practice, qualifying, race] = (["practice", "qualifying", "race"] as const).map((kind) => ({ kind }));
    expect(sameSessions([practice, race], [{ ...practice }, race])).toBe(true);
    expect(sameSessions([practice, race], [practice, qualifying, race]), "one added").toBe(false);
    expect(sameSessions([practice, race], [qualifying, race]), "one replaced").toBe(false);
  });

  // The starts are read again seconds after a change: until then, another
  // change would be worked out from the old days and undo it.
  it("tells a session moved to a day its start was not read on", () => {
    const s = (day: number | null, placed: Placed | null = null) => ({ day, placed });
    const days = new Map([[0, -1], [1, 0]]);
    expect(daysUnread([s(-2), s(0)], [s(-1), s(0)], days), "moved").toBe(true);
    expect(daysUnread([s(-1), s(0)], [s(null), s(null)], days), "written where it already ran").toBe(false);
    expect(daysUnread([s(-1), s(-1)], [s(-1), s(-1)], days), "read as it is, the days never going back").toBe(false);
    const oneDay = new Map([[0, 0], [1, 0]]);
    expect(daysUnread([s(-1, "typical"), s(0)], [s(null), s(null)], oneDay), "a day that waits for a spread season").toBe(false);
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

describe("hourSource", () => {
  it("stars a real season's hour without a source, or with one that does not say it is the scheduled one (CHAMP§6.3)", () => {
    expect(hourSource("typical", true)?.starred).toBe(true);
    expect(hourSource("unconfirmed", true)?.starred).toBe(true);
    expect(hourSource("sourced", true)?.starred).toBe(false);
  });

  it("stars nothing in a season that claims no real hour, nor an hour typed by hand", () => {
    expect(hourSource("typical", false)?.starred).toBe(false);
    expect(hourSource(null, true)).toBeNull();
  });
});
