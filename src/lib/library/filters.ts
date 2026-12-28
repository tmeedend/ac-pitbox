// Library filter model (SPEC §6.3).
//
// The bar used to hold eleven controls, permanently, over some 200 px of
// height - for a user who reaches for one or two of them. Every filter now
// lives as a CHIP, and its editor in a popover anchored to that chip, so the
// complexity of a filter no longer costs any room in the bar: a multi-token
// field with an operator takes the same 26 px as a checkbox.
//
// Three rules carry the whole thing:
//   R1  the chip is an anchor, not a control;
//   R2  clicking edits, the cross removes - the "no filter" state is the
//       ABSENCE of the entry, never a value kept around meaning "any";
//   R3  polarity belongs to the value, not to the filter: `brand = Ferrari`
//       and `brand != Abarth` live side by side in one chip. There is no
//       global include/exclude switch.
//
// This module is deliberately free of Svelte and of the DOM: catalogue,
// evaluation and summaries are plain functions, so the two library screens
// (cars and tracks) share them and they stay readable on their own.
import { carPerf, clampPerfPct, perfBand, PERF_DEFAULT_PCT } from "$lib/detail/carSpecs";
import { modTags } from "./cardSearch";
import { tagKey } from "./tagDisplay";
import { RESIDUALS, RESIDUAL_KEYS, familiesOrResidual, familyLookup, familyTagsOf, type CategoryFamily } from "./families";
import { classValueOf, isLegacyTag, legacyClassOf, type ClassAliases } from "./carClasses";
import type { ModCard, ModKind } from "./library";
import { t } from "$lib/i18n/index.svelte";

export type Sign = 1 | -1;
export type Operator = "and" | "or";

/** One value of a `val` filter, with the sense given to it. */
export interface SignedValue {
  value: string;
  sign: Sign;
}

/** State of ONE active filter. Absence of the key in `FilterMap` is the only
 * representation of "this filter does not apply" (R2). */
export type FilterState =
  | { type: "val"; values: SignedValue[]; op: Operator }
  | { type: "range"; min: number | null; max: number | null }
  | { type: "text"; text: string }
  | { type: "bool"; sign: Sign }
  /** Performance band, as a percentage of the SESSION car's kg/bhp (CIBLE§3.4).
   * Only the tolerance is stored: the reference is read from the context, so
   * the band follows the car one drives instead of freezing the ratio it had
   * the day the chip was posed - which is the whole point of "cars that run at
   * the level of mine". */
  | { type: "perf"; pct: number };

export type FilterMap = Record<string, FilterState>;

/**
 * The value that stands for "this mod carries none" (INDEX§4.3).
 *
 * A real value and not a separate flag, so that the "Not set" tile of the index
 * poses an ordinary token, which the chip then shows, excludes, clears and
 * persists like any other - one filter state, not two (INDEX§2). It can
 * never collide with a value read off a mod: no author writes this.
 */
export const UNSET_VALUE = "__unset__";

export interface FilterChoice {
  value: string;
  /** Translated label. Absent for values that come from the library itself
   * (a brand, an author, a tag - they are never translated). */
  labelKey?: string;
  /** Label as is, for a value of a fixed vocabulary the user named himself (a
   * category family he created keeps its name in every language). */
  label?: string;
}

export interface FilterDef {
  key: string;
  labelKey: string;
  type: FilterState["type"];
  /** The Tag filter of cars: two spellings of a tag are one (a circuit's `#` means a type). */
  tagText?: boolean;
  /** `val` with a FIXED vocabulary. Without it, the values offered are read
   * off the library (and so is their label). */
  choices?: FilterChoice[];
  /** `val`: exposes the AND/OR switch over inclusions. Only worth it on a
   * field a mod carries SEVERAL values of - on a single-valued field an AND
   * over two values could never match anything. */
  operator?: boolean;
  /** `bool`: label of the negative state ("Everything but favourites"). */
  negLabelKey?: string;
  /** Polarity taken when the filter (or one of its values) is first posed. */
  defaultSign?: Sign;
  /**
   * `val` read off the library: each value is a country name, so it is shown
   * with the game's own flag (`$lib/flags`).
   *
   * Implies NO `choices`: the flag is looked up by the label on screen, which
   * is the stored value itself only as long as the vocabulary is open. A fixed
   * vocabulary would translate its labels, and the lookup would miss.
   */
  flags?: boolean;
  /**
   * The values are classes of the catalogue (`class_id`), named in the user's
   * language by the screen (`withClassLabels`). A saved filter that still holds
   * a tag (`#gt3`) is read back as its class (`parseFilters`).
   */
  classes?: boolean;
  /** The values are the level of a track, named by the screen
   * (`withClassLabels`). */
  levels?: boolean;
  /** The values are the type of a car, `race` or `street`, named by the screen
   * (`withClassLabels`). */
  carTypes?: boolean;
  /**
   * The values are brands, drawn with the brand's elected logo
   * (`brandLogos.svelte.ts`, TAXO§10: the TERM level, not a car's badge).
   */
  logos?: boolean;
  /**
   * The values are track categories (`#drift`), drawn with their pictogram
   * and named as the user named them (`trackCategoryTable.svelte.ts`). The
   * name is set by the screen (`withTrackCategoryLabels`), like a country's.
   */
  categoryIcons?: boolean;
  /**
   * The filter offers the "carries none" value (`UNSET_VALUE`), under this
   * label. Only where the gap is worth seeing: a track without a country is a
   * hole in the data one may want to fill, and the index shows it as a tile.
   */
  unsetLabelKey?: string;
  /**
   * Label of a value read off the library, when it is not the value itself -
   * a country, stored under the game's English name and read in the user's
   * language (TAXO§12). Set by the screen (`withCountryLabels`), not here:
   * the translation needs the game table, a cache this module stays free of.
   * The value remains what is stored, matched and persisted.
   */
  labelOf?: (value: string) => string;
}

