import { describe, expect, it, vi } from "vitest";

// The wording is i18n's; what is tested here is which values reach the page,
// in which order, and with which provenance. The stub returns the key with its
// parameters, so a sentence stays readable in an assertion.
vi.mock("$lib/i18n/index.svelte", () => ({
  t: (key: string, params?: Record<string, string | number>) =>
    params ? `${key}(${Object.values(params).join(",")})` : key,
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const {
  aidChips,
  aidLabel,
  draftOf,
  isDerived,
  isEdited,
  keyFigures,
  mechanicsRows,
  nextAidState,
  parseInput,
  performance,
  reportLines,
} = await import("./techSheet");
import type { TechSheet } from "./techSheet";

function sheet(values: TechSheet["values"]): TechSheet {
  return { values, edited: [], fallback: {} };
}

describe("key figures", () => {
  it("formats numbers in the user's language and keeps the author's plus", () => {
    const f = keyFigures(
      sheet({
        weight: { value: { n: 1245, unit: "kg" }, source: "ui" },
        topspeed: { value: { n: 270, unit: "km/h", plus: true }, source: "ui" },
        power: { value: "(544+120)Bhp", source: "ui" },
      }),
      "fr",
    );
    // Strip order, whatever the order of the values.
    expect(f.map((x) => x.field)).toEqual(["power", "weight", "topspeed"]);
    expect(f[0]).toMatchObject({ author: "(544+120)Bhp" });
    expect(f[0].num).toBeUndefined();
    expect(f[1].num).toBe((1245).toLocaleString("fr"));
    expect(f[2]).toMatchObject({ num: "270+", unit: "km/h" });
  });

  // Every one of these is a real `ui_car.json`.
  it.each([
    ["power", "263bhp/8500rpm", "263", "bhp"],
    ["torque", "239Nm/7150rpm", "239", "Nm"],
    ["weight", "510 kg* Incl' Driver & 25kg", "510", "kg"],
    ["pwratio", "4.21kg/whp", "4.21", "kg/whp"],
    ["topspeed", "~200 km/h", "~200", "km/h"],
    ["topspeed", "280 km/h (maybe?)", "280", "km/h"],
    ["acceleration", "<3.0s 0-100", "<3.0", "s"],
    ["acceleration", "4.1s 0-62mph", "4.1", "s"],
    ["acceleration", "18 0-100", "18", "s"],
  ])("reads the number a text starts with, and keeps the text: %s %s", (field, text, num, unit) => {
    const [f] = keyFigures(sheet({ [field]: { value: text, source: "ui" } }), "en");
    expect(f).toMatchObject({ num, unit, author: text });
  });

  it.each([
    ["power", "(837+160)Bhp"],
    ["topspeed", "233-245 km/h"],
    ["topspeed", "175-190km/h"],
    ["acceleration", "0-100 | 3.93 сек"],
    ["acceleration", "0 - 100 kph in fast"],
    ["acceleration", "6.8s 0-60"],
  ])("shows the text alone when its first number is not the value: %s %s", (field, text) => {
    const [f] = keyFigures(sheet({ [field]: { value: text, source: "ui" } }), "en");
    expect(f.num, "a wrong number is worse than a text").toBeUndefined();
    expect(f.author).toBe(text);
  });

  it("puts power, torque and weight first, the range last, the unknown nowhere (R4)", () => {
    const p = performance(
      sheet({
        range: { value: 93.4, source: "physics" },
        acceleration: { value: { n: 5.3, unit: "s" }, source: "ui" },
        weight: { value: { n: 1608, unit: "kg" }, source: "ui" },
        power: { value: { n: 285, unit: "whp" }, source: "ui" },
      }),
      "en",
    );
    expect(p.main.map((f) => f.field)).toEqual(["power", "weight"]);
    expect(p.more.map((f) => [f.field, f.num, f.unit])).toEqual([
      ["acceleration", "5.3", "s"],
      ["range", "93", "km"],
    ]);
  });
});

describe("mechanics rows", () => {
  it("gives each piece of information its line, each part with its source", () => {
    const rows = mechanicsRows(
      sheet({
        engine_config: { value: "V8", source: "rules" },
        aspiration: { value: "TURBO", source: "physics" },
        rpm_limit: { value: 9000, source: "physics" },
        gearbox: { value: "SEQUENTIAL", source: "rules" },
        gears: { value: 6, source: "physics" },
      }),
      "fr",
    );
    expect(rows.map((r) => r.picto)).toEqual(["engine_config.V8", "aspiration.TURBO", "gearbox.SEQUENTIAL"]);
    // The rev limit goes with the engine, once.
    expect(rows.map((r) => r.figure !== null)).toEqual([true, false, true]);
    // The stub has no translation: a code without a label shows as itself.
    expect(rows[2]).toMatchObject({
      label: { text: "SEQUENTIAL", source: "rules" },
      figure: { source: "physics" },
    });
  });

  it("keeps the rev limit, the gears and the tank of a car nothing else is known of", () => {
    const rows = mechanicsRows(
      sheet({
        rpm_limit: { value: 7000, source: "physics" },
        gears: { value: 5, source: "physics" },
        fuel_tank: { value: 60, source: "physics" },
      }),
      "en",
    );
    expect(rows.map((r) => [r.key, r.figure !== null])).toEqual([
      ["aspiration", true],
      ["gearbox", true],
      ["fuel_tank", true],
    ]);
  });

  it("leaves out a line with nothing to say (R4)", () => {
    expect(mechanicsRows(sheet({}), "en")).toEqual([]);
  });
});

describe("electronics", () => {
  it("shows an absent ABS but never an absent DRS, and hides the unknown", () => {
    const chips = aidChips(
      sheet({
        "aid.abs": { value: false, source: "physics" },
        "aid.drs": { value: false, source: "user" },
        "aid.ers": { value: true, source: "physics" },
        "aid.ers_heat": { value: true, source: "physics" },
      }),
    );
    expect(chips.map((c) => [c.field, c.present])).toEqual([
      ["aid.abs", false],
      ["aid.ers", true],
    ]);
    expect(chips[1].sub).toBe("MGU-K + MGU-H");
  });

  it("says an absence in words, not only with a strike", () => {
    expect(aidLabel({ field: "aid.abs", present: false })).toBe("techsheet.without.abs");
    expect(aidLabel({ field: "aid.abs", present: true })).not.toContain("without");
  });

  it("cycles present, absent, unknown", () => {
    expect(nextAidState(true)).toBe(false);
    expect(nextAidState(false)).toBe(null);
    expect(nextAidState(null)).toBe(true);
  });
});

describe("provenance", () => {
  it("puts a sign only on deduced and corrected values", () => {
    for (const s of ["physics", "ui", "table", "computed"] as const) {
      expect(isDerived(s) || isEdited(s), `${s} carries no sign`).toBe(false);
    }
    expect(isDerived("rules"), "tags → ≈").toBe(true);
    expect(isEdited("rules")).toBe(false);
    expect(isEdited("user"), "user → ✎").toBe(true);
    expect(isDerived("user")).toBe(false);
  });
});

describe("edit mode inputs", () => {
  it("starts from the number, never from the author's text", () => {
    expect(draftOf("power", { value: { n: 470, unit: "bhp" }, source: "ui" })).toBe("470");
    expect(draftOf("power", { value: "(544+120)Bhp", source: "ui" })).toBe("");
    expect(draftOf("engine_config", { value: "V8", source: "rules" })).toBe("V8");
    expect(draftOf("gears", undefined)).toBe("");
  });

  it("reads a typed number, a decimal comma included", () => {
    expect(parseInput("2,65")).toBe(2.65);
    expect(parseInput("  ")).toBe(null);
    expect(parseInput("abc")).toBe(undefined);
    expect(parseInput("-3")).toBe(undefined);
  });
});

describe("reading report", () => {
  it("lists the columns that moved, in column order, zero counts left out", () => {
    const lines = reportLines({
      cars: 397,
      fields: {
        gearbox: { gained: 61, changed: 1, lost: 0 },
        aspiration: { gained: 287, changed: 105, lost: 0 },
      },
    });
    expect(lines).toEqual([
      { field: "aspiration", counts: [["gained", 287], ["changed", 105]] },
      { field: "gearbox", counts: [["gained", 61], ["changed", 1]] },
    ]);
  });
});
