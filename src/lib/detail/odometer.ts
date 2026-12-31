// The use made of a car or a track, as its sheet says it (§6, FICHE§7.1): the
// odometer, when there is one, and whether it was tried. Always shown, unlike
// the lines that vanish when they have nothing to say: "never tried" is itself
// an answer. The user's use of the mod, not a property of it, so it goes with
// its identity and not with its figures.
import { t } from "$lib/i18n/index.svelte";
import type { ModDetail } from "$lib/library/library";

export function usageLine(d: ModDetail): string {
  const parts: string[] = [];
  if (d.distance_km != null && d.distance_km > 0) {
    parts.push(`${t("detail.odometer")} ${d.distance_km.toFixed(1)} km`);
  }
  // Two sentences: the word agrees with the car or the track.
  if (d.kind === "Track") parts.push(d.tried ? t("detail.trackTriedYes") : t("detail.trackTriedNo"));
  else parts.push(d.tried ? t("detail.triedYes") : t("detail.triedNo"));
  return parts.join(" · ");
}
