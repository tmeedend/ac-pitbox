import { describe, expect, it, vi } from "vitest";

// `filters.ts` reaches i18n for the labels it puts on a chip; nothing tested
// here translates anything. The stub is what keeps this a pure-logic test,
// rather than a reason to teach the runner to compile runes (see
// `vitest.config.ts`).
vi.mock("$lib/i18n/index.svelte", () => ({ t: (key: string) => key }));

// Imported after the stub is registered, `vi.mock` being hoisted above a plain
// top-level import.
const { buildPredicate, filterDefs, parseFilters, serializeFilters, sortedByLabel, UNSET_VALUE } = await import("./filters");
const { TO_CONFIRM } = await import("./carClasses");
type FilterMap = Record<string, import("./filters").FilterState>;

const CAR_DEFS = filterDefs("Car");

/** What `parseFilters` returns for one key, or `undefined`. */
function restored(raw: string): FilterMap {
  return parseFilters(raw, CAR_DEFS).filters;
}

describe("parseFilters", () => {
  // The filter bar is persisted in `ui_prefs.json` and read back at every
  // start. Every failure below is silent by nature: the library simply opens
  // unfiltered, and nothing on screen says a preference was lost.
  it("reads back what the current version wrote, sign and operator included", () => {
    const filters: FilterMap = {
      tag: { type: "val", values: [{ value: "gt3", sign: 1 }, { value: "wip", sign: -1 }], op: "or" },
      year: { type: "range", min: 1990, max: null },
      favorite: { type: "bool", sign: -1 },
      description: { type: "text", text: "turbo" },
    };
    const back = parseFilters(serializeFilters("zonda", filters), CAR_DEFS);

    expect(back.query).toBe("zonda");
    expect(back.filters).toEqual(filters);
  });

  /** Generation 2: the eleven-control bar, with include/exclude tokens and
   * tri-states. */
  it("restores the tokens and tri-states of the eleven-control bar", () => {
    const filters = restored(
      JSON.stringify({
        query: "",
        brandTokens: [{ value: "Ferrari", mode: "inc" }, { value: "Fiat", mode: "exc" }],
        tagTokens: [{ value: "gt3", mode: "inc" }],
        tagMode: "or",
        favState: 1,
        driverState: -1,
        yearMin: 1990,
        yearMax: 1999,
      }),
    );

    expect(filters.brand).toEqual({
      type: "val",
      values: [{ value: "Ferrari", sign: 1 }, { value: "Fiat", sign: -1 }],
      op: "and",
    });
    expect(filters.tag).toEqual({ type: "val", values: [{ value: "gt3", sign: 1 }], op: "or" });
    expect(filters.favorite).toEqual({ type: "bool", sign: 1 });
    expect(filters.driver).toEqual({ type: "bool", sign: -1 });
    expect(filters.year).toEqual({ type: "range", min: 1990, max: 1999 });
  });

  /** Generation 1: single-valued selects and a comma-separated tag string. */
  it("restores the first generation's selects and comma-separated tags", () => {
    const filters = restored(JSON.stringify({ brand: "Ferrari", tag: "gt3, historique ,", class: "GT3" }));

    expect(filters.brand).toEqual({ type: "val", values: [{ value: "Ferrari", sign: 1 }], op: "and" });
    expect(filters.tag).toEqual({
      type: "val",
      values: [{ value: "gt3", sign: 1 }, { value: "historique", sign: 1 }],
      op: "and",
    });
    expect(filters.carClass).toEqual({ type: "val", values: [{ value: "GT3", sign: 1 }], op: "and" });
  });

  it("keeps `all` and an empty select for what they meant: no filter at all", () => {
    expect(restored(JSON.stringify({ brand: "all", class: "all", tag: "" }))).toEqual({});
  });

  /** The bound that said "no bound" must not start filtering. */
  it("drops a year bound that was the range's own edge", () => {
    expect(restored(JSON.stringify({ yearMin: 1950, yearMax: new Date().getFullYear() })).year).toBeUndefined();
  });

  /** The checkbox is gone; what it asked for is not. */
  it("folds the base-content checkbox into the state filter", () => {
    const filters = restored(JSON.stringify({ hideBaseContent: true }));
    expect(filters.state).toEqual({ type: "val", values: [{ value: "stock", sign: -1 }], op: "and" });
    expect(filters.base, "the old key does not survive under its own name").toBeUndefined();
  });

  it("folds it WITHOUT dropping a state the same preference carried", () => {
    const filters = restored(JSON.stringify({ state: "inactive", hideBaseContent: true }));
    expect(filters.state).toEqual({
      type: "val",
      values: [{ value: "inactive", sign: 1 }, { value: "stock", sign: -1 }],
      op: "and",
    });
  });

  it("drops what the catalogue no longer knows, and what changed type", () => {
    const filters = restored(
      JSON.stringify({
        query: "",
        filters: {
          gone: { type: "val", values: [{ value: "x", sign: 1 }], op: "and" },
          year: { type: "val", values: [{ value: "1990", sign: 1 }], op: "and" },
          tag: { type: "val", values: [{ value: "gt3", sign: 1 }, { value: "oops" }], op: "and" },
        },
      }),
    );

    expect(filters.gone, "a filter the catalogue lost").toBeUndefined();
    expect(filters.year, "a filter that changed type is dropped, never half-restored").toBeUndefined();
    expect(filters.tag, "a malformed value goes, the sound ones stay").toEqual({
      type: "val",
      values: [{ value: "gt3", sign: 1 }],
      op: "and",
    });
  });

  it("survives a preference that is not JSON at all", () => {
    expect(parseFilters("{not json", CAR_DEFS)).toEqual({ query: "", filters: {} });
    expect(parseFilters(null, CAR_DEFS)).toEqual({ query: "", filters: {} });
  });
});

