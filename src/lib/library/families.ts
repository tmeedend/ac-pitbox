// Category families of the car library (INDEX§6.1, TAXO§7.3).
//
// A family groups tags: `Prototype ← lmp1, group c, lmh…`. It is a relation of
// PARENTHOOD, not of identity — attaching `lmp1` to Prototype does not make the
// tag disappear, it stays filterable on its own through the Tag filter.
//
// **An index, not a rule engine.** Nothing here writes anything: the table is
// read from the tag rules (the one table the user can already edit, see
// `rules.rs`), and a car's families are a lookup over the tags it already
// carries. A mod imported tomorrow finds its families without any
// re-evaluation.
//
// Pure on purpose — no i18n, no Svelte — so the lookup is testable on its own.
import type { CategoryFamily } from "$lib/workshop/rules";
import { modTags } from "./cardSearch";
import type { ModCard } from "./library";

export type { CategoryFamily };

/**
 * A tag as families compare it: lowercased, trimmed, without its leading `#`.
 *
 * The same tag reaches a car under two spellings — `#rally` through a merge
 * rule, `rally` straight from its `ui_car.json` — and they must land in the
 * same family, otherwise the count of a tile depends on where the tag came
 * from.
 */
export function familyTag(tag: string): string {
  return tag.trim().toLowerCase().replace(/^#+/, "").trim();
}

/** Tag → family id. A tag listed in two families stays in the FIRST one: the
 * rule is "one tag, one family" (TAXO§7.3), and when a hand-edited table
 * breaks it, the order of the table is the only deterministic tie-break. */
export function familyLookup(families: CategoryFamily[]): Map<string, string> {
  const m = new Map<string, string>();
  for (const f of families) {
    for (const tag of f.tags) {
      const key = familyTag(tag);
      if (key && !m.has(key)) m.set(key, f.id);
    }
  }
  return m;
}

/**
 * What a car's families are read from: its tags - the file's, the rules',
 * the user's (`modTags`) - and the category the user forced. **Not its class**:
 * `street` and `race` are the two values of the class filter, no longer
 * families (TAXO§7.3). A car no family reaches is told apart by its class in
 * the computed entries below.
 */
export function familyTagsOf(
  c: Pick<ModCard, "tags_from_mod" | "tags_from_rule" | "tags_manual"> & Partial<Pick<ModCard, "category_forced">>,
): string[] {
  const tags = modTags(c);
  // A category the user forced counts for the families that declare it, like
  // any tag the rules produce: it is not in `tags_from_rule`, being no rule's.
  return c.category_forced ? [...tags, c.category_forced] : tags;
}

/**
 * The three computed entries that close the families (TAXO§6.1): not
 * families - no tag attaches to them - but what a car no family reaches is
 * filed under, by its class. Filterable like a family, so a car is always in
 * at least one of the values of the family filter.
 */
export const RESIDUAL_ROAD = "rest:road";
export const RESIDUAL_RACE = "rest:race";
export const RESIDUAL_NONE = "rest:none";
/** In the order they close every list, whatever their count. */
export const RESIDUALS = [RESIDUAL_ROAD, RESIDUAL_RACE, RESIDUAL_NONE];

/** Their label keys: written out, so the key check sees them. */
export const RESIDUAL_KEYS: Record<string, string> = {
  [RESIDUAL_ROAD]: "families.restRoad",
  [RESIDUAL_RACE]: "families.restRace",
  [RESIDUAL_NONE]: "families.restNone",
};

export function isResidual(id: string): boolean {
  return RESIDUALS.includes(id);
}

/** The residual a car with no family belongs to: its class, or none at all. */
export function residualOf(carClass: string | null | undefined): string {
  switch (carClass?.trim().toLowerCase()) {
    case "street":
      return RESIDUAL_ROAD;
    case "race":
      return RESIDUAL_RACE;
    default:
      return RESIDUAL_NONE;
  }
}

/** A card's families, or - when it has none - its residual. Never empty. */
export function familiesOrResidual(
  tags: string[],
  carClass: string | null | undefined,
  lookup: Map<string, string>,
  families: CategoryFamily[],
  classFamily: string | null = null,
): string[] {
  const ids = familiesOfTags(tags, lookup, families, classFamily);
  return ids.length ? ids : [residualOf(carClass)];
}

/** Families a set of tags reaches, each once, in the order of the table -
 * plus `classFamily`, the one a car's class adds (`ModCard.class_family`,
 * SPEC-classes.md section 6). */
export function familiesOfTags(
  tags: string[],
  lookup: Map<string, string>,
  families: CategoryFamily[],
  classFamily: string | null = null,
): string[] {
  const hit = new Set<string>();
  for (const tag of tags) {
    const id = lookup.get(familyTag(tag));
    if (id) hit.add(id);
  }
  if (classFamily) hit.add(classFamily);
  return families.filter((f) => hit.has(f.id)).map((f) => f.id);
}
