import { describe, expect, it } from "vitest";
import type { DriverCategory, Entry } from "./championship";
import { balanceClasses, categoryOfLevel, dealCategories } from "./classes";
import { emptyRuleset } from "./edit";

const bands: DriverCategory[] = [
  { id: "pro", ai_level: [95, 100] },
  { id: "gold", ai_level: [90, 95] },
  { id: "bronze", ai_level: [80, 90] },
];

const entry = (id: string, is_player = false): Entry => ({
  id,
  is_player,
  driver_name: "",
  nationality: null,
  car_id: "car",
  skin: null,
  team_id: null,
  ballast: 0,
  restrictor: 0,
  ai_level: null,
  aggression: null,
  hand_edited: [],
  car_class: null,
  category: null,
  crew: [],
});

describe("driver categories (CHAMP§7.3)", () => {
  it("puts the shared bound in the category above, the top one keeping its own", () => {
    expect(categoryOfLevel(bands, 95)?.id).toBe("pro");
    expect(categoryOfLevel(bands, 100)?.id).toBe("pro");
    expect(categoryOfLevel(bands, 94)?.id).toBe("gold");
    expect(categoryOfLevel(bands, 79)).toBeUndefined();
  });

  it("deals the opponents in turn, the player in the first category", () => {
    const list = [entry("me", true), entry("a"), entry("b"), entry("c"), entry("d")];
    dealCategories(list, bands);
    expect(list.map((e) => e.category)).toEqual(["pro", "pro", "gold", "bronze", "pro"]);
    expect(list[0].ai_level).toBeNull();
    expect(list[3].ai_level).toBe(85);
  });
});

describe("balancing per class (CHAMP§7.3)", () => {
  it("fills the deduced class or the one chosen by hand, and clears the hand marks", () => {
    const r = emptyRuleset("x");
    r.car_classes = [
      { id: "gt3", tags: [], families: [] },
      { id: "gt4", tags: [], families: [] },
    ];
    const a = {
      ...entry("a"),
      hand_edited: ["ballast" as const, "name" as const],
    };
    const b = { ...entry("b"), car_class: "gt4" };
    const list = [a, b, entry("c")];
    balanceClasses(r, list, { a: "gt4", b: "gt3" }, { gt4: { ballast: 30, restrictor: 5 } });
    expect([a.ballast, b.ballast, list[2].ballast]).toEqual([30, 30, 0]);
    expect(a.hand_edited).toEqual(["name"]);
  });
});
