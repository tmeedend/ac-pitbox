import { describe, expect, it } from "vitest";
import type { Entry, Team } from "./championship";
import { fieldGroups, fieldRow, fieldShape, lotOf, patchEntry, putCar, putCars, savedTeams, teamsListed, teamsOfDiscipline } from "./field";

const entry = (id: string, team_id: string | null, guest = false): Entry => ({
  id,
  is_player: false,
  driver_name: "",
  nationality: null,
  car_id: "car",
  skin: null,
  team_id,
  ballast: 0,
  restrictor: 0,
  ai_level: null,
  aggression: null,
  hand_edited: [],
  car_class: null,
  category: null,
  crew: [],
  guest,
});

const team = (id: string): Team => ({ id, name: id, color: "#fff", has_logo: false });
const teams = [team("beamer"), team("pageau"), team("rossa")];

describe("the field grouped by team (CHAMP§4)", () => {
  it("lists the entered teams in their order, then the cars without a team, then the guests", () => {
    const groups = fieldGroups(
      [entry("a", "pageau"), entry("b", null), entry("c", "beamer"), entry("d", "beamer", true), entry("e", "pageau")],
      teams,
      ["beamer", "pageau"],
    );
    expect(groups.map((g) => (g.kind === "team" ? g.team.id : g.kind)), "order of the groups").toEqual([
      "beamer",
      "pageau",
      "alone",
      "guests",
    ]);
    expect(groups[1].entries.map((e) => e.id), "a team's cars, in the field's order").toEqual(["a", "e"]);
    expect(groups[3].entries.map((e) => e.id), "a guest is a guest before being of a team").toEqual(["d"]);
  });

  it("shows an entered team with no car, and a car's team that the season does not enter", () => {
    const groups = fieldGroups([entry("a", "rossa")], teams, ["beamer"]);
    expect(groups.map((g) => (g.kind === "team" ? `${g.team.id}:${g.entries.length}` : g.kind))).toEqual([
      "beamer:0",
      "rossa:1",
    ]);
  });

  it("counts a car whose team is gone from the library as without a team", () => {
    const groups = fieldGroups([entry("a", "deleted")], teams, []);
    expect(groups.map((g) => g.kind)).toEqual(["alone"]);
  });
});

describe("the field's shape", () => {
  it("says the size teams share, and none when they differ", () => {
    const even = fieldShape(fieldGroups([entry("a", "beamer"), entry("b", "beamer"), entry("c", "pageau"), entry("d", "pageau"), entry("e", null)], teams, ["beamer", "pageau"]));
    expect(even, "two teams of two and one alone").toEqual({ cars: 5, teams: 2, teamSize: 2, alone: 1, guests: 0 });
    const uneven = fieldShape(fieldGroups([entry("a", "beamer"), entry("b", "beamer"), entry("c", "pageau")], teams, ["beamer", "pageau"]));
    expect(uneven.teamSize, "a team of two and a team of one").toBeNull();
  });

  it("leaves an empty team out of the count", () => {
    expect(fieldShape(fieldGroups([entry("a", "beamer")], teams, ["beamer", "pageau"])).teams).toBe(1);
  });
});

describe("the saved teams (CHAMP§4)", () => {
  it("groups the library's teams the season does not enter by the seasons entering them", () => {
    const groups = savedTeams(teams, ["beamer"], { pageau: ["F1 1991", "test"], rossa: ["F1 1991"] });
    expect(groups.map((g) => [g.season, g.teams.map((t) => t.id)])).toEqual([
      ["F1 1991", ["pageau", "rossa"]],
      ["test", ["pageau"]],
    ]);
  });

  it("puts the teams no season enters last, under no season", () => {
    const groups = savedTeams(teams, ["beamer"], { rossa: ["F1 1991"] });
    expect(groups.map((g) => [g.season, g.teams.map((t) => t.id)])).toEqual([
      ["F1 1991", ["rossa"]],
      [null, ["pageau"]],
    ]);
  });
});

describe("the saved teams by discipline (CHAMP§14.1bis)", () => {
  it("offers the teams of the same discipline's seasons, every team when asked", () => {
    const seen = { rossa: ["grand_prix"], beamer: ["touring"], pageau: ["touring", "grand_prix"] };
    const ids = (all: boolean) => teamsOfDiscipline(teams, "grand_prix", seen, all).map((t) => t.id);
    expect(ids(false), "the Grand Prix teams only").toEqual(teams.filter((t) => t.id === "rossa" || t.id === "pageau").map((t) => t.id));
    expect(ids(true), "all of them").toEqual(teams.map((t) => t.id));
  });
});

describe("the Teams window (CHAMP§14.1bis)", () => {
  const seen = { rossa: ["grand_prix"], beamer: ["touring"] };
  it("puts the season's own teams first, whatever their discipline", () => {
    expect(teamsListed(teams, ["beamer"], "grand_prix", seen, false, "").map((t) => t.id)).toEqual(["beamer", "rossa"]);
  });
  it("finds a team by its name, among all of them when asked", () => {
    const named = teams.map((tm) => ({ ...tm, name: tm.id === "pageau" ? "Équipe Pageau" : tm.name }));
    expect(teamsListed(named, [], "grand_prix", seen, true, "pageau").map((t) => t.id)).toEqual(["pageau"]);
  });
});

