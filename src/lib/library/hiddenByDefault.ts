// "Hidden by default" (§7.5): exclusions set once in the settings and applied
// to the Cars and Tracks libraries before any chip of the screen.
//
// Exclusions ONLY, never inclusions. An inclusion set somewhere else would
// empty the screen without the user being able to tell why; an exclusion is
// read at a glance ("12 hidden · Traffic") and costs nothing to lift. The
// whole state is therefore a `FilterMap` whose `val` filters only carry
// negative values - the same shape as the bar's, so the same predicate, the
// same editor and the same labels apply.
//
// Pure module: the persisted state and the per-screen suspension live in
// `hiddenByDefault.svelte.ts`.

import type { ClassAliases } from "./carClasses";
import { buildPredicate, readTagsAsClasses, type FilterContext, type FilterDef, type FilterMap, type FilterState, type SignedValue } from "./filters";
import type { ModCard, ModKind } from "./library";

/** Criteria a default exclusion may bear on, per library, in the order the
 * settings show them. Only fields with a closed or library-read vocabulary:
 * a free text or a range has no "value" one can name as hidden, and a
 * boolean (favourite, tried) hidden by default would be a filter of the
 * screen, not a habit. `family` only exists on a library that has a family
 * table: an unknown key is simply dropped at parse time. */
export const HIDDEN_KEYS: Record<ModKind, readonly string[]> = {
  Car: ["family", "category", "brand", "carClass", "tag", "author", "state"],
  Track: ["category", "tag", "author", "country", "state"],
};

/** The one-click suggestion of the settings: the traffic family, which only
 * exists for free-roam AI and is never the car one picks to drive. Matched
 * on the family rather than on the category, the category being Content
 * Manager's free first tag - the family catches `traffic-jp` too. */
export const TRAFFIC_SUGGESTION = { key: "family", value: "traffic" } as const;

/**
 * Reads the persisted exclusions back. Anything that is not a negative value
 * of an allowed criterion is dropped rather than half-restored: a positive
 * value here would be exactly the hidden inclusion this module exists to
 * forbid, whoever wrote it.
 */
export function parseHidden(raw: string | null, kind: ModKind, aliases?: ClassAliases): FilterMap {
  if (!raw) return {};
  let obj: unknown;
  try {
    obj = JSON.parse(raw);
  } catch {
    return {};
  }
  if (!obj || typeof obj !== "object") return {};
  const out: FilterMap = {};
  for (const key of HIDDEN_KEYS[kind]) {
    const st = (obj as Record<string, unknown>)[key] as Partial<FilterState> | undefined;
    if (!st || st.type !== "val" || !Array.isArray(st.values)) continue;
    const values = dedupe(
      (st.values as unknown[]).filter(
        (v): v is SignedValue =>
          !!v && typeof (v as SignedValue).value === "string" && (v as SignedValue).sign === -1,
      ),
    );
    if (values.length) out[key] = { type: "val", values, op: "and" };
  }
  // A car class hidden before the classes was a tag: read as its class.
  return kind === "Car" && aliases ? readTagsAsClasses(out, aliases) : out;
}

export function serializeHidden(hidden: FilterMap): string {
  return JSON.stringify(hidden);
}

function dedupe(values: SignedValue[]): SignedValue[] {
  const seen = new Set<string>();
  return values.filter((v) => {
    const k = v.value.toLowerCase();
    if (seen.has(k)) return false;
    seen.add(k);
    return true;
  });
}

/** Values hidden under one criterion, in the order they were added. */
export function hiddenValues(hidden: FilterMap, key: string): string[] {
  const st = hidden[key];
  return st?.type === "val" ? st.values.map((v) => v.value) : [];
}

/** Whether `value` is hidden under `key` (case-insensitive, like the
 * predicate). */
export function isHidden(hidden: FilterMap, key: string, value: string): boolean {
  const lc = value.toLowerCase();
  return hiddenValues(hidden, key).some((v) => v.toLowerCase() === lc);
}

/** Adds one exclusion. Returns a NEW map, so that a `$state` sees one write. */
export function addHidden(hidden: FilterMap, key: string, value: string): FilterMap {
  if (isHidden(hidden, key, value)) return hidden;
  const values = [...hiddenValues(hidden, key), value].map((v) => ({ value: v, sign: -1 as const }));
  return { ...hidden, [key]: { type: "val", values, op: "and" } };
}

/** Removes one exclusion; the criterion goes with its last value. */
export function removeHidden(hidden: FilterMap, key: string, value: string): FilterMap {
  const lc = value.toLowerCase();
  const left = hiddenValues(hidden, key).filter((v) => v.toLowerCase() !== lc);
  const { [key]: _gone, ...rest } = hidden;
  if (!left.length) return rest;
  return { ...rest, [key]: { type: "val", values: left.map((v) => ({ value: v, sign: -1 as const })), op: "and" } };
}

/** How many values are hidden, all criteria together. */
export function hiddenRuleCount(hidden: FilterMap): number {
  return Object.keys(hidden).reduce((n, key) => n + hiddenValues(hidden, key).length, 0);
}

/**
 * The exclusions that actually apply, given what the screen asks for.
 *
 * **The screen's own filter wins.** A value the user includes on purpose
 * ("Family = Traffic", posed from the bar or from a tile of the index) is no
 * longer hidden, otherwise the chip would return an empty list with nothing
 * to explain it. Only that value is released: hiding Traffic and Drift, then
 * asking for Traffic, still hides Drift.
 */
export function effectiveHidden(hidden: FilterMap, screen: FilterMap): FilterMap {
  const out: FilterMap = {};
  for (const key of Object.keys(hidden)) {
    const asked = screen[key];
    const included =
      asked?.type === "val" ? new Set(asked.values.filter((v) => v.sign > 0).map((v) => v.value.toLowerCase())) : null;
    const values = hiddenValues(hidden, key).filter((v) => !included?.has(v.toLowerCase()));
    if (values.length) out[key] = { type: "val", values: values.map((v) => ({ value: v, sign: -1 as const })), op: "and" };
  }
  return out;
}

/**
 * Splits a library into what it shows and how many cards the default
 * exclusions keep out, given the screen's own filter (see `effectiveHidden`).
 *
 * Returns the very `cards` array when nothing is hidden, so that a caller can
 * tell "no mask" by identity and skip recomputing what depends on the pool.
 */
export function applyHidden(
  cards: ModCard[],
  defs: FilterDef[],
  hidden: FilterMap,
  screen: FilterMap,
  ctx: FilterContext,
): { kept: ModCard[]; masked: number } {
  const mask = effectiveHidden(hidden, screen);
  if (!Object.keys(mask).length) return { kept: cards, masked: 0 };
  const keep = buildPredicate(defs, mask, ctx);
  const kept = cards.filter(keep);
  if (kept.length === cards.length) return { kept: cards, masked: 0 };
  return { kept, masked: cards.length - kept.length };
}
