import { describe, expect, it } from "vitest";
import { carsPerTeam, drawField, drawnTeams, placeFor, planOfSize, seasonEntries, teamCars, type FieldInput } from "./fieldDraw";
import type { DriverCategory, Entry } from "./championship";
import { blankEntry } from "./edit";

/** A library made for the test: `car` to its number of liveries. */
function field(cars: Record<string, number>, over: Partial<FieldInput> = {}, places = 6): FieldInput {
  return {
    plan: { counts: { "": places }, perTeam: 2, teamed: null },
    categories: [],
    playerCategory: null,
    inTeams: true,
    playerCar: "mine",
    playerSkin: null,
    pool: Object.keys(cars),
    sameCar: null,
    liveries: Object.fromEntries(Object.entries(cars).map(([id, n]) => [id, Array.from({ length: n }, (_, i) => `${id}_${i}`)])),
    close: {},
    classOf: {},
    byHand: {},
    ...over,
  };
}
const seats = (input: FieldInput) => drawField(input).units.map((u) => u.entries.map((e) => e.skin));
const skins = (input: FieldInput) => drawField(input).entries.map((e) => `${e.car_id}:${e.skin}`);

describe("the field drawn by teams (CHAMP§14.1bis)", () => {
  it("a team runs one car, in as many liveries as places, the player's first", () => {
    expect(seats(field({ a: 5, mine: 5, b: 5, c: 5 }))).toEqual([
      ["mine_0", "mine_1"],
      ["a_0", "a_1"],
      ["b_0", "b_1"],
    ]);
    expect(drawField(field({ a: 5, mine: 5, b: 5, c: 5 })).unused, "no team left for it").toEqual(["c"]);
  });

  it("eleven teams of the 2026 field are eleven different cars", () => {
    const cars = Object.fromEntries(["mine", ..."abcdefghijklm"].map((id) => [id, 3]));
    const draw = drawField(field(cars, {}, 22));
    expect(draw.units.length).toBe(11);
    expect(draw.units.every((u) => u.entries.every((e) => e.car_id === u.car)), "one car a team").toBe(true);
    expect(new Set(draw.units.map((u) => u.car)).size).toBe(11);
    expect(draw.unused).toEqual(["k", "l", "m"]);
  });

  it("too few cars: a second team takes the same one, with its next liveries", () => {
    expect(seats(field({ mine: 3, a: 4 }))).toEqual([
      ["mine_0", "mine_1"],
      ["a_0", "a_1"],
      ["a_2", "a_3"],
    ]);
  });

  it("too few liveries: the team completes with the closest car, in year then in kg/hp", () => {
    const close = {
      a: { year: 2020, ratio: 1 },
      mine: { year: 2026, ratio: 1 },
      old: { year: 2010, ratio: 1 },
      heavy: { year: 2021, ratio: 2 },
      light: { year: 2021, ratio: 1.1 },
    };
    const cars = { mine: 2, a: 1, old: 2, heavy: 2, light: 2 };
    expect(seats(field(cars, { close }, 4)), "of the closest year, the closest kg/hp").toEqual([
      ["mine_0", "mine_1"],
      ["a_0", "light_0"],
    ]);
  });

  it("the player's team completes too, and their livery is never an opponent's", () => {
    expect(seats(field({ mine: 1, a: 4 }, {}, 4))).toEqual([
      ["mine_0", "a_2"],
      ["a_0", "a_1"],
    ]);
    const all = skins(field({ mine: 2, a: 2 }, { playerSkin: "mine_1" }, 10));
    expect(all.filter((s) => s === "mine:mine_1").length, "the player's alone, liveries repeating").toBe(1);
  });

  it("no livery comes twice while the pool has one left", () => {
    for (const cars of [{ mine: 1, a: 3, b: 1, c: 7 }, { a: 1, b: 1, c: 10 }, { mine: 12 }] as Record<string, number>[]) {
      const all = skins(field({ mine: 1, ...cars }, { pool: Object.keys(cars) }, 12));
      expect(new Set(all).size, JSON.stringify(cars)).toBe(12);
    }
  });

  it("a single car of a single livery still fills the field", () => {
    expect(skins(field({ mine: 1 }, {}, 4)), "the game's own livery").toEqual([
      "mine:mine_0", "mine:null", "mine:null", "mine:null",
    ]);
    expect(skins(field({ a: 1 }, { liveries: {} }, 4)).length, "nothing read of the liveries").toBe(4);
    expect(drawField(field({}, {}, 4)).entries.length, "an empty pool: the player alone").toBe(1);
  });

  it("without teams, the cars go round the pool, a car out of liveries passed over", () => {
    expect(skins(field({ mine: 2, a: 1, b: 3 }, { inTeams: false }, 7))).toEqual([
      "mine:mine_0", "mine:mine_1", "a:a_0", "b:b_0", "b:b_1", "b:b_2", "mine:mine_1",
    ]);
  });

  it("the same car keeps the teams read in its liveries", () => {
    const sameCar = ["red_1", "red_2", "blue_1", "blue_2"];
    const input = field({ mine: 4 }, { sameCar }, 4);
    expect(seats(input)).toEqual([["red_1", "red_2"], ["blue_1", "blue_2"]]);
    const facts = sameCar.map((id) => ({ id, team: id.split("_")[0] }));
    expect(drawnTeams(drawField(input).units, facts, (id) => id).map((x) => x.name)).toEqual(["red", "blue"]);
  });

  it("a per-class field applies the rule in each class, its lone cars after its teams", () => {
    const classOf = { mine: "gt3", g1: "gt3", g2: "gt3", h1: "hyper", h2: "hyper" };
    const input = field(
      { mine: 2, h1: 1, g1: 4, h2: 4, g2: 4 },
      {
        classOf,
        plan: {
          counts: { hyper: 3, gt3: 4 },
          perTeam: 2,
          teamed: null,
          classes: {
            hyper: { teams: 1, cars_per_team: 2, others: { independent: 1 } },
            gt3: { teams: 2, cars_per_team: 2, others: {} },
          },
        },
      },
    );
    const draw = drawField(input);
    expect(draw.units.map((u) => [u.classId, u.team, u.entries.map((e) => e.skin)])).toEqual([
      ["gt3", true, ["mine_0", "mine_1"]],
      ["gt3", true, ["g1_0", "g1_1"]],
      ["hyper", true, ["h1_0", "h2_0"]],
      ["hyper", false, ["h2_1"]],
    ]);
    expect(draw.unused).toEqual(["g2"]);
  });

  it("every class at 0 car still seats a player whose car has no class", () => {
    const plan = {
      counts: { gt3: 0, hyper: 0 },
      perTeam: 2,
      teamed: null,
      classes: { gt3: { teams: 2, cars_per_team: 2, others: {} }, hyper: { teams: 1, cars_per_team: 2, others: {} } },
    };
    const draw = drawField(field({ mine: 2, g1: 2 }, { classOf: { g1: "gt3" }, plan }));
    expect(draw.units.map((u) => [u.classId, u.entries.map((e) => e.car_id)])).toEqual([["gt3", ["mine"]]]);
  });

  it("only the category in teams is in teams, the independents take the cars left", () => {
    const categories = ["works", "independent"].map((id) => ({ id, ai_level: [80, 90] }) as DriverCategory);
    const plan = { counts: { works: 4, independent: 2 }, perTeam: 2, teamed: "works" };
    const cars = { mine: 3, a: 3, b: 3 };
    const draw = drawField(field(cars, { categories, plan, playerCategory: "works" }));
    expect(draw.units.map((u) => [u.team, u.car, u.entries[0].category])).toEqual([
      [true, "mine", "works"],
      [true, "a", "works"],
      [false, "b", "independent"],
      [false, "mine", "independent"],
    ]);
    const lone = drawField(field(cars, { categories, plan, playerCategory: "independent" }));
    expect(lone.units.filter((u) => u.team).every((u) => u.entries.every((e) => !e.is_player)), "alone by their category").toBe(true);
  });

  it("a car put by hand takes one team, the others keep theirs", () => {
    const cars = { mine: 2, a: 4, b: 4, c: 4 };
    const before = drawField(field(cars));
    const key = placeFor(before, "", {})!;
    expect(key, "the last team").toBe(before.units[2].key);
    const after = drawField(field(cars, { byHand: { [key]: "c" } }));
    expect(after.units.map((u) => u.car)).toEqual(["mine", "a", "c"]);
    expect(after.unused, "the one it replaced").toEqual(["b"]);
    expect(placeFor(after, "", { [key]: "c" }), "the next one in keeps it").toBe(before.units[1].key);
  });

  it("replacing a team's car moves no other team", () => {
    const cars = { mine: 2, a: 4, b: 4, c: 4, d: 4 };
    const draw = drawField(field(cars, { byHand: { "/team1": "d" } }, 8));
    expect(draw.units.map((u) => u.car)).toEqual(["mine", "d", "b", "c"]);
    expect(draw.unused, "the replaced one").toEqual(["a"]);
    const twice = drawField(field(cars, { byHand: { "/team1": "b" } }, 8));
    expect(twice.units.map((u) => u.entries.map((e) => e.skin)), "a car already out: its next liveries").toEqual([
      ["mine_0", "mine_1"],
      ["b_2", "b_3"],
      ["b_0", "b_1"],
      ["c_0", "c_1"],
    ]);
    const alone = drawField(field(cars, { inTeams: false, byHand: { "/car2": "d" } }, 4));
    expect(alone.units.map((u) => u.car), "on their own too").toEqual(["mine", "mine", "d", "b"]);
  });

  it("a car from outside the pool comes in by hand, in its own liveries", () => {
    const input = field({ mine: 2, a: 4 }, { byHand: { "/team1": "f2" } }, 4);
    input.liveries = { ...input.liveries, f2: ["x", "y"] };
    expect(skins(input).slice(2)).toEqual(["f2:x", "f2:y"]);
  });

  it("two teams of the same car have two names", () => {
    const { units } = drawField(field({ mine: 2, a: 4 }));
    expect(drawnTeams(units, null, (id) => `${id} Team`).map((x) => x.name)).toEqual(["mine Team", "a Team", "a Team 2"]);
  });

  it("the same input draws the same field: what is shown is what is created", () => {
    const input = field({ mine: 2, a: 1, b: 9 }, {}, 14);
    expect(drawField(input)).toEqual(drawField(input));
  });
});

