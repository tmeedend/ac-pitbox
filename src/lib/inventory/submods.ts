// Pont typé vers les commandes L6 / §8 (contenu de base + sous-éléments).
import { invoke } from "@tauri-apps/api/core";

export interface SubModRow {
  id: string;
  sub_type: "SKIN" | "SOUND" | "TRACK_SKIN" | "TRACK_MOD";
  parent_id: string;
  name: string;
  library_path: string;
  source_archive: string | null;
  is_active: boolean;
  /** Faux si fourni avec le contenu initial du mod (§8) — non supprimable individuellement. */
  removable: boolean;
  imported_at: string;
  /** Auteur, saisi par l'utilisateur : aucun fichier de mod ne le porte. */
  author: string | null;
  /** Taille sur disque, octets. Renseignée par `listSubsByType` (vue transversale), `null` ailleurs. */
  size_bytes: number | null;
  /** Nom repris à la main (REFONTE§6.1) : `skin_01` ne dit rien de ce que la
   * livrée montre. `null` tant que rien n'a été saisi — le nom affiché reste
   * alors `name`. */
  display_name_user: string | null;
  /** Note libre (REFONTE§9). */
  notes_user: string | null;
  /** `"skeleton"`: it followed its host into the showcase (ESPACE§5.4). */
  content_state: "full" | "skeleton";
}

/** Indexe le contenu de base Kunos présent dans content/ (§8.1). Renvoie le nb indexé. */
/** Réindexe le contenu de base (§8.1). `resetUserEdits` efface en plus ce
 * que l'utilisateur a saisi dessus (nom, description, tags manuels, favori) —
 * jamais le défaut, et confirmé à l'écran avant d'être envoyé (§5bis.3). */
export function indexStockContent(resetUserEdits = false): Promise<number> {
  return invoke<number>("index_stock_content", { resetUserEdits });
}

/** Sous-éléments rattachés à une entité (skins/sons d'une voiture, §8.3). */
export function listSubMods(parentId: string): Promise<SubModRow[]> {
  return invoke<SubModRow[]>("list_sub_mods", { parentId });
}

/** Tous les sous-éléments d'un type, vue transversale (§8.3). */
export function listSubsByType(subType: string): Promise<SubModRow[]> {
  return invoke<SubModRow[]>("list_subs_by_type", { subType });
}

/** Active un mod de son (bascule exclusive du sfx/, §8.3). */
export function activateSound(subId: string): Promise<void> {
  return invoke<void>("activate_sound", { subId });
}

/** Restaure le son d'origine d'une voiture (§8.3). */
export function restoreSound(parentId: string): Promise<void> {
  return invoke<void>("restore_sound", { parentId });
}

/** Reconnaît les skins de circuit fournis avec le mod (§8) — à appeler avant de les lister. */
export function syncTrackSkins(trackId: string): Promise<void> {
  return invoke<void>("sync_track_skins", { trackId });
}

/** Skins de circuit actuellement actifs (§8, plusieurs possibles). */
export function listActiveTrackSkins(trackId: string): Promise<string[]> {
  return invoke<string[]>("list_active_track_skins", { trackId });
}

export interface TrackSkinOption {
  name: string;
  image: string | null;
  active: boolean;
  /** In the showcase, without its files (ESPACE§5.4): cannot be switched on. */
  freed: boolean;
}

/** Skins de circuit avec image résolue, pour le sélecteur de la barre latérale (§8). */
export function listTrackSkinOptions(trackId: string): Promise<TrackSkinOption[]> {
  return invoke<TrackSkinOption[]>("list_track_skin_options", { trackId });
}

/** Active/désactive un skin de circuit (§8, pas exclusif). */
export function setTrackSkinActive(trackId: string, skinName: string, active: boolean): Promise<void> {
  return invoke<void>("set_track_skin_active", { trackId, skinName, active });
}

/** Supprime un sous-élément (skin/son) de l'overlay (§8.3). */
export function deleteSubMod(id: string): Promise<void> {
  return invoke<void>("delete_sub_mod", { id });
}
