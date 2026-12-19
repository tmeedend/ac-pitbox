// SPEC-classes.md section 3 and section 6, step 1: how a class is named, and
// how a tag an old filter remembers is read as its class.
import { describe, expect, it } from "vitest";
import { classIdOfName, classNameOf, classValueOf, isLegacyTag, legacyClassOf, provenClassOf, TO_CONFIRM } from "./carClasses";

const labels: Record<string, string> = { "carClasses.gt3": "GT3", "carClasses.formula_tier2": "Formula tier 2" };
const translate = (key: string) => labels[key] ?? key;

describe("the name of a class", () => {
  it("is the catalogue's translation, or the user's own class read as words", () => {
    expect(classNameOf("formula_tier2", translate)).toBe("Formula tier 2");
    expect(classNameOf("hot_rods", translate)).toBe("hot rods");
  });

  it("gives back the id of the class whose name was typed, case and accents aside", () => {
    const ids = ["gt3", "formula_tier2"];
    expect(classIdOfName("formula TIER 2", ids, translate)).toBe("formula_tier2");
    expect(classIdOfName(" Hot Rods ", ids, translate)).toBe("Hot Rods");
  });
});

describe("a tag remembered by an old filter", () => {
  const aliases = { "formula 1": "grand_prix", gt3: "gt3" };

  it("leads to the class listing it, `#` and case aside", () => {
    expect(legacyClassOf("#Formula 1", aliases)).toBe("grand_prix");
    expect(legacyClassOf("#hot_rods", aliases)).toBeNull();
  });

  it("is told from a class id by its `#`", () => {
    expect(isLegacyTag("#gt3")).toBe(true);
    expect(isLegacyTag("gt3")).toBe(false);
  });
});

describe("a class that is a guess", () => {
  it("counts under \"to confirm\", and under no class for what rests on proof", () => {
    const guess = { class_id: "road_super", class_deduced: true };
    const proven = { class_id: "road_super", class_deduced: false };
    expect(classValueOf(guess)).toBe(TO_CONFIRM);
    expect(provenClassOf(guess)).toBeNull();
    expect(classValueOf(proven)).toBe("road_super");
    expect(provenClassOf(proven)).toBe("road_super");
    expect(classValueOf({ class_id: null, class_deduced: false }), "no class, nothing to confirm").toBeNull();
  });
});