describe("a season's field drawn again from the library (CHAMP§7.1)", () => {
  const cars = { mine: 5, a: 5, b: 5, c: 5 };
  const me: Entry = { ...blankEntry("me", "mine", true), team_id: "t2", ballast: 10 };

  it("gives each of the season's teams one car, the player keeping line and team", () => {
    const got = seasonEntries({ entries: [me], team_ids: ["t1", "t2", "t3"] }, drawField(field(cars, { pool: ["a", "b", "c"] })));
    expect(got.map((e) => [e.team_id, e.car_id])).toEqual([
      ["t2", "mine"], ["t2", "mine"], ["t1", "a"], ["t1", "a"], ["t3", "b"], ["t3", "b"],
    ]);
    expect(got[0]).toMatchObject({ id: "me", ballast: 10, skin: "mine_0" });
    expect(new Set(got.map((e) => e.id)).size, "ids of their own").toBe(6);
  });

  it("leaves without a team the cars past the season's teams", () => {
    const got = seasonEntries({ entries: [me], team_ids: ["t2", "t1"] }, drawField(field(cars)));
    expect(got.slice(4).map((e) => e.team_id)).toEqual([null, null]);
  });

  const run = (car: string, team: string, n = 2) =>
    Array.from({ length: n }, (_, i): Entry => ({ ...blankEntry(`${team}${i}`, car, false), team_id: team }));

  it("a team whose car is drawn again keeps it, the other cars go to the teams left", () => {
    const season = {
      entries: [me, ...run("a", "t1"), ...run("b", "t3"), ...run("gone", "t4")],
      team_ids: ["t1", "t2", "t3", "t4"],
    };
    const got = seasonEntries(season, drawField(field(cars, { pool: ["c", "b", "a"] }, 8)));
    const carsOf = (team: string) => [...new Set(got.filter((e) => e.team_id === team).map((e) => e.car_id))];
    expect({ t1: carsOf("t1"), t2: carsOf("t2"), t3: carsOf("t3"), t4: carsOf("t4") }).toEqual({
      t1: ["a"],
      t2: ["mine"],
      t3: ["b"],
      t4: ["c"],
    });
    expect([...teamCars(season)], "the player's team is not asked").toEqual([["t1", "a"], ["t3", "b"], ["t4", "gone"]]);
  });

  it("two teams of the same car keep one each", () => {
    const season = { entries: [me, ...run("a", "t1"), ...run("a", "t3")], team_ids: ["t1", "t3", "t2"] };
    const got = seasonEntries(season, drawField(field({ mine: 2, a: 4 }, { pool: ["a"] })));
    expect(got.map((e) => e.team_id)).toEqual(["t2", "t2", "t1", "t1", "t3", "t3"]);
  });

  it("draws as many cars a team as the season's have", () => {
    const team_ids = ["t1", "t2", "t3", "t4", "t5"];
    const ones = { entries: [me, ...["t1", "t3", "t4", "t5"].flatMap((id) => run("a", id, 1))], team_ids };
    expect(carsPerTeam(ones)).toBe(1);
    const got = seasonEntries(ones, drawField(field(cars, { plan: planOfSize([], null, 5, carsPerTeam(ones)) })));
    expect(got.map((e) => e.team_id).sort(), "five full teams, none empty").toEqual(team_ids);
    const threes = { entries: [me, ...run("a", "t1", 3), ...run("b", "t3", 3)], team_ids: ["t2", "t1", "t3"] };
    expect(carsPerTeam(threes), "the player's team, still short, is not the rule").toBe(3);
    expect(carsPerTeam({ entries: [me], team_ids: [] }), "no team: the shipped shape's").toBeNull();
  });

  it("an empty pool gives the player alone", () => {
    expect(drawField(field(cars, { pool: [] })).entries).toHaveLength(1);
  });

  it("keeps the real field's shape at another size, its lone cars in proportion", () => {
    const categories = [{ id: "works" }, { id: "private" }] as DriverCategory[];
    const real = { teams: 8, cars_per_team: 2, others: { private: 4 } };
    expect(planOfSize(categories, real, 20).counts).toEqual({ works: 16, private: 4 });
    expect(planOfSize(categories, real, 10).counts).toEqual({ works: 8, private: 2 });
    expect(planOfSize(categories, real, 24).counts, "the extra cars go in teams").toEqual({ works: 20, private: 4 });
    expect(planOfSize([], null, 7)).toMatchObject({ counts: { "": 7 }, perTeam: 2 });
  });
});
