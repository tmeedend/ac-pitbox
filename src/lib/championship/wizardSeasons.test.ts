import { describe, expect, it } from "vitest";
import type { RealRound, RealSession } from "./championship";
import prototypes from "../../../src-tauri/crates/championship/data/prototypes.json";
import shippedAliases from "../../../src-tauri/crates/championship/data/track_aliases.json";
import shippedGt from "../../../src-tauri/crates/championship/data/gt.json";
import shippedGp from "../../../src-tauri/crates/championship/data/grand-prix.json";
import shippedTouring from "../../../src-tauri/crates/championship/data/touring.json";
import shippedFits from "../../../src-tauri/crates/championship/data/fits.json";
import type { ModCard } from "$lib/library/library";
import {
  eraCars,
  fieldShortfall,
  seasonCars,
  type Fits,
  type WeekendChoice,
  fieldPlanOf,
  matchTrack,
  plannedCalendar,
  plannedWeekend,
  realWeekendOf,
  realLayout,
  realName,
  roundEvent,
  roundWeekend,
  roundMinutes,
  replaceRound,
} from "./wizard";
import { classRepeats, classTotals } from "./generator";
import { s, base, track, FITS, GP, circuit, car } from "./wizard.fixtures";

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
