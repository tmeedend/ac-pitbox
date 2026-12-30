import { describe, expect, it } from "vitest";
import type { Entry, RealRound, RealSession, Session, SessionKind } from "./championship";
import prototypes from "../../../src-tauri/crates/championship/data/prototypes.json";
import shippedAliases from "../../../src-tauri/crates/championship/data/track_aliases.json";
import shippedGt from "../../../src-tauri/crates/championship/data/gt.json";
import shippedGp from "../../../src-tauri/crates/championship/data/grand-prix.json";
import shippedTouring from "../../../src-tauri/crates/championship/data/touring.json";
import shippedFits from "../../../src-tauri/crates/championship/data/fits.json";
import type { ModCard } from "$lib/library/library";
import {
  acceptedLayout,
  mainLayout,
  averageRoundMinutes,
  carFits,
  eraCars,
  eraSpan,
  withinYears,
  fieldShortfall,
  seasonCars,
  chronological,
  refreshRounds,
  otherCategories,
  outOfEra,
  trackFits,
  recognizedCircuits,
  defaultPool,
  disciplinePick,
  closestYearFirst,
  poolPlaces,
  liveryOrder,
  liveryTeam,
  repairPool,
  teamNameOf,
  type Fits,
  dealByCounts,
  ESTIMATED_LAP_METRES,
  layoutFacts,
  lapMinutes,
  presetOf,
  SHARES,
  type WeekendChoice,
  fieldPlanOf,
  lapsOn,
  matchTrack,
  plannedCalendar,
  keptSessions,
  realHours,
  plannedWeekend,
  spreadDefault,
  realWeekendOf,
  realLayout,
  realName,
  roundEvent,
  roundWeekend,
  roundMinutes,
  seasonBands,
  replaceRound,
  addPlannedRound,
  roundSuggestions,
  lengthsRecap,
  shiftedBands,
  levelWord,
  aggressionWord,
  poolYears,
  bandPick,
  friezeLayout,
  seasonAt,
  TODAY_BAND,
  spreadPick,
  teamChunks,
  teamedEntries,
  fieldGroups,
  dealField,
  ofEra,
  defaultPlayerCategory,
  timeMultiplier,
  type PlannedRound,
} from "./wizard";
import { classDraws, classRepeats, classTotals } from "./generator";

const s = (kind: Session["kind"], duration: number | null = null): Session => ({
  kind,
  duration,
  grid: null,
});
const touring = [
  s("practice"),
  s("qualifying"),
  s("one_lap_qualifying"),
  s("sprint_race"),
  s("race"),
];
const real = [
  { kind: "qualifying" as const, minutes: 30, km: null },
  { kind: "one_lap_qualifying" as const, minutes: null, km: null },
  {
    kind: "sprint_race" as const,
    minutes: null,
    km: [50, 60] as [number, number],
  },
  { kind: "race" as const, minutes: null, km: [100, 140] as [number, number] },
];
const base = { practice_min: 20, qualifying_min: 15, race_laps: 10 };
const SPA = 7004;
const BRANDS_INDY = 1929;
const NORDSCHLEIFE = 20832;

const track = (
  id: string,
  name: string,
  year: number | null,
  layouts: string[] = [""],
) => ({ id_interne: id, display_name: name, year, layouts }) as ModCard;

// CHAMP§14.1bis: « short » keeps one practice, the last before the qualifying.
describe("a season's era (CHAMP§14.1bis)", () => {
  it("keeps the season's year and the ten before, and the undated", () => {
    expect([2026, 2016, 2015, 2027, 1979, null].map((y) => ofEra(y, 2026))).toEqual([true, true, false, false, false, true]);
    expect(ofEra(1979, null), "a season without a year takes them all").toBe(true);
  });
});

describe("keptSessions", () => {
  it("keeps the last practice before the qualifying, and hands a dropped one's place on", () => {
    const gp = [s("practice"), s("practice"), s("qualifying"), s("practice"), s("race")].map((x, i) => ({ ...x, duration: i }));
    expect(keptSessions(gp, "short").map((x) => x.duration)).toEqual([1, 2, 4]);
    const two = [{ ...s("practice"), day: -1, start_hours: 11 }, s("qualifying"), s("race")];
    expect(keptSessions(two, "none")[0]).toMatchObject({ kind: "qualifying", day: -1, start_hours: 11 });
  });

  it("spreads the weekend unless the sky is fixed", () => {
    expect((["real", "drawn", "fixed"] as const).map(spreadDefault)).toEqual([true, true, false]);
  });
});

describe("a round's real hours, given back with the season's weekend (CHAMP§6.3)", () => {
  const at = (kind: SessionKind, day: number, start_hours: number, placed: "typical" | "sourced"): Session => ({
    kind, duration: null, grid: null, day, start_hours, placed,
  });
  const format = [at("qualifying", -1, 13, "typical"), at("race", 0, 14, "typical")];
  const sessions = [at("practice", -1, 10, "typical"), at("qualifying", -1, 13, "typical"), at("race", 0, 15, "sourced")];
  const weekend = { date: "1991-03-10", sessions, real: [], own: false };

  it("finds them by the round's date, the dropped practices aside", () => {
    expect(realHours(format, [weekend], "1991-03-10").map((h) => h.start_hours)).toEqual([null, 15]);
    expect(realHours(format, [weekend], "1991-03-24"), "another round's").toEqual([]);
  });

  it("gives none to a round that ran a weekend of its own, or other sessions", () => {
    expect(realHours(format, [{ ...weekend, own: true }], "1991-03-10")).toEqual([]);
    expect(realHours([format[1]], [weekend], "1991-03-10")).toEqual([]);
  });
});

describe("plannedWeekend", () => {
  const realAll: WeekendChoice = {
    share: 1,
    practice: "real",
    qualifying: "real",
  };

  it("the share shortens the races only, the practices and qualifying stay real when chosen so", () => {
    const w = plannedWeekend(touring, base, real, { ...realAll, share: 0.5 });
    expect(
      w.map((p) => [p.kind, p.minutes, p.km, p.laps]),
      "half of the races, the rest whole",
    ).toEqual([
      ["practice", 20, null, null],
      ["qualifying", 30, null, null],
      ["one_lap_qualifying", null, null, null],
      ["sprint_race", null, 27.5, null],
      ["race", null, 60, null],
    ]);
    expect(w[1].realMinutes, "the real length stays known").toBe(30);
  });

  it("a short qualifying at Spa leaves three flying laps", () => {
    const w = plannedWeekend(
      [s("qualifying")],
      base,
      [{ kind: "qualifying", minutes: 60, km: null }],
      { ...realAll, qualifying: "short" },
      SPA,
    );
    expect(w[0].minutes, "5 laps of 2.8 min, rounded up to 5 min").toBe(15);
    const laps = Math.floor((w[0].minutes ?? 0) / lapMinutes(SPA));
    expect(
      laps - 2,
      "flying laps once the out and in laps are taken",
    ).toBeGreaterThanOrEqual(3);
  });

  it("a short qualifying never runs longer than the real one", () => {
    const w = plannedWeekend(
      [s("qualifying")],
      base,
      [{ kind: "qualifying", minutes: 10, km: null }],
      { ...realAll, qualifying: "short" },
      NORDSCHLEIFE,
    );
    expect(w[0].minutes, "45 min of laps, 10 min real").toBe(10);
  });

  it("short sessions count laps of the round's track, rounded up to five minutes", () => {
    const at = (metres: number) =>
      plannedWeekend(
        [s("practice", 90), s("qualifying", 60)],
        base,
        [],
        { ...realAll, practice: "short", qualifying: "short" },
        metres,
      ).map((p) => p.minutes);
    expect(at(BRANDS_INDY), "a short lap: five minutes each").toEqual([5, 5]);
    expect(at(NORDSCHLEIFE), "6 and 5 laps of 8.3 min").toEqual([50, 45]);
    expect(at(ESTIMATED_LAP_METRES), "without a length, 2 min laps").toEqual([
      15, 10,
    ]);
  });

  it("a short knockout stage is four laps of the track, to the minute (CHAMP§14.1bis)", () => {
    const knockout = [s("qualifying", 18), s("qualifying", 15), s("qualifying", 12), { ...s("race"), grid: { type: "knockout" as const, last: 10 } }];
    const w = plannedWeekend(knockout, base, [], { ...realAll, qualifying: "short" }, 5278);
    expect(w.slice(0, 3).map((p) => [p.stage, p.minutes]), "about 9 minutes at Melbourne").toEqual([
      [1, 9],
      [2, 9],
      [3, 9],
    ]);
    const plain = plannedWeekend([s("qualifying", 60), s("race")], base, [], { ...realAll, qualifying: "short" }, 5278);
    expect([plain[0].stage, plain[0].minutes], "another qualifying keeps five laps").toEqual([undefined, 15]);
  });

  it("the express sprint drops the practices but keeps a short qualifying", () => {
    const w = plannedWeekend(touring, base, real, {
      share: SHARES.express,
      ...presetOf("express"),
    });
    expect(
      w.map((p) => p.kind),
      "no practice",
    ).not.toContain("practice");
    expect(
      w.find((p) => p.kind === "qualifying")?.minutes,
      "5 laps of 2 min",
    ).toBe(10);
    expect(
      w.find((p) => p.kind === "one_lap_qualifying")?.minutes,
      "still one lap",
    ).toBeNull();
  });

  it("each share presets its practices and qualifying", () => {
    expect(presetOf("real")).toEqual({ practice: "real", qualifying: "real" });
    for (const k of ["half", "quarter", "custom"] as const)
      expect(presetOf(k), k).toEqual({
        practice: "short",
        qualifying: "short",
      });
    expect(presetOf("express")).toEqual({
      practice: "none",
      qualifying: "short",
    });
  });

  it("scales the format's own race laps when the season has no real weekend", () => {
    const w = plannedWeekend([s("race", 30)], base, [], {
      ...realAll,
      share: 0.25,
    });
    expect(w[0].laps, "a quarter of 30 laps").toBe(8);
  });

  it("never shortens a race below one lap", () => {
    const w = plannedWeekend([s("race", 2)], base, [], {
      ...realAll,
      share: 0.1,
    });
    expect(w[0].laps).toBe(1);
  });
});

describe("a real round's own race length (CHAMP§7)", () => {
  const realAll: WeekendChoice = { share: 1, practice: "real", qualifying: "real" };
  const endurance = [s("qualifying", 20), s("race")];
  const weekend = [{ kind: "race" as const, minutes: null, km: [300, 300] as [number, number] }];
  const at = (own: Partial<RealRound>): RealRound => ({ track: "Spa", layout: null, date: "2024-05-11", ...own });

  it("a round's own time runs over the weekend's, as a distance at the estimated speed", () => {
    const [, race] = plannedWeekend(endurance, base, roundWeekend(weekend, at({ race_minutes: 360 })), realAll);
    expect(race.realKm, "6 h at 150 km/h").toBe(900);
    const [, half] = plannedWeekend(endurance, base, roundWeekend(weekend, at({ race_minutes: 360 })), {
      ...realAll,
      share: 0.5,
    });
    expect(half.km, "the share applies to it").toBe(450);
  });

  it("a round's own distance runs over the weekend's", () => {
    const [, race] = plannedWeekend(endurance, base, roundWeekend(weekend, at({ race_km: 1812 })), realAll);
    expect(race.realKm).toBe(1812);
  });

  it("a round without its own length keeps the weekend's", () => {
    expect(roundWeekend(weekend, at({})), "nothing replaced").toEqual(weekend);
    expect(roundWeekend(weekend, null)).toEqual(weekend);
  });

  it("a round's own length is given to the first race, even when the weekend has none", () => {
    const [, race] = plannedWeekend(endurance, base, roundWeekend([], at({ race_minutes: 1440 })), realAll);
    expect(race.realKm, "24 h").toBe(3600);
  });

  it("the time per round counts each round's own length", () => {
    const m = averageRoundMinutes(endurance, base, weekend, realAll, [
      { metres: SPA, real: at({ race_minutes: 360 }) },
      { metres: SPA, real: at({ race_minutes: 1440 }) },
    ]);
    expect(m, "20 min of qualifying and 6 or 24 h").toBe(20 + 900);
  });

  it("a round takes the ruleset's event of its own length (DISC§4.5)", () => {
    const events = [
      { id: "6h", race_minutes: 360 },
      { id: "1812km", race_minutes: null, race_km: 1812 },
      { id: "24h", race_minutes: 1440 },
    ];
    expect(roundEvent(events, at({ race_minutes: 360 }))).toBe("6h");
    expect(roundEvent(events, at({ race_km: 1812 }))).toBe("1812km");
    expect(roundEvent(events, at({ race_minutes: 300 })), "no event of 5 h").toBeNull();
    expect(roundEvent(events, at({})), "no length of its own").toBeNull();
    expect(roundEvent(events, null)).toBeNull();
  });
});