/** The four exclusive states of a mod, plus `broken` which cuts across them.
 *
 * `active` deliberately excludes base content, unlike the old `<select>`:
 * `c.active` is true for stock content too, so "Active" used to return the
 * whole Kunos catalogue along with the deployed mods. Same arbitration as
 * `StateBadge`, which is what the user reads in the table's State column -
 * the filter and the badge now say the same thing. */
const STATE_CHOICES: FilterChoice[] = [
  { value: "active", labelKey: "common.active" },
  { value: "inactive", labelKey: "common.inactive" },
  { value: "stock", labelKey: "common.stockState" },
  { value: "unmanaged", labelKey: "common.unmanagedState" },
  // Its own state, not a kind of "inactive": a mod in the showcase cannot be
  // activated at all (ESPACE§4.3). Excluding it is the filter's contrary.
  { value: "showcase", labelKey: "showcase.state" },
  { value: "broken", labelKey: "common.brokenState" },
  // Cuts across the states, like "broken": a correction the mod caught up
  // with since it was made (§6.6).
  { value: "review", labelKey: "corrections.state" },
];

/** The catalogue for one library. It is NOT the same on both screens: brand,
 * year, class and driver outfit only exist for cars, which is why the pinned
 * set is stored per kind. Order here is a grouping of related questions, NOT
 * what the user reads: the add menu and the chip row list the filters by name
 * (`sortedByLabel`). */
export function filterDefs(kind: ModKind, families: CategoryFamily[] = []): FilterDef[] {
  const isCar = kind === "Car";
  const defs: FilterDef[] = [
    // A track carries SEVERAL types, a car exactly one class: the operator is
    // only offered where an AND can ever match. The key stays `category`, the
    // one pinned filters and saved grids already hold.
    {
      key: "category",
      labelKey: isCar ? "library.filterClass" : "library.filterCategory",
      type: "val",
      operator: !isCar,
      // A track's types are a closed list with pictograms, and a track without
      // one is a hole worth a tile of the index (INDEX§5.2). A car's classes
      // are the catalogue's, named by the screen, with the cars "to confirm" in
      // an entry of their own; a car with no class is findable too.
      ...(isCar ? { classes: true } : { categoryIcons: true }),
      unsetLabelKey: "index.unclassified",
    },
  ];
  // Families (INDEX§6.1) are a filter of their OWN, next to the class and not
  // in its place. The Opponents block poses the class for "same class as
  // mine": turned into families, that chip would widen a GT3 grid to every
  // race car. Absent when there is no table: a filter offering nothing but
  // "Unclassified" would be noise (INDEX§8).
  if (isCar && families.length) {
    defs.push({
      key: "family",
      labelKey: "library.filterFamily",
      type: "val",
      // A car carries SEVERAL families: the operator is what lets a second
      // tile cross with the first instead of replacing it (INDEX§7).
      operator: true,
      // The three computed entries close the list (TAXO§6.1): a car no
      // family reaches is in one of them, so the filter has no "unset".
      choices: [
        ...families.map((f) =>
          f.name ? { value: f.id, label: f.name } : { value: f.id, labelKey: `families.${f.id}` },
        ),
        ...RESIDUALS.map((id) => ({ value: id, labelKey: RESIDUAL_KEYS[id] })),
      ],
    });
  }
  if (isCar) {
    defs.push({
      key: "brand",
      labelKey: "library.filterBrand",
      type: "val",
      logos: true,
      // A fictional car of a studio has no brand (TAXO§7): a hole worth finding.
      unsetLabelKey: "index.unknownBrand",
    });
    // The one honest token for "the same car as mine" (WIKI§3.2). Matched on the
    // DISPLAY NAME rather than on the mod id: two mods of the same model then
    // both answer, which is what a one-make grid wants - and it keeps the
    // suggestion list readable, an id being exactly what one does not
    // recognise.
    defs.push({ key: "model", labelKey: "library.filterModel", type: "val" });
  }
  defs.push(
    { key: "tag", labelKey: "library.filterTag", type: "val", operator: true, tagText: isCar },
    { key: "author", labelKey: "library.filterAuthor", type: "val" },
    { key: "country", labelKey: "library.filterCountry", type: "val", flags: true, unsetLabelKey: "index.unset" },
  );
  if (!isCar) defs.push({ key: "trackLevel", labelKey: "library.filterLevel", type: "val", levels: true });
  if (isCar) {
    defs.push(
      { key: "year", labelKey: "library.filterYear", type: "range" },
      { key: "carClass", labelKey: "library.filterType", type: "val", carTypes: true },
      { key: "performance", labelKey: "library.filterPerformance", type: "perf" },
    );
  }
  defs.push(
    { key: "state", labelKey: "library.filterState", type: "val", choices: STATE_CHOICES },
    { key: "description", labelKey: "library.filterDescription", type: "text" },
    // Two filters for notes, not one: "a note that says X" and "any note at
    // all" are different questions, and the second is the one asked after a
    // long import session - which mods did I leave myself a word about?
    { key: "note", labelKey: "library.filterNote", type: "text" },
    { key: "hasNote", labelKey: "library.hasNote", type: "bool", negLabelKey: "library.hasNoNote" },
    { key: "favorite", labelKey: "library.favorites", type: "bool", negLabelKey: "library.favExcludedShort" },
  );
  if (isCar) {
    defs.push({ key: "driver", labelKey: "library.driverSet", type: "bool", negLabelKey: "library.driverSetExcludedShort" });
  }
  // No "base content" filter of its own: it says exactly what `state = stock`
  // says, and two controls for one question is how a bar grows back to eleven.
  // What it used to buy - one click to "everything but the Kunos cars" - is
  // bought instead by pinning State, whose editor offers that value with a
  // `−` next to it.
  defs.push({ key: "tried", labelKey: "library.tried", type: "bool", negLabelKey: "library.neverTried" });
  return defs;
}

