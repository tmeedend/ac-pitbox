//! Apps Python ou Lua/CSP d'AC (§8.4) : type **autonome** (ni voiture, ni
//! circuit, ni sous-élément). Stockées dans la bibliothèque, activables/
//! désactivables par junction comme le reste, vers `<ac>/apps/python/<id>` ou
//! `<ac>/apps/lua/<id>` selon le langage détecté (`app_lang`). Pas de fiche ni
//! de tags en v1 — juste nom, état, activation, ressources annexes (§4.5.2).

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use chrono::Local;
use rusqlite::Connection;
use serde::Serialize;

use crate::config::AppConfig;
use crate::modscan::FoundApp;
use crate::overlay::PendingFolderRow;
use crate::pending::{ACTION_DISCARD, ACTION_REPLACE_APP, SHAPE_APP_SETTINGS, SHAPE_OLDER_APP};
use crate::resources::{self, ExtractionMode};
use crate::{activation, overlay};

mod userfiles;
pub(crate) use userfiles::{rescue_written_files, settle_before_layer_change};

#[derive(Debug, Clone, Serialize)]
pub struct AppImported {
    pub name: String,
    /// Fichiers annexes redirigés vers le dossier ressources (§4.5.2).
    pub resources_extracted: usize,
    /// The app was in the showcase and got its files back (ESPACE§5.6).
    pub rehydrated: bool,
    /// An update (§8.4): the files of the previous copy the app wrote or the
    /// user edited, carried into the new one. Relative paths, `/`.
    pub settings_kept: Vec<String>,
    /// An update of an app imported before its files were fingerprinted: the
    /// previous copy's files the new one replaced, nothing telling an author's
    /// file from an edited one.
    pub settings_replaced: Vec<String>,
    /// Edited files the new copy ships again: the user's stay in place, and a
    /// pending question offers the new copy's ([`SHAPE_APP_SETTINGS`]).
    pub settings_asked: Vec<String>,
    /// Where the previous copy went: `Some(true)` the recycle bin,
    /// `Some(false)` deleted (the bin refused), `None` no previous copy.
    pub previous_recycled: Option<bool>,
    /// The pending question about `settings_asked`, for the batch's count.
    #[serde(skip)]
    pub settings_pending: Option<String>,
}

/// What an import did with the apps an archive delivered.
#[derive(Debug, Default)]
pub struct AppsFiled {
    pub imported: Vec<AppImported>,
    /// Pending-folder ids of the copies kept aside for the user (§8.4).
    pub parked: Vec<String>,
}

/// App avec son état d'activation (junction présente) pour la vue dédiée.
#[derive(Debug, Clone, Serialize)]
pub struct AppItem {
    pub id: String,
    pub source_archive: Option<String>,
    pub imported_at: String,
    pub active: bool,
    /// "python" | "lua" — déduit des fichiers stockés ([`app_lang`]), pas d'une
    /// colonne. Affiché sur la fiche : c'est ce qui dit si l'app suit la
    /// convention historique d'AC ou celle de CSP, et donc où elle est posée.
    pub lang: String,
    /// Nom repris à la main (REFONTE§6.1) : le titre de la fiche n'est plus le
    /// nom de dossier de l'app.
    pub display_name_user: Option<String>,
    /// Note libre (REFONTE§9).
    pub notes_user: Option<String>,
    /// Without its files (ESPACE§5.6): it cannot be activated until its
    /// archive is imported again.
    pub showcase: bool,
}

/// Sous-dossier `apps/<langue>/` où pointe la junction d'activation d'une app
/// (§8.4) : `lua` si les fichiers stockés incluent un script `<id>.lua`
/// (convention CSP), sinon `python` (convention historique `<id>.py`, aussi
/// le repli si aucun des deux n'est trouvé). Déduit des fichiers réellement
/// stockés plutôt que d'une colonne overlay dédiée — pas de migration de
/// schéma, et toujours juste même si le contenu de l'app change entre deux
/// réimports.
pub(crate) fn app_lang(stored_dir: &Path, id: &str) -> &'static str {
    lang_of(stored_dir.join(lua_script(id)).is_file())
}

/// The script that makes an app a CSP Lua app ([`app_lang`]).
fn lua_script(id: &str) -> String {
    format!("{id}.lua")
}

fn lang_of(has_lua_script: bool) -> &'static str {
    if has_lua_script {
        "lua"
    } else {
        "python"
    }
}

/// Un chemin de jeu qui vise **l'intérieur** du dossier d'une app :
/// `apps/<lang>/<AppId>[/<reste>]` → (`AppId`, `<reste>`).
///
/// C'est ce qui sépare une **couche d'app** (§8.4) d'un ajout au jeu
/// (§4.5.3) : ces fichiers ne sont pas posés *à côté* de l'app, ils sont posés
/// **dedans**, et c'est très exactement la définition d'une couche. Les traiter
/// comme des ajouts au jeu produisait deux défauts — le dossier de l'app créé
/// en vrai dossier quand elle n'est pas installée (bloquant son installation
/// ultérieure), et une écriture **à travers la junction** dans son dossier de
/// bibliothèque une fois active, qu'un réimport de l'app effaçait.
///
/// Le reste peut être vide : le reste balayé est alors le dossier de l'app
/// lui-même, et son contenu est la couche.
pub fn app_layer_target(rel: &Path) -> Option<(String, PathBuf)> {
    let mut it = rel.components();
    let first = it.next()?.as_os_str().to_str()?;
    if !first.eq_ignore_ascii_case("apps") {
        return None;
    }
    let lang = it.next()?.as_os_str().to_str()?;
    // Seulement les deux dossiers qu'AC lit réellement : `apps/` en contient
    // d'autres (`gui/`, `shaders/`…) qui ne sont pas des dossiers d'app.
    if !lang.eq_ignore_ascii_case("python") && !lang.eq_ignore_ascii_case("lua") {
        return None;
    }
    let id = it.next()?.as_os_str().to_str()?.to_string();
    Some((id, it.as_path().to_path_buf()))
}

/// Lien d'activation d'une app : `<ac>/apps/<lang>/<id>`.
pub(crate) fn app_link(cfg: &AppConfig, id: &str, lang: &str) -> Option<PathBuf> {
    cfg.ac_install_path
        .as_ref()
        .map(|ac| ac.join("apps").join(lang).join(id))
}

