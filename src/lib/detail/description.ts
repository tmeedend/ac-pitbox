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