/** Pinned out of the box. All three exist on BOTH screens, so the ghost row
 * reads the same for cars and for tracks - which is exactly why brand and
 * year are not in it. State is there for what the removed "base content"
 * checkbox used to do: on a real install the Kunos cars are the ones the user
 * knows by heart and is not looking for, and that stays the most frequent
 * negative filter of the screen. */
export function defaultPinned(): string[] {
  return ["category", "favorite", "state"];
}

/** What a mod has to be matched against for a given `val` filter, in its
 * ORIGINAL case (the suggestion list shows these strings, and "Ferrari" must
 * not become "ferrari" on screen). Comparison lowercases both sides. */
export interface FilterContext {
  isCar: boolean;
  /** All three tag origins merged - they are equivalent for filtering. */
  tagsOf: (c: ModCard) => string[];
  /** Category families of a card (`families.ts`), read off an index built once
   * per list load. */
  familiesOf: (c: ModCard) => string[];
  /** Effective description, markup stripped and lowercased; `undefined` when
   * the mod has none, which can then never match. */
  descOf: (c: ModCard) => string | undefined;
  /** The user's own note, lowercased; `undefined` when there is none. */
  noteOf: (c: ModCard) => string | undefined;
  /** Whether this car has been given a driver outfit of its own. */
  hasDriver: (id: string) => boolean;
  /** kg/bhp of a card, `null` when its spec sheet is unreadable (CIBLE§3.4). Read
   * off an index built once per list load, never re-parsed per keystroke. */
  ratioOf: (c: ModCard) => number | null;
  /** The car the band is measured against - the session car. `null` when there
   * is none, or when its own specs are unreadable. */
  perfRef: PerfRef | null;
  /** Whether a correction of this mod is to review (§6.6). */
  toReview: (id: string) => boolean;
}

/** The reference of a performance band, kept whole so the editor can say what
 * it is measuring against rather than showing a bare percentage. */
export interface PerfRef {
  id: string;
  name: string;
  bhp: number | null;
  kg: number | null;
  /** `null` when either side is unreadable - the band then cannot be drawn. */
  ratio: number | null;
}

const one = (v: string | null): string[] => (v ? [v] : []);

function stateValues(c: ModCard, ctx: FilterContext): string[] {
  const out = [
    c.is_unmanaged ? "unmanaged" : c.is_stock ? "stock" : c.showcase ? "showcase" : c.active ? "active" : "inactive",
  ];
  if (c.broken) out.push("broken");
  if (ctx.toReview(c.id_interne)) out.push("review");
  return out;
}

/** Values a card carries for a `val` filter. Returns a closure so the switch
 * is resolved ONCE per filter, not once per card: the predicate below runs
 * over the whole library on every keystroke of the search field.
 *
 * A filter that offers `UNSET_VALUE` gets it for a card carrying nothing, so
 * "Not set" is matched, counted and excluded by the very same code as a real
 * value. */
function valuesOf(def: FilterDef, ctx: FilterContext): (c: ModCard) => string[] {
  const get = rawValuesOf(def.key, ctx);
  if (!def.unsetLabelKey) return get;
  return (c) => {
    const v = get(c);
    return v.length ? v : [UNSET_VALUE];
  };
}

function rawValuesOf(key: string, ctx: FilterContext): (c: ModCard) => string[] {
  switch (key) {
    case "category":
      return ctx.isCar ? (c) => one(classValueOf(c)) : (c) => c.categories;
    case "brand":
      return (c) => one(c.brand);
    case "family":
      return ctx.familiesOf;
    case "model":
      return (c) => one(c.display_name ?? c.id_interne);
    case "author":
      return (c) => one(c.author);
    case "country":
      return (c) => one(c.country);
    case "carClass":
      return (c) => one(c.car_class);
    case "trackLevel":
      return (c) => one(c.track_level);
    case "tag":
      return (c) => (c.kind === "Car" ? ctx.tagsOf(c).map(tagKey) : ctx.tagsOf(c));
    case "state":
      return (c) => stateValues(c, ctx);
    default:
      return () => [];
  }
}

function boolOf(key: string, ctx: FilterContext): (c: ModCard) => boolean {
  switch (key) {
    case "favorite":
      return (c) => c.is_favorite;
    case "tried":
      return (c) => c.tried;
    // `is_stock` covers everything living in content/: the game's own content
    // AND mods installed outside Pit Box. "Base content" only means the first,
    // hence the explicit removal of the second.
    case "base":
      return (c) => c.is_stock && !c.is_unmanaged;
    case "hasNote":
      return (c) => !!c.notes_user;
    case "driver":
      return (c) => ctx.hasDriver(c.id_interne);
    default:
      return () => false;
  }
}