/// Importe les apps détectées : stockage bibliothèque + enregistrement (§8.4).
///
/// An app the library already holds is replaced only by a copy known to be
/// newer, or by the same copy. Any other is parked for the user: an archive
/// that embeds an app (a car shipping its settings app) froze it at the car's
/// release, and importing the car again silently took the app back to that
/// edition. `root` is where the archive was extracted, to name the parked
/// copy by its path in the archive.
// `cfg` joined `library` for what a layered app wrote in the game (§8.4); the
// importer passes `library` apart everywhere, like `file_tail`.
#[allow(clippy::too_many_arguments)]
pub fn import_apps(
    conn: &Connection,
    cfg: &AppConfig,
    library: &Path,
    source_name: &str,
    root: &Path,
    apps: &[FoundApp],
    copy: bool,
    mode: ExtractionMode,
) -> AppsFiled {
    let mut filed = AppsFiled::default();
    for app in apps {
        let held = held_copy(conn, library, &app.name);
        if held.is_some_and(|existing| !may_replace(conn, &app.name, &app.dir, &existing)) {
            // Parking failed (disk): the app the user has stays as it is,
            // which is the safe side of the two.
            if let Some(id) = park_copy(conn, library, source_name, root, app, copy) {
                filed.parked.push(id);
            }
            continue;
        }
        if let Some(imported) = store_app(conn, cfg, library, source_name, app, copy, mode) {
            filed.parked.extend(imported.settings_pending.clone());
            filed.imported.push(imported);
        }
    }
    filed
}

/// `VERSION` in the `[ABOUT]` section of an app's `manifest.ini` — the CSP
/// convention, and the only place an app states its version: Python apps
/// carry none (checked on a real library: every Lua app has it, no Python
/// one does).
pub(crate) fn manifest_version(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("manifest.ini")).ok()?;
    let version = crate::cardata::ini_value(&text, "[ABOUT]", "VERSION")?;
    (!version.is_empty()).then(|| version.to_string())
}

/// The library folder of an app that has its files, if the library holds one.
/// An app in the showcase (ESPACE§5.6) has nothing to protect.
fn held_copy(conn: &Connection, library: &Path, id: &str) -> Option<PathBuf> {
    overlay::get_app(conn, id)
        .ok()
        .flatten()
        .filter(|row| !row.is_skeleton())
        .and_then(|row| crate::libpath::resolve(Some(library), &row.library_path))
        .filter(|dir| dir.is_dir())
}

/// Whether `incoming` may replace the app held at `existing` without asking:
/// a version known to be newer, or the very same files (a plain reimport).
///
/// "The same files" is measured against what the app was imported with, when
/// that was recorded: the folder itself holds what the app wrote since, and
/// reimporting the very archive was asked about as if it were another
/// edition. Files the incoming copy has beyond the record are the annexes the
/// import moves to the resources (§4.5.2).
fn may_replace(conn: &Connection, id: &str, incoming: &Path, existing: &Path) -> bool {
    let (new, old) = (manifest_version(incoming), manifest_version(existing));
    if let (Some(new), Some(old)) = (&new, &old) {
        if crate::cup::compare_versions(Some(new), Some(old)) == Ordering::Greater {
            return true;
        }
    }
    if let Ok(Some(shipped)) = overlay::shipped_app_files(conn, id) {
        return match userfiles::fingerprint(incoming) {
            Ok(prints) => shipped.iter().all(|(path, print)| prints.get(path) == Some(print)),
            Err(e) => {
                log::warn!("may_replace {id}: fingerprint: {e}");
                false
            }
        };
    }
    match crate::identity::content_differs(incoming, existing) {
        Ok(differs) => !differs,
        Err(e) => {
            log::warn!("may_replace {}: compare: {e}", existing.display());
            false
        }
    }
}

/// Keeps an incoming copy of an app aside as a pending folder (§4.6ter).
fn park_copy(
    conn: &Connection,
    library: &Path,
    source_name: &str,
    root: &Path,
    app: &FoundApp,
    copy: bool,
) -> Option<String> {
    let rel = app.dir.strip_prefix(root).unwrap_or(Path::new(&app.name));
    let detected = crate::pending::Detected {
        shape: SHAPE_OLDER_APP.into(),
        title: None,
        description: None,
        readme: None,
        skin_target: None,
    };
    let owner = Some((app.name.as_str(), crate::extras::OwnerKind::App));
    crate::pending::park(conn, library, source_name, rel, &app.dir, owner, detected, copy, 0)
}

/// The two editions an older-copy question rests on, read live from disk like
/// the rest of a pending card (§4.5.5).
pub struct OlderCopy {
    pub incoming: Option<String>,
    pub installed: Option<String>,
}

impl OlderCopy {
    pub fn read(conn: &Connection, cfg: &AppConfig, row: &PendingFolderRow, parked: Option<&Path>) -> Self {
        let installed = row
            .owner_id
            .as_deref()
            .and_then(|id| app_folder_path(conn, cfg, id).ok())
            .and_then(|dir| manifest_version(&dir));
        Self {
            incoming: parked.and_then(manifest_version),
            installed,
        }
    }

    /// The suggestion and the answers, suggestion first. Keeping the installed
    /// app is suggested only when the parked copy is known to be older:
    /// otherwise neither answer is better up front.
    pub fn actions(&self) -> (String, Vec<String>) {
        let older = match (&self.incoming, &self.installed) {
            (Some(new), Some(old)) => crate::cup::compare_versions(Some(new), Some(old)) == Ordering::Less,
            _ => false,
        };
        if older {
            (
                ACTION_DISCARD.into(),
                vec![ACTION_DISCARD.into(), ACTION_REPLACE_APP.into()],
            )
        } else {
            (String::new(), vec![ACTION_REPLACE_APP.into(), ACTION_DISCARD.into()])
        }
    }
}

/// "Replace anyway" on a parked copy (§8.4): it takes the app's place, as an
/// import would have done, and is laid in the game the same way.
pub fn replace_with_parked(
    conn: &Connection,
    cfg: &AppConfig,
    row: &PendingFolderRow,
    parked: &Path,
) -> Result<(), String> {
    let id = row.owner_id.as_deref().ok_or(crate::errors::PENDING_UNKNOWN_ACTION)?;
    let library = cfg
        .library_path
        .as_deref()
        .ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    let mode = ExtractionMode::parse(&cfg.prefs.resource_extraction_mode);
    let app = FoundApp {
        name: id.to_string(),
        dir: parked.to_path_buf(),
    };
    store_app(conn, cfg, library, &row.archive, &app, false, mode).ok_or(crate::errors::PENDING_APP_NOT_REPLACED)?;
    // Same best effort as an import's activation: the copy is in place either
    // way, and an unconfigured game folder is no reason to undo it.
    if let Err(e) = activate_app(conn, cfg, id) {
        log::warn!("replace_with_parked {id}: activate: {e}");
    }
    Ok(())
}

