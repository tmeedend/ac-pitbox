// Pont typé vers les commandes L1 (bibliothèque & import).
import { invoke, convertFileSrc } from "@tauri-apps/api/core";
import { bumpLibraryVersion } from "./libraryVersion.svelte";
import type { PendingAction } from "$lib/workshop/pending";
import type { TechSheet } from "$lib/detail/techSheet";
import type { LayoutFact } from "$lib/championship/trackNames";

export type ModKind = "Car" | "Track";

/** Ce à quoi une couche se rattache (§4.4) : un mod, ou une app — qui vit dans
 * une autre table, avec sa propre clé. */
export type LayerHostKind = ModKind | "App";

export interface ModCard {
  id_interne: string;
  kind: ModKind;
  brand: string | null;
  /** Nom EFFECTIF (§5bis.3) : déjà celui saisi par l'utilisateur s'il en a
   * saisi un, sinon celui du `ui_*.json`. Rien à arbitrer côté écran. */
  display_name: string | null;
  /** Nom saisi par l'utilisateur, `null` si aucun. Ne sert qu'à SAVOIR qu'il y
   * a une surcharge (pré-remplir le champ d'édition, proposer d'y renoncer) —
   * jamais à l'affichage, `display_name` le porte déjà. */
  display_name_user: string | null;
  /** Description written by the user, `null` if none. Same role: `description`
   * already holds it. The one on screen depends on the language
   * (`shownDescription`). */
  description_user: string | null;
  /** Nom annoncé par le fichier du mod, que `display_name` masque dès qu'une
   * surcharge existe — à montrer à qui hésite à y renoncer. */
  display_name_file: string | null;
  /** Brand the user filed the car under by hand, `null` if none. `brand` is
   * already it: this only says the brand is a decision, and `brand_auto` where
   * going back lands. */
  brand_user: string | null;
  /** Brand computed from the mod's files and the rules, which `brand` hides
   * once a decision exists. */
  brand_auto: string | null;
  /** Year as the mod's own files give it, which `year` hides once corrected. */
  year_file: number | null;
  /** The year is a decision of the user's (a forced "unknown" included). */
  year_edited: boolean;
  /** What the rules computed for the category, which `category` hides once the
   * user's decision is laid on it (REGLES§3 level 4). */
  category_auto: string | null;
  /** The same for a track's categories. */
  categories_auto: string[];
  /** A track: the categories the user added to the computed list. */
  categories_added: string[];
  /** A track: the computed categories the user took off. */
  categories_removed: string[];
  /** Where the category comes from: `"manual"` once decided by the user. */
  category_source: "rules" | "manual";
  /** A car: its class of the catalogue (SPEC-classes.md section 6) - the one
   * the user filed it under, else the computed one. */
  class_id: string | null;
  /** A car: the class the user filed it under (`class_id` already is it). */
  class_forced: string | null;
  /** The class the catalogue computed, before the user's decision. */
  class_auto: string | null;
  /** The family the class adds to those of the car's tags (never Classic). */
  class_family: string | null;
  /** The class is a guess from power and weight, not yet confirmed
   * (SPEC-classes.md section 6, step 4): shown "to confirm", and no class to
   * pick opponents by. */
  class_deduced: boolean;
  /** A track: `international`, `national` or `club`, from its largest layout
   * (SPEC-classes.md 10.2); `null` for a stage, a road or a car. */
  track_level: string | null;
  year: number | null;
  car_class: string | null;
  category: string | null;
  /** Catégories de circuit (§5), multi-valué, ordonnées par priorité.
   * Vide pour une voiture (qui utilise `category`). */
  categories: string[];
  country: string | null;
  is_favorite: boolean;
  active_version_id: string | null;
  version_count: number;
  /** `null` pour le contenu de base (§4, `is_stock`) : pas de vraie date d'ajout disponible. */
  created_at: string | null;
  tags_from_mod: string[];
  tags_from_rule: string[];
  tags_manual: string[];
  drivetrain: string | null;
  engine_pos: string | null;
  aspiration: string | null;
  engine_config: string | null;
  gearbox: string | null;
  /** Pack d'origine commun aux mods d'une même archive multi-voitures (§4.4). */
  source_pack: string | null;
  /** URL d'origine (rempli plus tard par l'extension, §4.4). */
  source_url: string | null;
  /** Auteur de la version active (colonne §7.4). */
  author: string | null;
  /** Label de version de la version active (colonne §7.4). */
  active_version_label: string | null;
  /** Date de dernière mise à jour (import de la version la plus récente, §7.1). */
  updated_at: string | null;
  /** Layouts de la version active (colonne circuits §7.4). */
  layouts: string[];
  /** What those layouts say of themselves, read apart (`trackLayouts`) by the
   * championship wizard only: the list itself opens no layout file. */
  layout_facts?: LayoutFact[];
  /** Extensions CSP de la version active (colonne circuits §7.4). */
  csp_features: string[];
  /** Indexé depuis `content/` : contenu de base Kunos **ou** mod installé hors
   * Pit Box — lecture seule, non désactivable (§8.1). `is_unmanaged`
   * distingue les deux ; ne jamais présenter un `is_stock` seul comme du
   * contenu de jeu. */
  is_stock: boolean;
  /** Mod installé hors Pit Box, trouvé dans `content/` à l'indexation
   * (§8.2) : l'app n'y touche pas — pour le gérer, l'utilisateur retire
   * lui-même le dossier du jeu et importe le mod. */
  is_unmanaged: boolean;
  /** Date de publication estimée (dates de fichiers à l'import), remplaçable par L7 (§7.1). */
  published_at: string | null;
  /** Taille sur disque cumulée de toutes les versions, octets (§10). `null`
   * tant qu'aucune n'a été calculée (mod importé avant cette fonctionnalité). */
  size_bytes: number | null;
  preview: string | null;
  /** Tracé du circuit à superposer à la photo (circuits, §6.1). */
  outline: string | null;
  active: boolean;
  /** Distance parcourue (km) d'après CM, si connue (§6). */
  distance_km: number | null;
  /** « Déjà essayé » : lancé par l'app OU km CM > 0 (§6). */
  tried: boolean;
  /** Poids natif (voitures), lu à la volée dans ui_car.json (§6). */
  weight: string | null;
  /** Puissance native (voitures), lue dans la même fiche que le poids. Les
   * deux ensemble donnent le rapport kg/bhp du filtre `Performance` (CIBLE§3.4) —
   * porté par la carte pour que le calcul reste côté front, comme
   * `description` et `notes_user`. Texte brut de l'auteur, jamais nettoyé :
   * `carSpecs.ts` décide seul de ce qui est lisible. */
  bhp: string | null;
  /** Effective description (§6.1): the user's own text when they wrote one,
   * the `ui_*.json` one otherwise - already arbitrated Rust-side. Carried by
   * the card so the description filter runs client-side, with no backend
   * round-trip per keystroke. */
  description: string | null;
  /** The mod's own description by language, `null` for the one it already is
   * in (§5bis.3). Absent when there is none, or under a text of the user's. */
  translations?: Record<string, string | null>;
  /** `translations` are Pit Box's own texts of a Kunos track, which the game
   * only gives a place name (§5bis.3). Absent when false. */
  described_by_pitbox?: boolean;
  /** Badge/logo de la marque (ui/badge.png, voitures), à la place des initiales. */
  badge: string | null;
  /** Note libre (REFONTE§9), `null` quand il n'y en a pas. Portée par la carte
   * pour que le filtre « a une note » et la recherche restent côté front, sans
   * aller-retour backend à chaque frappe — même raison que `description`. */
  notes_user: string | null;
  /** Mod cassé (fichiers de la version active manquants/invalides, §6.4) —
   * même détection que l'écran Maintenance, signalée ici sur la carte. */
  broken: boolean;
  /** In the showcase (ESPACE§4.1): its heavy files are gone, `preview` is the
   * image frozen when they went. */
  showcase: boolean;
  /** Where the five spec fields come from when it is worth a sign (FICHE R5):
   * `"rules"` deduced from the tags, `"user"` corrected by hand. Absent: read
   * in the mod's own files. */
  tech_marks: Record<string, "rules" | "user">;
}

