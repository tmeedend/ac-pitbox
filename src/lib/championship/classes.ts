/** The classes of a multiclass season on screen (CHAMP§7.3, CHAMP§9.3). */
import type { CarClass, DriverCategory, Entry, Ruleset } from "./championship";

/** Whether the season has classes at all: nothing of this module shows otherwise. */
export const isMulticlass = (r: Ruleset): boolean => r.car_classes.length > 0 || r.categories.length > 0;

/** The category of an entry, among the ruleset's. */
export function categoryOf(r: Ruleset, e: Entry): DriverCategory | undefined {
  return r.categories.find((c) => c.id === e.category);
}

/** The car class an entry runs in: its own, else the one deduced from its car. */
export function carClassOf(r: Ruleset, e: Entry, deduced: Record<string, string>): CarClass | undefined {
  const id = e.car_class ?? deduced[e.id];
  return r.car_classes.find((c) => c.id === id);
}

/** The category an AI level falls in; the top category keeps its upper bound. */
export function categoryOfLevel(categories: DriverCategory[], level: number): DriverCategory | undefined {
  const top = Math.max(...categories.map((c) => c.ai_level[1]));
  return categories.find(
    (c) => (level >= c.ai_level[0] && level < c.ai_level[1]) || (c.ai_level[1] === top && level === top),
  );
}

/** Gives an entry a category, and an opponent the middle of its band (CHAMP§7.3). */
export function setCategory(e: Entry, c: DriverCategory | undefined): void {
  e.category = c?.id ?? null;
  if (c && !e.is_player) e.ai_level = Math.floor((c.ai_level[0] + c.ai_level[1]) / 2);
}

/** Whether an opponent's level sits outside its category's band: shown, never corrected. */
export function levelOutsideBand(r: Ruleset, e: Entry): boolean {
  const c = categoryOf(r, e);
  return !!c && !e.is_player && e.ai_level !== null && categoryOfLevel(r.categories, e.ai_level)?.id !== c.id;
}

/** A generated list's categories (CHAMP§7.3): the player keeps theirs, else
 * gets the first; the opponents are dealt each in turn, each at the middle of its band. */
export function dealCategories(entries: Entry[], categories: DriverCategory[]): void {
  if (categories.length === 0) return;
  let next = 0;
  for (const e of entries) {
    if (e.is_player) {
      e.category ??= categories[0].id;
      continue;
    }
    setCategory(e, categories[next % categories.length]);
    next++;
  }
}

/** The handicap of one car class (CHAMP§7.3). */
export interface ClassHandicap {
  ballast: number;
  restrictor: number;
}

/** The entries of the given classes, whose ballast or restrictor were typed by
 * hand: the screen asks before overwriting them. */
export function handEditedInClasses(
  r: Ruleset,
  entries: Entry[],
  deduced: Record<string, string>,
  values: Record<string, ClassHandicap>,
): Entry[] {
  return entries.filter(
    (e) =>
      values[carClassOf(r, e, deduced)?.id ?? ""] && e.hand_edited.some((f) => f === "ballast" || f === "restrictor"),
  );
}

/** Fills the ballast and restrictor of each class's entries, like the team
 * hierarchy: it fills, it does not lock, and the hand marks of those fields go. */
export function balanceClasses(
  r: Ruleset,
  entries: Entry[],
  deduced: Record<string, string>,
  values: Record<string, ClassHandicap>,
): void {
  for (const e of entries) {
    const v = values[carClassOf(r, e, deduced)?.id ?? ""];
    if (!v) continue;
    e.ballast = v.ballast;
    e.restrictor = v.restrictor;
    e.hand_edited = e.hand_edited.filter((f) => f !== "ballast" && f !== "restrictor");
  }
}

/** The categories a ruleset gets when classes are switched on (CHAMP§7.3):
 * the shared bound belongs to the category above. */
export const DEFAULT_CATEGORIES: DriverCategory[] = [
  { id: "pro", ai_level: [95, 100] },
  { id: "gold", ai_level: [90, 95] },
  { id: "silver", ai_level: [85, 90] },
  { id: "bronze", ai_level: [80, 85] },
];

/** A list typed as words: split on commas, trimmed, the empty ones dropped. */
export const words = (text: string): string[] =>
  text
    .split(",")
    .map((w) => w.trim())
    .filter(Boolean);