/// Stores one app in the library, in place of the copy already there, and
/// records it (§8.4). `None` when it could not be stored or recorded — the
/// cause is logged, and the rest of the batch goes on.
///
/// **What the app wrote in its folder survives an update** (§8.4): the
/// previous copy is set aside, the new one stored, and the previous copy's
/// files carried over by [`userfiles::carry_over`] before it goes to the
/// recycle bin. Whatever goes wrong before the new copy is in place, the
/// previous one is put back.
fn store_app(
    conn: &Connection,
    cfg: &AppConfig,
    library: &Path,
    source_name: &str,
    app: &FoundApp,
    copy: bool,
    mode: ExtractionMode,
) -> Option<AppImported> {
    // An app without its files comes back into its own folder, the one
    // its row names (ESPACE§5.6) — never one derived anew next to it.
    let freed_dir = overlay::get_app(conn, &app.name)
        .ok()
        .flatten()
        .filter(overlay::AppRow::is_skeleton)
        .and_then(|row| crate::libpath::resolve(Some(library), &row.library_path))
        .filter(|dir| dir.starts_with(library));
    let freed = freed_dir.as_deref().and_then(crate::skeleton::read_manifest);
    let dest = freed_dir.unwrap_or_else(|| library.join("apps").join(&app.name));
    let previous = set_previous_aside(conn, cfg, library, &app.name).ok()?;
    // What stays at `dest` is a showcase skeleton, or a folder no row names:
    // nothing of the user's.
    if dest.exists() {
        if let Err(e) = std::fs::remove_dir_all(&dest) {
            log::warn!("store_app {}: clear previous copy: {e}", app.name);
        }
    }
    // Fichiers annexes (§4.5.2) redirigés à part : une image à la racine
    // d'une app peut être une icône réellement utilisée par le script
    // (allow_root_images=false, jamais présumée annexe).
    let res_dir = resources::resources_dir_for(library, "apps", &[&app.name]);
    let Ok(resources_extracted) =
        resources::file_mod(&app.dir, &dest, &res_dir, mode, !copy, resources::Source::ModFolder)
    else {
        if let Some(manifest) = &freed {
            crate::skeleton::restore_manifest(&dest, manifest);
        }
        if let Some(previous) = &previous {
            put_previous_back(conn, cfg, &app.name, previous, &dest);
        }
        return None;
    };
    // What the archive shipped, before anything of the previous copy joins it.
    let prints = userfiles::fingerprint(&dest)
        .inspect_err(|e| log::warn!("store_app {}: fingerprint: {e}", app.name))
        .ok();
    // A known id keeps its row (`insert_app`): an app in the showcase
    // comes back with its name and note, complete again (ESPACE§5.6).
    if let Err(e) = overlay::insert_app(
        conn,
        &app.name,
        &crate::libpath::to_relative(Some(library), &dest),
        Some(source_name),
        &Local::now().to_rfc3339(),
    ) {
        log::warn!("import_apps {}: not recorded: {e}", app.name);
        if let Some(previous) = &previous {
            put_previous_back(conn, cfg, &app.name, previous, &dest);
        }
        return None;
    }
    if let Some(manifest) = &freed {
        crate::skeleton::warn_missing(&app.name, &dest, manifest);
    }
    let mut imported = AppImported {
        name: app.name.clone(),
        resources_extracted,
        rehydrated: freed.is_some(),
        settings_kept: Vec::new(),
        settings_replaced: Vec::new(),
        settings_asked: Vec::new(),
        previous_recycled: None,
        settings_pending: None,
    };
    if let Some(previous) = previous {
        carry_previous(
            conn,
            library,
            source_name,
            &dest,
            &previous.aside,
            prints.as_ref(),
            &mut imported,
        );
    }
    // Recorded once the previous record has served: it is what the carrying
    // compared the previous copy with. Without a fingerprint the record is
    // emptied: the previous edition's, kept, would make every file this one
    // changed look edited by the user at the next update.
    let empty = userfiles::Prints::new();
    if let Err(e) = overlay::record_shipped_app_files(conn, &app.name, prints.as_ref().unwrap_or(&empty)) {
        log::warn!("store_app {}: shipped files not recorded: {e}", app.name);
    }
    Some(imported)
}

/// The previous copy of an app, set aside while the new one is stored.
struct Previous {
    /// Where it was, and goes back if the new copy cannot be stored.
    held: PathBuf,
    aside: PathBuf,
    /// Its tree in the game was taken down: a failed update lays it again.
    was_laid: bool,
}

/// The previous copy of app `id`, moved next to where it was. `Ok(None)` when
/// there is none; `Err` when it could not be set aside — the update is then
/// given up (logged), the app the user has being the safe side.
///
/// What a layered app wrote in the game goes back to its library folder first,
/// and the game tree comes down: built on the previous copy's files, it would
/// otherwise be taken for the app's own writing at the next activation.
fn set_previous_aside(conn: &Connection, cfg: &AppConfig, library: &Path, id: &str) -> Result<Option<Previous>, ()> {
    let Some(held) = held_copy(conn, library, id) else {
        return Ok(None);
    };
    let tree = userfiles::laid_tree(cfg, id);
    if let Some(tree) = &tree {
        rescue_written_files(conn, cfg, id);
        if let Err(e) = crate::deploy::remove_deployment(tree) {
            log::warn!("store_app {id}: game folder not taken down: {e}");
            return Err(());
        }
    }
    let aside = library.join("apps").join(format!(".{id}.previous"));
    // Left by an update that stopped half way: already carried, or unwanted.
    if aside.exists() {
        if let Err(e) = crate::maintenance::trash_or_delete(&aside) {
            log::warn!("store_app {id}: stale previous copy: {e}");
            return Err(());
        }
    }
    // A file of it held open (the game running) refuses the move: a copy is
    // then set aside, and the folder cleared as far as it goes, as an update
    // always did.
    if let Err(e) = std::fs::rename(&held, &aside) {
        log::warn!("store_app {id}: previous copy not moved ({e}), copied aside");
        if let Err(e) = crate::archive::copy_dir(&held, &aside) {
            log::warn!("store_app {id}: previous copy not set aside: {e}");
            return Err(());
        }
        if let Err(e) = std::fs::remove_dir_all(&held) {
            log::warn!("store_app {id}: previous copy not cleared: {e}");
        }
    }
    Ok(Some(Previous {
        held,
        aside,
        was_laid: tree.is_some(),
    }))
}