describe("roundMinutes", () => {
  it("counts the minutes, the km at the estimated speed and the laps at the estimated lap", () => {
    const w = plannedWeekend(
      [s("qualifying", 30), s("race")],
      base,
      [{ kind: "race", minutes: null, km: [150, 150] }],
      { share: 1, practice: "real", qualifying: "real" },
    );
    expect(roundMinutes(w), "30 min and 150 km at 150 km/h").toBe(90);
  });

  it("the time per round is the mean of the planned rounds on their tracks", () => {
    const choice: WeekendChoice = {
      share: 1,
      practice: "real",
      qualifying: "short",
    };
    const m = averageRoundMinutes([s("qualifying", 60)], base, [], choice, [
      { metres: BRANDS_INDY, real: null },
      { metres: NORDSCHLEIFE, real: null },
    ]);
    expect(m, "5 and 45 min").toBe(25);
    expect(
      averageRoundMinutes([s("qualifying", 60)], base, [], choice, []),
      "no round yet: the estimated lap",
    ).toBe(10);
  });
});

describe("a round's layout (CHAMP§14.1bis)", () => {
  const layouts = [
    { id: "gp", length: "3908", pit_boxes: 24, name: "Grand Prix" },
    { id: "indy", length: "1929", pit_boxes: 16, name: "Indy" },
  ];

  it("gives its lap, its places and its display name", () => {
    expect(layoutFacts(layouts, "indy")).toEqual({ metres: 1929, pitBoxes: 16, name: "Indy" });
  });

  it("with no layout chosen starts as many cars as the first, as the season's check reads it", () => {
    expect(layoutFacts(layouts, null)).toEqual({ metres: ESTIMATED_LAP_METRES, pitBoxes: 24, name: null });
    expect(layoutFacts([], null).pitBoxes, "nothing said, nothing judged").toBeNull();
  });
});

describe("lapsOn and timeMultiplier", () => {
  it("turns a distance into laps of a track, at least one", () => {
    expect(lapsOn(60, 4000)).toBe(15);
    expect(lapsOn(1, 7000)).toBe(1);
  });

  it("makes time run as many times faster as the race is shorter", () => {
    expect(timeMultiplier(1)).toBe(1);
    expect(timeMultiplier(0.5)).toBe(2);
    expect(timeMultiplier(0.15)).toBe(7);
  });
});

describe("fieldPlanOf", () => {
  const cats = [
    { id: "works", ai_level: [90, 100] as [number, number] },
    { id: "independent", ai_level: [80, 90] as [number, number] },
  ];

  it("reads the real field: the teams' cars in the category no other count names", () => {
    const plan = fieldPlanOf(
      cats,
      { teams: 6, cars_per_team: 2, others: { independent: 5 } },
      10,
    );
    expect(plan, "six teams of two works cars, five independents").toEqual({
      counts: { works: 12, independent: 5 },
      perTeam: 2,
      teamed: "works",
    });
  });

  it("a series without categories keeps the field's independents out of its teams", () => {
    const plan = fieldPlanOf([], { teams: 7, cars_per_team: 2, others: { independent: 8 } }, 10);
    expect(plan).toEqual({ counts: { "": 14, independent: 8 }, perTeam: 2, teamed: "" });
    const entries = ["a", "b", "me"].map((id) => ({ id, is_player: id === "me" }) as Entry);
    expect(
      teamedEntries(entries, plan.teamed, 2).map((e) => e.id),
      "the player first, then as many as the teams hold",
    ).toEqual(["me", "a"]);
  });

  it("a field of two classes gives each class its number of cars, teamed on its own", () => {
    const plan = fieldPlanOf(
      [],
      {
        teams: 0,
        cars_per_team: 0,
        others: {},
        classes: {
          gt3: { teams: 2, cars_per_team: 2, others: {} },
          hypercar: { teams: 1, cars_per_team: 3, others: { independent: 1 } },
        },
      },
      10,
    );
    expect(plan.counts).toEqual({ gt3: 4, hypercar: 4 });
    const classOf = { h: "hypercar", g: "gt3" };
    const draws = classDraws(["h", "g", "unclassed"], plan.counts, classOf, "h");
    expect(draws, "each class from its own cars, the player counted in theirs").toEqual([
      { id: "gt3", cars: ["g"], opponents: 4 },
      { id: "hypercar", cars: ["h"], opponents: 3 },
    ]);
    const car = (id: string, car_id: string, is_player = false) => ({ id, car_id, is_player }) as Entry;
    const entries = [car("me", "h", true), car("a", "g"), car("b", "g"), car("c", "h"), car("d", "h"), car("e", "h")];
    const groups = fieldGroups([], plan, entries, classOf, null);
    expect(
      groups.map((g) => [g.perTeam, teamedEntries(g.entries, g.teamed, g.counts[""] ?? 0).map((x) => x.id)]),
      "the player's class first; its fourth car stays alone",
    ).toEqual([
      [3, ["me", "c", "d"]],
      [2, ["a", "b"]],
      [3, []], // the hypercar left alone
    ]);
  });

  it("a class's pairs take its category, even when its lone cars have the same one", () => {
    const fia = ["platinum", "gold", "silver", "bronze"].map((id) => ({ id, ai_level: [80, 90] as [number, number] }));
    const gt3 = { teams: 1, cars_per_team: 2, category: "bronze", others: { bronze: 2 } };
    const plan = fieldPlanOf(fia, { teams: 0, cars_per_team: 0, others: {}, classes: { gt3 } }, 10);
    const car = (id: string, is_player = false) => ({ id, car_id: "g", is_player, category: null }) as unknown as Entry;
    const draw = (player: string) => {
      const entries = [car("me", true), car("a"), car("b"), car("c"), car("extra")];
      const groups = fieldGroups(fia, plan, entries, { g: "gt3" }, player);
      dealField(fia, groups, player);
      const teamed = groups.flatMap((g) => teamedEntries(g.entries, g.teamed, g.counts[""] ?? 0).map((x) => x.id));
      return { teamed, categories: entries.map((e) => e.category) };
    };
    expect(draw("bronze")).toEqual({ teamed: ["me", "a"], categories: Array(5).fill("bronze") });
    expect(draw("platinum"), "the player keeps theirs, in the pair").toEqual({
      teamed: ["me", "a"],
      categories: ["platinum", "bronze", "bronze", "bronze", "bronze"],
    });
  });

  it("the player's category defaults to their class's pairs', not to the first", () => {
    const fia = ["platinum", "gold", "silver", "bronze"].map((id) => ({ id, ai_level: [80, 90] as [number, number] }));
    const plan = fieldPlanOf(
      fia,
      {
        teams: 0,
        cars_per_team: 0,
        others: {},
        classes: {
          hypercar: { teams: 7, cars_per_team: 2, category: "platinum", others: { gold: 4 } },
          gt3: { teams: 6, cars_per_team: 2, category: "bronze", others: { bronze: 6 } },
          lmp2: { teams: 1, cars_per_team: 2, others: { platinum: 1 } },
          open: { teams: 1, cars_per_team: 2, others: {} },
        },
      },
      10,
    );
    const of = (classId: string | undefined) => defaultPlayerCategory(fia, plan, classId);
    expect([of("hypercar"), of("gt3")]).toEqual(["platinum", "bronze"]);
    expect(of("lmp2"), "no category of its own: the first its lone cars leave").toBe("gold");
    expect([of("open"), of(undefined)], "nothing says: the first").toEqual(["platinum", "platinum"]);
    expect(defaultPlayerCategory(fia, fieldPlanOf(fia, null, 10), undefined), "one field").toBe("platinum");
  });

  it("a player who took a lone car's category drives alone", () => {
    const fia = ["platinum", "gold"].map((id) => ({ id, ai_level: [90, 100] as [number, number] }));
    const hypercar = { teams: 1, cars_per_team: 2, others: { gold: 2 } };
    const plan = fieldPlanOf(fia, { teams: 0, cars_per_team: 0, others: {}, classes: { hypercar } }, 10);
    const car = (id: string, is_player = false) => ({ id, car_id: "h", is_player, category: null }) as unknown as Entry;
    const entries = [car("me", true), car("a"), car("b"), car("c")];
    const groups = fieldGroups(fia, plan, entries, { h: "hypercar" }, "gold");
    dealField(fia, groups, "gold");
    expect(entries.map((e) => [e.id, e.category])).toEqual([
      ["me", "gold"],
      ["a", "platinum"],
      ["b", "platinum"],
      ["c", "gold"],
    ]);
  });

  it("a class with fewer cars than places says they repeat", () => {
    const counts = { gt3: 18, hypercar: 18 };
    const classOf = { h: "hypercar", g: "gt3" };
    const each = (pool: string[]) => pool.length;
    expect(classRepeats(["h", "g"], counts, classOf, "h", each)).toEqual([
      { id: "gt3", found: 1, places: 18 },
      { id: "hypercar", found: 1, places: 17 },
    ]);
    expect(classRepeats(["h"], counts, classOf, "h", () => 20), "enough liveries in the same car").toEqual([]);
    expect(classRepeats([], counts, classOf, "h", each), "an empty class is said otherwise").toEqual([]);
  });

  it("the recap says which class will stay empty, not the number asked for", () => {
    const counts = { gt3: 18, hypercar: 18 };
    const classOf = { h: "hypercar", g: "gt3" };
    expect(classTotals(["h", "g"], counts, classOf, "h")).toEqual(counts);
    expect(classTotals(["h"], counts, classOf, "h"), "no GT3 in the choice").toEqual({ gt3: null, hypercar: 18 });
    expect(classTotals(["g"], counts, classOf, "h"), "the player still drives in theirs").toEqual({
      gt3: 18,
      hypercar: 1,
    });
    expect(classTotals(["h"], { gt3: 0, hypercar: 18 }, classOf, "h").gt3, "none asked for").toBe(0);
  });

  it("a class none of whose cars are in the choice stays empty", () => {
    const draws = classDraws(["h"], { gt3: 18, hypercar: 18 }, { h: "hypercar" }, "h");
    expect(draws).toEqual([
      { id: "gt3", cars: [], opponents: 18 },
      { id: "hypercar", cars: ["h"], opponents: 17 },
    ]);
  });

  it("falls back on the generator's field, dealt over the categories", () => {
    expect(fieldPlanOf(cats, null, 10).counts, "five and five").toEqual({
      works: 5,
      independent: 5,
    });
    expect(
      fieldPlanOf([], null, 10).counts,
      "one count without categories",
    ).toEqual({ "": 10 });
  });
});

describe("teamChunks", () => {
  it("cuts the teamed cars in teams of their size, the player's team first", () => {
    const ids = ["a", "b", "p", "c", "d"];
    expect(teamChunks(ids, "p", 2)).toEqual([["p", "a"], ["b", "c"], ["d"]]);
  });
});

describe("the calendar", () => {
  it("spreads a shorter calendar over the season", () => {
    expect(spreadPick([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13], 4)).toEqual([
      1, 5, 9, 13,
    ]);
    expect(spreadPick([1, 2, 3], 5), "never more than there is").toEqual([
      1, 2, 3,
    ]);
  });

  it("finds a real circuit among the installed tracks, with its layout", () => {
    const tracks = [
      track("ks_silverstone", "Silverstone", 2020, [
        "gp",
        "international",
        "national",
      ]),
      track("ks_brands_hatch", "Brands Hatch", 2018, ["gp", "indy"]),
    ];
    expect(
      matchTrack(
        { track: "Brands Hatch", layout: "Indy", date: "1999-05-16" },
        tracks,
        1999,
      ),
    ).toEqual({
      track: tracks[1],
      layout: "indy",
      exact: true,
    });
    expect(
      matchTrack(
        { track: "Croft", layout: null, date: "1999-07-04" },
        tracks,
        1999,
      ),
      "not installed",
    ).toBeNull();
  });

  it("puts an installed track in place of a missing one, and says so", () => {
    const tracks = [
      track("ks_silverstone", "Silverstone", 2020),
      track("imola", "Imola", 1998),
    ];
    const real: RealRound[] = [
      { track: "Silverstone", layout: null, date: "1999-04-18" },
      { track: "Croft", layout: null, date: "1999-07-04" },
    ];
    const plan = plannedCalendar(real, tracks, 2, 1999);
    expect(
      plan.map((r) => [r.track?.id_interne, r.status, r.real?.track]),
    ).toEqual([
      ["ks_silverstone", "installed", "Silverstone"],
      ["imola", "replacement", "Croft"],
    ]);
  });

  it("takes the installed tracks closest to the season's year without a real calendar", () => {
    const tracks = [
      track("a", "A", 2020),
      track("b", "B", 1998),
      track("c", "C", null),
    ];
    const plan = plannedCalendar([], tracks, 2, 1999);
    expect(plan.map((r) => r.track?.id_interne)).toEqual(["b", "a"]);
  });

  it("takes the most recent installed tracks for a ruleset of today, which has no year", () => {
    const tracks = [track("old", "Old", 1971), track("undated", "Undated", null), track("new", "New", 2023)];
    const plan = plannedCalendar([], tracks, 3, null);
    expect(plan.map((r) => r.track?.id_interne), "newest first, undated last").toEqual(["new", "old", "undated"]);
  });
});

