import { describe, expect, it } from "vitest";
import type { RealRound } from "./championship";
import shippedAliases from "../../../src-tauri/crates/championship/data/track_aliases.json";
import shippedFits from "../../../src-tauri/crates/championship/data/fits.json";
import stockCar from "../../../src-tauri/crates/championship/data/stock-car.json";
import openWheel from "../../../src-tauri/crates/championship/data/american-openwheel.json";
import type { ModCard } from "$lib/library/library";
import { fieldShortfall, installedSuggested, plannedCalendar, seasonCars, type Fits } from "./wizard";

// DISC§15, DISC§16, CHAMP§7, CHAMP§14.1bis: the two 2021 seasons on made-up
// libraries — the shipped data, no installed mod beyond what each case says.
const circuit = (id: string, name: string, categories: string[], layouts: string[] = [""], year: number | null = null) =>
  ({ id_interne: id, display_name: name, year, layouts, categories }) as ModCard;
const car = (id: string, classId: string | null, year: number | null = null) => ({
  id_interne: id,
  display_name: id,
  year,
  class_id: classId,
});
const fits = shippedFits as Fits;
const accepting = (discipline: string) => ({ fit: shippedFits.disciplines[discipline as keyof typeof shippedFits.disciplines], fits });
const calendarOf = (season: { real: { calendar: unknown } }) => season.real.calendar as RealRound[];

const stock = stockCar.seasons[0];
const wheel = openWheel.seasons[0];
const plan = (discipline: string, season: typeof stock, tracks: ModCard[]) =>
  plannedCalendar(calendarOf(season), tracks, calendarOf(season).length, 2021, accepting(discipline), shippedAliases.aliases);

// What the base game ships of both: circuits and a Formula, no oval, no stock car.
const baseGame = [
  circuit("ks_barcelona", "Barcelona", ["#circuit"], ["layout_gp", "layout_short"], 2014),
  circuit("ks_laguna_seca", "Laguna Seca", ["#circuit"], [""], 2014),
  circuit("ks_nurburgring", "Nurburgring", ["#circuit"], ["layout_gp_a", "layout_sprint_a"], 2014),
  circuit("ks_vallelunga", "Vallelunga", ["#circuit"], ["extended", "club"], 2014),
];
const baseCars = [car("ks_formula_hybrid_2018", "grand_prix", 2018), car("ks_mclaren_p1", "gt3", 2013)];

describe("the 2021 seasons on the base game alone", () => {
  it("stock car: no car goes with it and the field says so, the calendar stays playable", () => {
    const fit = shippedFits.disciplines.stock_car;
    const places = 38 - 1;
    expect(seasonCars(baseCars, fit, 2021), "no stock car, no short-oval car").toEqual([]);
    expect(fieldShortfall(0, places), "said, an empty field").toEqual({ kind: "empty", found: 0, places });
    const rounds = plan("stock_car", stock, baseGame);
    expect(rounds.length, "a round per real round").toBe(36);
    expect(rounds.every((r) => r.real !== null), "every round keeps its real round, found or not").toBe(true);
    expect(
      rounds.filter((r) => r.status === "installed").map((r) => r.real?.track),
      "nothing is called installed but the circuit really there: no oval, so the Daytona and Charlotte rounds stand in",
    ).toEqual([]);
    expect(rounds.filter((r) => r.status === "replacement").length, "four circuits stand in once each").toBe(4);
    expect(rounds.filter((r) => r.status === "missing").length, "the others are said missing, their real circuit kept").toBe(32);
  });

  it("open-wheel: Laguna Seca is found where the base game has it, the rest stands in or is missing", () => {
    const rounds = plan("american_openwheel", wheel, baseGame);
    expect(rounds.length).toBe(16);
    const laguna = rounds.find((r) => r.real?.track.includes("Laguna Seca"))!;
    expect([laguna.track?.id_interne, laguna.status], "WeatherTech Raceway Laguna Seca is the base game's").toEqual([
      "ks_laguna_seca",
      "installed",
    ]);
    expect(rounds.some((r) => r.status === "installed" && r.real?.track.includes("Indianapolis")), "never Indianapolis").toBe(false);
    const fit = shippedFits.disciplines.american_openwheel;
    expect(seasonCars(baseCars, fit, 2021), "the base game's Formula is a Grand Prix car").toEqual([]);
    expect(fieldShortfall(0, 24)?.kind).toBe("empty");
  });
});

describe("a circuit with an oval and a road layout", () => {
  const daytonaRounds = (r: ReturnType<typeof plan>) => r.filter((x) => x.real?.track === "Daytona International Speedway");

  it("the oval round takes the oval, the road round the road, each installed", () => {
    const daytona = circuit("rt_daytona", "Daytona", ["#circuit"], ["road", "oval"], 2021);
    const rounds = daytonaRounds(plan("stock_car", stock, [daytona]));
    expect(rounds.map((r) => [r.real?.layout, r.layout, r.status])).toEqual([
      ["Oval", "oval", "installed"],
      ["Road", "road", "installed"],
      ["Oval", "oval", "installed"],
    ]);
  });

  it("as the mod names its layouts, the oval is found and the road course is said to stand in, never installed on the oval", () => {
    // rt_daytona: moto, motohist, nascar, sportscar, tri-oval — the road course is `sportscar`.
    const daytona = circuit("rt_daytona", "Daytona", ["#circuit"], ["moto", "motohist", "nascar", "sportscar", "tri-oval"], 2021);
    const rounds = daytonaRounds(plan("stock_car", stock, [daytona]));
    expect(rounds[0]).toMatchObject({ layout: "tri-oval", status: "installed" });
    expect(rounds[1].status, "the road layout is not found by its id: in place of, not installed").toBe("replacement");
    expect(rounds[1].real?.layout, "the round still says Road").toBe("Road");
  });
});

describe("the circuit a creator names", () => {
  it("Barber, under the name its mod's creator gave it, is found with the entry only", () => {
    const alabama = circuit("vrc_alabama", "Alabama Racing Course", ["#circuit"], [""], 2018);
    const barber = calendarOf(wheel).filter((r) => r.track === "Barber Motorsports Park");
    const found = (aliases: Record<string, readonly string[]>) =>
      plannedCalendar(barber, [alabama], 1, 2021, accepting("american_openwheel"), aliases)[0];
    expect(found({}).status, "without the entry it does not stand for Barber by name").not.toBe("installed");
    expect(found({ "Barber Motorsports Park": ["Alabama Racing Course"] }).status).toBe("installed");
  });
});

describe("the suggested cars", () => {
  it("the installed RSS cars come first, whatever class the library gives them", () => {
    // The Hyperion is filed `one_make_cup` (its `cup` tag): the stock-car fit leaves it out, the season still names it.
    const cars = [car("some_stock_car", "stock_car", 2020), car("rss_hyperion_2020", "one_make_cup", 2020)];
    const suggested = [{ ids: ["rss_hyperion_2020"] }];
    expect(installedSuggested(suggested, cars)).toEqual(["rss_hyperion_2020"]);
    expect(installedSuggested(suggested, [cars[0]]), "not installed, not offered").toEqual([]);
    expect(seasonCars(cars, shippedFits.disciplines.stock_car, 2021).map((c) => c.id_interne)).toEqual(["some_stock_car"]);
    const oval = [{ ids: ["rss_formula_americas_2020", "rss_formula_americas_2020_oval"] }];
    expect(installedSuggested(oval, [car("rss_formula_americas_2020_oval", "american_openwheel")])).toEqual([
      "rss_formula_americas_2020_oval",
    ]);
  });
});
