import { describe, expect, it } from "vitest";
import type { Entry, RealRound, Session } from "./championship";
import type { ModCard } from "$lib/library/library";
import {
  averageRoundMinutes,
  dealByCounts,
  ESTIMATED_LAP_METRES,
  lapMinutes,
  presetOf,
  SHARES,
  type WeekendChoice,
  fieldPlanOf,
  lapsOn,
  matchTrack,
  plannedCalendar,
  plannedWeekend,
  realWeekendOf,
  roundMinutes,
  seasonBands,
  spreadPick,
  teamChunks,
  timeMultiplier,
} from "./wizard";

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
      BRANDS_INDY,
      NORDSCHLEIFE,
    ]);
    expect(m, "5 and 45 min").toBe(25);
    expect(
      averageRoundMinutes([s("qualifying", 60)], base, [], choice, []),
      "no round yet: the estimated lap",
    ).toBe(10);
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
  it("lays each series on the time axis, two that overlap on two rows", () => {
    const r = (id: string, season: number, variant: string) => ({
      id,
      season,
      variant,
      era: null,
    });
    const bands = seasonBands([
      r("b94", 1994, "super_touring"),
      r("b99", 1999, "super_touring"),
      r("g88", 1988, "german"),
      r("g96", 1996, "german"),
      r("t", 2010, "ta2"),
    ]);
    expect(bands.map((b) => [b.key, b.from, b.to, b.lane])).toEqual([
      ["german", 1988, 1996, 0],
      ["super_touring", 1994, 1999, 1],
      ["ta2", 2010, 2010, 0],
    ]);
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