describe("a real round's circuit among the installed tracks (CHAMP§14.1bis)", () => {
  const round = (name: string): RealRound => ({
    track: name,
    layout: null,
    date: "2021-05-23",
  });
  const found = (
    name: string,
    tracks: ModCard[],
    aliases: Record<string, string[]> = {},
  ) => matchTrack(round(name), tracks, 2021, aliases)?.track.id_interne ?? null;

  it("a circuit installed under a name with a year is found", () => {
    expect(
      found("Circuit de Monaco", [track("monaco_2020", "Monaco 2020", 2020)]),
    ).toBe("monaco_2020");
    expect(
      found("Autódromo Hermanos Rodríguez", [
        track("hermanos_rodriguez1988", "Hermanos Rodriguez 1988", 1988),
      ]),
    ).toBe("hermanos_rodriguez1988");
  });

  it("a circuit installed under a three-letter name is found", () => {
    expect(
      found("Circuit de Spa-Francorchamps", [track("spa", "Spa", null)]),
    ).toBe("spa");
  });

  it("two names starting with the same word find each other", () => {
    expect(
      found("Jeddah Corniche Circuit", [
        track("jeddah21", "Jeddah 2024 - Saudi Arabian Grand Prix", 2024),
      ]),
    ).toBe("jeddah21");
  });

  it("a renamed circuit is found by its other names", () => {
    const losail = track("losail", "Losail International", 2019);
    expect(
      found("Lusail International Circuit", [losail]),
      "not by its words alone",
    ).toBeNull();
    expect(
      found("Lusail International Circuit", [losail], {
        "Lusail International Circuit": ["Losail"],
      }),
    ).toBe("losail");
  });

  // The table the wizard reads holds the creators' own names for their mods
  // beside the real aliases (`mod_names`, merged by the crate).
  it("a circuit installed under the name its mod's creator gave it is found with the entry, and not without", () => {
    const alabama = track("vrc_alabama", "Alabama Racing Course", 2018);
    expect(found("Barber Motorsports Park", [alabama]), "no entry: not recognised").toBeNull();
    expect(
      found("Barber Motorsports Park", [alabama], { "Barber Motorsports Park": ["Alabama Racing Course"] }),
    ).toBe("vrc_alabama");
    expect(
      recognizedCircuits(["Barber Motorsports Park"], { "Barber Motorsports Park": ["Alabama Racing Course"] })(alabama),
      "and the circuit goes with its discipline",
    ).toBe(true);
    expect(recognizedCircuits(["Barber Motorsports Park"])(alabama), "not without the entry").toBe(false);
  });

  it("a mod named Dijon is found for Dijon-Prenois", () => {
    expect(found("Dijon-Prenois", [track("dijon", "Dijon", 1989)], shippedAliases.aliases)).toBe("dijon");
  });

  it("a Masaryk Circuit mod is found for Brno", () => {
    expect(found("Brno", [track("masaryk", "Masaryk Circuit", 2020)], shippedAliases.aliases)).toBe("masaryk");
  });

  it("the Nürburgring is not the Nordschleife", () => {
    const loop = track("ring", "Nürburgring Nordschleife", 2021);
    const gp = track("ks_nurburgring", "Nurburgring", null);
    expect(found("Nürburgring", [loop, gp])).toBe("ks_nurburgring");
    expect(found("Nürburgring", [loop]), "no stand-in by name").toBeNull();
    expect(found("Nordschleife", [gp, loop])).toBe("ring");
  });

  it("a generic word alone never brings two circuits together", () => {
    expect(
      found("Circuit de Monaco", [
        track("zandvoort", "Circuit Zandvoort", 2020),
      ]),
    ).toBeNull();
    expect(
      found("Red Bull Ring", [track("knutstorp", "Ring Knutstorp", 2020)]),
    ).toBeNull();
    expect(
      found("Istanbul Park", [track("park", "Brands Hatch Park", 2020)]),
    ).toBeNull();
  });

  it("a track without a year takes the one its name gives", () => {
    const tracks = [
      track("ks_monza66", "Monza 1966 - Full Course", null),
      track("monza", "Monza", null),
    ];
    expect(found("Monza Circuit", tracks), "1966 is far from 2021").toBe(
      "monza",
    );
  });

  it("an edition without a year comes before one more than ten years off", () => {
    const tracks = [
      track("spa1988", "Spa-Francorchamps 1988", 1988),
      track("spa", "Spa", null),
    ];
    expect(found("Circuit de Spa-Francorchamps", tracks)).toBe("spa");
    expect(
      matchTrack(
        {
          track: "Circuit de Spa-Francorchamps",
          layout: null,
          date: "1988-08-28",
        },
        tracks,
        1988,
        {},
      )?.track.id_interne,
      "the 1988 season takes the 1988 edition",
    ).toBe("spa1988");
  });
});

describe("dealByCounts", () => {
  const cats = [
    { id: "works", ai_level: [90, 100] as [number, number] },
    { id: "independent", ai_level: [80, 90] as [number, number] },
  ];
  const entry = (id: string, is_player = false): Entry => ({
    id,
    is_player,
    driver_name: id,
    nationality: null,
    car_id: "car",
    skin: null,
    team_id: null,
    ballast: 0,
    restrictor: 0,
    ai_level: null,
    aggression: null,
    hand_edited: [],
    car_class: null,
    category: null,
    crew: [],
  });

  it("puts the player in their category and fills the counts in order", () => {
    const entries = [entry("p", true), entry("a"), entry("b"), entry("c")];
    dealByCounts(entries, cats, { works: 2, independent: 2 }, "independent");
    expect(
      entries.map((e) => e.category),
      "the player counts in theirs",
    ).toEqual(["independent", "works", "works", "independent"]);
  });
});

describe("seasonBands", () => {
  const r = (id: string, season: number, variant: string) => ({ id, season, variant, era: null });

  it("lays each series in order of its first year, overlapping ones included", () => {
    const bands = seasonBands([
      r("b94", 1994, "super_touring"),
      r("b99", 1999, "super_touring"),
      r("g88", 1988, "german"),
      r("g96", 1996, "german"),
      r("t", 2010, "ta2"),
    ]);
    expect(bands.map((b) => [b.key, b.from, b.to])).toEqual([
      ["german", 1988, 1996],
      ["super_touring", 1994, 1999],
      ["ta2", 2010, 2010],
    ]);
  });

  it("a ruleset over several years is a full band, those of no year make today's band, last", () => {
    const bands = seasonBands([
      { id: "eu", season: null, variant: "european", era: null },
      { id: "w2024", season: 2024, variant: "world", era: null },
      { id: "w14", season: null, variant: "world_2014_2016", era: null, years: [2014, 2016] },
      { id: "na", season: null, variant: "north_american", era: null },
    ]);
    expect(
      bands.map((b) => [b.key, b.whole, b.seasons.length, b.today]),
      "the period, the season, then today's two rulesets",
    ).toEqual([
      ["world_2014_2016", "w14", 0, []],
      ["world", null, 1, []],
      [TODAY_BAND, null, 0, ["eu", "na"]],
    ]);
  });

  it("a real season of a period's variant sits in the period's band, which keeps its chip and stays one band", () => {
    const bands = seasonBands([
      { id: "p", season: null, variant: "y2017_2025", era: null, years: [2017, 2025] },
      { id: "s21", season: 2021, variant: "y2017_2025", era: null },
    ]);
    expect(bands.map((b) => [b.key, b.from, b.to, b.whole, b.seasons.map((s) => s.id)]), "one band, 2017 to 2025").toEqual([
      ["y2017_2025", 2017, 2025, "p", ["s21"]],
    ]);
    expect(bandPick(bands[0], (id) => id === "s21"), "the real season is picked over the period").toBe("s21");
    expect(bandPick(bands[0], () => false), "the period when no season is real").toBe("p");
  });

  it("there is no band of today when every ruleset has a year", () => {
    const bands = seasonBands([r("a", 1990, "a"), r("b", 2000, "b")]);
    expect(bands.some((b) => b.key === TODAY_BAND), "only dated bands").toBe(false);
  });

  it("picking a discipline picks its most recent real season, else its most recent, else its first format", () => {
    const real = { weekend: [], field: null, calendar: [] };
    const s2026 = { season: 2026, real };
    const s2027 = { season: 2027, real: null };
    const format = { season: null, real: null };
    expect(disciplinePick([format, s2027, { season: 1990, real }, s2026]), "2026 raced, 2027 has not").toBe(s2026);
    expect(disciplinePick([format, { season: 1990, real: null }, s2027])).toBe(s2027);
    expect(disciplinePick([format, { season: null, real: null }])).toBe(format);
    expect(disciplinePick([]), "nothing shipped").toBeNull();
  });

  it("picking a band picks its most recent real season, else its last season, else the whole ruleset", () => {
    const seasons = [
      { year: 1990, id: "a" },
      { year: 1991, id: "b" },
      { year: 1992, id: "c" },
    ];
    expect(bandPick({ seasons, whole: null, today: [] }, (id) => id === "b"), "the real 1991").toBe("b");
    expect(bandPick({ seasons, whole: null, today: [] }, () => false), "the last season").toBe("c");
    expect(bandPick({ seasons: [], whole: "w", today: [] }, () => false), "a ruleset over several years").toBe("w");
  });

  it("picking today's band picks its first ruleset, and picking one of today lights that band", () => {
    const bands = seasonBands([r("g", 1990, "group_c"), { id: "eu", season: null, variant: "european", era: null }]);
    const today = bands[bands.length - 1];
    expect(bandPick(today, () => false), "today's first ruleset").toBe("eu");
    expect(
      bands.find((b) => b.whole === "eu" || b.today.includes("eu") || b.seasons.some((s) => s.id === "eu"))?.key,
      "the band a ruleset of today belongs to",
    ).toBe(TODAY_BAND);
  });
});

describe("the frieze's compressed time", () => {
  const band = (from: number, to: number) => ({ from, to, today: [] as string[] });

  it("a hole of 21 years becomes a break that says so", () => {
    const layout = friezeLayout([band(1982, 1992), band(2014, 2016)]);
    expect(layout.breaks.map((b) => b.years), "1993 to 2013").toEqual([21]);
    const [first, second] = layout.slots;
    const brk = layout.breaks[0];
    expect(brk.left, "the break starts where the first era ends").toBeCloseTo(first.left + first.width);
    expect(second.left, "the second era starts where the break ends").toBeCloseTo(brk.left + brk.width);
    expect(brk.width, "a break is narrower than the shortest era").toBeLessThan(second.width);
  });

  it("two eras that follow each other have no break, a hole of three years keeps its true width", () => {
    const next = friezeLayout([band(2004, 2006), band(2007, 2010)]);
    expect(next.breaks, "2006 then 2007").toEqual([]);
    expect(next.slots[1].left, "side by side").toBeCloseTo(next.slots[0].width);
    const hole = friezeLayout([band(2000, 2009), band(2013, 2022)]);
    expect(hole.breaks, "2010 to 2012: no break").toEqual([]);
    expect(hole.slots[1].left - hole.slots[0].width, "three years of the ten of an era").toBeCloseTo(
      (hole.slots[0].width * 3) / 10,
    );
  });

  it("no band is narrower than four years, a lone season included", () => {
    const layout = friezeLayout([band(1990, 2009), band(2010, 2010), band(2011, 2012)]);
    const year = layout.slots[0].width / 20;
    for (const s of layout.slots) expect(s.width, "at least four years").toBeGreaterThanOrEqual(4 * year - 1e-9);
    expect(seasonAt(band(2010, 2010), 2010), "a lone season sits in the middle of its band").toBe(50);
  });

  it("the Grand Prix keeps its eras' widths proportional to their years", () => {
    const eras = [
      band(1950, 1959),
      band(1960, 1960),
      band(1961, 1966),
      band(1967, 1978),
      band(1979, 1980),
      band(1981, 1990),
      band(1991, 2002),
      band(2003, 2009),
      band(2010, 2018),
      band(2019, 2024),
      band(2025, 2027),
    ];
    const layout = friezeLayout(eras);
    expect(layout.breaks, "no hole between Grand Prix eras").toEqual([]);
    const perYear = eras.flatMap((e, i) => (e.to - e.from + 1 >= 4 ? [layout.slots[i].width / (e.to - e.from + 1)] : []));
    for (const w of perYear) expect(w, "the same width for every year").toBeCloseTo(perYear[0]);
    const last = layout.slots[layout.slots.length - 1];
    expect(last.left + last.width, "the frieze is filled").toBeCloseTo(100);
  });

  it("today's band comes last, after a small space without a break, wider than a lone season", () => {
    const layout = friezeLayout([band(2024, 2024), { from: 2024, to: 2024, today: ["eu"] }]);
    const [season, today] = layout.slots;
    expect(layout.breaks, "no break before today").toEqual([]);
    expect(today.left, "a small space").toBeGreaterThan(season.left + season.width);
    expect(today.width, "wider than a lone season").toBeGreaterThan(season.width);
  });
});