export interface VersionRow {
  id: string;
  mod_id: string;
  version_label: string | null;
  author: string | null;
  imported_at: string;
  library_path: string;
  source_archive: string | null;
  content_signature: string | null;
  csp_features: string[];
  skins: string[];
  layouts: string[];
  tags_from_mod: string[];
  /** Date de publication estimée depuis les dates de fichiers (§7.1). */
  published_at: string | null;
  /** Taille sur disque de cette version, octets (§10). */
  size_bytes: number | null;
  /** Archive/dossier source conservé en bibliothèque (§10/§11), si le réglage
   * était activé à l'import. `null` = non conservé, pas de réinstallation possible. */
  kept_archive_path: string | null;
  /** `"skeleton"`: in the showcase (ESPACE§4.1), its heavy files are gone. */
  content_state: "full" | "skeleton";
  freed_at: string | null;
  freed_bytes: number | null;
  /** Where the archive came from (ESPACE§8.2), when Windows kept it. */
  source_site: string | null;
  source_file_name: string | null;
}

export interface HistoryRow {
  timestamp: string;
  event: string;
  details: string;
}

export interface NativeSpecs {
  bhp: string | null;
  torque: string | null;
  weight: string | null;
  topspeed: string | null;
  acceleration: string | null;
  pwratio: string | null;
  range: string | null;
  description: string | null;
  country: string | null;
  author: string | null;
  year: number | null;
  power_curve: [number, number][];
  torque_curve: [number, number][];
}

