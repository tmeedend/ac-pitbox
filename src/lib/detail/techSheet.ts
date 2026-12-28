// The tech sheet of a car, as the page shows it (FICHE§7) and edits it
// (FICHE§8).
//
// The backend has already decided every value and where it comes from
// (`techsheet::effective`); what is left here is the wording: numbers in the
// user's language, the rules' codes as words, a few values run into a sentence
// per row, and the two signs of R5 — "≈" before what the tags deduced, "✎"
// after what the user corrected. No colour carries a provenance any more.
//
// Pure functions, so the page and the tests share them; the locale is a
// parameter rather than read from the i18n state for the same reason.
import { invoke } from "@tauri-apps/api/core";
import { t } from "$lib/i18n/index.svelte";

/** Where a value comes from (R2). `computed` is a ratio worked out from two
 * others, never stored. */
export type TechSource = "user" | "physics" | "ui" | "table" | "rules" | "computed";

export interface Resolved {
  value: unknown;
  source: TechSource;
}

export interface TechSheet {
  values: Record<string, Resolved>;
  /** Fields the user decided — a value, or a forced "unknown". */
  edited: string[];
  /** What the mod itself says for each edited field: where "revert" goes. */
  fallback: Record<string, Resolved>;
}

/** A number the author wrote with a unit, their `+` kept. */
export interface Quantity {
  n: number;
  unit?: string;
  plus?: boolean;
}

/** One decision of the edit mode. `value: null` is "unknown". */
export interface TechEdit {
  field: string;
  value: unknown;
  revert?: boolean;
}

export function saveTechSheet(id: string, edits: TechEdit[]): Promise<void> {
  return invoke<void>("save_tech_sheet", { id, edits });
}

// --- The fields -------------------------------------------------------------

/** The key figures, in the order of the strip, with the unit a typed value
 * is stored in (the backend's `KEY_FIGURES`). */
export const KEY_FIGURES = [
  { field: "power", unit: "bhp" },
  { field: "torque", unit: "Nm" },
  { field: "weight", unit: "kg" },
  { field: "pwratio", unit: "kg/hp" },
  { field: "topspeed", unit: "km/h" },
  { field: "acceleration", unit: "s" },
] as const;

/** The closed lists (FICHE§8): the rules' codes, which are also what the
 * library filters and sorts on. */
export const CHOICES: Record<string, readonly string[]> = {
  engine_config: ["I4", "I6", "V6", "V8", "V10", "V12", "FLAT", "ROTARY", "ELECTRIC", "HYBRID", "DIESEL"],
  aspiration: ["NA", "TURBO", "TWIN_TURBO", "SUPERCHARGED"],
  engine_pos: ["FRONT", "MID", "REAR"],
  drivetrain: ["RWD", "FWD", "AWD"],
  gearbox: ["MANUAL", "SEQUENTIAL", "SEMIAUTO", "DCT", "AUTO", "PADDLES"],
};

/** The aids, in chip order. `showAbsent`: an absence worth saying — "no ABS"
 * on a 1966 car is information, "no DRS" on a hatchback is noise (FICHE§5). */
export const AIDS = [
  { field: "aid.abs", showAbsent: true },
  { field: "aid.tc", showAbsent: true },
  { field: "aid.edl", showAbsent: false },
  { field: "aid.drs", showAbsent: false },
  { field: "aid.kers", showAbsent: false },
  { field: "aid.ers", showAbsent: false },
  { field: "aid.4ws", showAbsent: false },
  { field: "aid.active_arb", showAbsent: false },
  { field: "aid.ebb", showAbsent: false },
] as const;

export function fieldLabel(field: string): string {
  return t(`techsheet.field.${field}`);
}

/** A code of the rules as a word ("RWD" → "propulsion"), the code itself when
 * the rules produce one this list does not know. */
export function choiceLabel(field: string, code: string): string {
  const key = `techsheet.value.${field}.${code}`;
  const label = t(key);
  return label === key ? code : label;
}

// --- Numbers ----------------------------------------------------------------

export function formatNumber(n: number, locale: string, digits = 2): string {
  return n.toLocaleString(locale, { maximumFractionDigits: digits });
}

export function isQuantity(v: unknown): v is Quantity {
  return typeof v === "object" && v !== null && typeof (v as Quantity).n === "number";
}

