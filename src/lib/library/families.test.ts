import { describe, expect, it } from "vitest";
import catalog from "../../../src-tauri/rules/taxonomy-catalog.json";
import {
  RESIDUAL_NONE,
  RESIDUAL_RACE,
  RESIDUAL_ROAD,
  familiesOfTags,
  familiesOrResidual,
  familyLookup,
  familyTag,
  familyTagsOf,
  residualOf,
} from "./families";
import { FAMILY_ICONS } from "./familyIcons";

const FAMILIES = [
  { id: "prototype", tags: ["#LMP1", "group c"] },
  { id: "classic", tags: ["vintage", "lmp1"] },
  { id: "race", tags: ["race"] },
];

describe("families", () => {
  // A car has no forced category any more (it has a class): its families come
  // from its three origins of tags, and a tag the user typed reaches them.
  it("reads the tags the user typed along with the others", () => {
    const car = { kind: "Car" as const, tags_from_mod: [], tags_from_rule: [], tags_manual: ["#hot_rods"] };
    const fams = [{ id: "hotrod", tags: ["hot_rods"] }];
    expect(familiesOfTags(familyTagsOf(car), familyLookup(fams), fams)).toEqual(["hotrod"]);
  });

  // TAXO§7.3: the class feeds no family. `street` and `race` are the two values
  // of the class filter; a car no family reaches is told apart by it instead.
  it("does not read the class as a tag", () => {
    const car = { kind: "Car" as const, tags_from_mod: ["rwd"], tags_from_rule: [], tags_manual: [], car_class: "street" };
    expect(familyTagsOf(car)).toEqual(["rwd"]);
  });

  // TAXO§6.1: a car no family reaches is in one of three computed entries,
  // by class - never in none, so the family filter always has a value for it.
  it("files a car no family reaches under its class", () => {
    const fams = [{ id: "gt", tags: ["gt3"] }];
    const lookup = familyLookup(fams);
    expect(familiesOrResidual(["gt3"], "race", lookup, fams)).toEqual(["gt"]);
    expect(familiesOrResidual(["rwd"], "street", lookup, fams)).toEqual([RESIDUAL_ROAD]);
    expect(familiesOrResidual(["rwd"], " Race ", lookup, fams)).toEqual([RESIDUAL_RACE]);
    expect(familiesOrResidual([], null, lookup, fams)).toEqual([RESIDUAL_NONE]);
    expect(residualOf("kart")).toBe(RESIDUAL_NONE);
  });

  // SPEC-classes.md section 6: the family of a car's class adds to those of its
  // tags, once - and a family the table no longer has reaches no car.
  it("adds the family of the class to those of the tags", () => {
    const fams = [{ id: "prototype", tags: ["lmp1"] }, { id: "gt", tags: ["gt3"] }];
    const lookup = familyLookup(fams);
    expect(familiesOfTags(["rwd"], lookup, fams, "gt"), "from the class alone").toEqual(["gt"]);
    expect(familiesOfTags(["gt3"], lookup, fams, "gt"), "once").toEqual(["gt"]);
    expect(familiesOfTags(["lmp1"], lookup, fams, "gt"), "in the table's order").toEqual(["prototype", "gt"]);
    expect(familiesOfTags(["rwd"], lookup, fams, "deleted"), "a family the table lacks").toEqual([]);
    expect(familiesOrResidual(["rwd"], "race", lookup, fams, "gt"), "no residual").toEqual(["gt"]);
  });

  // The same tag reaches a car as `#rally` through a rule and as `rally` from
  // its file: a tile count must not depend on where the tag came from.
  it("compares tags without case and without their leading #", () => {
    expect(familyTag("  #LMP1 ")).toBe("lmp1");
    const lookup = familyLookup(FAMILIES);
    expect(familiesOfTags(["lmp1"], lookup, FAMILIES)).toEqual(["prototype"]);
    expect(familiesOfTags(["#Race", "RACE"], lookup, FAMILIES)).toEqual(["race"]);
  });

  // TAXO§7.3: one tag, one family - a hand-edited table listing it
  // twice keeps it in the first.
  it("keeps a tag listed twice in the first family only", () => {
    expect(familiesOfTags(["lmp1"], familyLookup(FAMILIES), FAMILIES)).toEqual(["prototype"]);
  });

  // INDEX§6.1: a car belongs to as many families as its tags reach.
  it("gives a car every family its tags reach, in the order of the table", () => {
    const lookup = familyLookup(FAMILIES);
    expect(familiesOfTags(["race", "vintage", "#lmp1"], lookup, FAMILIES)).toEqual(["prototype", "classic", "race"]);
    expect(familiesOfTags(["traffic"], lookup, FAMILIES)).toEqual([]);
  });
});

describe("the shipped family table", () => {
  const shipped = catalog.families;

  // Otherwise the counters of the index stop meaning anything: a tag counted
  // in two families would be read as two different cars' worth of overlap.
  it("never lists one tag in two families", () => {
    const seen = new Map<string, string>();
    for (const f of shipped) {
      for (const tag of f.tags) {
        const key = familyTag(tag);
        expect(seen.get(key), `"${tag}" is in ${seen.get(key)} and ${f.id}`).toBeUndefined();
        seen.set(key, f.id);
      }
    }
  });

  it("names only silhouettes the app embeds", () => {
    for (const f of shipped) expect(FAMILY_ICONS[f.icon], `icon of ${f.id}`).toBeDefined();
  });
});