export interface LayoutItem {
  id: string;
  name: string;
  length: string | null;
  /** How many cars the layout can start (`pitboxes`). */
  pit_boxes: number | null;
  preview: string | null;
  outline: string | null;
}

export interface TrackDetail {
  description: string | null;
  layouts: LayoutItem[];
}

export interface ModDetail extends ModCard {
  versions: VersionRow[];
  history: HistoryRow[];
  specs: NativeSpecs | null;
  /** The tech sheet as shown (FICHE§6.3), cars only. */
  tech: TechSheet | null;
  track: TrackDetail | null;
  /** Nom du DLC Kunos d'origine (contenu de base uniquement) — `null` pour le
   * jeu de base ou un mod importé. */
  stock_pack: string | null;
}

export interface FuzzyConflict {
  existing_id: string;
  existing_name: string | null;
}

export interface ImportedMod {
  id_interne: string;
  kind: ModKind;
  display_name: string | null;
  /** EXTENSION : rangé comme couche à part (§4.4). AMBIGUOUS : rien écrit, à
   * trancher par l'utilisateur (mise à jour ou extension). PARKED : fragment
   * rangé sous un hôte absent, en attente de lui (§4.3bis). HOST_MISSING /
   * HOST_UNKNOWN : rien écrit, fragment dont l'hôte manque ou reste inconnu. */
  outcome:
    | "IMPORT"
    | "UPDATE_REPLACE"
    | "DUPLICATE"
    | "EXTENSION"
    | "AMBIGUOUS"
    | "UNMANAGED"
    | "PARKED"
    | "HOST_MISSING"
    | "HOST_UNKNOWN"
    | "REHYDRATED"
    | "LAYER_REHYDRATED"
    | "LAYER_REPLACE"
    // The layer is already there, file for file (§4.3).
    | "LAYER_DUPLICATE"
    // Nothing written: it looks like a layer already there, see `twin`.
    | "LAYER_TWIN";
  version_label: string | null;
  conflict: FuzzyConflict | null;
  /** Décompte de comparaison (§4.4), présent pour EXTENSION/AMBIGUOUS. */
  added_count?: number;
  overwritten_count?: number;
  existing_total?: number;
  /** Fichiers annexes redirigés vers le dossier ressources du mod (§4.5.2). */
  resources_extracted: number;
  /** Dossier entrant sans géométrie : une couche déguisée en mod (§4.3bis). */
  fragment?: boolean;
  /** Nom du dossier entrant quand il diffère de `id_interne` — pour un fragment
   * rattaché, `id_interne` désigne l'hôte, celui-ci ce qui a été rangé. */
  source_name?: string;
  /** Hôte visé par un fragment, quand il a pu être nommé (§4.3bis). */
  host_id?: string;
  /** REHYDRATED: files the showcase manifest expected and the archive did
   * not bring back (ESPACE§7.4). Absent when none. */
  missing_files?: number;
  /** UPDATE_REPLACE of a car whose sound mod was on (§8.3): the mod came off
   * the version left, the update plays its own sound. Absent otherwise. */
  sound_off?: SoundOff;
  /** What an `ImportDecision` about this one is keyed by: `id_interne` names
   * the host once a layer is attached. */
  decision_key?: string;
  /** LAYER_TWIN: the layer it may be an update of. EXTENSION: the one it was
   * laid beside, nobody being there to ask (bulk import). */
  twin?: LikelyTwin;
  /** EXTENSION, PARKED: the new layer, and whether its author ships it as an
   * option: filed, left off until the report's answer (PITBOX§6.2). */
  layer_id?: string;
  optional?: boolean;
}