describe("buildPredicate", () => {
  interface Fake {
    id_interne: string;
    tags: string[];
  }
  const ctx = {
    isCar: true,
    tagsOf: (c: unknown) => (c as Fake).tags,
    descOf: () => undefined,
    noteOf: () => undefined,
    hasDriver: () => false,
    ratioOf: () => null,
    perfRef: null,
    toReview: () => false,
  } as unknown as import("./filters").FilterContext;

  const car = (tags: string[]) => ({ id_interne: tags.join("_"), tags }) as unknown as import("./library").ModCard;

  const keep = (filters: FilterMap, tags: string[]) => buildPredicate(CAR_DEFS, filters, ctx)(car(tags));

  it("reads GTE-GT3, #gte-gt3 and gte-gt3 as one tag, on the card and in the filter", () => {
    const include = { tag: { type: "val" as const, values: [{ value: "#GTE-GT3", sign: 1 as const }], op: "or" as const } };
    for (const spelling of ["GTE-GT3", "#gte-gt3", "gte-gt3"]) {
      expect(keep(include, [spelling]), spelling).toBe(true);
    }
    expect(keep(include, ["gt3"])).toBe(false);
  });

  it("requires every included value under AND, and any of them under OR", () => {
    const values = [{ value: "gt3", sign: 1 as const }, { value: "endurance", sign: 1 as const }];
    expect(keep({ tag: { type: "val", values, op: "and" } }, ["gt3"])).toBe(false);
    expect(keep({ tag: { type: "val", values, op: "and" } }, ["gt3", "endurance"])).toBe(true);
    expect(keep({ tag: { type: "val", values, op: "or" } }, ["gt3"])).toBe(true);
  });

  /** The rule the editor writes out in so many words: an exclusion is never
   * subject to the operator. Under OR, a card matching one included value but
   * also an excluded one must still go. */
  it("applies an exclusion whatever the operator", () => {
    const values = [{ value: "gt3", sign: 1 as const }, { value: "wip", sign: -1 as const }];
    expect(keep({ tag: { type: "val", values, op: "or" } }, ["gt3"])).toBe(true);
    expect(keep({ tag: { type: "val", values, op: "or" } }, ["gt3", "wip"])).toBe(false);
    expect(keep({ tag: { type: "val", values, op: "and" } }, ["gt3", "wip"])).toBe(false);
  });

  /** SPEC-classes.md section 6: a class that is a guess is under "to confirm"
   * in the Class filter, not under the class it was guessed into; a car with no
   * class is found by "not set". */
  describe("the Class filter", () => {
    const classed = (class_id: string | null, class_deduced: boolean) =>
      ({ id_interne: `${class_id}${class_deduced}`, kind: "Car", class_id, class_deduced }) as unknown as import("./library").ModCard;
    const pick = (value: string) =>
      buildPredicate(CAR_DEFS, { category: { type: "val", values: [{ value, sign: 1 }], op: "or" } }, ctx);

    it("finds a proven class by its id, and not a car whose class is a guess", () => {
      expect(pick("road_super")(classed("road_super", false))).toBe(true);
      expect(pick("road_super")(classed("road_super", true))).toBe(false);
    });

    it("finds the guesses under their own entry", () => {
      expect(pick(TO_CONFIRM)(classed("road_super", true))).toBe(true);
      expect(pick(TO_CONFIRM)(classed("road_super", false))).toBe(false);
    });

    it("finds a car with no class by \"not set\"", () => {
      expect(pick(UNSET_VALUE)(classed(null, false))).toBe(true);
      expect(pick(UNSET_VALUE)(classed("gt3", false))).toBe(false);
    });
  });

  it("keeps everything when a filter holds nothing", () => {
    expect(keep({ tag: { type: "val", values: [], op: "and" } }, [])).toBe(true);
  });
});

