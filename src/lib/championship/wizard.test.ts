import { describe, expect, it } from "vitest";
import type { RealRound, Session, SessionKind } from "./championship";
import shippedAliases from "../../../src-tauri/crates/championship/data/track_aliases.json";
import type { ModCard } from "$lib/library/library";
import {
  averageRoundMinutes,
  recognizedCircuits,
  disciplinePick,
  ESTIMATED_LAP_METRES,
  layoutFacts,
  lapMinutes,
  presetOf,
  SHARES,
  type WeekendChoice,
  lapsOn,
  matchTrack,
  plannedCalendar,
  keptSessions,
  realHours,
  plannedWeekend,
  spreadDefault,
  realWeekendOf,
  roundEvent,
  roundWeekend,
  roundMinutes,
  seasonBands,
  replaceRound,
  addPlannedRound,
  roundSuggestions,
  lengthsRecap,
  bandPick,
  friezeLayout,
  seasonAt,
  TODAY_BAND,
  spreadPick,
  ofEra,
  timeMultiplier,
  type PlannedRound,
} from "./wizard";
import { s, touring, real, base, SPA, BRANDS_INDY, NORDSCHLEIFE, track } from "./wizard.fixtures";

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
