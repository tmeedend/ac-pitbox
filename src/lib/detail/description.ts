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

/** The description to show in `locale` (§5bis.3), or first in `picked`, a
 * language the interface does not speak: the translation in that language, else the English one, else the mod's own text. A language the
 * mod's text already is in holds `null` and stops the search there. `original`
 * is the mod's text when `text` is a translation of it, `null` otherwise - the
 * user's own text included, which comes with no translation. */
export function shownDescription(
  card: Pick<ModCard, "description" | "translations">,
  locale: string,
  picked: string | null = null,
): { text: string | null; original: string | null } {
  const known = card.translations ?? {};
  const translated = known[[picked, locale].find((l) => l !== null && l in known) ?? "en"];
  return translated ? { text: translated, original: card.description } : { text: card.description, original: null };
}

/** The languages `card` is translated into that the interface (`spoken`) does
 * not have: the only way to read those is to pick them on the sheet. */
export function otherLanguages(card: Pick<ModCard, "translations">, spoken: string[]): string[] {
  return Object.entries(card.translations ?? {})
    .filter(([lang, text]) => text && !spoken.includes(lang))
    .map(([lang]) => lang)
    .sort();
}

/** A language in its own words: "nl" is "Nederlands". */
export function languageName(code: string): string {
  try {
    return new Intl.DisplayNames([code], { type: "language" }).of(code) ?? code;
  } catch {
    return code;
  }
}
