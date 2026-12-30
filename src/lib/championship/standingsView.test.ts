import { describe, expect, it } from "vitest";
import type { Standings } from "./championship";
import { carBeside, driverName, evolution, gapToLeader, homeTable, honour, moves, penaltyValue, playerStanding, playerTable, podiums } from "./standingsView";

const table = (rows: [string, number, number][]): Standings => ({
  drivers: rows.map(([entry_id, position, points]) => ({ entry_id, position, points, wins: 0, rounds: [], penalties: [] })),
  teams: [],
  sessions: [],
  rounds_run: 0,
  classes: [],
});

describe("the standings after a launch", () => {
  // CHAMP§14.4: what the launch gave, and the places it moved.
  it("says the points gained and the places moved", () => {
    const before = table([
      ["a", 1, 25],
      ["b", 2, 18],
    ]);
    const after = table([
      ["b", 1, 43],
      ["a", 2, 43],
    ]);
    const m = moves(before, after);
    expect(m[0]).toEqual({ entry_id: "b", position: 1, points: 43, gained: 25, moved: 1 });
    expect(m[1]).toEqual({ entry_id: "a", position: 2, points: 43, gained: 18, moved: -1 });
  });
});

describe("the standings tab", () => {
  // CHAMP§14.2: the evolution since the round before, none after one round.
  it("counts the places moved since the round before", () => {
    const standings = table([
      ["b", 1, 43],
      ["a", 2, 43],
    ]);
    const previous = table([
      ["a", 1, 25],
      ["b", 2, 18],
    ]);
    expect(evolution({ standings, previous }, -1)).toEqual({ b: 1, a: -1 });
    expect(evolution({ standings, previous: null }, -1)).toEqual({});
  });

  // DISC§4.9: a final phase resets points, the places no longer follow them.
  it("gives a gap to all but the first, and none where the points say otherwise", () => {
    const s = table([
      ["a", 1, 50.5],
      ["b", 2, 40],
      ["c", 3, 90],
    ]);
    expect(s.drivers.map((d) => gapToLeader(s, d))).toEqual([null, 10.5, null]);
  });

  // CHAMP§14.2: the season's tally; a sprint and a retirement give none.
  it("counts the podiums of the main races", () => {
    const race = (kind: string, position: number, class_position: number, dnf = false) => ({
      kind,
      cars: [{ entry_id: "me", position, class_position, dnf, disqualified: false }],
    });
    const s = { sessions: [race("race", 2, 1), race("race", 5, 3), race("sprint_race", 1, 1), race("race", 3, 2, true)] };
    const all = s as unknown as Standings;
    expect([podiums(all, "me", false), podiums(all, "me", true)]).toEqual([1, 2]);
  });

  // CHAMP§9.3: a sprint won is no win, its main position is another.
  it("marks the main race's win and podium", () => {
    expect([1, 3, 4, null].map((main_position) => honour({ main_position }))).toEqual(["win", "podium", null, null]);
  });
});

describe("the table the result screen follows", () => {
  // CHAMP§14.4: the player's finest class, else the overall table.
  it("takes the last class the player runs in", () => {
    const s = table([["me", 1, 0]]);
    expect(playerTable(s, "me")).toBe(-1);
    s.classes = [
      {
        key: { car_class: "gt3", category: null },
        drivers: table([["me", 1, 0]]).drivers,
        teams: [],
      },
      {
        key: { car_class: null, category: "pro" },
        drivers: table([["me", 1, 0]]).drivers,
        teams: [],
      },
      {
        key: { car_class: null, category: "bronze" },
        drivers: table([["x", 1, 0]]).drivers,
        teams: [],
      },
    ];
    expect(playerTable(s, "me")).toBe(1);
    expect(homeTable(s, false, "me"), "no overall table: the home shows the player's class").toBe(1);
    expect(homeTable(s, true, "me"), "the ruleset keeps an overall one").toBe(-1);
  });
});

describe("the player's rank", () => {
  it("is their class's in a season with classes, not the overall one", () => {
    const s = table([["x", 1, 9], ["me", 2, 0]]);
    s.classes = [{ key: { car_class: "gt3", category: null }, drivers: table([["me", 1, 0]]).drivers, teams: [] }];
    expect(playerStanding(s, "me")?.position).toBe(1);
  });
});

describe("a penalty's value", () => {
  it("writes the value after the type, nothing for a disqualification", () => {
    expect(penaltyValue({ type: "time_added", seconds: 5 })).toBe(" +5 s");
    expect(penaltyValue({ type: "points_deducted", points: 3 })).toBe(" −3");
    expect(penaltyValue({ type: "disqualified" })).toBe("");
    expect(penaltyValue({ type: "not_scored" })).toBe("");
    expect(penaltyValue({ type: "laps_lost", laps: 2, after: 3 })).toBe(" −2");
  });
});

describe("a driver's name", () => {
  // CHAMP§9.3: the view names everyone, the screen says "you".
  it("says you for the player, their crew after, and the view's name for the others", () => {
    const drivers = { p: "Mate", solo: "", a: "Own", b: "Car #12" };
    expect(driverName(drivers, "p", "p", "You")).toBe("You / Mate");
    expect(driverName(drivers, "solo", "solo", "You")).toBe("You");
    expect(driverName(drivers, "a", "p", "You")).toBe("Own");
    expect(driverName(drivers, "gone", "p", "You"), "never empty").toBe("gone");
  });

  it("says the car beside the name, unless it already stands for it", () => {
    expect(carBeside("Own", "Car")).toBe("Car");
    expect(carBeside("Car", "Car")).toBe("");
    expect(carBeside("Car #12", "Car"), "told apart by its number").toBe("");
  });
});