/** The filters in alphabetical order of the name the user reads, in the current
 * language: the catalogue order means nothing to anyone who does not know it. */
export function sortedByLabel(defs: FilterDef[]): FilterDef[] {
  return [...defs].sort((a, b) => t(a.labelKey).localeCompare(t(b.labelKey), undefined, { sensitivity: "base" }));
}

/** One suggestion line of the editor. */
export interface FilterOption {
  value: string;
  label: string;
  count: number;
}

export function optionsOf(def: FilterDef, cards: ModCard[], ctx: FilterContext): FilterOption[] {
  return optionsFrom(def, cards, valuesOf(def, ctx));
}

/**
 * The suggestion lines of a `val` filter over any pool - mods here, servers on
 * the Online page - given what each item carries.
 *
 * Counted on the whole pool, never on the filtered results: a number that
 * moves with each token dropped is useless for deciding on the next one.
 */
export function optionsFrom<T>(def: FilterDef, items: T[], get: (item: T) => string[]): FilterOption[] {
  const counts = new Map<string, number>();
  for (const item of items) for (const v of get(item)) counts.set(v, (counts.get(v) ?? 0) + 1);
  // "Not set" goes LAST, and only when some mod is in that case: it is the gap
  // in the data, not a value among the others (INDEX§4.3).
  const unsetCount = counts.get(UNSET_VALUE) ?? 0;
  counts.delete(UNSET_VALUE);
  const unset: FilterOption[] = unsetCount
    ? [{ value: UNSET_VALUE, label: valueLabel(def, UNSET_VALUE), count: unsetCount }]
    : [];
  if (def.choices) {
    return [
      ...def.choices.map((ch) => ({ value: ch.value, label: valueLabel(def, ch.value), count: counts.get(ch.value) ?? 0 })),
      ...unset,
    ];
  }
  return [
    ...[...counts.entries()]
      .map(([value, count]) => ({ value, label: valueLabel(def, value), count }))
      .sort((a, b) => a.label.toLowerCase().localeCompare(b.label.toLowerCase())),
    ...unset,
  ];
}

/** Free-text terms: one per word, AND between them, each a plain "contains".
 * Reported bug: "GT-M Evo" did not return "GT-M Adonis Evo", searched as one
 * glued substring. */
function terms(text: string): string[] {
  return text.toLowerCase().split(/\s+/).filter(Boolean);
}

/**
 * The test of one `val` filter over the values an item carries, or `null` when
 * the filter says nothing. Shared by every pool the bar filters (mods,
 * servers), so that a token means the same thing on every screen.
 */
export function valTest(
  def: FilterDef,
  st: Extract<FilterState, { type: "val" }>,
): ((values: string[]) => boolean) | null {
  // A car's tag is its text without `#` or casing (tagDisplay.ts); the rest, its casing.
  const lc = def.tagText ? tagKey : (s: string) => s.toLowerCase();
  const inc = st.values.filter((v) => v.sign > 0).map((v) => lc(v.value));
  const exc = st.values.filter((v) => v.sign < 0).map((v) => lc(v.value));
  if (!inc.length && !exc.length) return null;
  // The operator governs the INCLUSIONS only. Exclusions are always
  // conjunctive - "except A or except B" means nothing, one wants both
  // gone - and excluding always wins over including, which is what a
  // "except" is for: "with jdm, without wip" must not let through a mod
  // carrying both.
  const all = def.operator && st.op === "and";
  return (values) => {
    const mine = values.map(lc);
    if (exc.some((x) => mine.includes(x))) return false;
    if (!inc.length) return true;
    return all ? inc.every((x) => mine.includes(x)) : inc.some((x) => mine.includes(x));
  };
}

/**
 * Compiles the active filters into ONE predicate.
 *
 * Everything that can be resolved per filter (splitting signs, lowercasing,
 * picking the accessor) is done here, once, and never per card: this runs over
 * the whole library on every keystroke of any field.
 */
export function buildPredicate(
  defs: FilterDef[],
  filters: FilterMap,
  ctx: FilterContext,
): (c: ModCard) => boolean {
  const tests: ((c: ModCard) => boolean)[] = [];

  for (const def of defs) {
    const st = filters[def.key];
    if (!st || st.type !== def.type) continue;

    if (st.type === "val") {
      const test = valTest(def, st);
      if (!test) continue;
      const get = valuesOf(def, ctx);
      tests.push((c) => test(get(c)));
    } else if (st.type === "bool") {
      const get = boolOf(def.key, ctx);
      const want = st.sign > 0;
      tests.push((c) => get(c) === want);
    } else if (st.type === "range") {
      const { min, max } = st;
      if (min == null && max == null) continue;
      tests.push((c) => {
        if (min != null && (c.year ?? 0) < min) return false;
        if (max != null && (c.year ?? 9999) > max) return false;
        return true;
      });
    } else if (st.type === "perf") {
      // No reference, or a reference whose own specs are unreadable: the chip
      // stays and says so, but it filters NOTHING. Emptying a library of 311
      // cars because the session car writes its power in `ps` would look like
      // a bug, and the user could not tell it from one.
      const ref = ctx.perfRef?.ratio;
      if (ref == null) continue;
      const { min, max } = perfBand(ref, clampPerfPct(st.pct));
      const get = ctx.ratioOf;
      // An unreadable car is EXCLUDED, never estimated into the band (CIBLE§3.4).
      tests.push((c) => {
        const r = get(c);
        return r != null && r >= min && r <= max;
      });
    } else {
      const words = terms(st.text);
      if (!words.length) continue;
      // Accessor resolved ONCE per filter, like `valuesOf` above: this runs
      // over the whole library on every keystroke.
      const hay = def.key === "note" ? ctx.noteOf : ctx.descOf;
      tests.push((c) => {
        const text = hay(c);
        return !!text && words.every((w) => text.includes(w));
      });
    }
  }

  if (!tests.length) return () => true;
  return (c) => tests.every((f) => f(c));
}