/** A layer of the same host that shares its archive name or its files (§4.3). */
export interface LikelyTwin {
  layer_id: string;
  name: string;
  imported_at: string;
  shared: number;
  total: number;
}

/** A sound mod taken off its car because the car changed version (§8.3). */
export interface SoundOff {
  sub_id: string;
  name: string;
}

/** Décision de reprise pour un import ambigu (§4.4) ou un fragment (§4.3bis). */
export interface ImportDecision {
  id: string;
  decision: "update" | "extension" | "park" | "standalone" | "layer_add" | `layer_replace:${string}`;
}

/** Couche/extension rattachée à une base (§4.4). */
export interface LayerRow {
  id: string;
  parent_id: string;
  parent_kind: ModKind;
  name: string;
  library_path: string;
  source_archive: string | null;
  added_count: number;
  overwritten_count: number;
  /** Appliquée à la composition en jeu (§4.4). */
  is_active: boolean;
  /** Ordre de priorité : la plus haute gagne à la superposition. */
  priority: number;
  imported_at: string;
  /** Nom repris à la main (REFONTE§8.3) : le nom dérivé de l'archive est
   * faillible par construction, donc corrigeable. `null` tant que rien n'a été
   * saisi — c'est alors `layerDisplayName` qui décide de l'affichage. */
  display_name_user: string | null;
  /** Note libre (REFONTE§9). */
  notes_user: string | null;
  /** `"skeleton"`: it followed its host into the showcase (ESPACE§5.4) — row
   * kept, files gone, never composed until its archive is imported again. */
  content_state: "full" | "skeleton";
}

/** Sous-élément rattaché (skin/son) routé à l'import (§8.3). */
export interface SubImported {
  sub_type: "SKIN" | "TRACK_SKIN" | "SOUND";
  parent_id: string;
  name: string;
  projected: boolean;
  warning: string | null;
  /** Fichiers annexes redirigés vers le dossier ressources (§4.5.2). */
  resources_extracted: number;
  /** La voiture/le circuit visé est-il dans la bibliothèque ? Faux = rangé sous
   * l'id visé, mais rien n'est posé dans le jeu tant que l'hôte manque (§4.3bis). */
  parent_known: boolean;
  /** Rien n'a été rangé : l'hôte manque et l'utilisateur n'a pas encore tranché
   * (§4.3bis). Même question, et même réponse, que pour une couche sans sa base. */
  awaiting_decision?: boolean;
  /** Its `pitbox.json` recognised one already here (PITBOX§6.2). */
  change: "added" | "updated" | "already_here";
}

/** Une couche rangée sur une app pendant cet import (§8.4). */
export interface AppLayerImported {
  app_id: string;
  name: string;
  files: number;
  /** L'app est-elle en bibliothèque ? Faux = la couche attend (§4.3bis). */
  host_known: boolean;
  /** Remplace le script principal de l'app : autorisé, mais signalé. */
  replaces_main_script: boolean;
}

/** App Python importée (§8.4). */
export interface AppImported {
  name: string;
  resources_extracted: number;
  /** It was without its files and got them back (ESPACE§5.6). */
  rehydrated: boolean;
  /** An update (§8.4): the files the app wrote, carried into the new copy. */
  settings_kept: string[];
  /** An update of an app imported before its files were fingerprinted: the
   * previous copy's files the new one replaced. */
  settings_replaced: string[];
  /** Edited files the update ships again: the user's stay, a pending
   * question offers the update's. */
  settings_asked: string[];
  /** Where the previous copy went: the recycle bin (`true`), deleted
   * (`false`), or there was none (`null`). */
  previous_recycled: boolean | null;
}