/** A figure as the band shows it: the number, the unit in small, the author's
 * `+`. When the author wrote something else than a number, `author` is what
 * they wrote, and `num` what it starts with, if it starts with one. */
export interface Figure {
  field: string;
  source: TechSource;
  num?: string;
  unit?: string;
  author?: string;
}

/** The number a text starts with, and its unit: "263bhp/8500rpm", "<3.0s
 * 0-100". Not a sum or a range ("233-245 km/h", "0-100 | 3.9"), whose first
 * number is not the value. */
const HEAD = /^([~≈<>]?\s*\d+(?:[.,\s]\d{3})*(?:[.,]\d+)?\+?)(?!\s*[-–+]\s*\d)(?![\d.,])\s*([a-z]+(?:\/[a-z]+)?)?/i;

function readAuthor(field: string, text: string): { num?: string; unit?: string } {
  // Timed to 60 mph: not the 0-100 the field is named after.
  if (field === "acceleration" && /0\s*[-–]\s*60/.test(text)) return {};
  const m = HEAD.exec(text.trim());
  if (!m || !/[1-9]/.test(m[1])) return {};
  return { num: m[1], unit: m[2] ?? (field === "acceleration" ? "s" : undefined) };
}

export function keyFigures(sheet: TechSheet, locale: string): Figure[] {
  const out: Figure[] = [];
  for (const { field } of KEY_FIGURES) {
    const r = sheet.values[field];
    if (!r) continue;
    if (isQuantity(r.value)) {
      out.push({
        field,
        source: r.source,
        num: formatNumber(r.value.n, locale) + (r.value.plus ? "+" : ""),
        unit: r.value.unit,
      });
    } else if (typeof r.value === "string") {
      out.push({ field, source: r.source, author: r.value, ...readAuthor(field, r.value) });
    }
  }
  return out;
}

/** The figures of the Performance group: the three one looks for first, then
 * the others, smaller. Unknown ones are left out (R4). */
export function performance(sheet: TechSheet, locale: string): { main: Figure[]; more: Figure[] } {
  const figures = keyFigures(sheet, locale);
  const main = ["power", "torque", "weight"];
  const range = sheet.values.range;
  return {
    main: figures.filter((f) => main.includes(f.field)),
    more: [
      ...figures.filter((f) => !main.includes(f.field)),
      ...(typeof range?.value === "number"
        ? [{ field: "range", source: range.source, num: formatNumber(range.value, locale, 0), unit: "km" }]
        : []),
    ],
  };
}

// --- Mechanics: a line per piece of information ----------------------------------

/** A value in words, with its own provenance. */
export interface Part {
  text: string;
  source: TechSource;
}

export interface MechanicsRow {
  key: "engine_config" | "aspiration" | "gearbox" | "fuel_tank";
  /** Key of `pictograms.ts`; a value it does not know has none. */
  picto: string;
  label: Part;
  figure: Part | null;
}

/** The lines beside the chassis, empty ones left out (R4). The rev limit goes
 * with the first thing known of the engine. */
export function mechanicsRows(sheet: TechSheet, locale: string): MechanicsRow[] {
  const v = sheet.values;
  const number = (f: string, text: (n: number) => string): Part | null =>
    typeof v[f]?.value === "number" ? { text: text(v[f].value as number), source: v[f].source } : null;
  const choice = (f: MechanicsRow["key"], figure: Part | null): MechanicsRow | null => {
    const code = v[f]?.value;
    if (typeof code !== "string") return null;
    return { key: f, picto: `${f}.${code}`, label: { text: choiceLabel(f, code), source: v[f].source }, figure };
  };
  const named = (key: MechanicsRow["key"], field: string, figure: Part | null): MechanicsRow | null =>
    figure && { key, picto: key, label: { text: fieldLabel(field), source: "ui" }, figure };

  const rpm = number("rpm_limit", (n) => t("techsheet.rpm", { n: formatNumber(n, locale, 0) }));
  const gears = number("gears", (n) => (n === 1 ? t("techsheet.gearsOne") : t("techsheet.gears", { count: n })));
  const config = choice("engine_config", rpm);
  return [
    config,
    choice("aspiration", config ? null : rpm) ?? (config ? null : named("aspiration", "rpm_limit", rpm)),
    choice("gearbox", gears) ?? named("gearbox", "gearbox", gears),
    named("fuel_tank", "fuel_tank", number("fuel_tank", (n) => `${formatNumber(n, locale, 0)} L`)),
  ].filter((r): r is MechanicsRow => r !== null);
}

