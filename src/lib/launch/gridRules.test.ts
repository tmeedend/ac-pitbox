import { describe, expect, it } from "vitest";
import type { ModCard } from "$lib/library/library";
import type { SkinItem } from "./launch";
import { newOpponent, type Opponent } from "./opponent";
import {
  driverKey,
  hasDuplicateDrivers,
  migrateTabPool,
  nearFirst,
  newTaken,
  pickCars,
  pickSkin,
  restoreOpponent,
} from "./gridRules";

const skin = (id: string, number: string | null = null, driver: string | null = null): SkinItem => ({
  id,
  name: id,
  preview: null,
  livery: null,
  driver,
  number,
  country: null,
  team: null,
});
const car = (id: string, over: Partial<ModCard> = {}): ModCard =>
  ({ id_interne: id, display_name: id, category: "#gt3", ...over }) as ModCard;
/** Always the first candidate: makes a random draw readable in a test. */
const first = () => 0;

describe("driverKey", () => {
  it("is the number and the name, case-insensitive", () => {
    expect(driverKey(skin("a", "59", "Juan"))).toBe(driverKey(skin("b", "59", "JUAN")));
  });

  // A livery that declares no driver imposes nothing on the others.
  it("is null for a silent livery", () => {
    expect(driverKey(skin("a"))).toBeNull();
  });

  // AC's own liveries say `"number": "0"` when they have no number.
  it("reads a number 0 as no number", () => {
    expect(driverKey(skin("a", "0"))).toBeNull();
    expect(driverKey(skin("a", "0", "Juan")), "the name still identifies").toBe(driverKey(skin("b", null, "juan")));
    expect(driverKey(skin("a", "00")), "00 is a real racing number").not.toBeNull();
  });
});

describe("pickSkin", () => {
  // The visible bug: two different liveries both saying "59 Juan" made two
  // grid rows nobody could tell apart.
  it("avoids a driver already on the grid, not only the same livery", () => {
    const taken = newTaken();
    pickSkin([skin("a", "59", "Juan")], taken, first);
    expect(pickSkin([skin("b", "59", "juan"), skin("c", "7", "Ana")], taken, first)).toBe("c");
  });

  it("falls back to a livery not yet taken, then to any, rather than none", () => {
    const taken = newTaken();
    const both = [skin("a", "1", "X"), skin("b", "1", "X")];
    expect(pickSkin(both, taken, first)).toBe("a");
    expect(pickSkin(both, taken, first)).toBe("b");
    expect(pickSkin(both, taken, first)).toBe("a");
  });

  it("gives null for a car without liveries", () => {
    expect(pickSkin([], newTaken())).toBeNull();
  });
});

describe("pickCars", () => {
  it("draws distinct cars first, avoiding those already on the grid", () => {
    const picks = pickCars([car("a"), car("b"), car("c")], 2, new Set(["a"]), first);
    expect(picks.map((c) => c.id_interne).sort()).toEqual(["b", "c"]);
  });

  // CIBLE§3.5: a thin pool duplicates rather than truncating the grid.
  it("completes a thin pool by repeating its cars", () => {
    expect(pickCars([car("a")], 3, new Set(), first).map((c) => c.id_interne)).toEqual(["a", "a", "a"]);
  });

  // A filter that keeps nothing gives an empty grid, never one drawn elsewhere.
  it("draws nothing from an empty pool", () => {
    expect(pickCars([], 5, new Set())).toEqual([]);
  });
});

// SPEC-classes.md §8: within the player's class, cars of about its kg/hp first.
describe("the player's performance level", () => {
  const perf = (id: string, bhp: string, kg: string, class_id: string | null = "gt3") =>
    car(id, { bhp, weight: kg, class_id });
  const player = perf("me", "500bhp", "1000kg"); // 2.0 kg/hp
  const near = perf("near", "480bhp", "1000kg"); // 2.08: +4 %
  const far = perf("far", "300bhp", "1000kg"); // 3.33: +67 %
  const other = perf("other", "300bhp", "1000kg", "gt4"); // far, but not the same class
  const unread = car("unread", { class_id: "gt3" });

  it("sets aside a car of the player's class whose kg/hp is off by more than 15 %", () => {
    const ids = nearFirst([far, near, other, unread], (c) => c, player).map((c) => c.id_interne);
    expect(ids, "far goes last, the others keep their order").toEqual(["near", "other", "unread", "far"]);
  });

  it("changes nothing when the player's kg/hp or class is unknown", () => {
    const list = [far, near];
    expect(nearFirst(list, (c) => c, car("me")), "no figures").toEqual(list);
    expect(nearFirst(list, (c) => c, perf("me", "500bhp", "1000kg", null)), "no class").toEqual(list);
    expect(nearFirst(list, (c) => c, null), "no player").toEqual(list);
  });

  it("a random fill takes the near cars before the far ones", () => {
    const picks = pickCars([far, near, perf("near2", "520bhp", "1000kg")], 2, new Set(), first, player);
    expect(picks.map((c) => c.id_interne).sort(), "the far car waits").toEqual(["near", "near2"]);
  });
});

