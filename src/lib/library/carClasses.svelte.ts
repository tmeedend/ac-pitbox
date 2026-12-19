// What the screens know of the class catalogue (SPEC-classes.md section 6):
// the table that turns a tag an old filter remembers into its class, and the
// names. The classes themselves are on the card (`class_id`), and the list a
// picker offers is `listCategoryChoices("Car")`.
import { t } from "$lib/i18n/index.svelte";
import { invokeSafe } from "$lib/invokeSafe";
import { carTypeNameOf, classNameOf, shownClassName, trackLevelNameOf, type ClassAliases } from "./carClasses";

let aliases = $state<ClassAliases>({});
let loading: Promise<void> | null = null;

/** Reads the table once. A READ: `invokeSafe` - a filter left as a tag is
 * better than a screen that waits. Awaited before a saved filter is read back
 * (`parseFilters`), so that it is read against the table. */
export function loadClassAliases(): Promise<void> {
  loading ??= invokeSafe<ClassAliases>("get_class_aliases", undefined, {}).then((a) => {
    aliases = a;
  });
  return loading;
}

/** The table, as loaded (empty before). */
export const classAliases = (): ClassAliases => aliases;

/** A class's name in the interface language. */
export const className = (id: string): string => classNameOf(id, t);

/** A car's class as the screens show it, "to confirm" included. */
export const shownClass = (c: { class_id: string | null; class_deduced?: boolean }): string | null =>
  shownClassName(c, t);

/** The type of a car (the `class` of its `ui_car.json`): road car or race car. */
export const carTypeLabel = (value: string): string => carTypeNameOf(value, t);
export const trackLevelLabel = (id: string): string => trackLevelNameOf(id, t);

/**
 * The filter catalogue with the class and the type of a car named in the user's
 * language, like `withCountryLabels`: a hook on the definition, because
 * `filters.ts` stays free of this module - its tests do not compile runes.
 */
export function withClassLabels<
  D extends { classes?: boolean; carTypes?: boolean; levels?: boolean; labelOf?: (v: string) => string },
>(
  defs: D[],
): D[] {
  return defs.map((d) => (d.classes
      ? { ...d, labelOf: className }
      : d.carTypes
        ? { ...d, labelOf: carTypeLabel }
        : d.levels
          ? { ...d, labelOf: trackLevelLabel }
          : d));
}