describe("realWeekendOf", () => {
  it("an unsourced season still runs the race distance its ruleset advises", () => {
    const real = realWeekendOf({
      real: null,
      recommended: { race_km: 305, sprint_km: null },
    });
    expect(real, "the 305 km of a Grand Prix").toEqual([
      { kind: "race", minutes: null, km: [305, 305] },
    ]);
    const race: Session[] = [{ kind: "race", duration: null } as Session];
    const [p] = plannedWeekend(
      race,
      { practice_min: 20, qualifying_min: 10, race_laps: 10 },
      real,
      { share: 1, practice: "real", qualifying: "real" },
    );
    expect(p.km, "a distance, not the default laps").toBe(305);
  });
});

// The shipped table (data/fits.json), as much of it as the cases need.
const FITS: Fits = {
  excluded_track_categories: [
    "#touge",
    "#freeroam",
    "#a2b",
    "#rally",
    "#rallycross",
    "#hillclimb",
    "#test",
  ],
  layout_only_categories: ["#drift", "#drag"],
  excluded_words: ["drift", "freeroam", "2way", "drag", "touge"],
  disciplines: {
    grand_prix: {
      tracks: ["#circuit", "#street"],
      classes: ["grand_prix"],
    },
    formula: {
      tracks: ["#circuit", "#street"],
      classes: ["grand_prix", "formula_tier3"],
    },
    gt: {
      tracks: ["#circuit", "#street"],
      classes: ["gt3"],
      min_track_level: "national",
    },
  },
};
const GP = FITS.disciplines.grand_prix;
const circuit = (
  id: string,
  name: string,
  categories: string[],
  layouts: string[] = [""],
  year: number | null = null,
) => ({ ...track(id, name, year, layouts), categories }) as ModCard;
const car = (id: string, classId: string | null, year: number | null = null) => ({
  id_interne: id,
  display_name: id,
  year,
  class_id: classId,
});

describe("what goes with a discipline", () => {
  const akina = circuit("akina", "Akina", ["#touge", "#drift", "#circuit"]);
  const ebisu = circuit("ebisu", "Ebisu Higashi", ["#drift"]);
  const barcelona = circuit(
    "barcelona",
    "Barcelona",
    ["#drift", "#circuit"],
    ["gp", "drift"],
  );
  const monza = circuit("monza", "Monza", ["#circuit"], ["gp"], 2021);
  const aspertsham = circuit("aspertsham", "Aspertsham", [
    "#freeroam",
    "#circuit",
  ]);
  const highlands = circuit("highlands", "Highlands Drift", [
    "#drift",
    "#circuit",
  ]);

  it("a Grand Prix calendar never offers a drift track", () => {
    const plan = plannedCalendar(
      [],
      [akina, ebisu, barcelona, monza, aspertsham, highlands],
      6,
      2021,
      {
        fit: GP,
        fits: FITS,
      },
    );
    expect(
      plan.map((r) => [r.track?.id_interne, r.layout]),
      "only the real circuits, on a real layout",
    ).toEqual([
      ["monza", "gp"],
      ["barcelona", "gp"],
    ]);
  });

  it("without a layout named by the source, the Grand Prix one comes before the others", () => {
    const bahrain = circuit(
      "bahrain",
      "Bahrain",
      ["#circuit"],
      ["endurance", "grandprix", "inner", "outer"],
    );
    expect(acceptedLayout(bahrain, FITS), "grandprix").toBe("grandprix");
    expect(mainLayout(bahrain), "without the table either").toBe("grandprix");
    const fuji = circuit(
      "fuji",
      "Fuji",
      ["#circuit"],
      ["layout_short", "layout_gp"],
    );
    expect(acceptedLayout(fuji, FITS), "layout_gp").toBe("layout_gp");
    const poznan = circuit(
      "poznan",
      "Tor Poznań",
      ["#circuit"],
      ["karting", "full", "short"],
    );
    expect(acceptedLayout(poznan, FITS), "the full track before karting").toBe(
      "full",
    );
    const plain = circuit("plain", "Plain", ["#circuit"], ["", "gp"]);
    expect(acceptedLayout(plain, FITS), "the default layout first").toBeNull();
    const other = circuit("other", "Other", ["#circuit"], ["north", "south"]);
    expect(acceptedLayout(other, FITS), "else the first").toBe("north");
  });

  // Suzuka as installed: its folders start alike, its Japanese round ran on
  // the short East course.
  const suzuka = (layout_facts?: ModCard["layout_facts"]) => ({
    ...circuit("rt_suzuka", "Suzuka", ["#circuit"], ["suzukaeast", "suzukagp", "suzukawest"]),
    layout_facts,
  });

  it("a Grand Prix layout is known by its folder without what the track's folders share, or by its name", () => {
    expect(mainLayout(suzuka()), "suzukagp, without its files read").toBe("suzukagp");
    expect(realLayout(suzuka(), "Grand Prix"), "as a source names it").toBe("suzukagp");
    expect(realLayout(suzuka(), "East")).toBe("suzukaeast");
    const named = {
      ...circuit("t", "T", ["#circuit"], ["a", "b"]),
      layout_facts: [
        { id: "a", name: "Suzuka Circuit East", length_m: 2243 },
        { id: "b", name: "Suzuka Circuit Grand Prix", length_m: 5807 },
      ],
    };
    expect(mainLayout(named), "its display name says it").toBe("b");
    expect(realLayout(named, "Grand Prix")).toBe("b");
  });

  it("a word every layout of the track carries names none of them", () => {
    const mod = {
      ...circuit("d", "Donington GP 2018", ["#circuit"], ["club", "national"]),
      layout_facts: [
        { id: "club", name: "Donington GP 2018 Club", length_m: 1800 },
        { id: "national", name: "Donington GP 2018 National", length_m: 3149 },
      ],
    };
    expect(realLayout(mod, "Grand Prix"), "the mod's « GP »").toBeUndefined();
    expect(mainLayout(mod), "the longest").toBe("national");
  });

  it("without a word to go by, the longest layout is taken, not the first", () => {
    const facts = [
      { id: "north", name: "North", length_m: 2100 },
      { id: "south", name: "South", length_m: 4800 },
      { id: "west", name: "West", length_m: null },
    ];
    const m = { ...circuit("o", "Other", ["#circuit"], ["north", "south", "west"]), layout_facts: facts };
    expect(mainLayout(m)).toBe("south");
    expect(acceptedLayout(m, FITS), "with the discipline's table too").toBe("south");
  });

  it("a freeroam layout of an accepted circuit is set aside", () => {
    const poznan = circuit(
      "poznan",
      "Tor Poznań",
      ["#drift", "#circuit"],
      ["drift", "freeroam", "full"],
    );
    expect(acceptedLayout(poznan, FITS), "the full layout").toBe("full");
    const only = circuit("only", "Only", ["#circuit"], ["freeroam"]);
    expect(acceptedLayout(only, FITS), "no layout left: the track goes").toBe(
      false,
    );
    expect(
      trackFits(only, GP, FITS) && acceptedLayout(only, FITS) !== false,
    ).toBe(false);
  });

  it("a whole track is ruled out by touge or freeroam, even when it also says circuit", () => {
    expect(trackFits(akina, GP, FITS), "touge").toBe(false);
    expect(trackFits(aspertsham, GP, FITS), "freeroam").toBe(false);
    expect(trackFits(barcelona, GP, FITS), "drift names a layout only").toBe(
      true,
    );
    expect(trackFits(ebisu, GP, FITS), "drift and nothing accepted").toBe(
      false,
    );
    expect(trackFits(highlands, GP, FITS), "drift in its name").toBe(false);
  });

  it("a missing real round is replaced only by an accepted track, else left empty", () => {
    const real: RealRound[] = [
      { track: "Monza", layout: null, date: "2021-09-12" },
      { track: "Monaco", layout: null, date: "2021-05-23" },
      { track: "Imola", layout: null, date: "2021-04-18" },
    ];
    const plan = plannedCalendar(real, [monza, akina, barcelona], 3, 2021, {
      fit: GP,
      fits: FITS,
    });
    expect(plan.map((r) => [r.track?.id_interne ?? null, r.status])).toEqual([
      ["monza", "installed"],
      ["barcelona", "replacement"],
      [null, "missing"],
    ]);
  });

  it("a car goes with the discipline by its class", () => {
    const f1 = car("f1_2021", "grand_prix", 2021);
    const gt3 = car("gt3", "gt3", 2021);
    const f3 = car("f3", "formula_tier3", 2019);
    expect(carFits(f1, GP), "a class the discipline takes").toBe(true);
    expect(carFits(gt3, GP), "a GT3").toBe(false);
    expect(carFits(f3, FITS.disciplines.formula), "a class of the formula").toBe(true);
    expect(carFits(f3, GP), "a class the Grand Prix does not take").toBe(false);
    expect(carFits(car("x", null), GP), "a car of no class").toBe(false);
  });

  it("a track below the discipline's level is left out, a street or ungraded one stays", () => {
    const gt = FITS.disciplines.gt;
    const at = (level: string | null, categories = ["#circuit"]) =>
      trackFits({ id_interne: "t", display_name: "T", categories, track_level: level }, gt, FITS);
    expect(at("international"), "above").toBe(true);
    expect(at("national"), "at the level").toBe(true);
    expect(at("club"), "below").toBe(false);
    expect(at(null), "no level: not graded, not refused").toBe(true);
    expect(at("club", ["#street"]), "a street track is not graded as a circuit").toBe(true);
    expect(trackFits({ id_interne: "t", display_name: "T", categories: ["#circuit"], track_level: "club" }, GP, FITS), "no minimum").toBe(true);
  });

  // SPEC-classes.md section 7: the minimum level is not asked of a circuit a
  // shipped real calendar names, tagged street or not.
  describe("a circuit of a shipped real calendar keeps its place whatever its level", () => {
    const calendar = ["Circuit de Monaco", "Adelaide Street Circuit", "Phoenix Street Circuit", "Jeddah Corniche Circuit"];
    const recognized = recognizedCircuits(calendar, shippedAliases.aliases);
    const gt = FITS.disciplines.gt;
    const national = (name: string) => ({ id_interne: name, display_name: name, categories: ["#circuit"], track_level: "national" });
    it.each(["Jeddah 2024 - Saudi Arabian Grand Prix", "Adelaide 1988", "Phoenix 1991", "Monaco 1966", "Monaco 1992 ASR"])(
      "%s",
      (name) => {
        expect(trackFits(national(name), gt, FITS), "without the calendar").toBe(true);
        const club = { ...national(name), track_level: "club" };
        expect(trackFits(club, gt, FITS), "asked").toBe(false);
        expect(trackFits(club, gt, FITS, recognized), "recognized").toBe(true);
      },
    );
    it("a circuit of no calendar still has its level asked", () => {
      const club = { ...national("Some Club Track"), track_level: "club" };
      expect(trackFits(club, gt, FITS, recognized)).toBe(false);
    });
  });

  it("the season's cars come by year, the undated last, and the era keeps ten years", () => {
    const cars = [
      car("a", "grand_prix", 1991),
      car("b", "grand_prix", 2020),
      car("c", "grand_prix", null),
      car("d", "gt3", 2021),
    ];
    expect(
      seasonCars(cars, GP, 2021).map((c) => c.id_interne),
    ).toEqual(["b", "a", "c"]);
    expect(
      eraCars(cars, GP, 2021).map((c) => c.id_interne),
      "1991 is out of era, the undated one in, last",
    ).toEqual(["b", "c"]);
    // An endurance grid's GT3s are outside the prototypes' fit.
    const also = (c: { id_interne: string }) => c.id_interne === "d";
    expect(
      eraCars(cars, GP, 2021, also).map((c) => c.id_interne),
      "a season's other class joins the pool",
    ).toContain("d");
  });

  describe("the years of « same era » set by hand", () => {
    const cars = [
      car("old", "grand_prix", 1955),
      car("mid", "grand_prix", 1960),
      car("now", "grand_prix", 1967),
      car("later", "grand_prix", 1970),
      car("undated", "grand_prix", null),
    ];
    const ERA: [number, number] = [1957, 1967];
    const kept = (years: [number, number]) =>
      seasonCars(cars, GP, 1967)
        .filter((c) => withinYears(c.year, years, ERA))
        .map((c) => c.id_interne);

    it("reach ten years before and after the season, never past today", () => {
      expect(eraSpan(cars, 1967, 2026)).toEqual([1957, 1977]);
      expect(eraSpan([{ year: 2020 }], 2020, 2026), "no car of a year to come").toEqual([2010, 2026]);
      expect(eraSpan([{ year: 2026 }], 2027, 2026), "a season to come").toEqual([2017, 2027]);
      expect(eraSpan(cars, null, 2026), "a season of no year: the years of its cars").toEqual([1955, 1970]);
    });

    it("are not offered when no year tells the cars apart", () => {
      expect(eraSpan([], 1967, 2026), "no car").toBeNull();
      expect(eraSpan([{ year: null }, { year: 1990 }], 1967, 2026), "none dated there").toBeNull();
      expect(eraSpan([{ year: 2020 }, { year: 2020 }], null, 2026), "a single year").toBeNull();
    });

    it("start as the era itself: no car later than the season, the undated in", () => {
      expect(kept(ERA)).toEqual(eraCars(cars, GP, 1967).map((c) => c.id_interne));
      expect(kept(ERA)).toEqual(["now", "mid", "undated"]);
    });

    it("widened past the season, take the later cars and keep the undated", () => {
      expect(kept([1957, 1977])).toEqual(["now", "later", "mid", "undated"]);
    });

    it("narrowed, both years included, leave the undated out", () => {
      expect(kept([1960, 1967])).toEqual(["now", "mid"]);
      expect(kept([1961, 1977]), "part of the era only").toEqual(["now", "later"]);
      expect(kept([1957, 1959]), "no car of those years").toEqual([]);
    });

    it("too few cars left is said", () => {
      const places = poolPlaces(kept([1967, 1967]), { now: 4 }, "me");
      expect(fieldShortfall(places, 21)).toEqual({ kind: "repeats", found: 4, places: 21 });
      expect(fieldShortfall(poolPlaces(kept([1957, 1959]), {}, "me"), 21)?.kind).toBe("empty");
    });
  });

  it("the car picker lists cars oldest first, the undated last, a year by name", () => {
    const cars = [
      { ...car("z", "gt3", 2016), display_name: "Zonda" },
      { ...car("n", "gt3", null), display_name: "None" },
      { ...car("a", "gt3", 2016), display_name: "Audi" },
      { ...car("o", "gt3", 2006), display_name: "Old" },
    ];
    expect(chronological(cars).map((c) => c.id_interne)).toEqual(["o", "a", "z", "n"]);
  });

  it("rounds edited by hand take a real track installed since, and keep what the hand picked", () => {
    const real = (track: string, date: string) => ({ track, layout: null, date });
    const track = (id: string) => ({ id_interne: id, display_name: id }) as ModCard;
    const monza = real("Monza", "2016-04-24");
    const spa = real("Spa", "2016-07-30");
    const paulRicard = real("Paul Ricard", "2016-06-25");
    const edited = [
      { track: null, layout: null, real: monza, status: "missing" as const },
      { track: track("imola"), layout: null, real: spa, status: "replacement" as const, byHand: true },
      { track: track("mugello"), layout: null, real: paulRicard, status: "replacement" as const },
      { track: null, layout: null, real: null, status: "missing" as const, date: "2016-10-01" },
    ];
    const proposed = [
      { track: track("monza"), layout: null, real: { ...monza }, status: "installed" as const },
      { track: track("spa"), layout: null, real: { ...spa }, status: "installed" as const },
      { track: track("paul_ricard"), layout: null, real: { ...paulRicard }, status: "installed" as const },
    ];
    const out = refreshRounds(edited, proposed).map((r) => r.track?.id_interne ?? null);
    expect(out[0], "a missing round finds its track").toBe("monza");
    expect(out[1], "a track picked by hand stays").toBe("imola");
    expect(out[2], "the wizard's stand-in gives way to the real track").toBe("paul_ricard");
    expect(out[3], "a round added by hand stays").toBeNull();
  });

  it("a track more than ten years from the season is said, its year given", () => {
    expect(outOfEra({ year: 2026 }, 2016), "ten years is still the era").toBeNull();
    expect(outOfEra({ year: 2027 }, 2016)).toBe(2027);
    expect(outOfEra({ year: null }, 2016), "an undated track says nothing").toBeNull();
    expect(outOfEra({ year: 1966 }, null), "a season of no year").toBeNull();
  });

  it("a field too short is said before creation", () => {
    expect(fieldShortfall(0, 10), "no car found: the player alone").toEqual({
      kind: "empty",
      found: 0,
      places: 10,
    });
    expect(fieldShortfall(3, 10), "three cars repeat over ten places").toEqual({
      kind: "repeats",
      found: 3,
      places: 10,
    });
    expect(fieldShortfall(12, 10), "enough cars").toBeNull();
    expect(fieldShortfall(0, 0), "no opponent asked for").toBeNull();
  });
});

