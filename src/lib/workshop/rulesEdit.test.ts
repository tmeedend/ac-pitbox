// The Rules screen's gestures as overlay decisions (REGLES§5, §8): switching
// off, forking and deleting are three different things, and confusing them
// would lose improvements (a fork is frozen) or a rule (a shipped rule is
// never deleted).
import { describe, expect, it } from "vitest";
import {
  addCategory,
  WHOLE_WORD,
  addRule,
  blankForm,
  editRule,
  fromForm,
  moveCategory,
  removeRule,
  restoreDefault,
  setCatalogOn,
  setCategoryOn,
  setEnabled,
  toForm,
} from "./rulesEdit";
import type { RulesOverlay } from "./rules";

const bayro = { id: "pitbox.brand.bayro", name_contains: "bayro", set_brand: "BMW" };

describe("rules overlay gestures", () => {
  it("switching a rule off and on leaves no decision behind", () => {
    const off = setEnabled({}, "brand_fix", bayro.id, false);
    expect(off.brand_fix?.disabled).toEqual([bayro.id]);
    const on = setEnabled(off, "brand_fix", bayro.id, true);
    expect(on.brand_fix?.disabled).toEqual([]);
    expect(on.brand_fix?.forks ?? {}).toEqual({}); // never a fork
  });

  it("editing a shipped rule forks it, and a fork edited again keeps its origin", () => {
    const o = editRule({}, "brand_fix", bayro.id, { ...bayro, set_brand: "BMW M" });
    expect(o.brand_fix?.forks?.[bayro.id]).toEqual({ rule: { ...bayro, set_brand: "BMW M" }, forked_from: "" });
    const saved: RulesOverlay = { brand_fix: { forks: { [bayro.id]: { rule: bayro, forked_from: "abc" } } } };
    const again = editRule(saved, "brand_fix", bayro.id, { ...bayro, set_brand: "Bayro" });
    expect(again.brand_fix?.forks?.[bayro.id].forked_from).toBe("abc");
    expect(restoreDefault(again, "brand_fix", bayro.id).brand_fix?.forks).toEqual({});
  });

  it("his own rules are added first, edited in place and deleted", () => {
    const o: RulesOverlay = { brand_fix: { own: [{ id: "own-1", name_contains: "lanzo", set_brand: "RSS" }] } };
    const added = addRule(o, "brand_fix", { id: "x", name_contains: "zeta", set_brand: "Z" });
    expect(added.brand_fix?.own?.map((r) => r.id)).toEqual([undefined, "own-1"]);
    const edited = editRule(o, "brand_fix", "own-1", { name_contains: "lanzo", set_brand: "RSS Cars" });
    expect(edited.brand_fix?.own).toEqual([{ id: "own-1", name_contains: "lanzo", set_brand: "RSS Cars" }]);
    expect(edited.brand_fix?.forks).toEqual({});
    const gone = removeRule(setEnabled(o, "brand_fix", "own-1", false), "brand_fix", "own-1");
    expect(gone.brand_fix?.own).toEqual([]);
    expect(gone.brand_fix?.disabled).toEqual([]);
  });

  it("never mutates the overlay it is given", () => {
    const o: RulesOverlay = {};
    setEnabled(o, "gearbox", "g", false);
    setCatalogOn(o, false);
    expect(o).toEqual({});
    expect(setCatalogOn(setCatalogOn(o, false), true)).toEqual({});
  });
});

describe("track categories", () => {
  it("a removed shipped category comes back rather than being added", () => {
    const off = setCategoryOn({}, "#rally", false);
    const back = addCategory(off, "Rally", ["#rally"]);
    expect(back.track_categories?.removed).toEqual([]);
    expect(back.track_categories?.added).toEqual([]);
    expect(addCategory({}, "#karting", ["#rally"]).track_categories?.added).toEqual(["#karting"]);
  });

  it("moving writes the whole effective order", () => {
    const o = moveCategory({}, ["#a", "#b", "#c"], 2, -1);
    expect(o.track_categories?.order).toEqual(["#a", "#c", "#b"]);
    expect(moveCategory({}, ["#a"], 0, -1)).toEqual({});
  });
});

