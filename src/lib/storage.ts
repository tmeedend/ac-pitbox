// Clés `localStorage` historiques — TOUTES LEGACY (§7.4).
//
// Aucune n'est plus réécrite : chaque réglage listé ici vit désormais soit
// dans un fichier JSON dédié écrit côté Rust (duo de session, presets de
// lancement, sessions enregistrées, colonnes de bibliothèque — visibilité,
// ordre et largeur), soit dans `ui_prefs.json` via `uiPrefs.svelte.ts` (tout
// le reste, migré en bloc au premier démarrage après la mise à jour par
// `uiPrefs.svelte.ts::migrateLegacyLocalStorage`). Raison du changement,
// partout la même : `localStorage` n'est pas garanti synchrone sur disque
// côté WebView2, ce qui perdait le réglage le plus récent à la fermeture de
// l'app plutôt qu'au moment du changement (bug réel constaté plusieurs fois :
// le circuit de session, puis la vue galerie/tableau, ne survivaient pas à un
// redémarrage). Voir CLAUDE.md, section « Persistance des petits réglages »,
// pour la règle à suivre sur tout nouveau réglage.
//
// Ce module reste la seule collection de clés — il continue de protéger
// contre une faute de frappe silencieuse dans les lectures de migration
// (`nav.svelte.ts`, `Launch.svelte`, `savedSessions.ts`, `columns.ts`,
// `uiPrefs.svelte.ts`) — mais plus aucune de ces clés n'est écrite.
import type { ModKind } from "$lib/library/library";

const PREFIX = "pitbox";

/** Suffixe de clé par type d'entité — la bibliothèque est rendue une fois par type. */
export function kindKey(kind: ModKind): "cars" | "tracks" {
  return kind === "Track" ? "tracks" : "cars";
}