/** Mod « autre » importé — type non reconnu, jamais perdu (§7.3). */
export interface OtherImported {
  id: string;
  resources_extracted: number;
  /** Zones du jeu touchées (§7.3) — ce qui permet au rapport de dire
   * « 2 pilotes » plutôt que « 2 éléments ». */
  categories?: string[];
  /** Composant optionnel (§4.6bis) : livré dans une archive à part **et**
   * modifiant le jeu de base. Importé, mais laissé inactif — à l'utilisateur
   * de trancher. */
  optional?: boolean;
  /** Nombre de fichiers du jeu de base qu'il remplacerait. */
  game_files_replaced?: number;
  /** It was without its files and got them back (ESPACE§5.6). */
  rehydrated: boolean;
  /** Its `pitbox.json` recognised one already here (PITBOX§6.2). */
  updated: boolean;
  already_here: boolean;
}

export interface ArchiveResult {
  archive: string;
  mods: ImportedMod[];
  error: string | null;
  subs: SubImported[];
  apps: AppImported[];
  others: OtherImported[];
  /** Couches posées sur une app (§8.4) : ce qui va DANS une app, à part
   * des ajouts au jeu, qui vont à côté. */
  app_layers?: AppLayerImported[];
  /** Fichiers livrés à côté du mod et rattachés à lui (§4.5.3). */
  extras?: number;
  /** Dossiers que l'auteur propose et dont le sort revient à l'utilisateur
   * (§4.6ter). La liste elle-même se lit en base (`listPendingFolders`) — ce
   * compte sert au résumé de fin de lot. */
  pending?: number;
  /** Proposed folders given the answer given at a previous import (§4.6ter),
   * not counted in `pending`. */
  reapplied?: ReappliedFolder[];
}

/** Mirrors `pending::Reapplied`. */
export interface ReappliedFolder {
  owner_id: string;
  name: string;
  action: PendingAction;
}

/** Miroir de `import_progress::Progress` (§4.2bis) — les deux changent ensemble. */
export interface ImportProgress {
  /** Rang de l'item en cours de rangement, 1-basé. 0 pendant le pesage du lot. */
  item_index: number;
  item_count: number;
  /** Lot entier, dans [0,1], pondéré en secondes estimées. */
  overall_ratio: number;
  /** Item courant, dans [0,1]. */
  item_ratio: number;
  /** Secondes restantes estimées, `null` tant que le lot n'en dit rien. */
  eta_secs: number | null;
  archive: string;
  /** "queued" : posé côté frontend dès le drop/la sélection, avant même le
   * premier événement backend — retour immédiat le temps que la commande
   * (async, §4.2) démarre réellement le traitement. */
  phase: "queued" | "sizing" | "extract" | "scan" | "filing" | "done" | "cancelled";
  /** Rang du mod dans l'item courant, quand il en contient plusieurs. */
  sub_current: number;
  sub_total: number;
  label: string;
}

/** Demande l'arrêt du lot d'import en cours (§4.2bis). */
export function cancelImport(): Promise<void> {
  return invoke<void>("cancel_import");
}

/** Tri d'un glisser-déposer : archives d'un côté, dossiers de l'autre (§4.2).
 * Seul le backend peut le faire — un chemin sans extension peut être un
 * dossier de mod comme un fichier quelconque. */
export interface DroppedPaths {
  archives: string[];
  folders: string[];
  lists: string[];
  /** `.pitbox` files (PITBOX§7). */
  pitboxes: string[];
}

export function splitDroppedPaths(paths: string[]): Promise<DroppedPaths> {
  return invoke<DroppedPaths>("split_dropped_paths", { paths });
}

export function importArchives(
  paths: string[],
  decisions: ImportDecision[] = [],
): Promise<ArchiveResult[]> {
  return invoke<ArchiveResult[]>("import_archives", { paths, decisions });
}

