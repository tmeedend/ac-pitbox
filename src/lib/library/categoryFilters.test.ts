// REGLES§3 level 4, seen from the screens: what the library shows for a
// category is what the cards carry - `category` for a car, `categories` for a
// track - and the backend has already laid the user's decision on it. A forced
// category the rules never produce, a category added to or taken off a track,
// must therefore reach the Category filter, and the pool the opponents grid
// draws from, with nothing more.
import { describe, expect, it, vi } from "vitest";

vi.mock("$lib/i18n/index.svelte", () => ({ t: (key: string) => key }));
// `columns.ts` reads the table preferences through runes modules the runner
// does not compile; nothing tested here reads a preference.
vi.mock("$lib/tablePrefs.svelte", () => ({ loadSavedPrefs: async () => null, saveTablePrefs: async () => {} }));
vi.mock("$lib/uiPrefs.svelte", () => ({ peekUiPref: () => null }));

const { buildCardIndex, buildPredicate, filterDefs, optionsOf, parseFilters, serializeFilters } = await import("./filters");
const { parseHidden } = await import("./hiddenByDefault");
const { columnsFor } = await import("./columns");
const { pickCars } = await import("$lib/launch/gridRules");
type ModCard = import("./library").ModCard;
type FilterMap = Record<string, import("./filters").FilterState>;

const card = (over: Partial<ModCard>): ModCard =>
  ({
    kind: "Car",
    category: null,
    class_id: null,
    categories: [],
    tags_from_mod: [],
    tags_from_rule: [],
    tags_manual: [],
    car_class: null,
    description: null,
    notes_user: null,
    bhp: null,
    weight: null,
    ...over,
  }) as ModCard;

function filterOn(kind: "Car" | "Track", cards: ModCard[]) {
  const defs = filterDefs(kind);
  const index = buildCardIndex(cards, defs, kind === "Car", () => false);
  const def = defs.find((d) => d.key === "category");
  if (!def) throw new Error("no category filter");
  const options = optionsOf(def, cards, index.ctx).map((o) => o.value);
  const keep = (value: string) => {
    const filters: FilterMap = { category: { type: "val", values: [{ value, sign: 1 }], op: "and" } };
    return cards.filter(buildPredicate(defs, filters, index.ctx)).map((c) => c.id_interne);
  };
  return { options, keep };
}

describe("a forced category in the screens", () => {
  it("offers a forced category the rules never produce, and keeps the car in the pool", () => {
    const cars = [
      card({ id_interne: "rules", class_id: "gt3", class_forced: null, category_source: "rules" }),
      card({ id_interne: "forced", class_id: "hot_rods", class_forced: "hot_rods", category_source: "manual" }),
    ];
    const { options, keep } = filterOn("Car", cars);
    expect(options).toContain("hot_rods");
    expect(keep("hot_rods")).toEqual(["forced"]);
    expect(keep("gt3")).toEqual(["rules"]);
  });

  it("reflects what was added to and taken off a track in the filter", () => {
    const tracks = [
      // computed #touge, #drift - the user took #touge off and added #rally.
      card({ id_interne: "edited", kind: "Track", categories: ["#rally", "#drift"], categories_added: ["#rally"] }),
      card({ id_interne: "plain", kind: "Track", categories: ["#touge", "#drift"] }),
    ];
    const { options, keep } = filterOn("Track", tracks);
    expect(options).toContain("#rally");
    expect(keep("#rally")).toEqual(["edited"]);
    expect(keep("#touge")).toEqual(["plain"]);
    expect(keep("#drift")).toEqual(["edited", "plain"]);
  });

  // The opponents grid draws from the cards the Category filter keeps - the
  // same predicate - so a forced category is a category the pool can be
  // narrowed to, and the draw reaches the car.
  it("lets the opponents grid draw a car from a forced category", () => {
    const cars = [
      card({ id_interne: "rules", class_id: "gt3" }),
      card({ id_interne: "forced", class_id: "hot_rods", class_forced: "hot_rods" }),
    ];
    const defs = filterDefs("Car");
    const index = buildCardIndex(cars, defs, true, () => false);
    const filters: FilterMap = { category: { type: "val", values: [{ value: "hot_rods", sign: 1 }], op: "and" } };
    const pool = cars.filter(buildPredicate(defs, filters, index.ctx));
    expect(pickCars(pool, 1, new Set()).map((c) => c.id_interne)).toEqual(["forced"]);
  });

  // The library's Category column reads what the card carries: the list a
  // track now has, in its order, not the single value the old group field wrote.
  it("shows a track's categories as they are now in the Category column", () => {
    const column = columnsFor("Track").find((c) => c.key === "category");
    if (!column) throw new Error("no category column");
    const edited = card({ kind: "Track", categories: ["#rally", "#drift"], categories_added: ["#rally"] });
    expect(column.value(edited)).toBe("#rally · #drift");
    expect(column.sortValue?.(edited)).toBe("#rally");
    expect(column.value(card({ kind: "Track", categories: [] })), "nothing: a dash").not.toContain("#");
  });
});