export const StorageKey = {
  // --- Migrées vers un fichier Rust dédié (fichier propre à chacune) ---
  sessionCar: `${PREFIX}.session.car`,
  sessionTrack: `${PREFIX}.session.track`,
  launchSelection: `${PREFIX}.launchSel`,
  launchPresets: `${PREFIX}.launchPresets`,
  /** Historique : sessions enregistrées, passées par `localStorage` puis par
   * `saved_sessions.json`, et désormais des presets `.cmpreset` (SESSION§3.6).
   * Plus aucune lecture ici — la clé reste pour que l'exclusion de la
   * migration en bloc (`uiPrefs.svelte.ts`) ait un nom quelque part. */
  savedSessions: `${PREFIX}.savedSessions`,
  /** Visibilité seule (jamais l'ordre ni la largeur, fonctionnalités
   * postérieures à cette clé) — le reste repart des défauts à la migration. */
  libraryColumns: (kind: ModKind) => `${PREFIX}.cols.${kindKey(kind)}`,

  // --- Migrées vers `ui_prefs.json` (bulk, `uiPrefs.svelte.ts`) ---
  showFileTags: `${PREFIX}.showFileTags`,
  /** The language mods' descriptions are shown in first, one the interface
   * does not speak (§5bis.3); absent: the interface's. */
  descriptionLanguage: `${PREFIX}.detail.descriptionLanguage`,
  importCopy: `${PREFIX}.import.copy`,
  transversalGroupBy: `${PREFIX}.transversal.groupBy`,
  transversalSortBy: `${PREFIX}.transversal.sortBy`,
  libraryView: (kind: ModKind) => `${PREFIX}.view.${kindKey(kind)}`,
  /** Retrait du préfixe de marque dans le nom affiché en grille (§7.4). Non
   * suffixée par type, contrairement à ses voisines : seules les voitures ont
   * une marque, il n'y a donc rien à distinguer. */
  gridHideBrand: `${PREFIX}.grid.hideBrand`,
  /** Le même réglage pour la vue TABLEAU, et volontairement séparé : la
   * grille montre une ligne d'identification, le tableau une colonne
   * « Marque » — deux présentations, deux décisions. */
  tableHideBrand: `${PREFIX}.table.hideBrand`,
  librarySortKey: (kind: ModKind) => `${PREFIX}.sort.${kindKey(kind)}.key`,
  librarySortDir: (kind: ModKind) => `${PREFIX}.sort.${kindKey(kind)}.dir`,
  libraryFilters: (kind: ModKind) => `${PREFIX}.filters.${kindKey(kind)}`,
  /** Filtres épinglés (§6.3), et leur ordre. Suffixée par type comme le reste
   * de l'écran, et pas seulement par symétrie : marque, année, classe et
   * pilote n'existent que pour les voitures — une liste partagée aurait posé
   * des fantômes sans objet sur l'écran des circuits. Cette clé-ci n'a jamais
   * connu `localStorage` : elle naît dans `ui_prefs.json`. */
  libraryPinned: (kind: ModKind) => `${PREFIX}.pinned.${kindKey(kind)}`,
  /** Exclusions applied by default to one library (§7.5), set in Settings ›
   * Libraries. Born in `ui_prefs.json`. */
  libraryHidden: (kind: ModKind) => `${PREFIX}.hidden.${kindKey(kind)}`,
  /** Contexte de recherche de l'inventaire (REFONTE§4.2) : champ libre,
   * facettes, regroupement, tri. Quatre clés qui n'ont jamais connu
   * `localStorage` — elles naissent dans `ui_prefs.json`.
   *
   * Distinctes des `transversal*` ci-dessus, qui nommaient les mêmes réglages
   * sur l'écran que l'inventaire remplace : leurs valeurs ne veulent plus dire
   * la même chose, et relire les anciennes poserait un regroupement inconnu. */
  inventoryQuery: `${PREFIX}.inventory.query`,
  inventoryFacets: `${PREFIX}.inventory.facets`,
  inventoryGroupBy: `${PREFIX}.inventory.groupBy`,
  inventorySortBy: `${PREFIX}.inventory.sortBy`,
  /** The screen the app was closed on, and the library the `Cars & tracks` rail
   * entry returns to (SPEC §7.2): the app reopens where it was left. Born in
   * `ui_prefs.json`. */
  navSection: `${PREFIX}.nav.section`,
  navLibrary: `${PREFIX}.nav.library`,
  /** `"1"` when the Story entry is turned on in a built installer
   * (`$lib/story/access.ts`). Absent everywhere else: a user who never saw
   * the entry has no trace of it. Born in `ui_prefs.json`. */
  storyStudio: `${PREFIX}.story.studio`,
  /** How fast a dialogue moves on by itself in Story Mode
   * (`slow` | `normal` | `fast`). Born in `ui_prefs.json`. */
  storyAutoSpeed: `${PREFIX}.story.autoSpeed`,
  /** `"1"` when the player muted the scenes' ambient sound in Story Mode.
   * Born in `ui_prefs.json`. */
  storyAmbientMuted: `${PREFIX}.story.ambientMuted`,
  /** `"1"` when a car's sheet is in the interior view, picture and engine
   * sound together (PREVIEW§15.1); anything else is the exterior. One for
   * every car. Born in `ui_prefs.json`. */
  interiorView: `${PREFIX}.detail.interiorView`,
  preferredSkin: (carId: string) => `${PREFIX}.skin.${carId}`,
  /** The livery a car's grid thumbnails are rendered in (GRILLE§5.4). */
  thumbnailSkin: (carId: string) => `${PREFIX}.thumbSkin.${carId}`,
  preferredLayout: (trackId: string) => `${PREFIX}.layout.${trackId}`,
  /** Tenue de pilote choisie pour cette voiture (PILOTE§1.4).
   * Une clé par voiture, comme le skin préféré : le filtre « pilote modifié »
   * de la bibliothèque la lit par carte, donc de façon synchrone. */
  driverOutfit: (carId: string) => `${PREFIX}.driver.car.${carId}`,
  /** Mod updates (§4.7), two JSON maps `"<kind>/<id>" → version`, born in
   * `ui_prefs.json`. `ignored`: the version the user chose to skip — a newer
   * one is announced again. `announced`: the version a toast already
   * announced — so the same update does not pop up at every startup. */
  /** The game folder screen (DOSSIER§6.4): chips and search as the library
   * stores them (`serializeFilters`), and the path of the selected node - a
   * path, not a node id, which a new scan renumbers. Born in `ui_prefs.json`. */
  gameFolderView: `${PREFIX}.gamefolder.view`,
  gameFolderSelected: `${PREFIX}.gamefolder.selected`,
  modUpdatesIgnored: `${PREFIX}.modUpdates.ignored`,
  modUpdatesAnnounced: `${PREFIX}.modUpdates.announced`,
  /** Whether a list of links may watch the Downloads folder (§4.8): "0" when
   * switched off. Born in `ui_prefs.json`. */
  linkListWatchDownloads: `${PREFIX}.linkList.watchDownloads`,
  /** Where the YouTube mini-player was dropped (§16.11), JSON; absent: its
   * place in the corner. Born in `ui_prefs.json`. */
  youtubePlayerPlace: `${PREFIX}.music.youtubePlayerPlace`,
  /** The delete confirmation's "How it works" panel (ESPACE§4.4), hidden by
   * "Do not show again". Born in `ui_prefs.json`. */
  showcaseHowItWorksHidden: `${PREFIX}.showcase.howItWorksHidden`,
  /** The Online page's toggles, tokens and pinned chips (SPEC-play-online.md,
   * "Filtres de base"), as `online/filters.ts` and `online/tokens.ts` read
   * them. Born in `ui_prefs.json`. */
  onlineFilters: `${PREFIX}.online.filters`,
  /** The Online page's open tab (all, favourites, recent). Born in `ui_prefs.json`. */
  onlineTab: `${PREFIX}.online.tab`,
  /** Whether the Online page's All tab groups servers by track ("1"/"0").
   * Born in `ui_prefs.json`. */
  onlineGrouped: `${PREFIX}.online.grouped`,
  /** The Online table's sort, `{ key, dir }` as JSON; empty for the default
   * order. Born in `ui_prefs.json`. */
  onlineSort: `${PREFIX}.online.sort`,
  /** Whether the Online watch runs in the background — friends, a slot
   * awaited ("0" = off). Settings › General. Born in `ui_prefs.json`. */
  onlineWatch: `${PREFIX}.online.watch`,
  /** Whether the ambience behind the session's Conditions moves ("0" = a still
   * scene). Settings › General. Born in `ui_prefs.json`. */
  weatherAnimations: `${PREFIX}.weather.animations`,
} as const;
