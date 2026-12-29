import { describe, expect, it } from "vitest";
import type { Standings } from "./championship";
import { carBeside, driverName, moves, penaltyValue, playerTable } from "./standingsView";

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
  });
});

describe("a penalty's value", () => {
  it("writes the value after the type, nothing for a disqualification", () => {
    expect(penaltyValue({ type: "time_added", seconds: 5 })).toBe(" +5 s");
    expect(penaltyValue({ type: "points_deducted", points: 3 })).toBe(" −3");
    expect(penaltyValue({ type: "disqualified" })).toBe("");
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
