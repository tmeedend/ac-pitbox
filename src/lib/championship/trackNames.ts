// The names of a real circuit: whether two of them are the same circuit
// (CHAMP§14.1bis). Pure and without imports: the creation wizard reads it,
// and so does the live bench of the in-game app (scripts/referee-live.mjs),
// which Node runs as it is.

/** Words that name no circuit by themselves: a match never rests on them. */
const GENERIC = new Set([
  "circuit",
  "circuito",
  "circuits",
  "international",
  "internacional",
  "autodromo",
  "autodrome",
  "autodrom",
  "park",
  "raceway",
  "speedway",
  "motorsport",
  "motorsports",
  "racing",
  "race",
  "track",
  "ring",
  "grand",
  "prix",
  "gp",
  "city",
  "street",
  "de",
  "del",
  "do",
  "da",
  "di",
  "du",
  "la",
  "le",
  "the",
  "of",
  "and",
]);

/** A circuit's name as the words that tell it apart: no years, numbers or
 * generic words, accents gone. */
function trackWords(name: string): string[] {
  return name
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .split(/[^a-z0-9]+/)
    .filter((w) => w && !/^\d+$/.test(w) && !GENERIC.has(w));
}

/** Words naming another circuit of the same site: both names say them, or
 * neither ("Nürburgring" is not the Nordschleife). */
const APART = ["nordschleife"];

/** Two names of the same circuit: the shorter's words all in the other, or
 * the same first word of at least four letters (CHAMP§14.1bis). */
export function sameTrackName(a: string, b: string): boolean {
  const wa = trackWords(a);
  const wb = trackWords(b);
  if (!wa.length || !wb.length) return false;
  // "Nurburgring Nordschleife" still answers "Nordschleife".
  if (APART.some((w) => wa.includes(w) !== wb.includes(w))) return false;
  const [small, big] = wa.length <= wb.length ? [wa, wb] : [wb, wa];
  if (small.every((w) => big.includes(w))) return true;
  return wa[0] === wb[0] && wa[0].length >= 4;
}

/** The year a name carries (`Monza 1966 - Full Course`), for a track the
 * library has no year for. */
export const yearInName = (name: string): number | null => {
  const m = /\b(19\d\d|20\d\d)\b/.exec(name);
  return m ? Number(m[1]) : null;
};

/** What a layout says of itself in its `ui_track.json`. */
export interface LayoutFact {
  /** Its folder, empty for a track without layouts. */
  id: string;
  name: string;
  length_m?: number | null;
}

/** A layout name's words, a source's « Grand Prix » as a mod's « gp »
 * (`layout_gp`). By words, not by substring: « international » holds
 * « national ». */
export const layoutWords = (s: string): string[] =>
  s
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/grand[^a-z0-9]*prix/g, "gp")
    .split(/[^a-z0-9]+/)
    .filter(Boolean);

/** What the folder names of a track's layouts all start with
 * (« suzuka » of `suzukagp`, `suzukaeast`): nothing when one of them is
 * just that. */
function commonPrefix(ids: string[]): string {
  if (ids.length < 2) return "";
  let n = 0;
  while (ids.every((id) => id[n] !== undefined && id[n] === ids[0][n])) n++;
  return ids.some((id) => id.length === n) ? "" : ids[0].slice(0, n);
}

/** The layouts whose names have every word of `want`, the fewest other words
 * first (« gp » before « gp_short »), then the longest. A layout is named by
 * its folder, by its folder without what the track's layouts share, and by
 * its display name without the words they share: the track's own say nothing
 * of a layout. */
export function layoutsNamed(layouts: string[], want: string[], facts: readonly LayoutFact[] = []): string[] {
  if (!want.length) return [];
  const ids = layouts.filter((l) => l !== "");
  const prefix = commonPrefix(ids);
  const names = facts.map((f) => layoutWords(f.name));
  const shared = new Set((names[0] ?? []).filter((w) => names.every((n) => n.includes(w))));
  const extra = (id: string) => {
    const at = facts.findIndex((f) => f.id === id);
    const said = [layoutWords(id), layoutWords(id.slice(prefix.length)), (names[at] ?? []).filter((w) => !shared.has(w))];
    return Math.min(...said.filter((ws) => want.every((w) => ws.includes(w))).map((ws) => ws.length));
  };
  return ids
    .map((id) => ({ id, extra: extra(id), length: lengthOf(id, facts) }))
    .filter((l) => l.extra !== Infinity)
    .sort((a, b) => a.extra - b.extra || b.length - a.length)
    .map((l) => l.id);
}

const lengthOf = (id: string, facts: readonly LayoutFact[]) => facts.find((f) => f.id === id)?.length_m ?? 0;

/** Among `layouts`, the one a season takes when its source names none
 * (CHAMP§14.1bis): the default (`""`, returned as `null`), else the Grand
 * Prix one, else the full one, else the longest — the first when no length
 * is known. */
export function preferredLayout(layouts: string[], facts: readonly LayoutFact[] = []): string | null {
  if (layouts.length === 0 || layouts.includes("")) return null;
  return (
    layoutsNamed(layouts, ["gp"], facts)[0] ??
    layoutsNamed(layouts, ["full"], facts)[0] ??
    layouts.reduce((best, l) => (lengthOf(l, facts) > lengthOf(best, facts) ? l : best))
  );
}
