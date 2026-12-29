// The class catalogue as the Classes tab of Classement reads it (SPEC-classes.md
// 6.1): each class with its proofs said in plain words. Pure, for Vitest -
// the translations come in as a function.

/** One proof and its guards (`pitbox_catalog::classes::Proof`). */
export interface ClassProof {
  alias: string;
  since?: number;
  until?: number;
  type?: "race" | "street";
  min_bhp?: number;
  below_bhp?: number;
  with_family?: string;
  unless_family?: string;
  unless_class?: string;
  unless_name?: string;
}

export interface CatalogClass {
  id: string;
  family: string;
  period?: { from: number; to?: number };
  tags?: ClassProof[];
  name_words?: ClassProof[];
  tags_of_family?: string;
  car_ids?: string[];
  file_class?: string[];
}

export interface ClassCatalog {
  classes: CatalogClass[];
}

export type Translate = (key: string, params?: Record<string, string | number>) => string;

/** « 1966–1981 », « 1950→ », or nothing for a class with no real-world period. */
export function periodText(c: CatalogClass): string {
  if (!c.period) return "";
  return c.period.to == null ? `${c.period.from}→` : `${c.period.from}–${c.period.to}`;
}

/** What narrows a proof, in words: « race car, from 2011 ». */
export function guardsText(
  p: ClassProof,
  t: Translate,
  names: { family: (id: string) => string; cls: (id: string) => string },
): string {
  const out: string[] = [];
  if (p.type) out.push(t(`carType.${p.type}`).toLowerCase());
  if (p.since != null) out.push(t("classTab.since", { year: p.since }));
  if (p.until != null) out.push(t("classTab.until", { year: p.until }));
  if (p.min_bhp != null) out.push(t("classTab.minBhp", { bhp: p.min_bhp }));
  if (p.below_bhp != null) out.push(t("classTab.belowBhp", { bhp: p.below_bhp }));
  if (p.with_family) out.push(t("classTab.withFamily", { family: names.family(p.with_family) }));
  if (p.unless_family) out.push(t("classTab.unlessFamily", { family: names.family(p.unless_family) }));
  if (p.unless_class) out.push(t("classTab.unlessClass", { name: names.cls(p.unless_class) }));
  if (p.unless_name) out.push(t("classTab.unlessName", { word: p.unless_name }));
  return out.join(", ");
}

/**
 * The proofs of a class, one line per kind and per set of guards:
 * « Tags: gt3, gt3 cup (race car, from 2006) ». The order is the engine's:
 * Kunos cars, tags, class of the file, words of the name.
 */
export function proofLines(
  c: CatalogClass,
  t: Translate,
  names: { family: (id: string) => string; cls: (id: string) => string },
): string[] {
  const lines: string[] = [];
  if (c.car_ids?.length) lines.push(t("classTab.proofKunos", { ids: c.car_ids.join(", ") }));
  const grouped = (key: string, proofs: ClassProof[] | undefined) => {
    const byGuard = new Map<string, string[]>();
    for (const p of proofs ?? []) {
      const guard = guardsText(p, t, names);
      byGuard.set(guard, [...(byGuard.get(guard) ?? []), p.alias]);
    }
    for (const [guard, aliases] of byGuard) {
      lines.push(t(key, { list: aliases.join(", "), guards: guard ? ` (${guard})` : "" }));
    }
  };
  grouped("classTab.proofTags", c.tags);
  if (c.tags_of_family) lines.push(t("classTab.proofFamily", { family: names.family(c.tags_of_family) }));
  if (c.file_class?.length) lines.push(t("classTab.proofFile", { list: c.file_class.join(", ") }));
  grouped("classTab.proofWords", c.name_words);
  return lines;
}

/** The classes by family, families in the order the catalogue first meets them. */
export function byFamily(classes: CatalogClass[]): { family: string; classes: CatalogClass[] }[] {
  const out = new Map<string, CatalogClass[]>();
  for (const c of classes) out.set(c.family, [...(out.get(c.family) ?? []), c]);
  return [...out].map(([family, list]) => ({ family, classes: list }));
}
