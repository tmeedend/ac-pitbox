import { describe, expect, it } from "vitest";
import { editDistance, fold, suggestionsFor } from "./text";

describe("fold", () => {
  // Rule: case and accents never make two names differ.
  it("lowercases and drops the accents, nothing else", () => {
    expect(fold("Škoda Citroën")).toBe("skoda citroen");
    expect(fold("Mercedes-Benz 300 SL"), "punctuation and digits are the caller's").toBe("mercedes-benz 300 sl");
  });
});

describe("suggestionsFor", () => {
  const tracks = ["Spa", "Monza", "Monza 1966", "Imola"];
  // Real bug: the last letter of "spa" or "monza" emptied the list.
  it("still offers a name typed in full", () => {
    expect(suggestionsFor("sp", tracks)).toEqual(["Spa"]);
    expect(suggestionsFor("spa", tracks), "in another case").toEqual(["Spa"]);
    expect(suggestionsFor("Monza", tracks), "a name others contain").toEqual(["Monza", "Monza 1966"]);
  });
  it("offers nothing once the only one left is the text itself", () => {
    expect(suggestionsFor("Imola", tracks)).toEqual([]);
  });
});

describe("editDistance", () => {
  it("counts insertions, deletions and substitutions", () => {
    expect(editDistance("porsche", "porsche")).toBe(0);
    expect(editDistance("", "abc"), "three insertions").toBe(3);
    expect(editDistance("abc", ""), "three deletions").toBe(3);
    expect(editDistance("kitten", "sitting")).toBe(3);
    expect(editDistance("lamborgini", "lamborghini"), "one letter forgotten").toBe(1);
  });
});
