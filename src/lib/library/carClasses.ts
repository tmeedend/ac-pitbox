// The class of a car as the screens name and read it (SPEC-classes.md section
// 3 and section 6, step 1). A class is an id of the shipped catalogue - its
// label is the translation `carClasses.<id>` -, or the name a user gave a class
// of their own, which has no translation and reads as itself.
//
// Pure, for Vitest: the translations come in as a function, the table of
// aliases as an argument; the reactive halves are in `carClasses.svelte.ts`.
import { fold } from "$lib/text";

/** The tag → class table of the catalogue (`get_class_aliases`): every tag a
 * class lists, and the class ids themselves. */
export type ClassAliases = Record<string, string>;

const labelKey = (id: string) => `carClasses.${id}`;

/** The name of a class: the catalogue's translation, else the id of a class
 * of the user's, read as words. `t` gives a key back when it has none. */
export function classNameOf(id: string, translate: (key: string) => string): string {
  const key = labelKey(id);
  const label = translate(key);
  return label !== key ? label : id.replace(/_/g, " ");
}

/** A car's class as a screen shows it: its name, and "to confirm" after it while
 * the class is a guess. A car with no class has none to show (`null`). */
export function shownClassName(
  c: { class_id: string | null; class_deduced?: boolean },
  translate: (key: string) => string,
): string | null {
  if (!c.class_id) return null;
  return classNameOf(c.class_id, translate) + (c.class_deduced ? ` (${translate("classDeduced.pill")})` : "");
}

/** The type of a car (the `class` of its `ui_car.json`): road car or race
 * car; a value the app has no word for reads as itself. */
export function carTypeNameOf(value: string, translate: (key: string) => string): string {
  const key = `carType.${value}`;
  const label = translate(key);
  return label === key ? value : label;
}

/** The level of a track (SPEC-classes.md 10.2): International, National or Club. */
export function trackLevelNameOf(id: string, translate: (key: string) => string): string {
  const key = `trackLevel.${id}`;
  const label = translate(key);
  return label === key ? id : label;
}

/** Levels from the highest, for a sort that reads as a ladder. */
export const trackLevelRank = (id: string | null): number => {
  const rank = ["international", "national", "club"].indexOf(id ?? "");
  return rank < 0 ? 3 : rank;
};

/** The value of the Class filter (and entry of the Classes tab) that holds the
 * cars whose class is a guess, "to confirm": they are not under the class they
 * were guessed into. Not a class id - the `rest:` prefix is the one the
 * families' residual entries use. */
export const TO_CONFIRM = "rest:confirm";

/** What a car counts as in the Class filter and the Classes tab: its class, or
 * "to confirm" while the class is a guess. */
export const classValueOf = (c: { class_id: string | null; class_deduced?: boolean }): string | null =>
  c.class_deduced && c.class_id ? TO_CONFIRM : c.class_id;

/** A car's class when something proves it: a class deduced from power and
 * weight is a guess, which a championship's "same class" does not rest on. */
export const provenClassOf = (c: { class_id: string | null; class_deduced?: boolean }): string | null =>
  c.class_deduced ? null : c.class_id;

/** The class a name typed or picked means: the one whose name it is, else the
 * text itself - a class of the user's, which the backend files by its slug. */
export function classIdOfName(name: string, ids: string[], translate: (key: string) => string): string {
  const folded = fold(name);
  return ids.find((id) => fold(classNameOf(id, translate)) === folded) ?? name.trim();
}

/** Whether a value is a tag the way cars used to be filed (`#gt3`) rather than
 * a class id: the first character is what an old filter, grid or session
 * wrote. */
export const isLegacyTag = (value: string) => value.trim().startsWith("#");

/** The class a remembered tag leads to - the first class of the catalogue
 * listing it - or `null` when no class does. */
export function legacyClassOf(value: string, aliases: ClassAliases): string | null {
  return aliases[value.trim().replace(/^#+/, "").trim().toLowerCase()] ?? null;
}