/** Import de dossiers déjà décompressés (§4.2). copy=true préserve la source. */
export function importFolders(
  paths: string[],
  copy: boolean,
  decisions: ImportDecision[] = [],
): Promise<ArchiveResult[]> {
  return invoke<ArchiveResult[]>("import_folders", { paths, copy, decisions });
}

/** Couches/extensions rattachées à une base (§4.4). */
/** Couches d'un hôte (§4.4). `kind` sépare les espaces de noms : une app vit
 * dans une autre table qu'un mod, donc rien n'empêche un circuit et une app de
 * porter le même id — sans lui, les couches de l'un remonteraient sur l'autre. */
export function listLayers(parentId: string, kind: LayerHostKind): Promise<LayerRow[]> {
  return invoke<LayerRow[]>("list_layers", { parentId, kind });
}

/** Toutes les couches d'un type (vue transversale add-ons, §4.4). */
export function listLayersByKind(kind: ModKind): Promise<LayerRow[]> {
  return invoke<LayerRow[]>("list_layers_by_kind", { kind });
}

/** Supprime une couche/extension (fichiers + overlay + recompose, §4.4). */
export function deleteLayer(id: string): Promise<void> {
  return invoke<void>("delete_layer", { id });
}

/** Active/désactive une couche puis recompose le contenu en jeu (§4.4). */
export function setLayerActive(id: string, active: boolean): Promise<void> {
  return invoke<void>("set_layer_active", { id, active });
}

/** Réordonne une couche (up = plus prioritaire) puis recompose (§4.4). */
export function reorderLayer(id: string, direction: "up" | "down"): Promise<void> {
  return invoke<void>("reorder_layer", { id, direction });
}

/** Un fichier apporté par une couche (§4.4). */
export interface LayerFile {
  /** Chemin relatif au dossier de l'hôte : où le fichier atterrit une fois composé. */
  rel_path: string;
  size_bytes: number;
  /** Le chemin existe déjà dans la base : la couche le remplace au lieu d'ajouter. */
  overwrites: boolean;
}

/** Fichiers apportés par une couche, avec ce que chacun fait à la base (§4.4). */
export function listLayerFiles(id: string): Promise<LayerFile[]> {
  return invoke<LayerFile[]>("list_layer_files", { id });
}

/** Ouvre le dossier d'une couche dans l'explorateur (§4.4). */
/** Un tracé apporté par une couche active (REFONTE§7.7). */
export interface LayoutOrigin {
  layout: string;
  layer_id: string;
  layer_name: string;
}

/** Tracés qu'une couche ajoute au circuit — ceux que la base ne connaît pas. */
export function layerLayoutOrigins(parentId: string, kind: LayerHostKind): Promise<LayoutOrigin[]> {
  return invoke<LayoutOrigin[]>("layer_layout_origins", { parentId, kind });
}

export function openLayerFolder(id: string): Promise<void> {
  return invoke<void>("open_layer_folder", { id });
}

// --- Import en masse (§4.2) ---
export type BulkStatus = "new" | "update" | "duplicate" | "ambiguous" | "rehydrate";

export interface BulkMod {
  id: string;
  kind: ModKind;
  name: string | null;
  status: BulkStatus;
  existing_id: string | null;
  existing_name: string | null;
}

/** A skin pack, sound or app the execution will file (§8.3, §8.4). `target`:
 *  the car or track it attaches to, or the app's own name. */
export interface BulkAddon {
  kind: "skin" | "sound" | "app" | "layer" | "other";
  target: string;
}

export interface BulkEntry {
  subfolder: string;
  path: string;
  ignored: boolean;
  mods: BulkMod[];
  addons: BulkAddon[];
}

export interface BulkExecItem {
  path: string;
  skip_ids: string[];
  replace_ids: string[];
}

export function analyzeBulkImport(parent: string): Promise<BulkEntry[]> {
  return invoke<BulkEntry[]>("analyze_bulk_import", { parent });
}

export function executeBulkImport(items: BulkExecItem[], copy: boolean): Promise<ArchiveResult[]> {
  return invoke<ArchiveResult[]>("execute_bulk_import", { items, copy });
}

/** The answer to a fuzzy conflict (§4.2); `layer` turns the new mod into a
 * layer of the old one (§4.3bis). */
