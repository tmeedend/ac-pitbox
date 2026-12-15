import { describe, expect, it } from "vitest";
import { distinctTags, tagKey } from "./tagDisplay";

describe("tagKey", () => {
  it("ignores the hash, the casing and the spaces around a tag", () => {
    expect(tagKey("#GTE-GT3")).toBe("gte-gt3");
    expect(tagKey(" gte-gt3 ")).toBe("gte-gt3");
    expect(tagKey("##Small Sports")).toBe("small sports");
  });
});

describe("distinctTags", () => {
  it("shows the three spellings of GTE-GT3 once, under the first", () => {
    expect(distinctTags(["GTE-GT3"], ["#gte-gt3", "race"], ["gte-gt3"])).toEqual(["GTE-GT3", "race"]);
  });

  it("keeps the order met and drops empty tags", () => {
    expect(distinctTags(["b", "", "#"], ["a", "B"])).toEqual(["b", "a"]);
  });

  it("keeps two tags that differ by more than casing or the hash", () => {
    expect(distinctTags(["gt3", "gt-3", "gt 3"])).toEqual(["gt3", "gt-3", "gt 3"]);
  });
});