// A filter saved before the classes holds the tags a car used to be filed
// under (`#gt3`). Read back, each is the class the catalogue leads it to; a tag
// no class lists stays a filter of tag. Nothing is rewritten on disk.
describe("a Category filter saved before the classes", () => {
  const aliases = { "formula 1": "grand_prix", gt3: "gt3" };
  const old = (values: [string, 1 | -1][]) =>
    JSON.stringify({
      query: "",
      filters: { category: { type: "val", op: "and", values: values.map(([value, sign]) => ({ value, sign })) } },
    });

  it("reads a tag as its class, keeps its sign, and moves an unknown tag to the tag filter", () => {
    const { filters } = parseFilters(
      old([["#formula 1", 1], ["#gt3", -1], ["#hot_rods", 1]]),
      filterDefs("Car"),
      aliases,
    );
    expect(filters.category).toEqual({
      type: "val",
      op: "and",
      values: [{ value: "grand_prix", sign: 1 }, { value: "gt3", sign: -1 }],
    });
    expect(filters.tag).toEqual({ type: "val", op: "and", values: [{ value: "#hot_rods", sign: 1 }] });
  });

  it("leaves a filter that already holds classes as it is", () => {
    const saved = serializeFilters("", {
      category: { type: "val", op: "and", values: [{ value: "grand_prix", sign: 1 }] },
    });
    expect(parseFilters(saved, filterDefs("Car"), aliases).filters.category).toEqual({
      type: "val",
      op: "and",
      values: [{ value: "grand_prix", sign: 1 }],
    });
  });

  it("does the same for a car class hidden by default", () => {
    const hidden = JSON.stringify({ category: { type: "val", op: "and", values: [{ value: "#formula 1", sign: -1 }] } });
    expect(parseHidden(hidden, "Car", aliases).category).toEqual({
      type: "val",
      op: "and",
      values: [{ value: "grand_prix", sign: -1 }],
    });
  });
});

// SPEC-classes.md 10.2: a track's level is on the card and in the filter, and
// the column sorts as a ladder, International first.
describe("a track's level in the screens", () => {
  const tracks = [
    card({ id_interne: "club", kind: "Track", track_level: "club" }),
    card({ id_interne: "intl", kind: "Track", track_level: "international" }),
    card({ id_interne: "stage", kind: "Track", track_level: null }),
  ];

  it("filters the library by level, and offers only the levels that exist", () => {
    const defs = filterDefs("Track");
    const index = buildCardIndex(tracks, defs, false, () => false);
    const def = defs.find((d) => d.key === "trackLevel");
    if (!def) throw new Error("no level filter");
    expect(optionsOf(def, tracks, index.ctx).map((o) => o.value).sort()).toEqual(["club", "international"]);
    const filters: FilterMap = { trackLevel: { type: "val", values: [{ value: "international", sign: 1 }], op: "and" } };
    expect(tracks.filter(buildPredicate(defs, filters, index.ctx)).map((c) => c.id_interne)).toEqual(["intl"]);
  });

  it("sorts International before National before Club, a track without level last", () => {
    const column = columnsFor("Track").find((c) => c.key === "level");
    if (!column?.sortValue) throw new Error("no level column");
    const sorted = [...tracks].sort((a, b) => Number(column.sortValue!(a)) - Number(column.sortValue!(b)));
    expect(sorted.map((c) => c.id_interne)).toEqual(["intl", "club", "stage"]);
  });
});

describe("the description filter", () => {
  it("finds a mod by its own text and by a translation of it (§5bis.3)", () => {
    const cars = [
      card({ id_interne: "translated", description: "A <b>fast</b> car", translations: { en: null, fr: "Une voiture rapide" } }),
      card({ id_interne: "mute" }),
    ];
    const defs = filterDefs("Car");
    const index = buildCardIndex(cars, defs, true, () => false);
    const found = (text: string) =>
      cars.filter(buildPredicate(defs, { description: { type: "text", text } }, index.ctx)).map((c) => c.id_interne);
    expect(found("fast")).toEqual(["translated"]);
    expect(found("rapide")).toEqual(["translated"]);
    expect(found("null")).toEqual([]);
  });
});