export type ConflictAction = "keep_both" | "replace" | "layer";

export function resolveConflict(
  newId: string,
  oldId: string,
  action: ConflictAction,
): Promise<void> {
  return invoke<void>("resolve_conflict", { newId, oldId, action });
}

export function listLibrary(): Promise<ModCard[]> {
  return invoke<ModCard[]>("list_library");
}

export function getModDetail(id: string): Promise<ModDetail | null> {
  return invoke<ModDetail | null>("get_mod_detail", { id });
}

/** Ouvre le dossier réel du mod (voiture/circuit, géré ou contenu de base)
 * dans l'explorateur — résolu et ouvert côté backend (voir open_mod_folder,
 * contourne le scope ACL du plugin opener). */
export function openModFolder(id: string): Promise<void> {
  return invoke<void>("open_mod_folder", { id });
}

/** Fichier annexe du mod, listé dans le bloc Ressources (§4.5.2). */
export interface ResourceFile {
  name: string;
  /** Chemin relatif à sa racine — celle que désigne `origin`. */
  rel_path: string;
  size_bytes: number;
  /** Document resté **dans** le dossier du mod (§4.5.1) : signalé, jamais déplacé. */
  /** D'où vient la ressource, donc contre quelle racine son chemin se résout :
   * `"resources"` (rangée à part à l'import), `"mod"` (restée dans le dossier
   * du mod, §4.5.1) ou `"pack"` (partagée par toutes les voitures du pack,
   * §4.4). */
  origin: "resources" | "mod" | "pack";
}

/** Fichiers annexes du mod, lus en direct sur disque (§4.5.2) — pas de cache,
 * un dépôt manuel dans le dossier ressources apparaît sans réimport. */
export function listModResources(id: string): Promise<ResourceFile[]> {
  return invoke<ResourceFile[]>("list_mod_resources", { id });
}

/** Une entrée de l'onglet « Ajouts au jeu » (§4.5.5). */
export interface ExtraFile {
  /** Chemin relatif à la racine d'Assetto Corsa — dit où le fichier atterrit. */
  rel_path: string;
  size_bytes: number;
  /** Posé dans le jeu par ce mod. Faux = un autre mod le fournit, ou mod inactif. */
  deployed: boolean;
  /** Mod qui fournit l'exemplaire posé, quand ce n'est pas celui-ci. */
  provided_by: string | null;
  /** Remplace un fichier du jeu — l'original est sauvegardé et sera restauré (§4.5.4). */
  replaces_game_file: boolean;
  /** Chemin qui n'en est pas un pour AC (dossier d'emballage de l'auteur) :
   * conservé en bibliothèque, jamais posé dans le jeu (§4.5.3). */
  off_game_path: boolean;
  /** Zone qu'un outil externe synchronise (`extension/config/tracks/loaded/`…) :
   * posé quand même, mais Content Manager peut le remplacer sans prévenir. */
  externally_managed: boolean;
  /** Un fichier étranger occupe déjà ce chemin : l'exemplaire du mod a perdu
   * l'arbitrage par date et attend (§4.5.4). */
  held_by_foreign_file: boolean;
}

/** Ce qu'un mod installe hors de son dossier `content/` (§4.5.3). */
export function listModExtras(id: string): Promise<ExtraFile[]> {
  return invoke<ExtraFile[]>("list_mod_extras", { id });
}

/** Lays down an addition the date arbitration was refusing (§4.6ter), and
 * returns how many files the mod now has in the game. Whatever occupies the
 * path is backed up first and restored when no mod claims it any more. */
export function forceModExtra(id: string, relPath: string): Promise<number> {
  return invoke<number>("force_mod_extra", { id, relPath });
}

/**
 * Une décision que l'**app** a prise seule au dernier import du mod (§4.6).
 * À ne pas confondre avec `ImportDecision` ci-dessus, qui est la décision de
 * l'**utilisateur** sur un cas ambigu (§4.4) : l'une rend compte, l'autre
 * arbitre.
 */
