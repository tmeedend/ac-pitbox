import type { SkinItem } from "./launch";

/**
 * The livery the session car will wear, by the rule of its sheet: the one
 * picked, else the one kept for the car, else the first of the list. `null`
 * for a car with none. A session without one left the game to Content Manager,
 * which sends the last livery it used itself (SESSION§1).
 */
export function drivenSkin<S extends Pick<SkinItem, "id">>(
  skins: S[],
  picked: string | null,
  preferred: string | null,
): S | null {
  return skins.find((s) => s.id === picked) ?? skins.find((s) => s.id === preferred) ?? skins[0] ?? null;
}

/** What the session car's photo is chosen from, as read from the installed
 * version; `null` while that is being read. */
export interface CarPhotos {
  skins: Pick<SkinItem, "id" | "preview">[];
  /** The mod's own picture, the one its library card falls back on. */
  mod: string | null;
}

/**
 * The session car's photo: its livery's, else the mod's. `stored`, the path
 * kept with the session pick, only stands in until the car is read: it names a
 * version folder, which an update of the mod removes (bug: an empty picture).
 */
export function sessionCarPhoto(photos: CarPhotos | null, skinId: string | null, stored: string | null): string | null {
  if (!photos) return stored;
  return photos.skins.find((s) => s.id === skinId)?.preview ?? photos.mod;
}
