import { describe, expect, it } from "vitest";
import type { LaunchState, LaunchView, RoundView, SessionKind, StoredResult } from "./championship";
import { barOf, begun, canSkip, endsOnQualifying, fallbackOf, nextLaunch, sessionMark, passable, skipConfirm, skipOf } from "./roundRun";

const launch = (sessions: number[], run = false, passed = false): LaunchView => ({
  sessions,
  run,
  passed,
  day: 0,
  start_hours: 14,
  time_multiplier: 1,
  timeline: [],
  weather_found: true,
  weather_slots: null,
  open_length: false,
  game_grids: [],
});

const round = (launches: LaunchView[], left: number[] = []): RoundView => ({
  round_id: "r1",
  state: "next",
  launches,
  player_position: null,
  player_points: 0,
  drawn_reversals: [],
  left_races: left,
  session_rules: [],
  knockouts: [],
  grids: [],
  brief: { days: [], races: [] },
});

const result = (session: number, laps = 10, simulated = false): StoredResult => ({
  id: `res-${session}`,
  line: {
    round_id: "r1",
    session,
    kind: "race",
    entry_id: "me",
    position: 1,
    laps,
    best_lap_ms: null,
    total_ms: 1,
    dnf: false,
    laps_led: 0,
  },
  session_id: null,
  launch_seed: null,
  recorded_at: "t",
  simulated,
});

const journal = (sessions: number[], over: Partial<LaunchState> = {}): LaunchState => ({
  championship_id: "c",
  round_id: "r1",
  sessions,
  started_at: 1,
  ended_at: 2,
  recorded: false,
  resulted: false,
  ...over,
});

// A sprint weekend: qualifying and sprint on Saturday, the race on Sunday.
const SPRINT: SessionKind[] = ["qualifying", "sprint_race", "race"];
const GP: SessionKind[] = ["practice", "qualifying", "race"];

describe("the next start (CHAMP§14.4bis)", () => {
  it("is the first neither run, passed nor skipped", () => {
    const ls = [launch([0], true), launch([1], false, true), launch([2]), launch([3])];
    expect(nextLaunch(ls)?.sessions, "past the run and the passed").toEqual([2]);
    expect(nextLaunch(ls, [2])?.sessions, "a practice skipped on screen").toEqual([3]);
    expect(nextLaunch([launch([0], true)]), "all run").toBeNull();
  });
});

describe("the action bar (CHAMP§14.4)", () => {
  const two = round([launch([0, 1], true), launch([2])]);

  it("shows the start in the game, only while the game runs", () => {
    const open = journal([2], { ended_at: null });
    expect(barOf({ status: two, results: [], last: open, inGame: true }).kind).toBe("live");
    expect(barOf({ status: two, results: [], last: open, inGame: false }).kind, "a journal left open").toBe("next");
    const elsewhere = { ...open, round_id: "r2" };
    expect(barOf({ status: two, results: [], last: elsewhere, inGame: true }).kind, "another round's").toBe("next");
  });

  it("says a start came back without a result, and why", () => {
    const lost = barOf({ status: two, results: [], last: journal([2]), inGame: false });
    expect(lost).toEqual({ kind: "interrupted", why: "not_recorded", sessions: [2] });
    const empty = barOf({ status: two, results: [], last: journal([2], { recorded: true }), inGame: false });
    expect(empty.kind === "interrupted" && empty.why, "a session with no lap").toBe("no_result");
    const done = barOf({ status: two, results: [], last: journal([0, 1], { resulted: true }), inGame: false });
    expect(done.kind, "a start with its result is not interrupted").toBe("next");
  });

  it("asks about a race stopped before the flag", () => {
    const stopped = round([launch([0], true), launch([1], true)], [1]);
    const bar = barOf({ status: stopped, results: [result(1, 4)], last: null, inGame: false });
    expect(bar).toEqual({ kind: "interrupted", why: "stopped", sessions: [1] });
    const never = round([launch([0], true), launch([1])], [1]);
    expect(barOf({ status: never, results: [], last: null, inGame: false }).kind, "a race never run is next").toBe("next");
  });

  it("is done once every start ran or was passed", () => {
    const all = round([launch([0], false, true), launch([1], true)]);
    expect(barOf({ status: all, results: [], last: null, inGame: false }).kind).toBe("done");
    expect(barOf({ status: undefined, results: [], last: null, inGame: false }).kind).toBe("none");
  });
});