// The Formula Hybrid 2021 as installed: fictional teams declaring theirs in
// ui_skin.json, the real 2021 ones named by their folder only.
const HYBRID = [
  { id: "-_001_icon_44", team: "Icon Prime" },
  { id: "-_002_champ_1_33", team: "Champ GP" },
  { id: "-_003_champ_33_white", team: "Champ GP" },
  { id: "10_pink_titansport_53", team: "TitanSport GP" },
  { id: "10_pink_titansport_77", team: "TitanSport GP" },
  { id: "11_white_ascar_12", team: "Ascar Sports" },
  { id: "11_white_ascar_36", team: "Ascar Sports" },
  { id: "a_33_Red_Bull_Racing_Honda_RB16B", team: null },
  { id: "b_11_Red_Bull_Racing_Honda_RB16B", team: null },
  { id: "c_44_Mercedes-AMG_F1_W12_E_Performance", team: null },
  { id: "d_77_Mercedes-AMG_F1_W12_E_Performance", team: null },
  { id: "e_16_Scuderia_Ferrari_SF21", team: null },
];

describe("the cars left out of a season for their category (CHAMP§14.1bis)", () => {
  it("lists the discipline's families in another class, of the era, the closest first", () => {
    const of = (id: string, cls: string | null, year: number, family: string | null) => ({ ...car(id, cls, year), class_family: family });
    const cars = [
      of("f1", "grand_prix", 2026, "openwheel"),
      of("f3", "formula_tier3", 2024, "openwheel"),
      of("f2", "formula_tier2", 2026, "openwheel"),
      of("tagged", null, 2025, null),
      of("old_f2", "formula_tier2", 1980, "openwheel"),
      of("gt3", "gt3", 2026, "gt"),
    ];
    const families = (c: { id_interne: string; class_family: string | null }) =>
      c.id_interne === "tagged" ? ["openwheel"] : c.class_family ? [c.class_family] : [];
    const FIT = shippedFits.disciplines.grand_prix;
    expect(otherCategories(cars, FIT, 2026, families, false)).toEqual(["f2", "tagged", "f3"]);
    expect(otherCategories(cars, FIT, 2026, families, true), "all eras").toEqual(["f2", "tagged", "f3", "old_f2"]);
    expect(otherCategories(cars.slice(1), FIT, 2026, families, true), "no car of the discipline: nothing to compare").toEqual([]);
  });
});

describe("the opponents' pool (CHAMP§14.1bis)", () => {
  const ORDERED = {
    suggested: 0,
    same_car: 46,
    era: 0,
    family: 0,
    category: 0,
    manual: 0,
  };

  it("the default choice is never empty when another fills the field", () => {
    expect(defaultPool(ORDERED, 9), "the same car fills nine places").toBe(
      "same_car",
    );
    expect(
      defaultPool({ ...ORDERED, suggested: 12 }, 9),
      "the suggested cars first",
    ).toBe("suggested");
  });

  it("without a choice that fills the field, the default is the one that finds the most, never by hand", () => {
    expect(
      defaultPool(
        {
          suggested: 1,
          same_car: 3,
          era: 5,
          family: 5,
          category: 2,
          manual: 30,
        },
        9,
      ),
    ).toBe("era");
    expect(
      defaultPool(
        {
          suggested: 0,
          same_car: 0,
          era: 0,
          family: 0,
          category: 0,
          manual: 4,
        },
        9,
      ),
      "nothing at all",
    ).toBe("suggested");
  });

  // Four cars of the era for twenty-one places: with one place a car, the
  // default left the era for cars thirty-five years older.
  it("a pool fills the places with its cars' liveries, not one place a car", () => {
    const liveries = { a: 12, b: 6, c: 4, me: 3, bare: 0 };
    expect(poolPlaces(["a", "b", "c"], liveries, "me")).toBe(22);
    expect(poolPlaces(["a", "me"], liveries, "me"), "the player keeps one of theirs").toBe(14);
    expect(poolPlaces(["bare", "unread"], liveries, "me"), "a car that lists none fills one").toBe(2);
    expect(poolPlaces([], liveries, "me"), "no car, no place").toBe(0);
    expect(poolPlaces(["me"], { me: 1 }, "me"), "a car there is, which repeats").toBe(1);
    const filled = { ...ORDERED, same_car: 2, era: poolPlaces(["a", "b", "c"], liveries, "me"), family: 90 };
    expect(defaultPool(filled, 21), "the era, not every year").toBe("era");
    expect(repairPool("same_car", filled, 21)).toEqual({ choice: "era", found: 22 });
  });

  it("the cars closest to the season's year are drawn first, the undated last", () => {
    const years: Record<string, number | null> = { old: 1991, none: null, now: 2026, near: 2024, near2: 2024 };
    const ids = Object.keys(years);
    expect(closestYearFirst(ids, (id) => years[id], 2026)).toEqual(["now", "near", "near2", "old", "none"]);
    expect(closestYearFirst(ids, (id) => years[id], null), "a season of no year").toEqual(ids);
  });

  it("a choice too short offers the first one that fills the field", () => {
    expect(repairPool("era", ORDERED, 9)).toEqual({
      choice: "same_car",
      found: 46,
    });
    expect(repairPool("same_car", ORDERED, 9), "already filled").toBeNull();
    expect(
      repairPool("era", { ...ORDERED, same_car: 4 }, 9),
      "none fills it",
    ).toBeNull();
  });

  it("a single car of the season with twelve liveries fills a field of ten in the same car", () => {
    const order = liveryOrder(HYBRID, 2);
    expect(order.length, "every livery, once").toBe(HYBRID.length);
    expect(new Set(order.slice(0, 10)).size, "ten different liveries").toBe(10);
  });

  it("two opponents never share a livery while one is left", () => {
    const order = liveryOrder(HYBRID, 2);
    expect(new Set(order).size).toBe(order.length);
  });

  it("the liveries of one team follow each other, full teams first, and name the team", () => {
    const order = liveryOrder(HYBRID, 2);
    expect(order.slice(0, 4), "Champ GP, then TitanSport GP").toEqual([
      "-_002_champ_1_33",
      "-_003_champ_33_white",
      "10_pink_titansport_53",
      "10_pink_titansport_77",
    ]);
    expect(
      order.slice(-2),
      "a team of one livery comes after the full ones",
    ).toEqual(["-_001_icon_44", "e_16_Scuderia_Ferrari_SF21"]);
    const team = (ids: string[]) => teamNameOf(ids, HYBRID);
    expect(
      team([
        "a_33_Red_Bull_Racing_Honda_RB16B",
        "b_11_Red_Bull_Racing_Honda_RB16B",
      ]),
    ).toBe("Red Bull Racing Honda RB16B");
    expect(team(["10_pink_titansport_53", "10_pink_titansport_77"])).toBe(
      "TitanSport GP",
    );
    expect(
      team(["e_16_Scuderia_Ferrari_SF21", "-_001_icon_44"]),
      "two teams: no name",
    ).toBeNull();
  });

  it("the player's livery opens the field with its team, the teams after it in the folders follow", () => {
    const order = liveryOrder(HYBRID, 2, "b_11_Red_Bull_Racing_Honda_RB16B");
    expect(
      order.slice(0, 4),
      "the player first, then the teammate, then the next team",
    ).toEqual([
      "b_11_Red_Bull_Racing_Honda_RB16B",
      "a_33_Red_Bull_Racing_Honda_RB16B",
      "c_44_Mercedes-AMG_F1_W12_E_Performance",
      "d_77_Mercedes-AMG_F1_W12_E_Performance",
    ]);
    expect(order.slice(4, 6), "back to the first teams of the folders").toEqual(
      ["-_002_champ_1_33", "-_003_champ_33_white"],
    );
    expect(new Set(order).size, "every livery once").toBe(HYBRID.length);
  });

  it("a player's livery without a full team still opens the field", () => {
    const order = liveryOrder(HYBRID, 2, "e_16_Scuderia_Ferrari_SF21");
    expect(order[0]).toBe("e_16_Scuderia_Ferrari_SF21");
    expect(order.slice(1, 3), "the full teams from the first").toEqual([
      "-_002_champ_1_33",
      "-_003_champ_33_white",
    ]);
  });

  it("a livery's team is the one it declares, else its folder without numbers or a leading letter", () => {
    expect(
      liveryTeam({ id: "3_dark-blue_lightning_28", team: "Blue Lightning GP" }),
    ).toBe("Blue Lightning GP");
    expect(
      liveryTeam({ id: "c_44_Mercedes-AMG_F1_W12_E_Performance", team: null }),
    ).toBe("Mercedes-AMG F1 W12 E Performance");
    expect(
      liveryTeam({ id: "red_7", team: null }),
      "a lower-case word takes a capital",
    ).toBe("Red");
    expect(liveryTeam({ id: "07", team: null }), "nothing left").toBeNull();
  });
});