// --- Electronics -------------------------------------------------------------

export interface Chip {
  field: string;
  present: boolean;
  source: TechSource;
  /** "MGU-K + MGU-H" on an ERS that has both. */
  sub?: string;
}

/** An aid in words: its name, or its absence ("No ABS"). */
export function aidLabel(chip: Pick<Chip, "field" | "present">): string {
  return chip.present ? fieldLabel(chip.field) : t(`techsheet.without.${chip.field.slice("aid.".length)}`);
}

/** Present aids, and the absences worth saying; unknown ones are no chip. */
export function aidChips(sheet: TechSheet): Chip[] {
  const out: Chip[] = [];
  for (const { field, showAbsent } of AIDS) {
    const r = sheet.values[field];
    if (typeof r?.value !== "boolean") continue;
    if (!r.value && !showAbsent) continue;
    const chip: Chip = { field, present: r.value, source: r.source };
    if (field === "aid.ers" && r.value && sheet.values["aid.ers_heat"]?.value === true) {
      chip.sub = "MGU-K + MGU-H";
    }
    out.push(chip);
  }
  return out;
}

// --- Provenance (R5) ------------------------------------------------------------

/** The sign before a value: deduced from the tags. */
export const isDerived = (s: TechSource) => s === "rules";
/** The sign after a value: corrected by the user. */
export const isEdited = (s: TechSource) => s === "user";

// --- The edit mode ---------------------------------------------------------------

/** Every field the edit mode offers, by kind — mirrors the backend's checks. */
export const NUMBER_FIELDS = ["rpm_limit", "gears", "fuel_tank", "range", "year"] as const;

const isKeyFigure = (field: string) => KEY_FIGURES.some((k) => k.field === field);

/** What a field's input starts from: the number of a quantity, a plain
 * number, a code. A key figure the author wrote as text is no starting value
 * — the input stays empty, the text shown beside it. */
export function draftOf(field: string, r: Resolved | undefined): string {
  if (!r) return "";
  if (isQuantity(r.value)) return String(r.value.n);
  if (typeof r.value === "number") return String(r.value);
  if (typeof r.value === "string" && !isKeyFigure(field)) return r.value;
  return "";
}

/** A typed number, or `null` for an empty input, or `undefined` when it does
 * not read as a positive number. Decimal comma accepted. */
export function parseInput(raw: string): number | null | undefined {
  const s = raw.trim().replace(",", ".");
  if (!s) return null;
  const n = Number(s);
  return Number.isFinite(n) && n > 0 ? n : undefined;
}

/** The three states of an aid in edit mode, in click order (FICHE§8). */
export type AidState = true | false | null;
export function nextAidState(s: AidState): AidState {
  return s === true ? false : s === false ? null : true;
}

// --- The report of a reading (FICHE§9.3) -------------------------------------

export interface FieldChanges {
  gained: number;
  changed: number;
  lost: number;
}

export interface TechSheetReport {
  cars: number;
  /** Per spec column: `drivetrain`, `aspiration`, `gearbox`, `engine_config`,
   * `engine_pos`. Only the columns that moved. */
  fields: Record<string, FieldChanges>;
}

/** The library column each field is shown under — the report speaks of the
 * columns, which is where the change is seen. */
export const COLUMN_LABEL: Record<string, string> = {
  drivetrain: "columns.drivetrain",
  aspiration: "columns.aspiration",
  gearbox: "columns.gearbox",
  engine_config: "columns.engineConfig",
  engine_pos: "columns.enginePos",
};

/** One line per column that moved, its non-zero counts only, in the order
 * of the library's columns. */
export function reportLines(r: TechSheetReport): { field: string; counts: [keyof FieldChanges, number][] }[] {
  return Object.keys(COLUMN_LABEL)
    .filter((f) => r.fields[f])
    .map((f) => ({
      field: f,
      counts: (["gained", "changed", "lost"] as const)
        .map((k) => [k, r.fields[f][k]] as [keyof FieldChanges, number])
        .filter(([, n]) => n > 0),
    }));
}