describe("a session's mark on the strip", () => {
  it("follows its results, the start in the game and the next one", () => {
    const status = round([launch([0, 1], true), launch([2]), launch([3])]);
    const results = [result(0), result(1, 10, true)];
    const next = barOf({ status, results, last: null, inGame: false });
    expect([0, 1, 2, 3].map((r) => sessionMark(r, status, results, next))).toEqual([
      "run",
      "simulated",
      "next",
      "upcoming",
    ]);
    const live = barOf({ status, results, last: journal([2], { ended_at: null }), inGame: true });
    expect(sessionMark(2, status, results, live)).toBe("live");
    const passed = round([launch([0], false, true), launch([1], true)]);
    expect(sessionMark(0, passed, [result(1)], { kind: "done" })).toBe("passed");
  });
});

// CHAMP§14.4ter: the draw leaves the player at the laps they ran, retired;
// they are not even at the start of a race they never ran.
describe("a race about to be simulated", () => {
  it("was begun only when it left lines in this very round", () => {
    expect(begun([result(1, 4)], "r1", 1), "left on lap 4").toBe(true);
    expect(begun([result(1, 0)], "r1", 1), "left before a lap: the player started").toBe(true);
    expect(begun([result(0)], "r1", 1), "only the qualifying was run").toBe(false);
    expect(begun([result(1)], "r2", 1), "another round's race").toBe(false);
  });
});

describe("skipping a round (CHAMP§14.4bis)", () => {
  it("is refused by what is wrong with the entries, not by a track too small", () => {
    expect(canSkip([{ severity: "blocking", round_id: "r" }])).toBe(true);
    expect(canSkip([{ severity: "warning", round_id: null }])).toBe(true);
    expect(canSkip([{ severity: "blocking", round_id: null }])).toBe(false);
  });

  it("says the player retires from a race they left, and is not at the start of the others", () => {
    expect(skipConfirm([result(1, 4)], "r1", [1, 2])).toEqual({ key: "championship.skip.confirmLeft", left: [1] });
    expect(skipConfirm([result(0)], "r1", [1, 2])).toEqual({ key: "championship.skip.confirm", left: [] });
  });
});

describe("the second gesture of the next start", () => {
  it("passes a practice to the session after it, or to the next start", () => {
    expect(skipOf([0, 1, 2], GP, [launch([0, 1, 2])])).toEqual({ kind: "practice", from: 1 });
    const alone = [launch([0]), launch([1, 2])];
    expect(skipOf([0], GP, alone)).toEqual({ kind: "practice", from: null });
    expect(skipOf([0], ["practice"], [launch([0])]), "nothing to pass to").toBeNull();
  });

  it("simulates a race without the player, and offers nothing before a qualifying", () => {
    expect(skipOf([1], SPRINT, [])).toEqual({ kind: "simulate", race: 1 });
    expect(skipOf([0], SPRINT, [])).toBeNull();
  });

  it("passes a qualifying, a knockout's later stages with it, then leaves the race to run", () => {
    expect(passable([0, 1, 2], GP, []), "past its practice too").toEqual([1]);
    expect(passable([2], GP, []), "none before a race").toEqual([]);
    const stages = [0, 1, 2].map((session) => ({ session, cars: 10 }));
    const q: SessionKind[] = ["qualifying", "qualifying", "qualifying", "race"];
    expect(passable([1], q, [stages]), "Q1 run, Q2 and Q3 go together").toEqual([1, 2]);

    const status = round([launch([0, 1, 2])]);
    const bar = barOf({ status, results: [result(1, 0, true)], last: null, inGame: false });
    expect(bar.kind === "next" && bar.from, "the race of the same start").toBe(2);
  });
});

describe("the fallback of an interrupted session", () => {
  it("starts the race from the standings after a qualifying, simulates a race", () => {
    expect(fallbackOf([0], SPRINT)).toEqual({ kind: "standings_grid", race: 1 });
    expect(fallbackOf([2], SPRINT)).toEqual({ kind: "simulate", race: 2 });
    expect(fallbackOf([0], ["practice", "race"]), "a practice has none").toBeNull();
  });
});

describe("a start the game does not end where the round does", () => {
  // DISC§9.2: Quick Drive closes a qualifying on a race that counts for nothing.
  it("is one with a qualifying and no race", () => {
    expect(endsOnQualifying([1], ["practice", "qualifying", "race"])).toBe(true);
    expect(endsOnQualifying([0, 1], ["practice", "qualifying", "race"])).toBe(true);
    expect(endsOnQualifying([1, 2], ["practice", "qualifying", "race"]), "the race is the round's").toBe(false);
    expect(endsOnQualifying([0], ["practice", "qualifying", "race"]), "a practice alone").toBe(false);
  });
});