/// The new copy could not be stored: the previous one goes back where it was,
/// and in the game if it was laid there.
fn put_previous_back(conn: &Connection, cfg: &AppConfig, id: &str, previous: &Previous, dest: &Path) {
    // Only a half-written new copy can be at `dest` now.
    if dest.exists() {
        if let Err(e) = std::fs::remove_dir_all(dest) {
            log::warn!("store_app {id}: half-stored copy left: {e}");
        }
    }
    if let Err(e) = std::fs::rename(&previous.aside, &previous.held) {
        log::warn!(
            "store_app {id}: previous copy left at {}: {e}",
            previous.aside.display()
        );
        return;
    }
    if previous.was_laid {
        if let Err(e) = activate_app(conn, cfg, id) {
            log::warn!("store_app {id}: previous copy not laid again: {e}");
        }
    }
}

/// Carries the previous copy's files into the new one, asks about the edited
/// ones it ships again, and sends the previous copy to the recycle bin (§8.4).
fn carry_previous(
    conn: &Connection,
    library: &Path,
    source_name: &str,
    dest: &Path,
    aside: &Path,
    prints: Option<&userfiles::Prints>,
    imported: &mut AppImported,
) {
    let id = imported.name.clone();
    // What the previous copy was imported with; `None` before the fingerprints.
    let shipped = overlay::shipped_app_files(conn, &id)
        .inspect_err(|e| log::warn!("store_app {id}: shipped files: {e}"))
        .ok()
        .flatten();
    let asked = library.join("apps").join(format!(".{id}.settings"));
    if asked.exists() {
        if let Err(e) = std::fs::remove_dir_all(&asked) {
            log::warn!("store_app {id}: stale settings: {e}");
        }
    }
    // Without the new copy's fingerprint nothing can be compared: carrying
    // blindly could put old files over the new script. The previous copy is
    // in the recycle bin, and the log says so.
    match prints.map(|p| userfiles::carry_over(aside, dest, shipped.as_ref(), p, &asked)) {
        Some(Ok(carried)) => {
            imported.settings_kept = carried.kept;
            imported.settings_replaced = carried.replaced;
            imported.settings_asked = carried.conflicts;
        }
        Some(Err(e)) => log::warn!("store_app {id}: previous copy not read, nothing carried: {e}"),
        None => log::warn!("store_app {id}: new copy not fingerprinted, nothing carried"),
    }
    if !imported.settings_asked.is_empty() {
        let detected = crate::pending::Detected {
            shape: SHAPE_APP_SETTINGS.into(),
            ..Default::default()
        };
        let owner = Some((id.as_str(), crate::extras::OwnerKind::App));
        imported.settings_pending = crate::pending::park(
            conn,
            library,
            source_name,
            // Not the app's name alone: an app at the root of its archive is
            // parked under that very path when its copy is asked about, and
            // « Replace anyway » would store the question over its own row.
            &Path::new(&id).join("settings"),
            &asked,
            owner,
            detected,
            false,
            0,
        );
        if imported.settings_pending.is_none() {
            // The user's files are in place; only the new copy's are lost,
            // and the archive still has them.
            log::warn!("store_app {id}: settings question not parked");
        }
    }
    if asked.exists() {
        let _ =
            std::fs::remove_dir_all(&asked).inspect_err(|e| log::warn!("store_app {id}: settings folder left: {e}"));
    }
    imported.previous_recycled = crate::maintenance::trash_or_delete(aside)
        .inspect_err(|e| log::warn!("store_app {id}: previous copy left at {}: {e}", aside.display()))
        .ok();
}

/// "Take the new version's" on a settings question (§8.4): the files the new
/// copy shipped replace the user's in the app's library folder. A layered app
/// is taken out of the game for it, then laid again: its tree holds the
/// user's files, and would be taken for the app's own writing.
pub fn take_new_settings(
    conn: &Connection,
    cfg: &AppConfig,
    row: &PendingFolderRow,
    parked: &Path,
) -> Result<(), String> {
    let id = row.owner_id.as_deref().ok_or(crate::errors::PENDING_UNKNOWN_ACTION)?;
    let dir = app_folder_path(conn, cfg, id)?;
    let active = is_app_active(cfg, id);
    if active {
        deactivate_app(conn, cfg, id)?;
    }
    let files = walkdir::WalkDir::new(parked).into_iter().filter_map(Result::ok);
    for entry in files.filter(|e| e.file_type().is_file()) {
        let rel = entry.path().strip_prefix(parked).unwrap_or(entry.path());
        let dest = dir.join(rel);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::copy(entry.path(), &dest).map_err(|e| e.to_string())?;
    }
    if active {
        activate_app(conn, cfg, id)?;
    }
    Ok(())
}

/// Dossier bibliothèque d'une app, pour l'ouvrir dans l'explorateur.
pub fn app_folder_path(conn: &Connection, cfg: &AppConfig, id: &str) -> Result<PathBuf, String> {
    let app = overlay::get_app(conn, id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::APP_NOT_FOUND)?;
    crate::libpath::resolve(cfg.library_path.as_deref(), &app.library_path)
        .ok_or_else(|| crate::errors::LIBRARY_NOT_CONFIGURED.to_string())
}

/// Liste les apps avec leur état d'activation (junction présente).
pub fn list_apps(conn: &Connection, cfg: &AppConfig) -> Result<Vec<AppItem>, String> {
    let rows = overlay::list_apps(conn).map_err(|e| e.to_string())?;
    Ok(rows
        .into_iter()
        .map(|a| {
            let stored = crate::libpath::resolve(cfg.library_path.as_deref(), &a.library_path);
            let lang = stored
                .as_deref()
                .map(|d| {
                    if a.is_skeleton() {
                        freed_app_lang(d, &a.id)
                    } else {
                        app_lang(d, &a.id)
                    }
                })
                .unwrap_or("python");
            // Même définition d'« active » que `is_app_active` : junction pour
            // une app nue, arbre composé dès qu'une couche l'est (§8.4).
            // La dupliquer ici affichait « inactive » une app pourtant posée.
            let active = is_app_active(cfg, &a.id);
            let showcase = a.is_skeleton();
            AppItem {
                id: a.id,
                source_archive: a.source_archive,
                imported_at: a.imported_at,
                active,
                lang: lang.to_string(),
                showcase,
                display_name_user: a.display_name_user,
                notes_user: a.notes_user,
            }
        })
        .collect())
}

