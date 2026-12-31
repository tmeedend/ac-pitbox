import { afterEach, describe, expect, it, vi } from "vitest";

vi.stubGlobal("$state", <T>(value: T) => value);
const { setLocale, t } = await import("./index.svelte");

describe("t with a count", () => {
  afterEach(() => setLocale(null));

  it("takes the singular for one, and for zero in French only", () => {
    setLocale("fr");
    expect(t("library.results", { count: 0 })).toBe("0 résultat");
    expect(t("library.results", { count: "1" })).toBe("1 résultat");
    expect(t("library.results", { count: 2 })).toBe("2 résultats");
    setLocale("en");
    expect(t("library.results", { count: 0 })).toBe("0 results");
    expect(t("library.results", { count: 1 })).toBe("1 result");
  });

  it("keeps the language's own text when it has no singular", () => {
    setLocale("de");
    expect(t("launch.pickerSelected", { count: 1 })).toBe("1 ausgewählt");
  });

  it("keeps the only text of a key that has no singular at all", () => {
    setLocale("fr");
    expect(t("gamefolder.seeOthers", { count: 1 })).toBe("Voir les 1 autres");
  });
});
