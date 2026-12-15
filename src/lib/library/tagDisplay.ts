// A tag's identity for the eye and the Tag filter: its text without `#`s,
// trimmed, lowercased (LOT-nettoyage-regles §4). The `#` of a car's tag means
// nothing any more (its class is its own field) and an author's casing is
// arbitrary, so `GTE-GT3`, `#gte-gt3` and `gte-gt3` are one tag. Display only:
// nothing is rewritten, neither in the mod nor in the base.

/** What two spellings of one tag share. */
export function tagKey(tag: string): string {
  return tag.replace(/^[#\s]+/, "").trim().toLowerCase();
}

/**
 * The tags once each, in the order met, under the spelling of the first. Later
 * lists give way to earlier ones: `distinctTags(rules, mod)` shows a tag the
 * rules also produced only once. An empty tag is dropped.
 */
export function distinctTags(...lists: string[][]): string[] {
  const seen = new Set<string>();
  const out: string[] = [];
  for (const tag of lists.flat()) {
    const key = tagKey(tag);
    if (!key || seen.has(key)) continue;
    seen.add(key);
    out.push(tag);
  }
  return out;
}