/** A filter present in the map but saying nothing yet - an editor opened and
 * closed without a value. It renders as a GHOST chip, exactly like a pinned
 * filter that has never been touched. */
export function isBlank(st: FilterState): boolean {
  switch (st.type) {
    case "val":
      return st.values.length === 0;
    case "range":
      return st.min == null && st.max == null;
    case "text":
      return st.text.trim() === "";
    case "bool":
    case "perf":
      return false;
  }
}

/** The state a filter takes when posed from the add menu. */
export function blankState(def: FilterDef): FilterState {
  switch (def.type) {
    case "val":
      return { type: "val", values: [], op: "and" };
    case "range":
      return { type: "range", min: null, max: null };
    case "text":
      return { type: "text", text: "" };
    case "bool":
      return { type: "bool", sign: def.defaultSign ?? 1 };
    case "perf":
      return { type: "perf", pct: PERF_DEFAULT_PCT };
  }
}

/** Label of one value, for the chip summary and the posed tokens. Only a
 * fixed vocabulary is translated - a brand, a tag or an author never is. */
export function valueLabel(def: FilterDef, value: string): string {
  if (value === UNSET_VALUE && def.unsetLabelKey) return t(def.unsetLabelKey);
  if (def.labelOf) return def.labelOf(value);
  const choice = def.choices?.find((c) => c.value === value);
  if (choice?.label) return choice.label;
  return choice?.labelKey ? t(choice.labelKey) : value;
}

/** Whether any filter says something, or the search box does. What the index
 * of the library waits for to give way to the list (INDEX§3): a pinned
 * chip left blank is a ghost, and filters nothing. */
export function hasActiveFilter(filters: FilterMap, query: string): boolean {
  return query.trim() !== "" || Object.values(filters).some((st) => !isBlank(st));
}

/**
 * Poses one value from outside the chip editor - a tile of the index (INDEX§2,
 * R2). Returns a NEW map, for the same reason as `toggleChip`: the caller
 * assigns it, and a `$state` proxy sees one write.
 *
 * **Crossing or replacing is deduced from the filter, never decided per
 * taxonomy** (INDEX§7). A filter with an operator is one a mod carries
 * several values of: a second value is ADDED, and a freshly posed chip starts
 * on AND - "Prototype" then "Race" means racing prototypes. A single-valued
 * filter is REPLACED: "Japan" then "Italy" would match nothing. An operator
 * the user already set to OR in the editor is left alone.
 */
export function poseValue(defs: FilterDef[], filters: FilterMap, key: string, value: string): FilterMap {
  const def = defs.find((d) => d.key === key);
  if (!def || def.type !== "val") return filters;
  const st = filters[key];
  const current = st?.type === "val" ? st : null;
  if (!def.operator || !current) {
    return { ...filters, [key]: { type: "val", values: [{ value, sign: 1 }], op: "and" } };
  }
  const values = current.values.filter((v) => v.value !== value);
  return { ...filters, [key]: { type: "val", values: [...values, { value, sign: 1 }], op: current.op } };
}

/** What a chip shows to the right of its label. Structured rather than a
 * single string because inclusions and exclusions are not styled the same,
 * and because the `+N` overflow must still be readable in full by a screen
 * reader (`ariaSummary` below). */
/** One value of a chip: what is shown, and what it is - the flag of a country
 * is looked up by the value, the label being translated. */
export interface ChipValue {
  value: string;
  label: string;
}

export interface ChipSummary {
  /** `val` only. */
  inc: ChipValue[];
  incMore: number;
  exc: ChipValue[];
  excMore: number;
  /** Operator pill - set only when it would actually change the result, that
   * is with at least two inclusions. With one value AND and OR agree and the
   * pill would be noise. */
  op?: Operator;
  /** range / text / bool: the whole summary in one string. */
  plain?: string;
  /** `bool` in its negative state, and `val` exclusions: said by the WORD
   * ("except", "Everything but…"), never by a colour of its own - amber stays
   * reserved for real warnings. */
  negative?: boolean;
}

const CAP = 2;

export function chipSummary(def: FilterDef, st: FilterState): ChipSummary {
  const empty: ChipSummary = { inc: [], incMore: 0, exc: [], excMore: 0 };
  if (st.type === "val") {
    const labels = (sign: Sign) =>
      st.values.filter((v) => v.sign === sign).map((v) => ({ value: v.value, label: valueLabel(def, v.value) }));
    const inc = labels(1);
    const exc = labels(-1);
    return {
      inc: inc.slice(0, CAP),
      incMore: Math.max(0, inc.length - CAP),
      exc: exc.slice(0, CAP),
      excMore: Math.max(0, exc.length - CAP),
      op: def.operator && inc.length > 1 ? st.op : undefined,
    };
  }
  if (st.type === "range") {
    const dash = "…";
    return { ...empty, plain: `${st.min ?? dash} – ${st.max ?? dash}` };
  }
  if (st.type === "text") return { ...empty, plain: st.text };
  // The chip carries the tolerance and nothing else. The reference car, the
  // computed kg/bhp bounds and the count of cars left out for unreadable specs
  // are three lines of prose: they live in the editor popover, which is where
  // one goes to change the tolerance anyway - and which is what the mock-up
  // itself draws (`Performance : ±15%`).
  if (st.type === "perf") return { ...empty, plain: `±${clampPerfPct(st.pct)}%` };
  return { ...empty, plain: "", negative: st.sign < 0 };
}

