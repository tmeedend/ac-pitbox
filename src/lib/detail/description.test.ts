import { describe, expect, it } from "vitest";
import { descriptionText, languageName, otherLanguages, shownDescription } from "./description";

it("reads a mod's description without its markup, line breaks kept", () => {
  expect(descriptionText("<b>Fast</b><br>R&amp;D &#8220;x&#8221; &lt;1 t")).toBe("Fast\nR&D “x” <1 t");
});

it("decodes an entity once", () => {
  expect(descriptionText("&amp;lt;")).toBe("&lt;");
});

const mod = (translations?: Record<string, string | null>) => ({ description: "峠の車", translations });

describe("shownDescription (§5bis.3)", () => {
  it("shows the translation in the interface's language, with the original at hand", () => {
    expect(shownDescription(mod({ fr: "Voiture", en: "Car" }), "fr")).toEqual({ text: "Voiture", original: "峠の車" });
  });
  it("falls back on English, then on the mod's own text", () => {
    expect(shownDescription(mod({ en: "Car" }), "de").text, "English stands in").toBe("Car");
    expect(shownDescription(mod({ fr: "Voiture" }), "de"), "nothing readable: the original").toEqual({
      text: "峠の車",
      original: null,
    });
    expect(shownDescription(mod(), "fr").text, "never translated").toBe("峠の車");
  });
  it("keeps the mod's text when it already is in the language, even with English known", () => {
    expect(shownDescription(mod({ fr: null, en: "Car" }), "fr")).toEqual({ text: "峠の車", original: null });
  });
  it("shows the language picked on a sheet first, where there is one", () => {
    expect(shownDescription(mod({ fr: "Voiture", nl: "Auto" }), "fr", "nl").text).toBe("Auto");
    expect(shownDescription(mod({ fr: "Voiture" }), "fr", "nl").text, "not in Dutch: as before").toBe("Voiture");
    expect(shownDescription(mod({ ja: null, fr: "Voiture" }), "fr", "ja"), "already in it").toEqual({
      text: "峠の車",
      original: null,
    });
  });
});

it("offers the languages the interface does not speak, in their own words", () => {
  expect(otherLanguages(mod({ fr: "Voiture", nl: "Auto", ja: null }), ["fr", "en"])).toEqual(["nl"]);
  expect(otherLanguages(mod(), ["fr"])).toEqual([]);
  expect(languageName("nl")).toBe("Nederlands");
  expect(languageName("x!")).toBe("x!");
});