describe("the 2024 world championship in the wizard (DISC§12, CHAMP§7)", () => {
  const season = prototypes.world_seasons.seasons.find((x) => x.year === 2024)!;
  const round = (track: string) => season.real.calendar.find((c) => c.track === track)! as RealRound;
  const realHalf: WeekendChoice = { share: 0.5, practice: "real", qualifying: "real" };
  const raceOf = (track: string) =>
    plannedWeekend([s("race")], base, roundWeekend([], round(track)), realHalf).find((p) => p.kind === "race")!;

  it("each round takes the event of its own length", () => {
    expect(roundEvent(season.events, round("Lusail International Circuit"))).toBe("1812km");
    expect(roundEvent(season.events, round("Circuit de la Sarthe"))).toBe("24h");
    expect(roundEvent(season.events, round("Bahrain International Circuit"))).toBe("8h");
  });

  it("at half its length, the 24 hours run twelve hours and Qatar half its 1812 km", () => {
    expect(roundMinutes([raceOf("Circuit de la Sarthe")]), "12 h").toBe(720);
    expect(raceOf("Lusail International Circuit").km, "906 km").toBe(906);
  });

  it("a track installed as « Le Mans » is found for the Circuit de la Sarthe", () => {
    const m = matchTrack(
      round("Circuit de la Sarthe"),
      [track("rt_le_mans", "Le Mans", 2023)],
      2024,
      shippedAliases.aliases,
    );
    expect(m?.track.id_interne).toBe("rt_le_mans");
  });
});

describe("the opponents' level and aggression", () => {
  const categories = [
    { id: "platinum", ai_level: [95, 100] as [number, number] },
    { id: "gold", ai_level: [90, 95] as [number, number] },
    { id: "bronze", ai_level: [80, 85] as [number, number] },
  ];

  it("the level shifts every band together, each keeping its gap", () => {
    expect(shiftedBands(categories, -5).map((c) => c.ai_level), "five down").toEqual([
      [90, 95],
      [85, 90],
      [75, 80],
    ]);
    expect(shiftedBands(categories, 0), "no shift, the ruleset's bands").toEqual(categories);
  });

  it("a band shifted past the game's range stops at its bound", () => {
    expect(shiftedBands(categories, 3)[0].ai_level, "the top stops at 100").toEqual([98, 100]);
    expect(shiftedBands(categories, -12)[2].ai_level, "the bottom stops at 70").toEqual([70, 73]);
  });

  it("a level and an aggression each say their word", () => {
    expect([75, 85, 92, 97].map(levelWord)).toEqual(["beginner", "intermediate", "confirmed", "veryFast"]);
    expect([0, 50, 90].map(aggressionWord)).toEqual(["careful", "normal", "combative"]);
  });

  it("a pool's years run from its oldest dated car to its newest", () => {
    expect(poolYears([{ year: 2021 }, { year: null }, { year: 2019 }]), "the undated left out").toEqual([2019, 2021]);
    expect(poolYears([{ year: null }]), "none dated").toBeNull();
  });
});

describe("the calendar's rounds, changed by hand", () => {
  const lusail = { track: "Lusail International Circuit", layout: null, date: "2024-03-02" };
  const imola = { track: "Imola", layout: null, date: "2024-04-21" };
  const planned = (): PlannedRound[] => [
    { track: track("losail", "Losail", 2020), layout: null, real: lusail, status: "installed" },
    { track: track("imola", "Imola", 2020), layout: null, real: imola, status: "installed" },
  ];

  it("a replaced round keeps its date and the real round it stands for", () => {
    const [r] = replaceRound(planned(), 0, track("bahrain", "Bahrain", 2020), "gp");
    expect(r.real, "the real round kept: its date, its name").toEqual(lusail);
    expect([r.track?.id_interne, r.layout, r.status], "on the new track, in place of the real one").toEqual([
      "bahrain",
      "gp",
      "replacement",
    ]);
  });

  it("a round put back on its real track is no longer a replacement", () => {
    const moved = replaceRound(planned(), 1, track("monza", "Monza", 2020), null);
    expect(replaceRound(moved, 1, track("imola2", "Imola", 2022), null)[1].status).toBe("installed");
  });

  it("an added round comes last, dated at the season's cadence, of no track yet", () => {
    const rounds = addPlannedRound(planned(), 14);
    expect(rounds.length).toBe(3);
    expect(rounds[2], "after Imola's 21 April").toEqual({
      track: null,
      layout: null,
      real: null,
      status: "missing",
      date: "2024-05-05",
    });
    expect(addPlannedRound([], 14)[0].date, "no dated round, no date").toBeNull();
  });

  it("the suggestions skip the round's own track and put those already in the calendar last", () => {
    const candidates = [track("imola", "Imola", 2020), track("monza", "Monza", 1990), track("spa", "Spa", 2021)];
    const got = roundSuggestions(candidates, planned(), 0, 2024, "");
    expect(got.map((x) => [x.track.id_interne, x.why])).toEqual([
      ["spa", "era"],
      ["monza", "fits"],
      ["imola", "inCalendar"],
    ]);
    expect(roundSuggestions(candidates, planned(), 0, 2024, "mon").map((x) => x.track.id_interne), "by name").toEqual([
      "monza",
    ]);
  });

  it("the lengths' recap says each length once with its count", () => {
    expect(lengthsRecap(["6 h", "6 h", "1 812 km", "6 h", "24 h"])).toBe("6 h ×3, 1 812 km, 24 h");
  });
});

describe("the GT world season of 2003", () => {
  // CHAMP§14.1bis: its real calendar finds the circuits under the names their
  // mods commonly go by.
  it("finds its ten circuits in a library that has them", () => {
    const library = [
      "Barcelona", "Magny Cours", "Enna", "Masaryk Ring", "Donington Park",
      "Spa", "Scandinavian Raceway", "Oschersleben", "Estoril 1988", "Monza",
    ].map((name, i) => track(`t${i}`, name, null));
    const season = shippedGt.seasons.find((s) => s.id === "world-2003")!;
    const plan = plannedCalendar(
      season.real.calendar as RealRound[], library, 10, 2003, undefined, shippedAliases.aliases,
    );
    expect(plan.map((r) => r.track?.display_name)).toEqual(library.map((t) => t.display_name));
    expect(plan.every((r) => r.status === "installed"), "none stood in").toBe(true);
  });
});

describe("the GT Europe seasons of 2016", () => {
  // CHAMP§14.1bis: both calendars find their circuits in a library.
  it.each([
    ["europe-sprint-2016", ["Misano World Circuit", "Brands Hatch", "Nurburgring", "Hungaroring", "Barcelona"]],
    ["europe-endurance-2016", ["Monza", "Silverstone", "Paul Ricard", "Spa", "Nurburgring"]],
  ])("%s finds its five circuits", (id, names) => {
    const library = names.map((name, i) => track(`t${i}`, name, null));
    const season = shippedGt.seasons.find((s) => s.id === id)!;
    const plan = plannedCalendar(
      season.real.calendar as RealRound[], library, 5, 2016, undefined, shippedAliases.aliases,
    );
    expect(plan.map((r) => r.track?.display_name)).toEqual(names);
    expect(plan.every((r) => r.status === "installed"), "none stood in").toBe(true);
  });
});

// DISC§13, CHAMP§7, CHAMP§14.1bis: the 1997 Super Touring real season on
// three made-up libraries - the shipped data, no installed mod named.
describe("the 1997 Super Touring season in any library", () => {
  const season = shippedTouring.seasons.find((x) => x.year === 1997)!;
  const calendar = season.real!.calendar as RealRound[];
  const field = season.real!.field;
  const places = field.teams * field.cars_per_team + field.others.independent - 1;
  const TOURING = shippedFits.disciplines.touring;
  const accept = { fit: TOURING, fits: shippedFits as Fits };
  const plan = (tracks: ModCard[]) =>
    plannedCalendar(calendar, tracks, season.rounds, 1997, accept, shippedAliases.aliases);
  // As the shipped Kunos tracks name their layouts.
  const brands = circuit("ks_brands_hatch", "Brands Hatch", ["#circuit"], ["gp", "indy"], 2014);
  const silverstone = circuit("ks_silverstone", "Silverstone", ["#circuit"], ["gp", "international", "national"], 2014);

  it("on the base game alone, every round has a track and the short field is said, never empty", () => {
    const base = [
      brands,
      silverstone,
      circuit("monza", "Monza", ["#circuit"], ["gp"], 2014),
      circuit("spa", "Spa", ["#circuit"], ["gp"], 2014),
      circuit("ks_vallelunga", "Vallelunga", ["#circuit"], ["extended", "club"], 2014),
      circuit("imola", "Imola", ["#circuit"], ["gp"], 2014),
      circuit("ks_drift", "Drift", ["#drift"]),
    ];
    const rounds = plan(base);
    expect(rounds.length, "a round per real round").toBe(12);
    expect(
      rounds.filter((r) => r.status === "missing").map((r) => [r.real?.track, r.track]),
      "the rounds left without a track are said missing, their real circuit kept",
    ).toEqual([
      ["Croft", null],
      ["Knockhill", null],
      ["Snetterton", null],
      ["Thruxton", null],
    ]);
    expect(rounds[3], "Brands Hatch on its Indy layout").toMatchObject({ layout: "indy", status: "installed" });
    expect(rounds[1], "Silverstone on the International").toMatchObject({ layout: "international", status: "installed" });
    expect(
      rounds.filter((r) => r.status === "replacement").map((r) => r.real?.track),
      "the four other base circuits stand in for the first missing rounds",
    ).toEqual(["Donington Park", "Thruxton", "Oulton Park", "Donington Park"]);
    expect(rounds.some((r) => r.track?.id_interne === "ks_drift"), "never a drift track").toBe(false);
    // The base game's touring cars: Group A and Class 1, within the era.
    const cars = [car("group_a_1992", "touring_group_a", 1992), car("class_1_1993", "touring_class1", 1993)];
    const pool = eraCars(cars, TOURING, 1997);
    expect(pool.length, "both of them").toBe(2);
    expect(fieldShortfall(pool.length, places), "the field repeats its cars, and says so").toEqual({
      kind: "repeats",
      found: 2,
      places: 22,
    });
  });

  it("cars of the decade but none of 1997 fill the field, the closest first, never a later one", () => {
    const cars = [
      car("st_1995", "super_touring", 1995),
      car("st_1996", "super_touring", 1996),
      car("st_1998", "super_touring", 1998),
      car("gt_1996", "gt2", 1996),
    ];
    expect(eraCars(cars, TOURING, 1997).map((c) => c.id_interne), "touring cars up to 1997 only").toEqual([
      "st_1996",
      "st_1995",
    ]);
  });

  it("a car of no year is of the era too, after the dated ones", () => {
    const cars = [car("undated", "super_touring", null), car("st_1996", "super_touring", 1996)];
    expect(eraCars(cars, TOURING, 1997).map((c) => c.id_interne), "the dated one first").toEqual(["st_1996", "undated"]);
    expect(seasonCars(cars, TOURING, 1997).map((c) => c.id_interne), "all eras: last").toEqual([
      "st_1996",
      "undated",
    ]);
    expect(eraCars(cars, TOURING, null).length, "a season of no year takes it").toBe(2);
  });

  it("a circuit installed without the round's layout runs it « in place of » that layout", () => {
    const gpOnly = circuit("brands_gp", "Brands Hatch", ["#circuit"], ["gp"], 1997);
    const rounds = plan([gpOnly]);
    expect([rounds[3].track?.id_interne, rounds[3].layout, rounds[3].status], "on its GP, in place of the Indy").toEqual([
      "brands_gp",
      "gp",
      "replacement",
    ]);
    expect(realName(rounds[3].real!), "the layout named").toBe("Brands Hatch Indy");
    expect(plan([gpOnly, brands])[3], "an edition that has the Indy comes first").toMatchObject({
      track: { id_interne: "ks_brands_hatch" },
      layout: "indy",
      status: "installed",
    });
  });

  it("a source's Grand Prix is a mod's gp, and a track named after its layout has it", () => {
    expect(realLayout(circuit("d", "Donington Park", ["#circuit"], ["national", "layout_gp"]), "Grand Prix")).toBe("layout_gp");
    expect(realLayout(circuit("s", "Silverstone International", ["#circuit"], [""]), "International")).toBeNull();
    expect(realLayout(circuit("s", "Silverstone 1991", ["#circuit"], [""]), "International"), "unknown").toBeUndefined();
    expect(realLayout(circuit("d", "Donington Park", ["#circuit"], [""]), "Grand Prix"), "its one course").toBeNull();
    expect(realLayout(circuit("d", "Donington Park", ["#circuit"], ["national"]), "Grand Prix"), "only the National").toBeUndefined();
    expect(
      realLayout(circuit("d", "Donington GP 2018", ["#circuit"], ["national"]), "Grand Prix"),
      "a mod's « GP » is not a course",
    ).toBeUndefined();
  });

  it("a layout is found by its words: National is not International, gp comes before gp_short", () => {
    expect(realLayout(silverstone, "National"), "not « international »").toBe("national");
    expect(realLayout(circuit("s", "Silverstone", ["#circuit"], ["layout_international", "layout_national"]), "National")).toBe(
      "layout_national",
    );
    expect(realLayout(circuit("b", "Brands Hatch", ["#circuit"], ["gp_short", "gp"]), "Grand Prix")).toBe("gp");
    expect(realLayout(circuit("s", "Silverstone", ["#circuit"], ["gp", "international"]), "National"), "none").toBeUndefined();
  });

  it("a round put by hand on its circuit takes the layout the source names, if the circuit has it", () => {
    const planned = plan([brands]);
    expect(replaceRound(planned, 3, brands, "gp")[3], "the Indy, not the GP picked").toMatchObject({
      layout: "indy",
      status: "installed",
    });
    const gpOnly = circuit("brands_gp", "Brands Hatch", ["#circuit"], ["gp"], 1997);
    expect(replaceRound(planned, 3, gpOnly, "gp")[3], "no Indy: in place of it").toMatchObject({
      layout: "gp",
      status: "replacement",
    });
  });

  it("with every circuit and several layouts each, each round takes its own layout", () => {
    const full = [
      brands,
      silverstone,
      circuit("donington", "Donington Park", ["#circuit"], ["gp", "national"], 1997),
      circuit("oulton", "Oulton Park", ["#circuit"], ["fosters", "island", "international"], 1997),
      circuit("thruxton", "Thruxton", ["#circuit"], [""], 1997),
      circuit("croft", "Croft", ["#circuit"], [""], 1997),
      circuit("knockhill", "Knockhill", ["#circuit"], [""], 1997),
      circuit("snetterton", "Snetterton", ["#circuit"], ["300", "200"], 1997),
    ];
    const rounds = plan(full);
    expect(rounds.every((r) => r.status === "installed"), "every round on its real circuit").toBe(true);
    expect(rounds.map((r) => [r.track?.id_interne, r.layout])).toEqual([
      ["donington", "gp"],
      ["ks_silverstone", "international"],
      ["thruxton", null],
      ["ks_brands_hatch", "indy"],
      ["oulton", "fosters"],
      ["donington", "national"],
      ["croft", null],
      ["knockhill", null],
      ["snetterton", "300"],
      ["thruxton", null],
      ["ks_brands_hatch", "indy"],
      ["ks_silverstone", "international"],
    ]);
    const cars = Array.from({ length: 22 }, (_, i) => car(`st_${i}`, "super_touring", 1995 + (i % 3)));
    expect(fieldShortfall(eraCars(cars, TOURING, 1997).length, places), "a full field").toBeNull();
  });
});

