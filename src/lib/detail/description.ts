import type { ModCard } from "$lib/library/library";

// A mod's description as plain text: the `ui_*.json` files carry the markup of
// Content Manager's editor, line breaks and entities included.
export function descriptionText(html: string): string {
  return html
    .replace(/<\/?br\s*\/?>/gi, "\n")
    .replace(/<[^>]+>/g, "")
    .replace(/&#(\d+);/g, (_, n) => String.fromCharCode(+n))
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&quot;/g, '"')
    .replace(/&apos;/g, "'")
    // Last, or `&amp;lt;` would be decoded twice.
    .replace(/&amp;/g, "&")
    .trim();
}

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
