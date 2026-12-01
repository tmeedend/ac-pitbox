import { describe, expect, it, vi } from "vitest";

// `filters.ts` reaches i18n for its chip labels; nothing here translates.
vi.mock("$lib/i18n/index.svelte", () => ({ t: (key: string) => key }));

const { addHidden, applyHidden, effectiveHidden, hiddenRuleCount, parseHidden, removeHidden, serializeHidden } = await import(
  "./hiddenByDefault"
);
const { buildPredicate, filterDefs } = await import("./filters");
type FilterMap = Record<string, import("./filters").FilterState>;
type ModCard = import("./library").ModCard;

// SPEC §7.5: the default exclusions are exclusions and nothing else.
describe("parseHidden", () => {
  it("reads back what was written", () => {
    const hidden = addHidden(addHidden({}, "family", "traffic"), "brand", "Fiat");
    expect(parseHidden(serializeHidden(hidden), "Car")).toEqual(hidden);
  });

  // A positive value posed by default would empty the library with nothing on
  // screen to say why - the one thing this setting must never do.
  it("drops any inclusion, whoever wrote it", () => {
    const raw = JSON.stringify({
      family: { type: "val", values: [{ value: "traffic", sign: -1 }, { value: "race", sign: 1 }], op: "or" },
      brand: { type: "val", values: [{ value: "Ferrari", sign: 1 }], op: "and" },
    });
    expect(parseHidden(raw, "Car")).toEqual({
      family: { type: "val", values: [{ value: "traffic", sign: -1 }], op: "and" },
    });
  });

  it("drops criteria the library does not offer and shapes it does not know", () => {
    const raw = JSON.stringify({
      favorite: { type: "bool", sign: -1 },
      brand: { type: "val", values: [{ value: "Fiat", sign: -1 }], op: "and" },
      year: { type: "range", min: 1990, max: null },
    });
    // Tracks have no brand: the same file read for the track library is empty.
    expect(parseHidden(raw, "Track")).toEqual({});
    expect(Object.keys(parseHidden(raw, "Car"))).toEqual(["brand"]);
  });

  it("starts empty on a missing or broken preference", () => {
    expect(parseHidden(null, "Car")).toEqual({});
    expect(parseHidden("{not json", "Car")).toEqual({});
  });
});

describe("addHidden / removeHidden", () => {
  it("never lists a value twice, whatever its case", () => {
    const once = addHidden({}, "tag", "Traffic");
    expect(addHidden(once, "tag", "traffic")).toBe(once);
    expect(hiddenRuleCount(once)).toBe(1);
  });

  it("removes the criterion with its last value", () => {
    const two = addHidden(addHidden({}, "tag", "wip"), "tag", "drift");
    expect(removeHidden(two, "tag", "WIP")).toEqual({
      tag: { type: "val", values: [{ value: "drift", sign: -1 }], op: "and" },
    });
    expect(removeHidden(removeHidden(two, "tag", "wip"), "tag", "drift")).toEqual({});
  });
});

// SPEC §7.5: the screen's own filter wins over the default exclusion.
describe("effectiveHidden", () => {
  const hidden = addHidden(addHidden({}, "family", "traffic"), "family", "drift");

  it("releases a value the screen includes on purpose, and only that one", () => {
    const screen: FilterMap = { family: { type: "val", values: [{ value: "Traffic", sign: 1 }], op: "and" } };
    expect(effectiveHidden(hidden, screen)).toEqual({
      family: { type: "val", values: [{ value: "drift", sign: -1 }], op: "and" },
    });
  });

  it("keeps everything when the screen excludes the same value or asks nothing", () => {
    const screen: FilterMap = { family: { type: "val", values: [{ value: "traffic", sign: -1 }], op: "and" } };
    expect(effectiveHidden(hidden, screen)).toEqual(hidden);
    expect(effectiveHidden(hidden, {})).toEqual(hidden);
  });

  it("hides through the library's own predicate", () => {
    const defs = filterDefs("Car");
    const card = (id: string, brand: string) => ({ id_interne: id, brand }) as unknown as ModCard;
    const ctx = {
      isCar: true,
      tagsOf: () => [],
      familiesOf: () => [],
      descOf: () => undefined,
      noteOf: () => undefined,
      hasDriver: () => false,
      ratioOf: () => null,
      perfRef: null,
      toReview: () => false,
    };
    const keep = buildPredicate(defs, effectiveHidden(addHidden({}, "brand", "Fiat"), {}), ctx);
    expect(keep(card("a", "Fiat")), "a hidden brand is out").toBe(false);
    expect(keep(card("b", "Ferrari")), "any other brand stays").toBe(true);
  });
});

describe("applyHidden", () => {
  const defs = filterDefs("Car");
  const ctx = {
    isCar: true,
    tagsOf: () => [],
    familiesOf: () => [],
    descOf: () => undefined,
    noteOf: () => undefined,
    hasDriver: () => false,
    ratioOf: () => null,
    perfRef: null,
    toReview: () => false,
  };
  const cards = [
    { id_interne: "a", brand: "Fiat" },
    { id_interne: "b", brand: "Ferrari" },
  ] as unknown as ModCard[];

  it("counts what the exclusions keep out", () => {
    const { kept, masked } = applyHidden(cards, defs, addHidden({}, "brand", "fiat"), {}, ctx);
    expect(kept.map((c) => c.id_interne)).toEqual(["b"]);
    expect(masked).toBe(1);
  });

  // The library tells "no mask" by identity, to keep the index it already has.
  it("hands back the same array when nothing is hidden", () => {
    expect(applyHidden(cards, defs, {}, {}, ctx).kept).toBe(cards);
    expect(applyHidden(cards, defs, addHidden({}, "brand", "Lotus"), {}, ctx).kept).toBe(cards);
  });
});
