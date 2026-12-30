// The picture of each session type (SESSION§1.1): the gallery's cards and the
// session block of the column. 1280 × 720 WebP files of 120 KB at most, converted
// from originals that stay out of the repository; a type without one
// is drawn as an icon (`SessionTypePicture`).
import type { SessionType } from "$lib/launch/launch";

const IMAGES = import.meta.glob<string>("$lib/assets/session-types/*.webp", { eager: true, import: "default" });

/** The URL of a type's picture, or null while it has none. */
export function sessionTypeImage(type: SessionType): string | null {
  return Object.entries(IMAGES).find(([path]) => path.endsWith(`/${type}.webp`))?.[1] ?? null;
}
