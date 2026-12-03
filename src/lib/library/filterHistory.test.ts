// Which filter changes are one step of the back button (§7.2bis).
import { describe, expect, it } from "vitest";
import { continuesStep, parseStep, serializeStep, type FilterStep } from "./filterHistory";

const step = (query: string, filters: FilterStep["filters"] = {}, browseAll = false): FilterStep => ({
  query,
  filters,
  browseAll,
});
const ferrari: FilterStep["filters"] = { decade: { type: "range", min: 1990, max: 1999 } };

describe("continuesStep", () => {
  it("folds the letters of one search into one step", () => {
    expect(continuesStep(step("fer"), step("ferr")), "typing on").toBe(true);
    expect(continuesStep(step("ferr"), step("fer")), "erasing a letter").toBe(true);
  });

  it("makes starting and emptying a search steps of their own", () => {
    expect(continuesStep(step(""), step("f")), "first letter").toBe(false);
    expect(continuesStep(step("f"), step("")), "box emptied").toBe(false);
    expect(continuesStep(null, step("f")), "nothing noted yet").toBe(false);
  });

  it("makes a chip a step even while a search is typed", () => {
    expect(continuesStep(step("fer"), step("fer", ferrari))).toBe(false);
    expect(continuesStep(step("fer"), step("fer", {}, true))).toBe(false);
  });
});

describe("serializeStep / parseStep", () => {
  it("round-trips what decides between the index and a list", () => {
    const s = step("gt", ferrari, true);
    expect(parseStep(serializeStep(s))).toEqual(s);
  });
});
