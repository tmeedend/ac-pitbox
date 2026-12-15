// « Why this class? » on a car's sheet (LOT-nettoyage-regles §6): the proof
// that decided, in a line. Pure, for Vitest; the backend gives the proof
// (`get_class_why`), the guards are said as the Classes tab says them.
import { guardsText, type ClassProof, type Translate } from "$lib/workshop/classCatalog";

/** `pitbox_catalog::classes::Why`. */
export interface ClassWhy {
  kind: "kunos" | "tag" | "file_class" | "name_word" | "deduced";
  value: string;
  proof?: ClassProof;
}

/** What the line needs of the sheet. */
export interface ClassWhyInput {
  /** The user filed the car under this class. */
  forced: boolean;
  /** The car's class, none when no proof gives it one. */
  classId: string | null;
  why: ClassWhy | null;
}

/**
 * The line under the class, or `null` when it cannot be told yet (the proof is
 * still being read).
 */
export function whyLine(
  input: ClassWhyInput,
  t: Translate,
  names: { family: (id: string) => string; cls: (id: string) => string },
): string | null {
  if (input.forced) return t("classWhy.forced");
  if (!input.classId) return t("classWhy.none");
  const { why } = input;
  if (!why) return null;
  const guards = why.proof ? guardsText(why.proof, t, names) : "";
  const suffix = guards ? ` (${guards})` : "";
  switch (why.kind) {
    case "kunos":
      return t("classWhy.kunos");
    case "deduced":
      return t("classWhy.deduced");
    case "tag":
      return t("classWhy.tag", { tag: why.value, guards: suffix });
    case "file_class":
      return t("classWhy.file", { value: why.value });
    case "name_word":
      return t("classWhy.name", { word: why.value, guards: suffix });
  }
}