describe("row editor", () => {
  it("an empty 'name contains' is refused: it would match every car", () => {
    expect(fromForm("brand_fix", { a: " ", b: "BMW", c: "" })).toBeNull();
    expect(fromForm("brand_fix", { a: "Bayro", b: "BMW", c: "" })).toEqual({
      name_contains: "bayro",
      set_brand: "BMW",
    });
  });

  it("a class rule needs a class or tags, and round-trips through the form", () => {
    expect(fromForm("class_fix", { a: "rally", b: "", c: "" })).toBeNull();
    const r = fromForm("class_fix", { a: "Rally, hillclimb", b: "race", c: "#rally" });
    expect(r).toEqual({ from: ["rally", "hillclimb"], set_class: "race", add: ["#rally"] });
    expect(toForm("class_fix", r!)).toEqual({ a: "rally, hillclimb", b: "race", c: "#rally" });
  });

  it("a spec value keeps its case", () => {
    expect(fromForm("drivetrain", { a: "rwd, propulsion", b: "RWD", c: "" })).toEqual({
      from: ["rwd", "propulsion"],
      set: "RWD",
    });
  });
});

// A whole-word name rule has no field on the form: editing it must not turn it
// back into a substring rule, which would tag every Cupra.
describe("a whole-word name rule through the form", () => {
  it("keeps its mark when edited, and an ordinary rule never gains one", () => {
    const rule = { name_contains: "cup", whole_word: true, add: ["#cup"] };
    expect(fromForm("name_to_tag", toForm("name_to_tag", rule))).toEqual(rule);
    const plain = { name_contains: "lanzo", add: ["#gt1"] };
    expect(fromForm("name_to_tag", toForm("name_to_tag", plain))).toEqual(plain);
  });
});

// REGLES§8: a rule written before `whole_word` existed carries no mark and keeps
// matching any substring; a new name rule starts as a whole-word one.
describe("the whole-word mark", () => {
  it("an old rule without it reads as a substring rule and is written back without it", () => {
    const old = { id: "pitbox.name.lanzo", name_contains: "lanzo", add: ["#gt1"] };
    expect(toForm("name_to_tag", old).c).toBe("");
    expect(fromForm("name_to_tag", toForm("name_to_tag", old))).toEqual({ name_contains: "lanzo", add: ["#gt1"] });
  });

  it("a new name rule starts whole-word, the other sections do not", () => {
    expect(blankForm("name_to_tag").c).toBe(WHOLE_WORD);
    expect(blankForm("brand_fix").c).toBe("");
    expect(fromForm("name_to_tag", { ...blankForm("name_to_tag"), a: "cup", b: "#cup" })).toMatchObject({ whole_word: true });
  });

  it("can be unticked on a rule that has it", () => {
    const rule = { name_contains: "cup", whole_word: true, add: ["#cup"] };
    const form = { ...toForm("name_to_tag", rule), c: "" };
    expect(fromForm("name_to_tag", form)).toEqual({ name_contains: "cup", add: ["#cup"] });
  });
});

describe("the year rules", () => {
  const fromYear = { id: "pitbox.category.classic-from-year", before: 1990, add: ["#classic"] };
  const noYear = { id: "pitbox.category.classic-without-year", unknown_tagged: ["vintage", "historic"], add: ["#classic"] };

  // Shipped only, no editor yet: the switch is the one gesture they have, and
  // it is the same decision as for any other list.
  it("switch off like any shipped rule, never as a fork", () => {
    const off = setEnabled({}, "year_to_tag", fromYear.id, false);
    expect(off.year_to_tag?.disabled).toEqual([fromYear.id]);
    expect(off.year_to_tag?.forks ?? {}).toEqual({});
  });

  it("read as what they wait for and what they give, and cannot be written by a form", () => {
    expect(toForm("year_to_tag", fromYear)).toEqual({ a: "1990", b: "#classic", c: "" });
    expect(toForm("year_to_tag", noYear)).toEqual({ a: "vintage, historic", b: "#classic", c: "" });
    expect(fromForm("year_to_tag", { a: "1990", b: "#classic", c: "" }), "no editor yet").toBeNull();
  });
});
