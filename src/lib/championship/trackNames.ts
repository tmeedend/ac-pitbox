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

/** Among `layouts`, the one a season takes when its source names none
 * (CHAMP§14.1bis): the default (`""`, returned as `null`), else the Grand
 * Prix one, else the full one, else the first. */
export function preferredLayout(layouts: string[]): string | null {
  if (layouts.length === 0 || layouts.includes("")) return null;
  const words = (l: string) => l.toLowerCase().split(/[^a-z0-9]+/);
  const says = (l: string, ...w: string[]) => {
    const ws = words(l);
    return (
      w.some((x) => ws.includes(x)) ||
      (ws.includes("grand") && ws.includes("prix"))
    );
  };
  return (
    layouts.find((l) => says(l, "gp", "grandprix")) ??
    layouts.find((l) => words(l).includes("full")) ??
    layouts[0]
  );
}