/** The complete summary in words, uncapped: the `aria-label` of the chip, and
 * its tooltip. A `+2` must not hide values a screen reader cannot reach. */
export function ariaSummary(def: FilterDef, st: FilterState): string {
  const label = t(def.labelKey);
  if (st.type === "bool") return st.sign > 0 ? label : t(def.negLabelKey ?? def.labelKey);
  if (st.type === "range") return `${label} : ${st.min ?? "…"} – ${st.max ?? "…"}`;
  if (st.type === "text") return `${label} : ${st.text}`;
  if (st.type === "perf") return `${label} : ±${clampPerfPct(st.pct)}%`;
  const inc = st.values.filter((v) => v.sign > 0).map((v) => valueLabel(def, v.value));
  const exc = st.values.filter((v) => v.sign < 0).map((v) => valueLabel(def, v.value));
  const parts: string[] = [];
  if (inc.length) parts.push(inc.join(def.operator && st.op === "and" ? ` ${t("filters.opAnd")} ` : ", "));
  if (exc.length) parts.push(`${t("filters.except")} ${exc.join(", ")}`);
  return `${label} : ${parts.join(" · ")}`;
}

/** Decade shortcuts of the year editor, derived from the library rather than
 * hard-coded: a collection that starts in 1930 must be offered 1930, and one
 * that stops in 1999 has no use for a "2010 +" button. */
export function decadePresets(years: number[]): { label: string; min: number; max: number }[] {
  const known = years.filter((y) => y > 0);
  if (!known.length) return [];
  const from = Math.floor(Math.min(...known) / 10) * 10;
  const to = Math.floor(Math.max(...known) / 10) * 10;
  const out: { label: string; min: number; max: number }[] = [];
  for (let d = from; d <= to; d += 10) out.push({ label: `${d}s`, min: d, max: d + 9 });
  return out;
}

// --- Persistence (§7.4) --------------------------------------------------
//
// Values live in `ui_prefs.json` alongside the view mode and the sort, keyed
// per kind. They survive a restart, deliberately: coming back to a library one
// had filtered is what the chips row is for - it says at a glance what is
// applied, which is precisely what the old eleven-control bar did not.

interface Snapshot {
  query: string;
  filters: FilterMap;
}

export function serializeFilters(query: string, filters: FilterMap): string {
  return JSON.stringify({ query, filters } satisfies Snapshot);
}

/** Keeps only what the current catalogue knows about, and only if the stored
 * shape still matches the declared type: a filter that changed type between
 * two versions is dropped rather than half-restored. */
export function sanitizeFilterMap(raw: unknown, defs: FilterDef[]): FilterMap {
  const out: FilterMap = {};
  if (!raw || typeof raw !== "object") return out;
  for (const def of defs) {
    const st = (raw as Record<string, unknown>)[def.key] as FilterState | undefined;
    if (!st || typeof st !== "object" || st.type !== def.type) continue;
    if (st.type === "val" && Array.isArray(st.values)) {
      out[def.key] = {
        type: "val",
        values: st.values.filter((v) => v && typeof v.value === "string" && (v.sign === 1 || v.sign === -1)),
        op: st.op === "or" ? "or" : "and",
      };
    } else if (st.type === "range") {
      out[def.key] = { type: "range", min: numOrNull(st.min), max: numOrNull(st.max) };
    } else if (st.type === "text" && typeof st.text === "string") {
      out[def.key] = { type: "text", text: st.text };
    } else if (st.type === "bool") {
      out[def.key] = { type: "bool", sign: st.sign === -1 ? -1 : 1 };
    } else if (st.type === "perf") {
      out[def.key] = { type: "perf", pct: clampPerfPct(st.pct) };
    }
  }
  return out;
}

const numOrNull = (v: unknown): number | null => (typeof v === "number" && Number.isFinite(v) && v !== 0 ? v : null);

/**
 * Reads back the saved filters, from whichever of the three shapes they were
 * written in. Nothing is thrown away: every older form maps exactly onto the
 * new one, so a library left filtered before an update opens filtered after
 * it.
 *
 * Shape 3 (current) carries `filters`; shapes 1 and 2 are the flat snapshot of
 * the eleven-control bar, itself already holding two generations (a
 * comma-separated tag string and single-value selects, then include/exclude
 * tokens and tri-states).
 */
export function parseFilters(raw: string | null, defs: FilterDef[], aliases?: ClassAliases): Snapshot {
  const fallback: Snapshot = { query: "", filters: {} };
  if (!raw) return fallback;
  let obj: Record<string, unknown>;
  try {
    obj = JSON.parse(raw) as Record<string, unknown>;
  } catch {
    return fallback;
  }
  const query = typeof obj.query === "string" ? obj.query : "";
  const stored = obj.filters && typeof obj.filters === "object" ? (obj.filters as FilterMap) : legacyFilters(obj);
  const filters = sanitizeFilterMap(foldBaseIntoState(stored), defs);
  return { query, filters: aliases && defs.some((d) => d.key === "category" && d.classes) ? readTagsAsClasses(filters, aliases) : filters };
}