describe("hasDuplicateDrivers", () => {
  const skins: Record<string, SkinItem> = { a: skin("a", "59", "Juan"), b: skin("b", "59", "Juan"), c: skin("c") };
  const opp = (id: string, over: Partial<Opponent> = {}): Opponent => ({ ...newOpponent("car", id), ...over });
  const skinOf = (o: Opponent) => (o.car_skin ? skins[o.car_skin] : undefined);

  it("sees two rows whose liveries declare the same driver", () => {
    expect(hasDuplicateDrivers([opp("a"), opp("b")], skinOf)).toBe(true);
  });

  it("lets a typed name tell them apart", () => {
    expect(hasDuplicateDrivers([opp("a"), opp("b", { driver_name: "Ana" })], skinOf)).toBe(false);
  });

  it("ignores rows with no identity at all", () => {
    expect(hasDuplicateDrivers([opp("c"), opp("c")], skinOf)).toBe(false);
  });

  // Real grid: BMW M3 E30 `black`, Ferrari 458 `03_blupozzi`, Huracán
  // `nero_noctis`, Lotus 2-Eleven `red` — four different Kunos liveries, all
  // `"number": "0"` with no driver. "Two drivers share the same number."
  it("does not take liveries numbered 0 for the same driver", () => {
    const zeros: Record<string, SkinItem> = { black: skin("black", "0"), blupozzi: skin("blupozzi", "0") };
    const zeroOf = (o: Opponent) => (o.car_skin ? zeros[o.car_skin] : undefined);
    expect(hasDuplicateDrivers([opp("black"), opp("blupozzi")], zeroOf)).toBe(false);
  });

  it("avoids nothing in the draw because of a number 0", () => {
    const taken = newTaken();
    pickSkin([skin("black", "0")], taken, first);
    expect(pickSkin([skin("blupozzi", "0"), skin("other", "7")], taken, first)).toBe("blupozzi");
  });
});

describe("restoreOpponent", () => {
  // Fields absent from an older file must come back as `Auto` (null), never as
  // `undefined`, which the backend would read as a missing field.
  it("fills the fields an older grid did not have", () => {
    const old = { car_id: "x", ai_level: 90, car_skin: "s" } as Opponent;
    expect(restoreOpponent(old)).toEqual({
      car_id: "x",
      ai_level: 90,
      aggression: null,
      car_skin: "s",
      driver_name: null,
      nationality: null,
      ballast: 0,
      restrictor: 0,
    });
  });

  it("clamps a strength saved when the floor was lower, and keeps Auto", () => {
    expect(restoreOpponent({ ...newOpponent("x", null), ai_level: 10 }).ai_level).toBeGreaterThan(10);
    expect(restoreOpponent(newOpponent("x", null)).ai_level).toBeNull();
  });

  // A row's aggression survives a saved grid or session (SESSION§3.2). It was
  // once dropped here, unseen while no column of the screen set it.
  it("keeps a row's aggression, clamped, and Auto as Auto", () => {
    expect(restoreOpponent({ ...newOpponent("x", null), aggression: 67 }).aggression).toBe(67);
    expect(restoreOpponent({ ...newOpponent("x", null), aggression: 140 }).aggression).toBe(100);
    expect(restoreOpponent(newOpponent("x", null)).aggression).toBeNull();
  });
});

describe("migrateTabPool", () => {
  const player = car("ks_ferrari_488_gt3", { display_name: "Ferrari 488 GT3" });

  it("turns the old 'same car' tab into a Model token", () => {
    expect(migrateTabPool({ grid_mode: "same_car" }, player).model).toEqual({
      type: "val",
      values: [{ value: "Ferrari 488 GT3", sign: 1 }],
      op: "and",
    });
  });

  it("turns 'same category' and a year range into two tokens", () => {
    const m = migrateTabPool({ grid_mode: "same_category", year_min: 2010, year_max: 2016 }, { ...player, class_id: "gt3" });
    expect(m.category).toEqual({ type: "val", values: [{ value: "gt3", sign: 1 }], op: "and" });
    expect(m.year).toEqual({ type: "range", min: 2010, max: 2016 });
  });

  // A preset from before the classes chose a category by its tag: it is read
  // as the class the catalogue leads that tag to, and given up when none does.
  it("reads the category a preset chose as its class", () => {
    const aliases = { "formula 1": "grand_prix" };
    const chosen = (tag: string) => migrateTabPool({ grid_mode: "same_category", category_selection: tag }, player, aliases);
    expect(chosen("#formula 1").category).toEqual({ type: "val", values: [{ value: "grand_prix", sign: 1 }], op: "and" });
    expect(chosen("#hot_rods").category, "a tag no class lists is no filter").toBeUndefined();
  });

  // 0 meant "no bound" on both sides already.
  it("reads a zero year as no bound", () => {
    expect(migrateTabPool({ grid_mode: "free", year_min: 0, year_max: 0 }, player)).toEqual({});
  });
});