describe("the State filter and the showcase", () => {
  // ESPACE§4.3: "In the showcase" is a value of the State chip, and so is its
  // contrary (excluding it). A mod in the showcase is not "inactive": it
  // cannot be activated at all, and filtering on "inactive" to find what to
  // switch on must not list it.
  const ctx = { isCar: true, tagsOf: () => [], toReview: (id: string) => id === "corrected" } as unknown as import("./filters").FilterContext;
  const card = (over: Record<string, unknown>) =>
    ({ id_interne: "x", active: false, is_stock: false, is_unmanaged: false, broken: false, showcase: false, ...over }) as unknown as import("./library").ModCard;
  const state = (value: string, sign: 1 | -1): FilterMap => ({
    state: { type: "val", values: [{ value, sign }], op: "or" },
  });
  const keep = (filters: FilterMap, c: import("./library").ModCard) => buildPredicate(CAR_DEFS, filters, ctx)(c);

  it("finds the mods in the showcase, and only them", () => {
    expect(keep(state("showcase", 1), card({ showcase: true }))).toBe(true);
    expect(keep(state("showcase", 1), card({}))).toBe(false);
  });

  it("does not count them as inactive", () => {
    expect(keep(state("inactive", 1), card({ showcase: true }))).toBe(false);
  });

  it("leaves them out when excluded", () => {
    expect(keep(state("showcase", -1), card({ showcase: true }))).toBe(false);
    expect(keep(state("showcase", -1), card({ active: true }))).toBe(true);
  });
  // §6.6: "Corrections to review" cuts across the states, like "broken".
  it("finds the mods with a correction to review, whatever their state", () => {
    expect(keep(state("review", 1), card({ id_interne: "corrected", active: true }))).toBe(true);
    expect(keep(state("review", 1), card({ active: true }))).toBe(false);
    expect(keep(state("active", 1), card({ id_interne: "corrected", active: true }))).toBe(true);
  });
});

describe("sortedByLabel", () => {
  it("lists the filters by name, whatever the catalogue order, without touching it", () => {
    const keys = CAR_DEFS.map((d) => d.key);
    const sorted = sortedByLabel(CAR_DEFS);
    // `t` is the identity here: the name read is the label key.
    const names = sorted.map((d) => d.labelKey);
    expect(names, "filters are in alphabetical order of their label").toEqual(
      [...names].sort((a, b) => a.localeCompare(b, undefined, { sensitivity: "base" })),
    );
    expect(CAR_DEFS.map((d) => d.key), "the catalogue itself is left as it was").toEqual(keys);
    expect(sorted.length, "nothing is lost or duplicated").toBe(CAR_DEFS.length);
  });
});
