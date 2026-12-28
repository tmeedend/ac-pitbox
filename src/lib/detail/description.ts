import type { ModCard } from "$lib/library/library";

/** The description to show in `locale` (§5bis.3): the translation in that
 * language, else the English one, else the mod's own text. A language the
 * mod's text already is in holds `null` and stops the search there. `original`
 * is the mod's text when `text` is a translation of it, `null` otherwise - the
 * user's own text included, which comes with no translation. */
export function shownDescription(
  card: Pick<ModCard, "description" | "translations">,
  locale: string,
): { text: string | null; original: string | null } {
  const known = card.translations ?? {};
  const translated = known[locale in known ? locale : "en"];
  return translated ? { text: translated, original: card.description } : { text: card.description, original: null };
}
