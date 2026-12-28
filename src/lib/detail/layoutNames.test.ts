import { describe, expect, it } from "vitest";
import { shortLayoutNames } from "./layoutNames";

describe("a layout's name under its thumbnail", () => {
  it("drops what every layout begins with", () => {
    expect(shortLayoutNames(["Nurburgring - 1967 - Beton", "Nurburgring - 1967 - Beton WET", "Nurburgring - 1967 - Sud"])).toEqual([
      "Beton",
      "Beton WET",
      "Sud",
    ]);
  });
  it("keeps whole a name that is only the shared part", () => {
    expect(shortLayoutNames(["Nürburgring", "Nürburgring GP"])).toEqual(["Nürburgring", "GP"]);
  });
  it("only cuts between words, and changes nothing when nothing is shared", () => {
    expect(shortLayoutNames(["Grand Prix", "Grandstand"])).toEqual(["Grand Prix", "Grandstand"]);
  });
  it("leaves a single layout alone", () => {
    expect(shortLayoutNames(["Imola GP"])).toEqual(["Imola GP"]);
  });
});
