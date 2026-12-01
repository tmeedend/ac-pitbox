// Corrections the mod caught up with (§6.6): the bridge to their commands,
// and how a value reads on screen. Free of the translations, so it is tested:
// the words come in (`ValueWords`), the labels are in `correctionsState`.
import { invoke } from "@tauri-apps/api/core";

/** Mirrors `override_watch::Review`. */
export interface Review {
  mod_id: string;
  kind: "Car" | "Track";
  /** The mod's name as shown. */
  name: string;
  /** `name`, `description`, `brand`, `position`, or `tech.<field>`. */
  field: string;
  /** The correction, still applied. */
  user: unknown;
  /** What the mod said when it was made; `null` for nothing. */
  was: unknown;
  /** What the mod says now; `null` for nothing. */
  now: unknown;
}

export function listCorrectionsToReview(): Promise<Review[]> {
  return invoke<Review[]>("corrections_to_review");
}

/** `keep`: keep the correction, asked again at the mod's next change;
 * otherwise the mod's value comes back. */
export function settleCorrection(modId: string, field: string, keep: boolean): Promise<void> {
  return invoke("settle_correction", { modId, field, keep });
}

export const TECH = "tech.";

/** The words a value may need, in the user's language. */
export interface ValueWords {
  nothing: string;
  yes: string;
  no: string;
  /** A code of the tech sheet as a word (`RWD` → "propulsion"). */
  choice: (field: string, code: string) => string;
}

/** Longer descriptions are cut: the fiche shows them whole. */
const MAX_TEXT = 90;

const num = (n: number, locale: string, digits: number) => n.toLocaleString(locale, { maximumFractionDigits: digits });

/** A value as the review shows it, `locale` for numbers. */
export function correctionValueText(field: string, v: unknown, locale: string, words: ValueWords): string {
  if (v === null || v === undefined) return words.nothing;
  if (field === "position" && Array.isArray(v) && v.length === 2) {
    return v.map((n) => num(Number(n), locale, 4)).join(", ");
  }
  if (typeof v === "object" && v !== null && typeof (v as { n?: unknown }).n === "number") {
    const q = v as { n: number; unit?: string };
    return `${num(q.n, locale, 2)} ${q.unit ?? ""}`.trim();
  }
  if (typeof v === "number") return num(v, locale, 2);
  if (typeof v === "boolean") return v ? words.yes : words.no;
  if (typeof v === "string") {
    if (field.startsWith(TECH)) return words.choice(field.slice(TECH.length), v);
    const plain = v.replace(/<[^>]*>/g, " ").replace(/\s+/g, " ").trim();
    return plain.length > MAX_TEXT ? `${plain.slice(0, MAX_TEXT - 1)}…` : plain;
  }
  return JSON.stringify(v);
}
