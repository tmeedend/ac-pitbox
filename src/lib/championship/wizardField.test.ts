import { describe, expect, it } from "vitest";
import type { Entry, RealRound } from "./championship";
import shippedAliases from "../../../src-tauri/crates/championship/data/track_aliases.json";
import shippedFits from "../../../src-tauri/crates/championship/data/fits.json";
import type { ModCard } from "$lib/library/library";
import {
  acceptedLayout,
  mainLayout,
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
  closestYearFirst,
  poolPlaces,
  liveryOrder,
  liveryTeam,
  repairPool,
  teamNameOf,
  dealByCounts,
  fieldPlanOf,
  plannedCalendar,
  realLayout,
  shiftedBands,
  levelWord,
  aggressionWord,
  poolYears,
  teamChunks,
  teamedEntries,
  fieldGroups,
  dealField,
  defaultPlayerCategory,
} from "./wizard";
import { classDraws, classRepeats, classTotals } from "./generator";
import { FITS, GP, circuit, car, HYBRID } from "./wizard.fixtures";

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