/**
 * A car's `category` filter saved before the classes holds tags (`#gt3`):
 * each is read as the class the catalogue's aliases lead it to. A tag no class
 * lists stays a filter of tag - the car still carries it or not. Nothing is
 * rewritten on disk: the next save writes the classes (SPEC-classes.md section
 * 6, step 1).
 */
export function readTagsAsClasses(filters: FilterMap, aliases: ClassAliases): FilterMap {
  const st = filters.category;
  if (st?.type !== "val" || !st.values.some((v) => isLegacyTag(v.value))) return filters;
  const classes: SignedValue[] = [];
  const tags: SignedValue[] = [];
  for (const v of st.values) {
    const to = isLegacyTag(v.value) ? legacyClassOf(v.value, aliases) : v.value;
    const into = to === null ? tags : classes;
    const value = to ?? v.value;
    if (!into.some((x) => x.value === value && x.sign === v.sign)) into.push({ value, sign: v.sign });
  }
  const out: FilterMap = { ...filters };
  if (classes.length) out.category = { ...st, values: classes };
  else delete out.category;
  const tag = out.tag;
  if (tags.length) {
    const held = tag?.type === "val" ? tag.values : [];
    out.tag = {
      type: "val",
      op: tag?.type === "val" ? tag.op : "and",
      values: [...held, ...tags.filter((v) => !held.some((h) => h.value === v.value))],
    };
  }
  return out;
}

/**
 * Replays a stored "base content" filter as a value of `state`.
 *
 * The checkbox is gone - `state = stock` says exactly the same thing - but a
 * preference that carried it must not evaporate: `sanitizeFilterMap` drops
 * keys the catalogue no longer knows, so without this a saved "everything but
 * the base content" would come back as no filter at all, silently. It folds
 * rather than overwrites, because a preference can legitimately hold BOTH (the old
 * `<select>` said active/inactive while the checkbox said base content).
 */
function foldBaseIntoState(stored: FilterMap): FilterMap {
  const base = stored.base;
  if (!base || base.type !== "bool") return stored;
  const { base: _dropped, ...rest } = stored;
  const current = rest.state;
  const values = current?.type === "val" ? [...current.values] : [];
  if (!values.some((v) => v.value === "stock")) values.push({ value: "stock", sign: base.sign });
  return { ...rest, state: { type: "val", values, op: current?.type === "val" ? current.op : "and" } };
}

/** Token of the removed include/exclude field, as it was persisted. */
interface LegacyToken {
  value: string;
  mode: "inc" | "exc";
}

function legacyValues(raw: unknown, olderSelect?: unknown, olderCsv?: unknown): SignedValue[] {
  if (Array.isArray(raw)) {
    return (raw as LegacyToken[])
      .filter((tk) => tk && typeof tk.value === "string")
      .map((tk) => ({ value: tk.value, sign: tk.mode === "exc" ? -1 : 1 }));
  }
  // Generation 1: a single-valued `<select>`, `"all"` meaning no filter.
  if (typeof olderSelect === "string" && olderSelect !== "" && olderSelect !== "all") {
    return [{ value: olderSelect, sign: 1 }];
  }
  // Generation 1 for tags: a comma-separated string, all of them included.
  if (typeof olderCsv === "string") {
    return olderCsv
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean)
      .map((value) => ({ value, sign: 1 as Sign }));
  }
  return [];
}

function legacyTri(raw: unknown, older?: boolean, olderSign: Sign = 1): FilterState | undefined {
  const v = raw === 1 || raw === -1 ? raw : older ? olderSign : 0;
  return v === 0 ? undefined : { type: "bool", sign: v };
}

function legacyFilters(sf: Record<string, unknown>): Record<string, FilterState> {
  const out: Record<string, FilterState> = {};
  const putVal = (key: string, values: SignedValue[], op: Operator = "and") => {
    if (values.length) out[key] = { type: "val", values, op };
  };
  putVal("category", legacyValues(sf.catTokens, sf.category));
  putVal("brand", legacyValues(sf.brandTokens, sf.brand));
  putVal("author", legacyValues(sf.authorTokens, sf.author));
  putVal("country", legacyValues(sf.countryTokens, sf.country));
  putVal("tag", legacyValues(sf.tagTokens, undefined, sf.tag), sf.tagMode === "or" ? "or" : "and");
  if (typeof sf.class === "string" && sf.class !== "all") {
    putVal("carClass", [{ value: sf.class, sign: 1 }]);
  }
  // The old `<select>` only knew active/inactive, and its "active" also
  // returned base content (see STATE_CHOICES). Restoring it as the new,
  // narrower "active" is the correction, not a loss: it is what the user was
  // asking for and did not get.
  if (sf.state === "active" || sf.state === "inactive") {
    putVal("state", [{ value: sf.state, sign: 1 }]);
  }
  if (typeof sf.desc === "string" && sf.desc.trim()) out.description = { type: "text", text: sf.desc };
  const fav = legacyTri(sf.favState, !!sf.fav);
  if (fav) out.favorite = fav;
  const driver = legacyTri(sf.driverState);
  if (driver) out.driver = driver;
  // The sense flipped: the old checkbox was "never tried" (ticked = never),
  // the tri-state is "already tried". A ticked saved preference is therefore
  // the NEGATIVE state.
  const tried = legacyTri(sf.triedState, !!sf.neverTried, -1);
  if (tried) out.tried = tried;
  // Left under its old key on purpose: `foldBaseIntoState` folds it into
  // `state` right after, and it does so for BOTH the legacy shapes and the
  // short-lived one where it was a chip of its own - one place, one rule.
  const base = legacyTri(sf.stockState, !!sf.hideBaseContent, -1);
  if (base) out.base = base;
  // A bound saved before "empty" existed carried the range's own edge as its
  // "no bound" sentinel; `numOrNull` drops a 0 the same way. Neither ever
  // filtered anything, and neither must start to.
  const min = numOrNull(sf.yearMin) === 1950 ? null : numOrNull(sf.yearMin);
  const max = numOrNull(sf.yearMax) === new Date().getFullYear() ? null : numOrNull(sf.yearMax);
  if (min != null || max != null) out.year = { type: "range", min, max };
  return out;
}

