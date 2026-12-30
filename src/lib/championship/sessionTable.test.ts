import { describe, expect, it } from "vitest";
import type { ChampionshipView, Classified, RoundView, ScoredSession, SessionKind } from "./championship";
import { followed, tableLines } from "./sessionTable";

const car = (entry_id: string, position: number, more: Partial<Classified> = {}): Classified => ({
  entry_id,
  position,
  game_position: position,
  laps: 20,
  best_lap_ms: 90_000 + position,
  total_ms: 1_800_000 + position * 1000,
  dnf: false,
  disqualified: false,
  not_scored: false,
  absent: false,
  laps_led: 0,
  points: 0,
  class_position: null,
  class_points: 0,
  ...more,
});
const session = (rank: number, kind: SessionKind, cars: Classified[]): ScoredSession => ({ round_id: "r", session: rank, kind, cars });
const view = (sessions: ScoredSession[], more: { stages?: number[]; start?: string[]} = {}) =>
  ({
    standings: { sessions },
    starts: more.start ? [{ round_id: "r", session: sessions[0].session, order: more.start }] : [],
    rounds: [{ round_id: "r", knockouts: more.stages ? [more.stages.map((x) => ({ session: x, cars: 0 }))] : [] } as unknown as RoundView],
  }) as unknown as ChampionshipView;

describe("a race's table", () => {
  // CHAMP§14.3: seconds on the same lap, laps beyond, the lap of a retirement.
  it("says how far behind the first each car is", () => {
    const s = session(2, "race", [
      car("a", 1),
      car("b", 2),
      car("c", 3, { laps: 18 }),
      car("d", 4, { laps: 16, dnf: true }),
      car("e", 5, { disqualified: true }),
    ]);
    const lines = tableLines(view([s]), s);
    expect(lines.map((l) => l.behind)).toEqual([
      { kind: "ran", laps: 20 },
      { kind: "time", ms: 1000 },
      { kind: "laps", laps: 2 },
      { kind: "dnf", lap: 17 },
      { kind: "dsq" },
    ]);
    expect(lines.map((l) => l.position)).toEqual([1, 2, 3, null, null]);
    expect(lines.every((l) => l.moved === null), "no grid known: nothing gained nor lost").toBe(true);
  });

  // CHAMP§14.2: seventh overall and second of their class is « P2 · 18 pts »,
  // never the place of one table with the points of the other.
  it("gives the player's place and points in one table, their class's when they have one", () => {
    expect(followed(car("me", 7, { points: 6, class_position: 2, class_points: 18 }))).toEqual({ place: 2, points: 18 });
    expect(followed(car("me", 7, { points: 6 }))).toEqual({ place: 7, points: 6 });
  });

  it("counts the places from the grid that started, and marks the best lap", () => {
    const s = session(2, "race", [car("a", 1), car("b", 2, { best_lap_ms: 80_000 }), car("c", 3), car("late", 4)]);
    const lines = tableLines(view([s], { start: ["c", "b", "a"] }), s);
    expect(lines.map((l) => l.moved)).toEqual([2, 0, -2, null]);
    expect(lines.filter((l) => l.fastest).map((l) => l.car.entry_id)).toEqual(["b"]);
  });

  // CHAMP§14.4bis: a round skipped is no retirement of the player's.
  it("says the player was not at the start of a race drawn without them", () => {
    const s = session(2, "race", [car("a", 1), car("b", 2, { dnf: true, laps: 0 }), car("me", 3, { dnf: true, laps: 0, absent: true })]);
    expect(tableLines(view([s]), s).map((l) => l.behind?.kind)).toEqual(["ran", "dnf", "absent"]);
  });

  it("no lap timed: no best lap, no gap", () => {
    const s = session(2, "race", [car("a", 1, { best_lap_ms: null, total_ms: 0 }), car("b", 2, { best_lap_ms: null, total_ms: 0 })]);
    const lines = tableLines(view([s]), s);
    expect(lines.map((l) => l.fastest)).toEqual([false, false]);
    expect(lines[1].behind).toBeNull();
  });
});

describe("a qualifying's table", () => {
  // DISC§9.4: Q3's table goes on with the cars Q2 then Q1 left behind.
  it("says the stage each car reached, the cars knocked out after", () => {
    const q1 = session(0, "qualifying", [car("a", 1), car("b", 2), car("c", 3), car("d", 4)]);
    const q2 = session(1, "qualifying", [car("b", 1), car("a", 2), car("c", 3)]);
    const q3 = session(2, "qualifying", [car("a", 1), car("b", 2)]);
    const v = view([q1, q2, q3], { stages: [0, 1, 2] });
    const got = (s: ScoredSession) => tableLines(v, s).map((l) => [l.car.entry_id, l.position, l.stage, l.session]);
    expect(got(q3)).toEqual([
      ["a", 1, 3, 2],
      ["b", 2, 3, 2],
      ["c", 3, 2, 1],
      ["d", 4, 1, 0],
    ]);
    expect(got(q1).map((x) => x[2]), "the first stage says how far each went").toEqual([3, 3, 2, 1]);
    expect(tableLines(v, q3)[1].behind).toEqual({ kind: "time", ms: 1 });
  });

  // A place alone would pass for one earned on a lap.
  it("says which cars set no time", () => {
    const none = { best_lap_ms: null, total_ms: 0 };
    const q = session(1, "qualifying", [car("a", 1), car("b", 2), car("me", 3, none)]);
    expect(tableLines(view([q]), q).map((l) => l.behind?.kind)).toEqual([undefined, "time", "no_time"]);
    const empty = session(1, "qualifying", [car("a", 1, none)]);
    expect(tableLines(view([empty]), empty)[0].behind, "nobody did").toEqual({ kind: "no_time" });
  });

  it("an ordinary one has no stage", () => {
    const q = session(1, "qualifying", [car("a", 1), car("b", 2)]);
    expect(tableLines(view([q]), q).map((l) => l.stage)).toEqual([null, null]);
  });
});
