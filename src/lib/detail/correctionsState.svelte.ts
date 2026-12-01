// The corrections to review of the whole library (§6.6), read once and kept
// here: the notification, the fiche and the library's State filter all show
// them. Read again on every library change (an update, a reimport, a rule
// change) and after a correction is settled.
import { errorText } from "$lib/errors";
import { bumpLibraryVersion } from "$lib/library/libraryVersion.svelte";
import { i18n, t } from "$lib/i18n/index.svelte";
import { choiceLabel, fieldLabel } from "$lib/detail/techSheet";
import { correctionValueText, listCorrectionsToReview, settleCorrection, TECH, type Review } from "./corrections";

export const corrections = $state<{ list: Review[] }>({ list: [] });

let reading = 0;

/** A READ that may fail quietly: the list then stays as it was. */
export async function refreshCorrections(): Promise<void> {
  const ticket = ++reading;
  try {
    const list = await listCorrectionsToReview();
    if (ticket === reading) corrections.list = list;
  } catch (e) {
    console.warn("corrections to review not read", e);
  }
}

export function correctionsOf(modId: string): Review[] {
  return corrections.list.filter((r) => r.mod_id === modId);
}

export function hasCorrectionsToReview(modId: string): boolean {
  return corrections.list.some((r) => r.mod_id === modId);
}

/** A WRITE: never silent (golden rule 6's corollary). Returns the error text,
 * or `null` once settled. */
export async function settle(r: Review, keep: boolean): Promise<string | null> {
  try {
    await settleCorrection(r.mod_id, r.field, keep);
  } catch (e) {
    console.error("settle_correction", e);
    return errorText(e);
  }
  // The fiche and the library show the value now in force; their reload
  // also reads the list again (`CorrectionsToast`).
  bumpLibraryVersion();
  return null;
}

const OWN_FIELDS = ["name", "description", "brand", "position"];

export function correctionFieldLabel(field: string): string {
  if (field.startsWith(TECH)) return fieldLabel(field.slice(TECH.length));
  return OWN_FIELDS.includes(field) ? t(`corrections.field.${field}`) : field;
}

export function correctionValue(field: string, v: unknown): string {
  return correctionValueText(field, v, i18n.locale, {
    nothing: t("corrections.nothing"),
    yes: t("corrections.yes"),
    no: t("corrections.no"),
    choice: choiceLabel,
  });
}