/** Pinned filters, per kind. Unknown keys are dropped (a catalogue may have
 * lost a filter), and an absent preference falls back on the factory set. */
export function parsePinned(raw: string | null, defs: FilterDef[]): string[] {
  if (!raw) return defaultPinned().filter((k) => defs.some((d) => d.key === k));
  try {
    const list = JSON.parse(raw) as unknown;
    if (!Array.isArray(list)) throw new Error("not a list");
    return list.filter((k): k is string => typeof k === "string" && defs.some((d) => d.key === k));
  } catch {
    return defaultPinned().filter((k) => defs.some((d) => d.key === k));
  }
}

/** What a pool of cards offers the filter bar, computed once per list load. */
export interface CardIndex {
  ctx: FilterContext;
  /** Values offered for a `val` filter, with their counts. */
  optionsFor: (key: string) => FilterOption[];
  /** Decade shortcuts of the year filter, deduced from the pool. */
  yearPresets: { label: string; min: number; max: number }[];
  /** How many cars of the pool a performance band can never keep, because
   * their spec sheet is unreadable (CIBLE§3.4). Said out loud in the editor rather
   * than swallowed: on a real library of 311 cars it is 20 of them. */
  perfUnreadable: number;
}

/**
 * Builds the indexes the filter bar reads.
 *
 * Descriptions and notes are lowercased **once per list load** rather than at
 * each keystroke: ~400 KB of prose over a full library, cheap to walk and not
 * cheap to lowercase again per letter typed. Markup is stripped first — 116 of
 * the 124 descriptions measured on a real library carry HTML (`<br>`, `<b>`,
 * `<font color=…>`), so matching the raw text would make "b", "br", "font" or
 * "color" hit nearly every mod.
 *
 * Counts are computed on the **whole pool**, not on the filtered result: a
 * number that moves each time a chip is dropped is no help in deciding the
 * next chip.
 */
export function buildCardIndex(
  cards: ModCard[],
  defs: FilterDef[],
  isCar: boolean,
  hasDriver: (id: string) => boolean,
  /** Id of the car the performance band is measured against - the session car.
   * `null` on the track library, and on a first run with no session car yet. */
  perfRefId: string | null = null,
  /** Category families (`families.ts`); empty where the screen offers none. */
  families: CategoryFamily[] = [],
  /** Whether a correction of a mod is to review (§6.6); only the libraries
   * offer it. */
  toReview: (id: string) => boolean = () => false,
): CardIndex {
  const descIndex = new Map<string, string>();
  const noteIndex = new Map<string, string>();
  // Parsed ONCE per list load, like the descriptions above and for the same
  // reason: the tolerance slider re-evaluates the predicate at every notch, and
  // re-reading 311 spec sheets per notch is what makes a slider stutter.
  const ratioIndex = new Map<string, number>();
  let perfUnreadable = 0;
  let perfRef: PerfRef | null = null;
  // Once per list load too: a card's families are a lookup over all of its
  // tags, and the index counts them for every tile.
  const familyIndex = new Map<string, string[]>();
  const lookup = familyLookup(families);
  for (const c of cards) {
    if (families.length) familyIndex.set(c.id_interne, familiesOrResidual(familyTagsOf(c), c.car_class, lookup, families, c.class_family));
    // The mod's text and its translations: a word seen in either finds it.
    const desc = [c.description, ...Object.values(c.translations ?? {})].filter(Boolean).join("\n");
    if (desc) descIndex.set(c.id_interne, desc.replace(/<[^>]*>/g, " ").toLowerCase());
    if (c.notes_user) noteIndex.set(c.id_interne, c.notes_user.toLowerCase());
    if (!isCar) continue;
    const perf = carPerf(c.bhp, c.weight);
    if (perf.ratio != null) ratioIndex.set(c.id_interne, perf.ratio);
    else perfUnreadable++;
    if (c.id_interne === perfRefId) {
      perfRef = { id: c.id_interne, name: c.display_name ?? c.id_interne, bhp: perf.bhp, kg: perf.kg, ratio: perf.ratio };
    }
  }
  const ctx: FilterContext = {
    isCar,
    tagsOf: modTags,
    familiesOf: (c) => familyIndex.get(c.id_interne) ?? [],
    descOf: (c) => descIndex.get(c.id_interne),
    noteOf: (c) => noteIndex.get(c.id_interne),
    hasDriver,
    ratioOf: (c) => ratioIndex.get(c.id_interne) ?? null,
    perfRef,
    toReview,
  };
  const options = new Map<string, FilterOption[]>();
  for (const def of defs) {
    if (def.type === "val") options.set(def.key, optionsOf(def, cards, ctx));
  }
  return {
    ctx,
    optionsFor: (key) => options.get(key) ?? [],
    yearPresets: isCar ? decadePresets(cards.map((c) => c.year ?? 0)) : [],
    perfUnreadable,
  };
}