describe("an entry as a row of the shared opponents table (CHAMP§7)", () => {
  const same = (raw: string) => raw;

  it("shows an entry nobody named or set as left to the livery and the season", () => {
    const row = fieldRow(entry("a", null), same);
    expect(row.driver_name, "an empty name is not a name").toBeNull();
    expect([row.nationality, row.ai_level, row.aggression]).toEqual([null, null, null]);
  });

  it("shows an imported country under the game's own name", () => {
    const e = { ...entry("a", null), nationality: "FRA" };
    expect(fieldRow(e, () => "France").nationality).toBe("France");
  });

  it("shows a saved ballast beyond the cell's range as it is", () => {
    expect(fieldRow({ ...entry("a", null), ballast: 260 }, same).ballast).toBe(260);
  });

  it("writes a cell back and marks what the hierarchy and the generator would write over", () => {
    const e = entry("a", null);
    patchEntry(e, { ballast: 40 });
    patchEntry(e, { driver_name: "Ann" });
    patchEntry(e, { nationality: "France" });
    expect([e.ballast, e.driver_name, e.nationality]).toEqual([40, "Ann", "France"]);
    expect(e.hand_edited, "a country is never written over").toEqual(["ballast", "name"]);
  });

  it("gives an emptied cell back, and only that cell", () => {
    const e = { ...entry("a", null), driver_name: "Ann", ai_level: 90, aggression: 50, skin: "red" };
    patchEntry(e, { ai_level: null });
    patchEntry(e, { driver_name: null });
    patchEntry(e, { car_skin: null });
    expect([e.ai_level, e.driver_name, e.skin, e.aggression]).toEqual([null, "", null, 50]);
  });

  it("keeps a typed AI level in Content Manager's range", () => {
    const e = entry("a", null);
    patchEntry(e, { ai_level: 45 });
    expect(e.ai_level).toBe(70);
  });

  it("drops the livery with the car, and nothing when the car is the same", () => {
    const e = { ...entry("a", null), skin: "red" };
    putCar(e, "car");
    expect([e.skin, e.hand_edited]).toEqual(["red", []]);
    putCar(e, "other");
    expect([e.car_id, e.skin, e.hand_edited]).toEqual(["other", null, ["car"]]);
  });
});

describe("one car for several entries (CHAMP§7)", () => {
  const all = new Set(["a", "b", "c", "d"]);
  const skins = (entries: Entry[]) => entries.map((e) => `${e.car_id}:${e.skin}`);

  it("changes only the entries picked, each in a livery nobody wears", () => {
    const field = [entry("a", null), entry("b", null), entry("c", null), { ...entry("d", null), car_id: "gt3", skin: "red" }];
    putCars(field, new Set(["a", "c"]), "gt3", ["red", "blue", "green"]);
    expect(skins(field)).toEqual(["gt3:blue", "car:null", "gt3:green", "gt3:red"]);
  });

  it("leaves an entry already in that car as it is", () => {
    const field = [{ ...entry("a", null), car_id: "gt3", skin: "red" }, entry("b", null)];
    putCars(field, all, "gt3", ["blue", "red"]);
    expect(skins(field)).toEqual(["gt3:red", "gt3:blue"]);
    expect(field[0].hand_edited, "nothing typed on it").toEqual([]);
  });

  it("starts the liveries over when they run out, without the player's", () => {
    const field = [entry("a", null), entry("b", null), { ...entry("c", null), is_player: true }, entry("d", null)];
    putCars(field, all, "gt3", ["red", "blue"]);
    expect(skins(field), "the player is served first").toEqual(["gt3:blue", "gt3:blue", "gt3:red", "gt3:blue"]);
  });

  it("leaves the livery to the game when the car has none to give", () => {
    const field = [entry("a", null), entry("b", null)];
    putCars(field, all, "gt3", []);
    expect(skins(field)).toEqual(["gt3:null", "gt3:null"]);
  });
});

describe("what several cars allow together (CHAMP§7)", () => {
  const ids = (entries: Entry[] | undefined) => entries?.map((e) => e.id);
  const you = { ...entry("you", "beamer"), is_player: true };

  it("never takes out the player's car, nor one with a result", () => {
    const lot = lotOf([you, entry("a", null), entry("b", null)], new Set(["b"]));
    expect(ids(lot.removable)).toEqual(["a"]);
  });

  it("invites those that are not guests yet, and classifies them once all are", () => {
    const mixed = lotOf([you, entry("a", null), entry("b", null, true)], new Set());
    expect([mixed.guests?.guest, ids(mixed.guests?.entries)], "the player is never invited").toEqual([true, ["a"]]);
    const all = lotOf([you, entry("b", null, true)], new Set());
    expect([all.guests?.guest, ids(all.guests?.entries)]).toEqual([false, ["b"]]);
    expect(lotOf([you], new Set()).guests, "the player alone").toBeNull();
  });

  it("tells a shared team from no team, and from several", () => {
    expect(lotOf([entry("a", "rossa"), entry("b", "rossa")], new Set()).team).toBe("rossa");
    expect(lotOf([entry("a", null), entry("b", null)], new Set()).team).toBeNull();
    expect(lotOf([entry("a", null), entry("b", "rossa")], new Set()).team).toBeUndefined();
  });
});
