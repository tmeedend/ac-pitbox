// Pont typé vers le backend Rust pour la configuration (§12).
import { invoke } from "@tauri-apps/api/core";

export interface Prefs {
  tracking_panel_open: boolean;
  library_view: "gallery" | "table";
  default_cm_preset: string | null;
  /** Langue forcée ("fr", "en"…) ; `null` = langue système. */
  language: string | null;
  /** Niveau de zoom de l'interface, en % (ex. 125) ; `null` = 100. */
  ui_zoom: number | null;
  /** Zoom appliqué en plus de `ui_zoom` en mode Big Picture ; `null` = reprend `ui_zoom`. */
  bigpicture_zoom: number | null;
  /** Vue imposée en Big Picture : "dense" | "comfortable" | "table" | "keep".
   * `null` = le défaut, les vignettes espacées. */
  bigpicture_view: string | null;
  /** Scène de l'aperçu 3D (`content/showroom/<id>`) ; `null` = la plus légère. */
  showroom_scene: string | null;
  /** Extraction des fichiers annexes du mod à l'import (§4.5.2) — jamais reposée
   * à chaque import : "none" | "info_only" (défaut) | "all". */
  /** Proposition d'import des presets Content Manager refusée (§6.1) — un
   * refus est définitif, elle ne revient pas. */
  cm_import_declined: boolean;
  resource_extraction_mode: "none" | "info_only" | "all";
  /** Conserve l'archive/dossier source de chaque mod importé, en plus du
   * contenu extrait (§10/§11). Défaut : false. */
  keep_source_archive: boolean;
  /** Mécanisme de déploiement dans content/ (§2) : "hardlink" (défaut, même
   * disque requis) | "symlink" (junction, tout disque, mode développeur ou
   * élévation requis). Un mod à couche(s) active(s) reste toujours en
   * hardlinks quel que soit ce réglage (une junction ne fusionne pas). */
  deploy_mode: "hardlink" | "symlink";
  /** Enrichissement Wikipédia en ligne (§8). L'app interroge Wikipédia à
   * l'ouverture d'une fiche, ce qui révèle indirectement le contenu de la
   * bibliothèque — d'où un interrupteur, et non un simple confort. */
  wiki_online: boolean;
  /** Vérification des mises à jour de mods au registre CUP (§4.7), celui que
   * lit Content Manager. Même raison d'être un interrupteur que
   * `wiki_online` : une requête vers un serveur tiers. */
  mod_updates_online: boolean;
  /** The small map on a track's sheet (§6.5), from OpenStreetMap. */
  track_map_online: boolean;
  /** How often the startup backup is taken (§10); a new version's first
   * start takes one whatever this says. */
  backup_frequency: "startup" | "daily" | "weekly";
  /** The AI connector (MCP§3): off by default. */
  mcp_connector: boolean;
}

export interface AppConfig {
  ac_install_path: string | null;
  library_path: string | null;
  content_manager_exe: string | null;
  sevenzip_exe: string | null;
  quickbms_exe: string | null;
  acd_bms_script: string | null;
  prefs: Prefs;
}

export interface Check {
  ok: boolean;
  level: "required" | "optional";
  message: string;
}

export interface ConfigValidation {
  ac_install: Check;
  content_dir: Check;
  content_writable: Check;
  library: Check;
  content_manager: Check;
  sevenzip: Check;
  quickbms: Check;
  deploy_mode: Check;
  /** What the two folders call for (§2); null until both are set. */
  suggested_deploy_mode: Prefs["deploy_mode"] | null;
  is_valid: boolean;
}

export function emptyConfig(): AppConfig {
  return {
    ac_install_path: null,
    library_path: null,
    content_manager_exe: null,
    sevenzip_exe: null,
    quickbms_exe: null,
    acd_bms_script: null,
    prefs: {
      tracking_panel_open: true,
      library_view: "gallery",
      default_cm_preset: null,
      language: null,
      ui_zoom: null,
      bigpicture_zoom: null,
      bigpicture_view: null,
      showroom_scene: null,
      cm_import_declined: false,
      resource_extraction_mode: "info_only",
      keep_source_archive: false,
      wiki_online: true,
      mod_updates_online: true,
      track_map_online: true,
      deploy_mode: "hardlink",
      backup_frequency: "weekly",
      mcp_connector: false,
    },
  };
}

// Les champs vides côté UI doivent partir en `null` (pas en chaîne vide).
function clean(cfg: AppConfig): AppConfig {
  const norm = (v: string | null) => (v && v.trim() !== "" ? v.trim() : null);
  return {
    ...cfg,
    ac_install_path: norm(cfg.ac_install_path),
    library_path: norm(cfg.library_path),
    content_manager_exe: norm(cfg.content_manager_exe),
    sevenzip_exe: norm(cfg.sevenzip_exe),
    quickbms_exe: norm(cfg.quickbms_exe),
    acd_bms_script: norm(cfg.acd_bms_script),
  };
}

export function getConfig(): Promise<AppConfig> {
  return invoke<AppConfig>("get_config");
}

export function saveConfig(cfg: AppConfig): Promise<void> {
  return invoke<void>("save_config", { config: clean(cfg) });
}

/**
 * Changes part of the config and writes it — the way every screen that edits
 * `config.json` after the first setup goes (Settings, Fichiers › Importer).
 *
 * **Read just before written.** The file is written whole, and a screen that
 * wrote back the copy it had read on arrival undid whatever another screen had
 * written since. So `edit` receives the file as it is on disk now, and
 * changes only what it means to change.
 * **Queued**, so two changes made in a row are read-modify-written one after
 * the other and the second sees the first. **Retried once** (a file locked for
 * a second by an antivirus is the usual failure), then rejected: the caller
 * shows it — a setting that silently fails to save is the bug of CLAUDE.md
 * rule 6. A failed write does not freeze the ones queued after it.
 * Resolves to the config as written.
 */
let configWrites: Promise<unknown> = Promise.resolve();

export function updateConfig(edit: (current: AppConfig) => AppConfig): Promise<AppConfig> {
  const run = configWrites.then(async () => {
    const next = edit(await getConfig());
    try {
      await saveConfig(next);
    } catch (first) {
      console.warn("save_config: first attempt failed, retrying", first);
      await saveConfig(next);
    }
    return next;
  });
  configWrites = run.catch((e) => console.error("save_config: settings not written to disk", e));
  return run;
}

/** `updateConfig` for preferences only. */
export function updatePrefs(patch: Partial<Prefs>): Promise<AppConfig> {
  return updateConfig((cfg) => ({ ...cfg, prefs: { ...cfg.prefs, ...patch } }));
}

export function validateConfig(cfg: AppConfig): Promise<ConfigValidation> {
  return invoke<ConfigValidation>("validate_config", { config: clean(cfg) });
}

export interface DetectedPaths {
  ac_install_path: string | null;
  content_manager_exe: string | null;
  sevenzip_exe: string | null;
  /** Suggestion de bibliothèque dans le dossier utilisateur — rien n'y existe
   * forcément encore, c'est une proposition de nom, pas une détection. */
  library_path: string | null;
}

export function autodetectPaths(): Promise<DetectedPaths> {
  return invoke<DetectedPaths>("autodetect_paths");
}

/** Ouvre la page Windows « Pour les développeurs » (§2, prérequis symlink). */
export function openDeveloperModeSettings(): Promise<void> {
  return invoke<void>("open_developer_mode_settings");
}
