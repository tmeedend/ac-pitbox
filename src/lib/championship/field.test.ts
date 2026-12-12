import { describe, expect, it } from "vitest";
import type { Entry, Team } from "./championship";
import { fieldGroups, fieldShape, savedTeams, teamsListed, teamsOfDiscipline } from "./field";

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