// DISC§11.4: the GT1 seasons hold whatever the library: a season depends on no
// mod, so the wizard must say what is missing rather than fail.
describe("the GT1 seasons of 1997 and 1998 in any library", () => {
  const fits: Fits = shippedFits;
  const gtFit = fits.disciplines.gt;
  const seasonOf = (id: string) => shippedGt.seasons.find((s) => s.id === id)!;
  // The places of each class, as fieldPlanOf counts a field by class.
  const countsOf = (id: string): Record<string, number> =>
    Object.fromEntries(
      Object.entries(seasonOf(id).real.field.classes).map(([k, c]) => [
        k,
        c.teams * c.cars_per_team + Object.values<number | undefined>(c.others).reduce<number>((a, b) => a + (b ?? 0), 0),
      ]),
    );
  // What the backend's class lookup gives: each car in the season class that
  // takes its catalogue class, the others in none.
  const classOfLib = (id: string, cars: ReturnType<typeof car>[]) =>
    Object.fromEntries(
      cars.flatMap((c) => {
        const k = seasonOf(id).car_classes.find((x) => x.classes.includes(c.class_id ?? ""));
        return k ? [[c.id_interne, k.id]] : [];
      }),
    );
  const baseCars = [
    car("ks_ferrari_488_gt3", "gt3", 2016),
    car("ks_mclaren_650_gt3", "gt3", 2015),
    car("ferrari_458_gt2", "gte", 2011),
    car("bmw_m3_e30", null, 1986),
  ];
  const baseTracks = [
    "Spa", "Silverstone", "Monza", "Mugello", "Nurburgring", "Red Bull Ring",
    "Laguna Seca", "Barcelona", "Imola", "Brands Hatch", "Vallelunga", "Zandvoort",
  ].map((name, i) => circuit(`ks_${i}`, name, ["#circuit"]));
  const plan = (id: string, tracks: ModCard[]) =>
    plannedCalendar(
      seasonOf(id).real.calendar as RealRound[],
      tracks,
      seasonOf(id).real.calendar.length,
      seasonOf(id).season,
      { fit: gtFit, fits },
      shippedAliases.aliases,
    );

  it.each(["world-1997", "world-1998"])("%s on the base game alone: an empty field said so, every round on a track", (id) => {
    const counts = countsOf(id);
    const classOf = classOfLib(id, baseCars);
    expect(classOf, "no GT1 nor GT2 among the base cars").toEqual({});
    const total = Object.values(counts).reduce((a, b) => a + b, 0);
    expect(fieldShortfall(0, total - 1)?.kind, "the wizard says the field is empty").toBe("empty");
    expect(classTotals([], counts, classOf, "ks_ferrari_488_gt3"), "the player alone in the first class").toEqual({
      gt1: 1,
      gt2: null,
    });
    const rounds = plan(id, baseTracks);
    expect(rounds.every((r) => r.status !== "missing"), "every round has a track").toBe(true);
  });

  it("the base game's tracks run the 1997 rounds they host, the others stood in", () => {
    const rounds = plan("world-1997", baseTracks);
    expect(rounds.filter((r) => r.status === "installed").map((r) => r.track?.display_name)).toEqual([
      "Silverstone", "Nurburgring", "Spa", "Red Bull Ring", "Mugello", "Laguna Seca",
    ]);
  });

  it.each(["world-1997", "world-1998"])("%s offers an undated GT1 by « same era »", (id) => {
    const season = seasonOf(id).season!;
    const cars = [car("rss_gt1_undated", "gt1", null), car("gt2_late", "gt2", season + 1), car("gt1_old", "gt1", season - 11)];
    expect(eraCars(cars, gtFit, season).map((c) => c.id_interne), "the undated GT1 only").toEqual(["rss_gt1_undated"]);
  });

  it.each(["world-1997", "world-1998"])("%s with GT1 cars and no GT2: the GT1 class fills, the GT2 one stays empty", (id) => {
    const cars = [
      car("clk_gtr", "gt1", 1997),
      car("ks_porsche_911_gt1", "gt1", 1998),
      car("mclaren_f1_gtr", "gt1", 1997),
      ...baseCars,
    ];
    const counts = countsOf(id);
    const classOf = classOfLib(id, cars);
    const pool = Object.keys(classOf);
    expect(classTotals(pool, counts, classOf, "clk_gtr"), "GT1 full, GT2 said empty").toEqual({
      gt1: counts.gt1,
      gt2: null,
    });
    expect(classRepeats(pool, counts, classOf, "clk_gtr", (cars) => cars.length), "three GT1 cars repeat").toEqual([
      { id: "gt1", found: 3, places: counts.gt1 - 1 },
    ]);
  });

  it.each([
    ["world-1997", ["Hockenheim", "Silverstone", "Helsinki Thunder", "Nurburgring", "Spa", "A1 Ring", "Suzuka", "Donington Park", "Mugello", "Sebring", "Laguna Seca"]],
    ["world-1998", ["Oschersleben", "Silverstone", "Hockenheim", "Dijon", "Hungaroring", "Suzuka", "Donington Park", "Red Bull Ring", "Homestead", "Laguna Seca"]],
  ])("%s finds every circuit in a library that has them", (id, names) => {
    const rounds = plan(id, names.map((name, i) => circuit(`t${i}`, name, ["#circuit"])));
    expect(rounds.map((r) => r.track?.display_name)).toEqual(names);
    expect(rounds.every((r) => r.status === "installed"), "none stood in").toBe(true);
  });
});