/// [`app_lang`] for an app in the showcase: its script is gone, the manifest
/// still names it (ESPACE§5.6).
fn freed_app_lang(stored_dir: &Path, id: &str) -> &'static str {
    let lua = lua_script(id).to_lowercase();
    lang_of(
        crate::skeleton::read_manifest(stored_dir)
            .is_some_and(|m| m.removed.iter().any(|f| f.path.to_lowercase() == lua)),
    )
}

/// Active une app dans `<ac>/apps/<lang>/<id>` : junction vers le dossier
/// bibliothèque quand elle est nue, arbre composé par hardlinks dès qu'une
/// couche est active (§8.4, même règle qu'au §2 pour les mods).
pub fn activate_app(conn: &Connection, cfg: &AppConfig, id: &str) -> Result<(), String> {
    let app = overlay::get_app(conn, id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::APP_NOT_FOUND)?;
    // Without its files (ESPACE§5.6), a junction would lay an empty folder
    // in the game.
    if app.is_skeleton() {
        return Err(crate::errors::CONTENT_FREED.into());
    }
    let target = crate::libpath::resolve(cfg.library_path.as_deref(), &app.library_path)
        .ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    let lang = app_lang(&target, id);
    let link = app_link(cfg, id, lang).ok_or(crate::errors::AC_NOT_CONFIGURED)?;

    // Garde-fou : ne jamais écraser un vrai dossier (app installée hors de
    // l'app). Un déploiement à nous — junction ou arbre composé marqué — se
    // retire, lui, sans autre forme de procès : c'est nous qui l'avons posé.
    if link.exists() {
        if activation::is_junction(&link) {
            activation::remove_junction(&link)?;
        } else if crate::deploy::is_deployed(&link) {
            rescue_written_files(conn, cfg, id);
            crate::deploy::remove_deployment(&link)?;
        } else {
            return Err(crate::errors::REAL_APP_FOLDER_EXISTS.into());
        }
    }
    if let Some(parent) = link.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    // Junction d'abord, systématiquement : c'est ce qui rend l'app « active »
    // (`is_app_active`), donc ce que `recompose` exige avant de projeter quoi
    // que ce soit. Il la remplacera lui-même par un arbre composé s'il y a des
    // couches.
    activation::create_junction(&link, &target)?;
    if let Err(e) = crate::compose::recompose(conn, cfg, id) {
        log::warn!("recompose app {id}: {e}");
    }
    // Ajouts au jeu (§4.5.3) : une app en a autant qu'une voiture — configs
    // CSP, textures, fichiers de `cfg/` livrés à côté de son dossier. Même
    // best-effort qu'ailleurs : un ajout non posé ne doit pas empêcher l'app
    // de tourner, mais laisse une trace.
    if let Err(e) = crate::extras::deploy(conn, cfg, crate::extras::OwnerKind::App, id) {
        log::warn!("deploy_extras app {id}: {e}");
    }
    Ok(())
}

/// L'app est-elle posée dans AC ? Les deux emplacements sont testés : le
/// langage se déduit des fichiers stockés ([`app_lang`]), et un appelant qui
/// n'a pas la bibliothèque sous la main n'a pas à le savoir.
///
/// **Les deux formes de déploiement comptent** (§8.4) : junction pour une
/// app nue, arbre composé marqué dès qu'une couche est active. Ne tester que la
/// junction ferait passer pour inactive toute app à couche — et `recompose`,
/// qui s'appuie là-dessus, refuserait alors de la reprojeter.
pub fn is_app_active(cfg: &AppConfig, id: &str) -> bool {
    let Some(ac) = cfg.ac_install_path.as_ref() else {
        return false;
    };
    ["python", "lua"].iter().any(|lang| {
        let link = ac.join("apps").join(lang).join(id);
        activation::is_junction(&link) || crate::deploy::is_deployed(&link)
    })
}

/// Désactive une app : retire ce que nous avons posé dans `apps/python/` ou
/// `apps/lua/`, selon celui des deux qui est effectivement occupé — pas besoin
/// de rouvrir la bibliothèque pour deviner le langage à l'avance.
///
/// Les ajouts au jeu partent **avant** : l'ordre n'a pas d'importance
/// fonctionnelle (les deux mécanismes sont indépendants), mais un retrait raté
/// ne doit pas laisser d'ajouts posés sans rien qui les réclame.
pub fn deactivate_app(conn: &Connection, cfg: &AppConfig, id: &str) -> Result<(), String> {
    if let Err(e) = crate::extras::undeploy(conn, cfg, id) {
        log::warn!("undeploy_extras app {id}: {e}");
    }
    let ac = cfg.ac_install_path.as_ref().ok_or(crate::errors::AC_NOT_CONFIGURED)?;
    for lang in ["python", "lua"] {
        let link = ac.join("apps").join(lang).join(id);
        if activation::is_junction(&link) {
            return activation::remove_junction(&link);
        }
        if crate::deploy::is_deployed(&link) {
            rescue_written_files(conn, cfg, id);
            return crate::deploy::remove_deployment(&link);
        }
        if link.exists() {
            return Err(crate::errors::REAL_APP_FOLDER_UNTOUCHED.into());
        }
    }
    Ok(()) // déjà inactive dans les deux emplacements
}