export interface ImportJournalEntry {
  /** Clé i18n courte — le libellé vit dans les locales, jamais en base. */
  kind: string;
  /** Le chemin sur lequel la décision a porté, tel qu'il était dans l'archive. */
  subject: string;
  /** Ce qui en a été fait (destination, mod de rattachement), quand ça s'impose. */
  detail: string | null;
  archive: string;
  decided_at: string;
}

/** Journal des décisions du dernier import (§4.6) — vide pour la plupart des mods. */
export function listImportDecisions(id: string): Promise<ImportJournalEntry[]> {
  return invoke<ImportJournalEntry[]>("list_import_decisions", { id });
}

/** Ouvre un fichier annexe avec l'application par défaut de l'OS (§4.5.2). */
export function openModResource(id: string, relPath: string, origin: string): Promise<void> {
  return invoke<void>("open_mod_resource", { id, relPath, origin });
}

/** URL `asset://` d'une ressource, pour l'afficher dans un `<img>` (§4.5.2). */
export async function modResourceSrc(id: string, relPath: string, origin: string): Promise<string> {
  return convertFileSrc(await modResourcePath(id, relPath, origin));
}

/** Chemin absolu d'une ressource, **non converti** : c'est ce qu'attend le
 * générateur de miniatures (`getThumbnail`), qui travaille sur le fichier et
 * non sur une URL. Résolu et validé côté backend comme le reste (§4.5.2). */
export function modResourcePath(id: string, relPath: string, origin: string): Promise<string> {
  return invoke<string>("get_mod_resource_path", { id, relPath, origin });
}

/**
 * Octets bruts d'une ressource (§4.5.2). Passe par l'IPC plutôt que par
 * `asset://` : un `fetch` du protocole personnalisé dépendrait de ses en-têtes
 * CORS, là où une commande Tauri renvoie l'`ArrayBuffer` sans intermédiaire.
 * Échoue au-delà du plafond de prévisualisation (`errors.resourceTooLarge`).
 */
export function readModResource(id: string, relPath: string, origin: string): Promise<ArrayBuffer> {
  return invoke<ArrayBuffer>("read_mod_resource", { id, relPath, origin });
}

export async function activateMod(id: string, versionId?: string): Promise<void> {
  await invoke<void>("activate_mod", { id, versionId: versionId ?? null });
  bumpLibraryVersion();
}

export async function deactivateMod(id: string): Promise<void> {
  await invoke<void>("deactivate_mod", { id });
  bumpLibraryVersion();
}

export function setFavorite(id: string, favorite: boolean): Promise<void> {
  return invoke<void>("set_favorite", { id, favorite });
}

export function setManualTags(id: string, tags: string[]): Promise<void> {
  return invoke<void>("set_manual_tags", { id, tags });
}

export function setModField(
  id: string,
  field: string,
  value: string | null,
): Promise<void> {
  return invoke<void>("set_mod_field", { id, field, value });
}

/** Files a car under a brand typed by hand; `null` goes back to the computed
 * one. Stored in Pit Box's base, never in the mod's files. */
export function setModBrand(id: string, brand: string | null): Promise<void> {
  return invoke<void>("set_mod_brand", { id, brand });
}

/** The brands cars are filed under, sorted: the suggestions of the brand field. */
export function listCarBrands(): Promise<string[]> {
  return invoke<string[]>("list_car_brands");
}

export function reapplyRules(): Promise<number> {
  return invoke<number>("reapply_rules");
}

/** Transforme un chemin de fichier local en URL utilisable par <img>. */
export function previewSrc(path: string | null, revision?: number): string | null {
  if (!path) return null;
  const url = convertFileSrc(path);
  // **Une révision quand le fichier a pu changer sous le même chemin.** Le
  // protocole `asset://` sert un fichier local par son chemin, et le navigateur
  // le met en cache par URL : activer ou désactiver une couche remplace
  // `skins/<nom>/preview.jpg` sans que son chemin bouge, et l'ancienne image
  // restait affichée (bug réel, `ks_toyota_ae86_tuned`). Le paramètre n'est pas
  // lu côté Rust — le protocole ne regarde que le chemin — il ne sert qu'à
  // donner une URL neuve. Absent, rien ne change : la quasi-totalité des
  // appels n'en ont pas besoin.
  return revision ? `${url}?v=${revision}` : url;
}