// CHAMP§7, CHAMP§14.1bis: the Grand Prix real seasons of 1962 to 1986, 2000, 2004,
// 2005, 2010 and 2013 on made-up libraries - the shipped data, no installed mod
// named. A season depends on no library: what the library holds only decides
// the state of each round and the cars on offer.
describe("the 1962 to 2013 Grand Prix real seasons in any library", () => {
  const season = (year: number) => shippedGp.seasons.find((x) => x.year === year)!;

  // DISC§9.4: Q1 took the forty-six minutes of the whole knockout, Q2 and Q3
  // the format's own length.
  it("a real knockout qualifying runs each part at its own length", () => {
    const knockout = [s("practice"), s("qualifying"), s("qualifying"), s("qualifying"), s("race")];
    const base = { practice_min: 60, qualifying_min: 30, race_laps: 10 };
    const minutes = (year: number) =>
      plannedWeekend(knockout, base, season(year).real!.weekend as RealSession[], { share: 1, practice: "real", qualifying: "real" })
        .filter((p) => p.kind === "qualifying")
        .map((p) => p.minutes);
    expect(minutes(2026)).toEqual([18, 15, 13]);
    expect(minutes(2021)).toEqual([18, 15, 12]);
    expect(minutes(2013)).toEqual([20, 15, 10]);
    expect(minutes(2010)).toEqual([20, 15, 10]);
  });
  const calendarOf = (year: number) => season(year).real!.calendar as RealRound[];
  const accept = { fit: GP, fits: FITS };
  const plan = (year: number, tracks: ModCard[]) =>
    plannedCalendar(calendarOf(year), tracks, season(year).races!, year, accept, shippedAliases.aliases);
  // The tracks of a base game with no DLC and no mod: a few modern circuits.
  const baseGame = [
    circuit("imola", "Imola", ["#circuit"], ["gp"], 2020),
    circuit("monza", "Monza", ["#circuit"], ["gp", "junior"], 2020),
    circuit("spa", "Spa", ["#circuit"], ["gp"], 2020),
    circuit("silverstone", "Silverstone", ["#circuit"], ["gp", "international", "national"], 2020),
    circuit("ring", "Nürburgring", ["#circuit"], ["gp", "sprint"], 2020),
    circuit("barcelona", "Barcelona", ["#circuit"], ["gp"], 2020),
    circuit("club", "Vallelunga", ["#circuit"], ["extended", "club"], 2020),
    circuit("drifts", "Drift", ["#drift"]),
  ];
  // Every circuit of the five calendars, as a modern library names them.
  const everyCircuit = [
    ...baseGame,
    circuit("albert", "Albert Park", ["#circuit"], ["gp"], 2020),
    circuit("interlagos", "Interlagos", ["#circuit"], ["gp"], 2020),
    circuit("montreal", "Circuit Gilles Villeneuve", ["#circuit"], ["gp"], 2020),
    circuit("magny", "Magny-Cours", ["#circuit"], ["gp"], 2020),
    circuit("redbull", "Red Bull Ring", ["#circuit"], ["gp"], 2020),
    circuit("hockenheim", "Hockenheimring", ["#circuit"], ["gp", "short"], 2020),
    circuit("hungaroring", "Hungaroring", ["#circuit"], ["gp"], 2020),
    circuit("indianapolis", "Indianapolis Motor Speedway", ["#circuit"], ["oval", "road"], 2020),
    circuit("suzuka", "Suzuka", ["#circuit"], ["gp"], 2020),
    circuit("sepang", "Sepang", ["#circuit"], ["gp"], 2020),
    circuit("sakhir", "Sakhir", ["#circuit"], ["gp"], 2020),
    circuit("shanghai", "Shanghai", ["#circuit"], ["gp"], 2020),
    circuit("istanbul", "Istanbul Park", ["#circuit"], ["gp"], 2020),
    circuit("monaco", "Monaco", ["#street"], ["gp"], 2020),
    circuit("marina", "Marina Bay", ["#street"], ["gp"], 2020),
    circuit("buddh", "Buddh", ["#circuit"], ["gp"], 2020),
    circuit("korea", "Korean International Circuit", ["#circuit"], ["gp"], 2020),
    circuit("yas", "Yas Marina", ["#circuit"], ["gp"], 2020),
    circuit("cota", "COTA", ["#circuit"], ["gp"], 2020),
    circuit("valencia", "Valencia Street Circuit", ["#street"], ["gp"], 2010),
  ];

  it("on the base game alone, every round has its line, the absent circuits are said and never replaced by a wrong one", () => {
    for (const year of [1979, 1986, 1994, 1997, 2000, 2004, 2005, 2010, 2013]) {
      const rounds = plan(year, baseGame);
      expect(rounds.length, `${year}: a round per real round`).toBe(season(year).races);
      expect(rounds.every((r) => r.real !== null), `${year}: every round keeps its real circuit`).toBe(true);
      expect(rounds.some((r) => r.track?.id_interne === "drifts"), `${year}: never a drift track`).toBe(false);
      const missing = rounds.filter((r) => r.status === "missing");
      expect(missing.length, `${year}: some circuits are to install`).toBeGreaterThan(0);
      expect(missing.every((r) => r.track === null), `${year}: a missing round has no track`).toBe(true);
    }
    const r2013 = plan(2013, baseGame);
    for (const far of ["Buddh International Circuit", "Korea International Circuit"]) {
      const round = r2013.find((r) => r.real?.track === far)!;
      expect(round.status, `${far} is not installed`).not.toBe("installed");
    }
    expect(
      r2013.find((r) => r.real?.track === "Nürburgring"),
      "the German round, on the Grand Prix layout the source names",
    ).toMatchObject({ layout: "gp", status: "installed" });
  });

  it("no car of the era in the base game: the pool is empty and says so, never an error", () => {
    // The base game's single-seaters are modern: none is of 2000 or before.
    const cars = [car("base_formula_a", "grand_prix", 2016), car("base_formula_b", "grand_prix", 2018)];
    for (const year of [2000, 2004, 2005, 2013]) {
      const places = season(year).real!.field!.teams * season(year).real!.field!.cars_per_team - 1;
      const pool = eraCars(cars, GP, year);
      expect(pool, `${year}: no car of the era`).toEqual([]);
      expect(fieldShortfall(pool.length, places), `${year}: said empty`).toEqual({
        kind: "empty",
        found: 0,
        places,
      });
    }
  });

  it("a single car of the era fills the field, repeated, and the real 10 x 2 stays beside it", () => {
    const cars = [car("only_2004_car", "grand_prix", 2004)];
    for (const year of [2004, 2005]) {
      const field = season(year).real!.field!;
      expect([field.teams, field.cars_per_team], `${year}: the real form`).toEqual([10, 2]);
      const pool = eraCars(cars, GP, year);
      expect(pool.length, `${year}: the car is of the era`).toBe(1);
      expect(fieldShortfall(pool.length, 19), `${year}: it repeats, and says so`).toEqual({
        kind: "repeats",
        found: 1,
        places: 19,
      });
      expect(fieldPlanOf([], field, 20), `${year}: the real field is still read`).toEqual({
        counts: { "": 20 },
        perTeam: 2,
        teamed: null,
      });
    }
  });

  it("with a full library, every circuit is installed but the ones that no longer exist as they were", () => {
    const aside = (year: number) =>
      plan(year, everyCircuit)
        .filter((r) => r.status !== "installed")
        .map((r) => [r.real?.track, r.status]);
    expect(aside(2000), "only the old Hockenheim stands in").toEqual([["Hockenheimring", "replacement"]]);
    expect(aside(2004), "the modern Hockenheim is the one of 2004").toEqual([]);
    expect(aside(2005)).toEqual([]);
    expect(aside(2013)).toEqual([]);
    expect(aside(2010), "only the longer loop of Bahrain stands in").toEqual([
      ["Bahrain International Circuit", "replacement"],
    ]);
    const hockenheim = plan(2000, everyCircuit).find((r) => r.real?.track === "Hockenheimring")!;
    expect(hockenheim, "on the installed circuit's own layout, not the old one").toMatchObject({
      layout: "gp",
      track: { id_interne: "hockenheim" },
    });
    const withOld = [circuit("hockenheim_old", "Hockenheimring", ["#circuit"], ["gp", "old"], 2000)];
    expect(
      plan(2000, [...everyCircuit.filter((t) => t.id_interne !== "hockenheim"), ...withOld]).find(
        (r) => r.real?.track === "Hockenheimring",
      ),
      "an edition that has the old layout takes the round",
    ).toMatchObject({ layout: "old", status: "installed" });
  });

  it("Aida takes today's Okayama, and Buenos Aires the layout its season ran on", () => {
    const aida = plan(1994, [circuit("oka", "Okayama International Circuit", ["#circuit"], ["gp"])]);
    expect(aida.find((r) => r.real?.track === "TI Circuit Aida")).toMatchObject({
      status: "installed",
      track: { id_interne: "oka" },
    });
    const galvez = [circuit("galvez", "Autódromo Oscar y Juan Gálvez", ["#circuit"], ["circuito_15", "circuito_6"])];
    const layout = (year: number) =>
      plan(year, galvez).find((r) => r.real?.track === "Autódromo de Buenos Aires")?.layout;
    expect([layout(1979), layout(1997)]).toEqual(["circuito_15", "circuito_6"]);
  });

  it("the A1-Ring and the Red Bull Ring are one circuit, under either name", () => {
    const austria = (year: number, tracks: ModCard[]) =>
      plan(year, tracks).filter((r) => /A1-Ring|Red Bull Ring/.test(r.real?.track ?? ""));
    expect(austria(2000, [circuit("rbr", "Red Bull Ring", ["#circuit"], ["gp"])])).toMatchObject([
      { status: "installed", track: { id_interne: "rbr" } },
    ]);
    const a1 = [circuit("a1", "A1-Ring", ["#circuit"], ["gp"])];
    expect(austria(2021, a1).map((r) => r.status), "both rounds of 2021 on the A1-Ring").toEqual([
      "installed",
      "installed",
    ]);
  });

  it("1967: Spa, Le Mans and the Nordschleife are told apart, an edition of another form stands in", () => {
    const old = circuit("spa_old", "Spa-Francorchamps 1967", ["#circuit"], ["old"], 1967);
    const library = [
      circuit("zandvoort", "Zandvoort", ["#circuit"], ["gp"], 2020),
      circuit("lemans", "Le Mans", ["#circuit"], ["24h", "bugatti"], 2020),
      circuit("nordschleife", "Nordschleife", ["#circuit"], ["nordschleife", "tourist"], 2020),
      circuit("spa", "Spa", ["#circuit"], ["gp"], 2020),
      circuit("hermanos", "Autódromo Hermanos Rodríguez", ["#circuit"], ["gp"], 2020),
      circuit("mosport", "Canadian Tire Motorsport Park", ["#circuit"], ["gp"], 2020),
    ];
    const rounds = plan(1967, library);
    const of = (track: string) => rounds.find((r) => r.real?.track === track)!;
    expect(rounds.length, "eleven rounds").toBe(11);
    expect(of("Circuit de Spa-Francorchamps"), "today's Spa is not the 14 km one").toMatchObject({
      status: "replacement",
      layout: "gp",
    });
    expect(of("Circuit de la Sarthe"), "Le Mans, on its Bugatti circuit").toMatchObject({
      status: "installed",
      layout: "bugatti",
    });
    expect(of("Nordschleife"), "the Nordschleife is its own circuit").toMatchObject({ status: "installed" });
    expect(of("Ciudad Deportiva Magdalena Mixhuca"), "Mexico, under its modern name").toMatchObject({
      status: "installed",
      track: { id_interne: "hermanos" },
    });
    expect(of("Mosport International Raceway"), "Mosport, under its modern name").toMatchObject({
      status: "installed",
      track: { id_interne: "mosport" },
    });
    expect(
      plan(1967, [old]).find((r) => r.real?.track === "Circuit de Spa-Francorchamps"),
      "a Spa edition that has an old layout takes the round",
    ).toMatchObject({ status: "installed", layout: "old" });
    const nurburgring = plan(1967, [circuit("ring", "Nürburgring", ["#circuit"], ["gp"], 2020)]);
    expect(
      nurburgring.find((r) => r.real?.track === "Nordschleife")?.status,
      "the Grand Prix circuit never stands for the Nordschleife",
    ).not.toBe("installed");
  });

  it("1962, 1970, 1975: today's edition of a circuit that was another road stands in, the Nordschleife and the Österreichring are their own", () => {
    const of = (year: number, tracks: ModCard[], track: string) =>
      plan(year, tracks).find((r) => r.real?.track === track)!;
    const modern = [
      circuit("spa", "Spa", ["#circuit"], ["gp"], 2020),
      circuit("interlagos", "Interlagos", ["#circuit"], ["gp"], 2020),
      circuit("brands", "Brands Hatch", ["#circuit"], ["indy", "gp"], 2020),
    ];
    expect(of(1970, modern, "Circuit de Spa-Francorchamps").status, "today's Spa").toBe("replacement");
    expect(of(1975, modern, "Interlagos Circuit"), "today's Interlagos").toMatchObject({
      status: "replacement",
      track: { id_interne: "interlagos" },
    });
    expect(of(1970, modern, "Brands Hatch"), "not the Indy").toMatchObject({ status: "installed", layout: "gp" });
    const nords = [circuit("nords", "Nordschleife", ["#circuit"], ["nordschleife"], 2020)];
    for (const year of [1962, 1975]) expect(of(year, nords, "Nordschleife").status, `${year}`).toBe("installed");
    const styria = "Österreichring";
    expect(of(1975, [circuit("oring", "Osterreichring", ["#circuit"], ["gp"], 1975)], styria).status).toBe("installed");
    expect(of(1975, [circuit("rbr", "Red Bull Ring", ["#circuit"], ["gp"], 2020)], styria).status).not.toBe("installed");
  });

  it("1962, 1970, 1975: a circuit is found under the other name a mod gives it", () => {
    for (const [year, real, mod] of [
      [1962, "Prince George Circuit", "East London"],
      [1970, "Circuit de Charade", "Clermont-Ferrand"],
      [1975, "Montjuïc Circuit", "Montjuich Park"],
      [1975, "Scandinavian Raceway", "Anderstorp"],
      [1975, "Autódromo de Buenos Aires", "Autodromo Juan y Oscar Galvez"],
    ] as const) {
      const track = circuit("found", mod, ["#circuit"], ["old", "circuit_15"], year);
      expect(plan(year, [track]).find((r) => r.real?.track === real), `${mod} is ${real}`).toMatchObject({
        status: "installed",
        track: { id_interne: "found" },
      });
    }
  });

  it("1967: no weekend and no field are sourced, each round runs its own length", () => {
    const real = season(1967).real!;
    expect(real.weekend, "nothing to read").toEqual([]);
    expect("field" in real, "no field of a shape").toBe(false);
    const weekend = realWeekendOf({ real: real as never, recommended: { race_km: 300, sprint_km: null } });
    expect(weekend, "the advised distance when no week-end is sourced").toEqual([
      { kind: "race", minutes: null, km: [300, 300] },
    ]);
    const monaco = calendarOf(1967)[1];
    expect(roundWeekend(weekend, monaco), "Monaco's own 100 laps").toEqual([
      { kind: "race", minutes: null, km: [315, 315] },
    ]);
    expect(fieldPlanOf([], null, 10), "the generator's field of ten, in twos").toEqual({
      counts: { "": 10 },
      perTeam: 2,
      teamed: null,
    });
    const era = [car("period_a", "grand_prix", 1967), car("period_b", "grand_prix", 1966)];
    expect(eraCars(era, GP, 1967).length, "the period single-seaters of the official content").toBe(2);
    expect(eraCars([], GP, 1967).length, "or none of them").toBe(0);
    expect(fieldShortfall(0, 9), "said empty").toMatchObject({ kind: "empty" });
  });
});
