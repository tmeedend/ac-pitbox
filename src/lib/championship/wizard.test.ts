import { describe, expect, it } from "vitest";
import type { Entry, RealRound, Session } from "./championship";
import type { ModCard } from "$lib/library/library";
import {
  dealByCounts,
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

const track = (
  id: string,
  name: string,
  year: number | null,
  layouts: string[] = [""],
) => ({ id_interne: id, display_name: name, year, layouts }) as ModCard;

describe("plannedWeekend", () => {
  it("takes the real lengths at the share, the race distances at the middle of their range", () => {
    const w = plannedWeekend(touring, base, real, 0.5, false);
    expect(
      w.map((p) => [p.kind, p.minutes, p.km, p.laps]),
      "half of the real weekend",
    ).toEqual([
      ["practice", 10, null, null],
      ["qualifying", 15, null, null],
      ["one_lap_qualifying", null, null, null],
      ["sprint_race", null, 27.5, null],
      ["race", null, 60, null],
    ]);
    expect(
      w[1].realMinutes,
      "the real length stays known behind the share",
    ).toBe(30);
  });

  it("drops the practices of an express weekend and leaves a one-lap qualifying at one lap", () => {
    const w = plannedWeekend(touring, base, real, 0.15, true);
    expect(
      w.map((p) => p.kind),
      "no practice",
    ).not.toContain("practice");
    expect(
      w.find((p) => p.kind === "one_lap_qualifying")?.minutes,
      "still one lap",
    ).toBeNull();
  });

  it("scales the format's own lengths when the season has no real weekend", () => {
    const w = plannedWeekend(
      [s("qualifying"), s("race", 30)],
      base,
      [],
      0.25,
      false,
    );
    expect(
      w.map((p) => [p.minutes, p.laps]),
      "the season's quali, the race's laps",
    ).toEqual([
      [4, null],
      [null, 8],
    ]);
  });

  it("never shortens a session below one minute or one lap", () => {
    const w = plannedWeekend(
      [s("qualifying", 2), s("race", 2)],
      base,
      [],
      0.1,
      false,
    );
    expect(w.map((p) => p.minutes ?? p.laps)).toEqual([1, 1]);
  });
});

describe("roundMinutes", () => {
  it("counts the minutes, the km at the estimated speed and the laps at the estimated lap", () => {
    const w = plannedWeekend(
      [s("qualifying", 30), s("race")],
      base,
      [{ kind: "race", minutes: null, km: [150, 150] }],
      1,
      false,
    );
    expect(roundMinutes(w), "30 min and 150 km at 150 km/h").toBe(90);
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
    const real = realWeekendOf({ real: null, recommended: { race_km: 305, sprint_km: null } });
    expect(real, "the 305 km of a Grand Prix").toEqual([{ kind: "race", minutes: null, km: [305, 305] }]);
    const race: Session[] = [{ kind: "race", duration: null } as Session];
    const [p] = plannedWeekend(race, { practice_min: 20, qualifying_min: 10, race_laps: 10 }, real, 1, false);
    expect(p.km, "a distance, not the default laps").toBe(305);
  });
});