/// Supprime proprement une app : désactive (retire la junction), efface les
/// fichiers de bibliothèque, puis la ligne overlay (§8.4).
pub fn remove_app(conn: &Connection, cfg: &AppConfig, id: &str) -> Result<(), String> {
    let app = overlay::get_app(conn, id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::APP_NOT_FOUND)?;
    // Désactive si une junction est présente, python ou lua (ignore l'absence
    // des deux, et un vrai dossier étranger — rien à faire dans ce cas ici,
    // seuls les fichiers de bibliothèque et l'overlay nous appartiennent).
    // Retire aussi ses ajouts au jeu d'AC (§4.5.3), avant d'effacer leur source
    // en bibliothèque : « l'ajout vit et meurt avec son mod ».
    let _ = deactivate_app(conn, cfg, id);
    if let Some(dir) = crate::libpath::resolve(cfg.library_path.as_deref(), &app.library_path) {
        let _ = std::fs::remove_dir_all(dir);
    }
    if let Some(lib) = &cfg.library_path {
        crate::extras::remove_tree(lib, crate::extras::OwnerKind::App, id);
    }
    overlay::delete_app(conn, id).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modscan;

    #[test]
    fn app_detected_and_imported() {
        let base = crate::testutil::temp_dir("app");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();

        // App AC : apps/python/MyApp/MyApp.py
        let app = base.join("src").join("apps").join("python").join("MyApp");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(app.join("MyApp.py"), b"# app").unwrap();

        let found = modscan::scan_apps(&base.join("src"));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "MyApp");

        let res = import_apps(
            &conn,
            &AppConfig::default(),
            &library,
            "myapp.7z",
            &base.join("src"),
            &found,
            true,
            ExtractionMode::InfoOnly,
        );
        assert_eq!(res.imported.len(), 1);
        assert!(library.join("apps").join("MyApp").join("MyApp.py").is_file());
        assert!(overlay::app_exists(&conn, "MyApp").unwrap());

        // Suppression propre : fichiers + overlay effacés (pas de junction ici).
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        remove_app(&conn, &cfg, "MyApp").unwrap();
        assert!(!library.join("apps").join("MyApp").exists());
        assert!(!overlay::app_exists(&conn, "MyApp").unwrap());
    }

    #[test]
    fn lua_app_detected_and_activated_under_apps_lua_not_python() {
        // Bug réel : les apps Lua/CSP (`apps/lua/<App>/<App>.lua`, convention
        // aussi répandue que Python en pratique — HUD, réglages de voiture…)
        // n'étaient reconnues ni à l'import (`is_app` ne testait que `.py`),
        // ni correctement activées (toujours liées sous `apps/python/`, où AC
        // ne les charge jamais).
        let base = crate::testutil::temp_dir("app-lua");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(&ac).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };

        let app = base.join("src").join("apps").join("lua").join("MyLuaApp");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(app.join("MyLuaApp.lua"), b"-- app").unwrap();

        let found = modscan::scan_apps(&base.join("src"));
        assert_eq!(found.len(), 1, "détecté malgré l'extension .lua");
        assert_eq!(found[0].name, "MyLuaApp");

        import_apps(
            &conn,
            &AppConfig::default(),
            &library,
            "myluaapp.7z",
            &base.join("src"),
            &found,
            true,
            ExtractionMode::InfoOnly,
        );
        assert!(overlay::app_exists(&conn, "MyLuaApp").unwrap());

        activate_app(&conn, &cfg, "MyLuaApp").unwrap();
        assert!(
            activation::is_junction(&ac.join("apps").join("lua").join("MyLuaApp")),
            "junction posée sous apps/lua/, pas apps/python/"
        );
        assert!(!ac.join("apps").join("python").join("MyLuaApp").exists());

        deactivate_app(&conn, &cfg, "MyLuaApp").unwrap();
        assert!(
            !ac.join("apps").join("lua").join("MyLuaApp").exists(),
            "désactivée proprement"
        );
    }

    #[test]
    fn python_app_still_activates_under_apps_python() {
        // Non-régression : la convention historique reste le repli par défaut.
        let base = crate::testutil::temp_dir("app-python-activate");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(&ac).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };

        let app = base.join("src").join("apps").join("python").join("MyApp");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(app.join("MyApp.py"), b"# app").unwrap();
        let found = modscan::scan_apps(&base.join("src"));
        import_apps(
            &conn,
            &AppConfig::default(),
            &library,
            "myapp.7z",
            &base.join("src"),
            &found,
            true,
            ExtractionMode::InfoOnly,
        );

        activate_app(&conn, &cfg, "MyApp").unwrap();
        assert!(activation::is_junction(&ac.join("apps").join("python").join("MyApp")));

        deactivate_app(&conn, &cfg, "MyApp").unwrap();
        assert!(!ac.join("apps").join("python").join("MyApp").exists());
    }

    #[test]
    fn an_app_with_a_layer_is_composed_instead_of_junctioned() {
        // Règle (§8.4) : une app nue reste jonctionnée — c'est plus léger et
        // c'est ce qui existait — mais dès qu'une couche est active, elle bascule
        // en composition par hardlinks. Même règle qu'au §2 pour les mods, et
        // pour la même raison physique : une junction ne pointe que vers UNE
        // cible, elle ne sait rien fusionner.
        //
        // Cas réel à l'origine : une voiture et un circuit livrent des fichiers
        // dans le dossier d'une app (`RSS_Settings`, `CamTool_2`). Faute de
        // couches, ils étaient posés comme « ajouts au jeu » — donc écrits À
        // TRAVERS la junction, dans le dossier bibliothèque de l'app, qu'un
        // réimport de celle-ci effaçait.
        let base = crate::testutil::temp_dir("app-layer");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(&ac).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };

        let src = base.join("src").join("CamTool_2");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("CamTool_2.py"), b"# app").unwrap();
        let found = modscan::scan_apps(&base.join("src"));
        import_apps(
            &conn,
            &AppConfig::default(),
            &library,
            "camtool.7z",
            &base.join("src"),
            &found,
            true,
            ExtractionMode::InfoOnly,
        );

        // App nue : junction, comme avant.
        activate_app(&conn, &cfg, "CamTool_2").unwrap();
        let link = ac.join("apps").join("python").join("CamTool_2");
        assert!(activation::is_junction(&link), "app nue : junction");

        // La couche qu'un circuit apporte : ses caméras, dans data/.
        let layer = base.join("layer");
        std::fs::create_dir_all(layer.join("data")).unwrap();
        std::fs::write(layer.join("data").join("gunma-1.json"), b"{}").unwrap();
        let (layer_id, _) = crate::layers::store_layer(
            &conn,
            &library,
            "CamTool_2",
            crate::layers::HostKind::App,
            "pk_gunma_cycle_sports_center",
            &layer,
            true,
            &crate::identity::DiffStats {
                added: 1,
                overwritten: 0,
                existing_total: 1,
            },
            "gunma.7z",
            ExtractionMode::InfoOnly,
        )
        .unwrap();

        crate::compose::recompose(&conn, &cfg, "CamTool_2").unwrap();
        assert!(
            !activation::is_junction(&link),
            "couche active : plus de junction, une junction ne fusionne pas"
        );
        assert!(crate::deploy::is_deployed(&link), "arbre composé marqué comme le nôtre");
        assert!(link.join("CamTool_2.py").is_file(), "la base de l'app est là");
        assert!(
            link.join("data").join("gunma-1.json").is_file(),
            "ce que la couche apporte est là aussi"
        );
        assert!(is_app_active(&cfg, "CamTool_2"), "un composé compte comme actif");

        // Retirer la couche rend l'app à son état nu, sans rien perdre.
        crate::compose::remove_layer(&conn, &cfg, &layer_id).unwrap();
        assert!(activation::is_junction(&link), "retour à la junction");
        assert!(
            !link.join("data").join("gunma-1.json").exists(),
            "la couche a bien disparu du jeu"
        );
        assert!(
            library.join("apps").join("CamTool_2").join("CamTool_2.py").is_file(),
            "la base en bibliothèque n'a jamais été touchée"
        );

        deactivate_app(&conn, &cfg, "CamTool_2").unwrap();
        assert!(!link.exists(), "désactivation propre");
    }

    /// A Lua app imported, renamed and annotated, then left without its files
    /// as an imported library export brings it in (ESPACE§5.6).
    fn freed_lua_app(tag: &str) -> (crate::testutil::TempDir, std::path::PathBuf, Connection, AppConfig) {
        let base = crate::testutil::temp_dir(tag);
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(&ac).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac),
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let app = base.join("src").join("apps").join("lua").join("MyLuaApp");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(app.join("MyLuaApp.lua"), b"-- app").unwrap();
        let found = modscan::scan_apps(&base.join("src"));
        import_apps(
            &conn,
            &AppConfig::default(),
            &library,
            "myluaapp.7z",
            &base.join("src"),
            &found,
            true,
            ExtractionMode::InfoOnly,
        );
        use crate::usermeta::{set_display_name, set_note, EntityKind};
        set_display_name(&conn, EntityKind::App, "MyLuaApp", Some("Lap timer")).unwrap();
        set_note(&conn, EntityKind::App, "MyLuaApp", Some("keep it")).unwrap();
        let folder = library.join("apps").join("MyLuaApp");
        crate::testutil::free_addon(&conn, "apps", "MyLuaApp", &folder, Some("myluaapp.7z"));
        (base, library, conn, cfg)
    }

    /// Rule (ESPACE§5.6): an app without its files is never laid in the game —
    /// a junction would point at an empty folder — and its listing still says
    /// what it is.
    #[test]
    fn an_app_without_its_files_is_never_laid_in_the_game() {
        let (_base, _library, conn, cfg) = freed_lua_app("app-freed");
        assert_eq!(
            activate_app(&conn, &cfg, "MyLuaApp").err().as_deref(),
            Some(crate::errors::CONTENT_FREED),
            "the guard refuses"
        );
        let ac = cfg.ac_install_path.as_ref().unwrap();
        assert!(!ac.join("apps").join("lua").join("MyLuaApp").exists(), "nothing laid");

        let item = list_apps(&conn, &cfg).unwrap().pop().unwrap();
        assert!(item.showcase, "listed without its files");
        assert!(!item.active);
        assert_eq!(item.lang, "lua", "its language is read from the manifest");
        assert_eq!(item.display_name_user.as_deref(), Some("Lap timer"));
    }

    /// Rule (ESPACE§5.6): importing the app again brings its files back into
    /// its row, name and note kept, and it can be laid again.
    #[test]
    fn reimporting_its_archive_brings_an_app_back_with_its_name_and_note() {
        let (base, library, conn, cfg) = freed_lua_app("app-refill");
        let found = modscan::scan_apps(&base.join("src"));
        let back = import_apps(
            &conn,
            &AppConfig::default(),
            &library,
            "myluaapp.7z",
            &base.join("src"),
            &found,
            true,
            ExtractionMode::InfoOnly,
        );
        assert!(back.imported[0].rehydrated, "the report says the files came back");

        let row = overlay::get_app(&conn, "MyLuaApp").unwrap().unwrap();
        assert!(!row.is_skeleton(), "complete again");
        assert_eq!(row.display_name_user.as_deref(), Some("Lap timer"), "its name survived");
        assert_eq!(row.notes_user.as_deref(), Some("keep it"), "its note survived");
        let folder = library.join("apps").join("MyLuaApp");
        assert!(folder.join("MyLuaApp.lua").is_file(), "its script is back");
        assert!(
            !folder.join(crate::skeleton::MANIFEST_NAME).exists(),
            "the manifest is gone"
        );
        activate_app(&conn, &cfg, "MyLuaApp").expect("it can be laid again");

        let again = import_apps(
            &conn,
            &AppConfig::default(),
            &library,
            "myluaapp.7z",
            &base.join("src"),
            &found,
            true,
            ExtractionMode::InfoOnly,
        );
        assert!(
            !again.imported[0].rehydrated,
            "a complete app imported again is a plain reimport"
        );
        assert!(again.parked.is_empty(), "the same copy is not asked about");
    }

    /// A library and game folder for the version rules (§8.4).
    fn app_setup(tag: &str) -> (crate::testutil::TempDir, Connection, AppConfig) {
        let base = crate::testutil::temp_dir(tag);
        let (library, ac) = (base.join("library"), base.join("ac"));
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(&ac).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac),
            library_path: Some(library),
            ..Default::default()
        };
        (base, conn, cfg)
    }

    /// Imports `RSS_Settings` from an archive extracted at `<base>/<archive>`,
    /// with that `VERSION` in its `manifest.ini` (none when `None`) and that
    /// script. Activates what got imported, as the importer does.
    fn import_rss(
        base: &Path,
        conn: &Connection,
        cfg: &AppConfig,
        archive: &str,
        version: Option<&str>,
        script: &str,
    ) -> AppsFiled {
        let root = base.join(archive);
        let app = root.join("apps").join("lua").join("RSS_Settings");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(app.join("RSS_Settings.lua"), script).unwrap();
        if let Some(v) = version {
            std::fs::write(
                app.join("manifest.ini"),
                format!("[ABOUT]\nNAME = RSS Settings\nVERSION = {v}\n"),
            )
            .unwrap();
        }
        let found = modscan::scan_apps(&root);
        let library = cfg.library_path.as_ref().unwrap();
        let filed = import_apps(
            conn,
            cfg,
            library,
            archive,
            &root,
            &found,
            true,
            ExtractionMode::InfoOnly,
        );
        for a in &filed.imported {
            activate_app(conn, cfg, &a.name).unwrap();
        }
        filed
    }

    fn library_version(cfg: &AppConfig) -> Option<String> {
        manifest_version(&cfg.library_path.as_ref().unwrap().join("apps").join("RSS_Settings"))
    }

    /// Rule (§8.4): a car archive that embeds an older edition of an app never
    /// takes the user's app back to it — the copy waits for the user, keeping
    /// the installed one is suggested, and both editions are shown.
    #[test]
    fn an_older_copy_never_replaces_the_app_unasked() {
        let (base, conn, cfg) = app_setup("app-older");
        import_rss(&base, &conn, &cfg, "rss_settings.7z", Some("3.1"), "-- 3.1");
        let filed = import_rss(&base, &conn, &cfg, "rss_car.7z", Some("3.0"), "-- 3.0");

        assert!(filed.imported.is_empty(), "not imported");
        assert_eq!(filed.parked.len(), 1, "kept aside for the user");
        assert_eq!(
            library_version(&cfg).as_deref(),
            Some("3.1"),
            "the installed edition stays"
        );

        let card = crate::pending::list(&conn, &cfg).unwrap().pop().unwrap();
        assert_eq!(card.shape, SHAPE_OLDER_APP);
        assert_eq!(card.owner_id.as_deref(), Some("RSS_Settings"));
        assert_eq!(
            card.rel_path, "apps/lua/RSS_Settings",
            "named by its path in the archive"
        );
        assert_eq!(card.suggestion, ACTION_DISCARD, "keeping the newer one is suggested");
        assert_eq!(card.actions, vec![ACTION_DISCARD, ACTION_REPLACE_APP]);
        assert_eq!(card.incoming_version.as_deref(), Some("3.0"));
        assert_eq!(card.installed_version.as_deref(), Some("3.1"));

        crate::pending::resolve(&conn, &cfg, &card.id, ACTION_DISCARD).unwrap();
        assert_eq!(
            library_version(&cfg).as_deref(),
            Some("3.1"),
            "still the installed edition"
        );
        assert!(
            crate::pending::list(&conn, &cfg).unwrap().is_empty(),
            "nothing left to ask"
        );
    }

    /// Rule (§8.4): "Replace anyway" puts the parked copy in the app's place
    /// and lays it in the game, as an import would have.
    #[test]
    fn replace_anyway_puts_the_parked_copy_in_place() {
        let (base, conn, cfg) = app_setup("app-replace");
        import_rss(&base, &conn, &cfg, "rss_settings.7z", Some("3.1"), "-- 3.1");
        import_rss(&base, &conn, &cfg, "rss_car.7z", Some("3.0"), "-- 3.0");
        let card = crate::pending::list(&conn, &cfg).unwrap().pop().unwrap();

        crate::pending::resolve(&conn, &cfg, &card.id, ACTION_REPLACE_APP).unwrap();
        assert_eq!(
            library_version(&cfg).as_deref(),
            Some("3.0"),
            "the parked edition replaced it"
        );
        let link = cfg.ac_install_path.as_ref().unwrap().join("apps/lua/RSS_Settings");
        assert_eq!(
            std::fs::read_to_string(link.join("RSS_Settings.lua")).unwrap(),
            "-- 3.0",
            "the game sees the replaced copy"
        );
        assert!(
            crate::pending::list(&conn, &cfg).unwrap().is_empty(),
            "nothing left to ask"
        );
    }

    /// Rule (§8.4): a copy known to be newer is an update, applied at once.
    #[test]
    fn a_newer_copy_replaces_the_app() {
        let (base, conn, cfg) = app_setup("app-newer");
        import_rss(&base, &conn, &cfg, "rss_car.7z", Some("3.0"), "-- 3.0");
        let filed = import_rss(&base, &conn, &cfg, "rss_settings.7z", Some("3.1"), "-- 3.1");
        assert_eq!(filed.imported.len(), 1, "imported");
        assert!(filed.parked.is_empty(), "not asked");
        assert_eq!(library_version(&cfg).as_deref(), Some("3.1"));
    }

    /// Rule (§8.4): when either copy does not state its version, a different
    /// copy is asked about, with no answer suggested — Python apps have none.
    #[test]
    fn a_different_copy_without_version_is_asked_without_suggestion() {
        let (base, conn, cfg) = app_setup("app-unknown");
        import_rss(&base, &conn, &cfg, "first.7z", None, "-- one");
        let filed = import_rss(&base, &conn, &cfg, "second.7z", None, "-- two");
        assert_eq!(filed.parked.len(), 1, "asked");

        let card = crate::pending::list(&conn, &cfg).unwrap().pop().unwrap();
        assert_eq!(card.suggestion, "", "neither answer is better up front");
        assert_eq!(card.actions, vec![ACTION_REPLACE_APP, ACTION_DISCARD]);
        assert_eq!(card.incoming_version, None);
    }

    /// Rule (§8.4): a same-numbered copy whose files differ is asked too —
    /// the number does not say which of the two is right.
    #[test]
    fn a_same_version_with_other_files_is_asked() {
        let (base, conn, cfg) = app_setup("app-same-version");
        import_rss(&base, &conn, &cfg, "first.7z", Some("3.1"), "-- one");
        let filed = import_rss(&base, &conn, &cfg, "second.7z", Some("3.1"), "-- two");
        assert_eq!(filed.parked.len(), 1, "asked");
        let card = crate::pending::list(&conn, &cfg).unwrap().pop().unwrap();
        assert_eq!(card.suggestion, "", "no suggestion between two equal numbers");
    }

    /// Rule (§8.4): the answer about an older copy is never remembered — the
    /// next archive is compared afresh, and asked again.
    #[test]
    fn an_older_copy_is_asked_again_at_the_next_import() {
        let (base, conn, cfg) = app_setup("app-asked-again");
        import_rss(&base, &conn, &cfg, "rss_settings.7z", Some("3.1"), "-- 3.1");
        import_rss(&base, &conn, &cfg, "rss_car.7z", Some("3.0"), "-- 3.0");
        let card = crate::pending::list(&conn, &cfg).unwrap().pop().unwrap();
        crate::pending::resolve(&conn, &cfg, &card.id, ACTION_DISCARD).unwrap();

        let again = import_rss(&base, &conn, &cfg, "rss_car.7z", Some("3.0"), "-- 3.0");
        assert_eq!(again.parked.len(), 1, "asked again, not answered from memory");
        assert_eq!(crate::pending::list(&conn, &cfg).unwrap().len(), 1);
    }
}
