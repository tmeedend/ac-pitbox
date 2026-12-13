//! What an app writes in its own folder survives (§8.4): settings, saved laps,
//! positions on screen. Nothing standardises where an app keeps them — a
//! `config.ini` it ships and edits, a `data/` it creates — so the rule rests on
//! what the archive shipped, fingerprinted at each import.
//!
//! Two moments put those files at risk, and both are handled here:
//!
//! - **an update** replaces the app's library folder: the files the app wrote
//!   are carried into the new copy ([`carry_over`]);
//! - **a layered app** is laid in the game as a tree of hardlinks rebuilt from
//!   the library at every layer switch: what the app wrote there exists only in
//!   the game, and goes back to the library before the tree comes down
//!   ([`rescue_written_files`]).

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

use crate::config::AppConfig;
use crate::overlay::ShippedFile;

/// Files by normalised relative path (lower case, `/`), the form
/// `app_shipped_files` stores: Windows paths differ by case only in spelling.
pub(crate) type Prints = BTreeMap<String, ShippedFile>;

/// `rel` in the form of a [`Prints`] key.
fn norm(rel: &Path) -> String {
    rel.to_string_lossy().to_lowercase().replace('\\', "/")
}

fn sha256_of(path: &Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        match file.read(&mut buf)? {
            0 => break,
            n => hasher.update(&buf[..n]),
        }
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// Every regular file under `dir`, by relative path as it is spelled on disk.
fn files_under(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for entry in WalkDir::new(dir) {
        let entry = entry?;
        if entry.file_type().is_file() {
            out.push(entry.path().strip_prefix(dir).unwrap_or(entry.path()).to_path_buf());
        }
    }
    Ok(out)
}

/// The fingerprint of every file of an app's folder, as just stored.
pub(crate) fn fingerprint(dir: &Path) -> std::io::Result<Prints> {
    let mut prints = Prints::new();
    for rel in files_under(dir)? {
        let path = dir.join(&rel);
        let size = std::fs::metadata(&path)?.len();
        prints.insert(
            norm(&rel),
            ShippedFile {
                size,
                sha256: sha256_of(&path)?,
            },
        );
    }
    Ok(prints)
}

/// Whether `path` holds the bytes `print` describes.
fn matches(path: &Path, print: &ShippedFile) -> std::io::Result<bool> {
    Ok(std::fs::metadata(path)?.len() == print.size && sha256_of(path)? == print.sha256)
}

fn copy_into(src: &Path, dest: &Path) -> std::io::Result<()> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::copy(src, dest).map(|_| ())
}

/// A file an app does not write: its code, its native libraries, its manifest.
fn is_code(key: &str) -> bool {
    key == "manifest.ini"
        || [".lua", ".py", ".pyc", ".pyd", ".dll"]
            .iter()
            .any(|ext| key.ends_with(ext))
}

/// What an update did with the files of the previous copy (§8.4). Paths are
/// relative to the app's folder, with `/`, as the user reads them.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Carried {
    /// Written by the app (or edited), absent from the new copy: carried over.
    pub kept: Vec<String>,
    /// Different from what the new copy ships, with no record telling an
    /// author's file from an edited one (an app imported before the
    /// fingerprints): the new copy's file is in place.
    pub replaced: Vec<String>,
    /// Edited or written by the app, and shipped again by the new copy: the
    /// user's file stays in place, the new copy's goes to `aside`, and the
    /// user is asked (§8.4).
    pub conflicts: Vec<String>,
}

/// Carries the files of `old`, the previous copy of an app, into `new`, the
/// copy just stored (§8.4). `shipped` is what `old` was imported with, `None`
/// when it was imported before the fingerprints; `new_prints` is `new` as the
/// archive shipped it. The new copy's version of a conflicting file is put in
/// `aside`, at the same relative path.
///
/// Per file of `old`:
/// - the same bytes as what it shipped: the author's, the new copy decides —
///   replaced, or gone if the author removed it;
/// - otherwise (edited, or written by the app), absent from `new`: kept;
/// - otherwise, `new` ships it with other bytes: a conflict, the user's file
///   stays until the user answers;
/// - with no record of what was shipped, a file `new` does not have is kept
///   (it may be the app's), one it has with other bytes is replaced — nothing
///   says which of the two is the user's — and said.
///
/// A file that cannot be carried is left in `old`, which goes to the recycle
/// bin, and the log says so: the update is not undone for one file.
pub(crate) fn carry_over(
    old: &Path,
    new: &Path,
    shipped: Option<&Prints>,
    new_prints: &Prints,
    aside: &Path,
) -> std::io::Result<Carried> {
    let mut carried = Carried::default();
    for rel in files_under(old)? {
        let from = old.join(&rel);
        // One unreadable file is logged and left in `old`, never a reason to
        // stop carrying the others.
        if let Err(e) = carry_one(&rel, &from, new, shipped, new_prints, aside, &mut carried) {
            log::warn!("app update: {} not carried over: {e}", from.display());
        }
    }
    Ok(carried)
}

/// [`carry_over`] for the file `from`, at `rel` in the previous copy.
fn carry_one(
    rel: &Path,
    from: &Path,
    new: &Path,
    shipped: Option<&Prints>,
    new_prints: &Prints,
    aside: &Path,
    carried: &mut Carried,
) -> std::io::Result<()> {
    let key = norm(rel);
    if let Some(print) = shipped.and_then(|s| s.get(&key)) {
        if matches(from, print)? {
            return Ok(()); // the author's, untouched: the new copy decides
        }
    }
    match new_prints.get(&key) {
        None => {
            copy_into(from, &new.join(rel))?;
            carried.kept.push(key);
        }
        Some(print) if matches(from, print)? => {}
        Some(_) if shipped.is_none() => {
            // The script and the manifest are the author's by nature: an app
            // never rewrites them, and listing them would bury the one
            // settings file among the files every update changes.
            if !is_code(&key) {
                carried.replaced.push(key);
            }
        }
        Some(_) => {
            copy_into(&new.join(rel), &aside.join(rel))?;
            copy_into(from, &new.join(rel))?;
            carried.conflicts.push(key);
        }
    }
    Ok(())
}

/// The app's folder in the game when it is a tree of hardlinks — a layered app
/// (§8.4) — and not a junction.
pub(crate) fn laid_tree(cfg: &AppConfig, id: &str) -> Option<PathBuf> {
    let ac = cfg.ac_install_path.as_deref()?;
    ["python", "lua"]
        .iter()
        .map(|lang| ac.join("apps").join(lang).join(id))
        .find(|link| crate::deploy::is_deployed(link))
}

/// Brings back to the library what a layered app wrote in its folder in the
/// game (§8.4), before that folder — a tree of hardlinks — is taken down.
///
/// A file the deployment does not plan, or whose bytes no longer match the
/// library file it was linked from (the app rewrote it whole, which breaks
/// the link), is copied into the app's library folder. A file edited in place
/// is still the library's file, and needs nothing. One a **layer** provides is
/// left, and logged: it belongs to the layer, and copying it into the app
/// would overwrite what the app itself ships at that path.
///
/// **The plan must still be the one the tree was built from**: once a layer is
/// switched off or removed, its files in the tree look like the app's own.
/// A change of layers therefore goes through [`settle_before_layer_change`]
/// first.
///
/// Best-effort and silent when there is nothing to do: a junction writes
/// straight into the library, and an app not laid in the game wrote nothing.
pub(crate) fn rescue_written_files(conn: &Connection, cfg: &AppConfig, id: &str) {
    let Some(deployed) = laid_tree(cfg, id) else {
        return;
    };
    let Some((base, layers)) = crate::compose::planned_sources(conn, cfg, id) else {
        return;
    };
    let plan: BTreeMap<String, PathBuf> = crate::deploy::planned_files(&base, &layers)
        .into_iter()
        .map(|(rel, src)| (norm(&rel), src))
        .collect();
    let files = match files_under(&deployed) {
        Ok(files) => files,
        Err(e) => {
            log::warn!("rescue {id}: {} unreadable: {e}", deployed.display());
            return;
        }
    };
    for rel in files {
        if rel.as_os_str() == crate::deploy::MARKER_FILE {
            continue;
        }
        let from = deployed.join(&rel);
        let rescued = match plan.get(&norm(&rel)) {
            None => true,
            Some(src) => match crate::identity::same_content(&from, src) {
                Ok(true) => false,
                Ok(false) if src.starts_with(&base) => true,
                Ok(false) => {
                    log::warn!(
                        "rescue {id}: {} changed in game, but a layer provides it",
                        rel.display()
                    );
                    false
                }
                Err(e) => {
                    log::warn!("rescue {id}: {} not compared: {e}", rel.display());
                    false
                }
            },
        };
        if !rescued {
            continue;
        }
        match copy_into(&from, &base.join(&rel)) {
            Ok(()) => log::info!("rescue {id}: {} written by the app, kept in the library", rel.display()),
            Err(e) => log::warn!("rescue {id}: {} not kept: {e}", rel.display()),
        }
    }
}

/// Before the layers of app `id` change (switched, reordered, removed): what
/// the app wrote in its tree in the game goes to the library while the tree
/// still matches its plan, and the tree gives way to a junction on the app's
/// folder. The recomposition that follows rebuilds it from the new plan, with
/// nothing left to mistake for the app's writing. Nothing to do for an app laid
/// by a junction, or not laid.
pub(crate) fn settle_before_layer_change(conn: &Connection, cfg: &AppConfig, id: &str) -> Result<(), String> {
    let Some(tree) = laid_tree(cfg, id) else {
        return Ok(());
    };
    rescue_written_files(conn, cfg, id);
    let base = super::app_folder_path(conn, cfg, id)?;
    crate::deploy::remove_deployment(&tree)?;
    crate::activation::create_junction(&tree, &base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::{activate_app, deactivate_app, import_apps, AppsFiled};
    use crate::pending::{ACTION_KEEP_SETTINGS, ACTION_TAKE_NEW_SETTINGS, SHAPE_APP_SETTINGS};
    use crate::resources::ExtractionMode;

    const APP: &str = "Sidekick";

    /// A library, a game folder and a base, for the rules of §8.4.
    fn setup(tag: &str) -> (crate::testutil::TempDir, Connection, AppConfig) {
        let base = crate::testutil::temp_dir(tag);
        let (library, ac) = (base.join("library"), base.join("ac"));
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(&ac).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac),
            library_path: Some(library),
            ..Default::default()
        };
        (base, conn, cfg)
    }

    /// Imports the Lua app [`APP`] at `version`, shipping `files` beside its
    /// script, and lays it in the game as the importer does.
    fn import(base: &Path, conn: &Connection, cfg: &AppConfig, version: &str, files: &[(&str, &str)]) -> AppsFiled {
        let root = base.join(format!("archive-{version}"));
        let app = root.join("apps").join("lua").join(APP);
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(app.join(format!("{APP}.lua")), format!("-- {version}")).unwrap();
        std::fs::write(app.join("manifest.ini"), format!("[ABOUT]\nVERSION = {version}\n")).unwrap();
        for (rel, content) in files {
            let path = app.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, content).unwrap();
        }
        let found = crate::modscan::scan_apps(&root);
        let library = cfg.library_path.clone().unwrap();
        let archive = format!("sidekick-{version}.7z");
        let filed = import_apps(
            conn,
            cfg,
            &library,
            &archive,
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

    fn in_library(cfg: &AppConfig, rel: &str) -> PathBuf {
        cfg.library_path.as_ref().unwrap().join("apps").join(APP).join(rel)
    }

    fn in_game(cfg: &AppConfig, rel: &str) -> PathBuf {
        cfg.ac_install_path
            .as_ref()
            .unwrap()
            .join("apps")
            .join("lua")
            .join(APP)
            .join(rel)
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// Writes as the app does: in its folder in the game, whatever lays it.
    fn app_writes(cfg: &AppConfig, rel: &str, content: &str) {
        let path = in_game(cfg, rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    /// Lays a layer on [`APP`] holding `rel`, and recomposes: the app is then a
    /// tree of hardlinks in the game.
    fn add_layer(base: &Path, conn: &Connection, cfg: &AppConfig, rel: &str) -> String {
        let src = base.join("layer-src");
        let path = src.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "layer").unwrap();
        let (id, _) = crate::layers::store_layer(
            conn,
            cfg.library_path.as_ref().unwrap(),
            APP,
            crate::layers::HostKind::App,
            "a_car",
            &src,
            true,
            &crate::identity::DiffStats {
                added: 1,
                overwritten: 0,
                existing_total: 1,
            },
            "a_car.7z",
            ExtractionMode::InfoOnly,
        )
        .unwrap();
        crate::compose::recompose(conn, cfg, APP).unwrap();
        assert!(laid_tree(cfg, APP).is_some(), "a layered app is a tree in the game");
        id
    }

    /// Rule (§8.4): a file the app wrote in its folder is still there after an
    /// update, and the import report says so.
    #[test]
    fn an_update_keeps_the_files_the_app_wrote() {
        let (base, conn, cfg) = setup("userfiles-kept");
        import(&base, &conn, &cfg, "1.0", &[]);
        app_writes(&cfg, "data/laps.json", "[71.2]");

        let filed = import(&base, &conn, &cfg, "1.1", &[]);

        assert_eq!(
            read(&in_library(&cfg, "data/laps.json")),
            "[71.2]",
            "the app's file survived"
        );
        assert_eq!(
            read(&in_library(&cfg, "Sidekick.lua")),
            "-- 1.1",
            "the update is in place"
        );
        assert_eq!(filed.imported[0].settings_kept, vec!["data/laps.json"], "and said");
        assert!(filed.parked.is_empty(), "nothing to ask");
        assert_eq!(
            filed.imported[0].previous_recycled,
            Some(false),
            "the previous copy is gone (no bin in tests)"
        );
        assert!(
            !cfg.library_path
                .as_ref()
                .unwrap()
                .join("apps")
                .join(".Sidekick.previous")
                .exists(),
            "nothing left beside the app"
        );
    }

    /// Rule (§8.4): a shipped file nobody touched follows the update, and a
    /// file the author dropped is not brought back.
    #[test]
    fn an_untouched_shipped_file_follows_the_update() {
        let (base, conn, cfg) = setup("userfiles-untouched");
        import(
            &base,
            &conn,
            &cfg,
            "1.0",
            &[("config.ini", "size=1"), ("old.lua", "--")],
        );

        let filed = import(&base, &conn, &cfg, "1.1", &[("config.ini", "size=2")]);

        assert_eq!(read(&in_library(&cfg, "config.ini")), "size=2", "the author's new file");
        assert!(
            !in_library(&cfg, "old.lua").exists(),
            "a file the author removed stays removed"
        );
        let imported = &filed.imported[0];
        assert!(
            imported.settings_kept.is_empty() && imported.settings_asked.is_empty(),
            "nothing to say"
        );
    }

    /// Rule (§8.4): a shipped file the user edited, which the update ships
    /// again, keeps the user's content and asks — keeping it suggested.
    #[test]
    fn an_edited_file_shipped_again_stays_and_is_asked() {
        let (base, conn, cfg) = setup("userfiles-asked");
        import(&base, &conn, &cfg, "1.0", &[("config.ini", "size=1")]);
        app_writes(&cfg, "config.ini", "size=9");

        let filed = import(&base, &conn, &cfg, "1.1", &[("config.ini", "size=2")]);

        assert_eq!(
            read(&in_library(&cfg, "config.ini")),
            "size=9",
            "the user's settings stay meanwhile"
        );
        assert_eq!(filed.imported[0].settings_asked, vec!["config.ini"]);
        assert_eq!(filed.parked.len(), 1, "one question, counted with the batch");
        let card = crate::pending::list(&conn, &cfg).unwrap().pop().unwrap();
        assert_eq!(card.shape, SHAPE_APP_SETTINGS);
        assert_eq!(card.owner_id.as_deref(), Some(APP));
        assert_eq!(card.files, vec!["config.ini"], "the files in question are named");
        assert_eq!(
            card.suggestion, ACTION_KEEP_SETTINGS,
            "keeping what is in place is suggested"
        );
        assert_eq!(card.actions, vec![ACTION_KEEP_SETTINGS, ACTION_TAKE_NEW_SETTINGS]);
    }

    /// Rule (§8.4): "take the new version's" puts the update's file in place of
    /// the user's, in the game too.
    #[test]
    fn taking_the_new_settings_replaces_the_users_file() {
        let (base, conn, cfg) = setup("userfiles-take");
        import(&base, &conn, &cfg, "1.0", &[("config.ini", "size=1")]);
        app_writes(&cfg, "config.ini", "size=9");
        import(&base, &conn, &cfg, "1.1", &[("config.ini", "size=2")]);
        let card = crate::pending::list(&conn, &cfg).unwrap().pop().unwrap();

        crate::pending::resolve(&conn, &cfg, &card.id, ACTION_TAKE_NEW_SETTINGS).unwrap();

        assert_eq!(read(&in_library(&cfg, "config.ini")), "size=2", "the update's file");
        assert_eq!(read(&in_game(&cfg, "config.ini")), "size=2", "what the game reads");
        assert!(crate::pending::list(&conn, &cfg).unwrap().is_empty(), "answered");
    }

    /// Rule (§8.4): "keep mine" leaves the user's file, and the question goes.
    #[test]
    fn keeping_the_settings_leaves_the_users_file() {
        let (base, conn, cfg) = setup("userfiles-keep");
        import(&base, &conn, &cfg, "1.0", &[("config.ini", "size=1")]);
        app_writes(&cfg, "config.ini", "size=9");
        import(&base, &conn, &cfg, "1.1", &[("config.ini", "size=2")]);
        let card = crate::pending::list(&conn, &cfg).unwrap().pop().unwrap();

        crate::pending::resolve(&conn, &cfg, &card.id, ACTION_KEEP_SETTINGS).unwrap();

        assert_eq!(read(&in_library(&cfg, "config.ini")), "size=9", "the user's file");
        assert!(crate::pending::list(&conn, &cfg).unwrap().is_empty(), "answered");
    }

    /// Rule (§8.4): an app imported before the fingerprints keeps the files the
    /// update does not ship; one it ships is replaced, nothing telling the
    /// user's from the author's — and said.
    #[test]
    fn an_app_without_a_record_keeps_extra_files_and_says_what_was_replaced() {
        let (base, conn, cfg) = setup("userfiles-legacy");
        import(&base, &conn, &cfg, "1.0", &[("config.ini", "size=1")]);
        conn.execute("DELETE FROM app_shipped_files", []).unwrap();
        app_writes(&cfg, "config.ini", "size=9");
        app_writes(&cfg, "data/laps.json", "[71.2]");

        let filed = import(&base, &conn, &cfg, "1.1", &[("config.ini", "size=2")]);

        assert_eq!(read(&in_library(&cfg, "data/laps.json")), "[71.2]", "kept");
        assert_eq!(read(&in_library(&cfg, "config.ini")), "size=2", "replaced");
        let imported = &filed.imported[0];
        assert_eq!(imported.settings_kept, vec!["data/laps.json"]);
        assert_eq!(
            imported.settings_replaced,
            vec!["config.ini"],
            "said, since it may have been the user's"
        );
        assert!(filed.parked.is_empty(), "no question without a record to found it on");
    }

    /// Rule (§8.4): importing the same archive again is not asked as another
    /// edition because the app wrote in its folder since.
    #[test]
    fn the_same_archive_again_is_not_another_edition() {
        let (base, conn, cfg) = setup("userfiles-same");
        import(&base, &conn, &cfg, "1.0", &[]);
        app_writes(&cfg, "data/laps.json", "[71.2]");

        let filed = import(&base, &conn, &cfg, "1.0", &[]);

        assert_eq!(filed.imported.len(), 1, "reimported, not parked");
        assert!(filed.parked.is_empty(), "no question");
        assert_eq!(read(&in_library(&cfg, "data/laps.json")), "[71.2]", "and still kept");
    }

    /// Rule (§8.4): what a layered app wrote in its tree in the game survives a
    /// layer switched off, and the layer's files do not join the app.
    #[test]
    fn a_layer_switch_keeps_what_the_app_wrote_and_nothing_of_the_layer() {
        let (base, conn, cfg) = setup("userfiles-layer");
        import(&base, &conn, &cfg, "1.0", &[]);
        let layer = add_layer(&base, &conn, &cfg, "cars/a_car.ini");
        app_writes(&cfg, "data/laps.json", "[71.2]");

        crate::compose::set_layer_active(&conn, &cfg, &layer, false).unwrap();

        assert_eq!(
            read(&in_library(&cfg, "data/laps.json")),
            "[71.2]",
            "kept in the library"
        );
        assert_eq!(
            read(&in_game(&cfg, "data/laps.json")),
            "[71.2]",
            "and still read by the app"
        );
        assert!(
            !in_library(&cfg, "cars/a_car.ini").exists(),
            "the layer's file is not the app's"
        );

        crate::compose::set_layer_active(&conn, &cfg, &layer, true).unwrap();
        crate::compose::remove_layer(&conn, &cfg, &layer).unwrap();
        assert!(
            !in_library(&cfg, "cars/a_car.ini").exists(),
            "nor once the layer is removed"
        );
        assert!(!in_game(&cfg, "cars/a_car.ini").exists(), "which leaves the game");
    }

    /// Rule (§8.4): a file the app rewrote whole in its tree (which breaks the
    /// hardlink) goes back to the library when the app is switched off.
    #[test]
    fn a_rewritten_file_in_the_tree_goes_back_to_the_library() {
        let (base, conn, cfg) = setup("userfiles-rewrite");
        import(&base, &conn, &cfg, "1.0", &[("config.ini", "size=1")]);
        add_layer(&base, &conn, &cfg, "cars/a_car.ini");
        let shipped = in_game(&cfg, "config.ini");
        std::fs::remove_file(&shipped).unwrap();
        std::fs::write(&shipped, "size=9").unwrap();

        deactivate_app(&conn, &cfg, APP).unwrap();

        assert_eq!(
            read(&in_library(&cfg, "config.ini")),
            "size=9",
            "the app's version is kept"
        );
    }

    /// Rule (§8.4): the update of a layered app keeps what the app wrote in its
    /// tree, and lays the new copy, not the files of the previous one.
    #[test]
    fn the_update_of_a_layered_app_keeps_what_it_wrote() {
        let (base, conn, cfg) = setup("userfiles-layer-update");
        import(&base, &conn, &cfg, "1.0", &[]);
        add_layer(&base, &conn, &cfg, "cars/a_car.ini");
        app_writes(&cfg, "data/laps.json", "[71.2]");

        let filed = import(&base, &conn, &cfg, "1.1", &[]);

        assert_eq!(filed.imported[0].settings_kept, vec!["data/laps.json"]);
        assert_eq!(
            read(&in_game(&cfg, "Sidekick.lua")),
            "-- 1.1",
            "the game runs the update"
        );
        assert_eq!(
            read(&in_game(&cfg, "data/laps.json")),
            "[71.2]",
            "with what the app wrote"
        );
        assert_eq!(read(&in_game(&cfg, "cars/a_car.ini")), "layer", "and its layer");
    }

    /// Rule (§8.4): after « Replace anyway » on a copy at the root of its
    /// archive, the question about the user's edited file is still asked —
    /// the copy and the question once took the same pending slot.
    #[test]
    fn replacing_anyway_a_copy_at_the_archive_root_still_asks_about_settings() {
        let (base, conn, cfg) = setup("userfiles-root");
        let library = cfg.library_path.clone().unwrap();
        // A Python app (no version) delivered at the root of `sidekick.zip`.
        let deliver = |config: &str| {
            let root = base.join(format!("root-{config}"));
            let app = root.join(APP);
            std::fs::create_dir_all(&app).unwrap();
            std::fs::write(app.join(format!("{APP}.py")), "# app").unwrap();
            std::fs::write(app.join("config.ini"), config).unwrap();
            let found = crate::modscan::scan_apps(&root);
            import_apps(
                &conn,
                &cfg,
                &library,
                "sidekick.zip",
                &root,
                &found,
                true,
                ExtractionMode::InfoOnly,
            )
        };
        deliver("size=1");
        let in_lib = library.join("apps").join(APP).join("config.ini");
        std::fs::write(&in_lib, "size=9").unwrap();

        let filed = deliver("size=2");
        assert_eq!(
            filed.parked.len(),
            1,
            "another edition without a version is asked about"
        );
        let older = crate::pending::list(&conn, &cfg).unwrap().pop().unwrap();
        assert_eq!(older.rel_path, APP, "parked under the app's own name");
        crate::pending::resolve(&conn, &cfg, &older.id, crate::pending::ACTION_REPLACE_APP).unwrap();

        let cards = crate::pending::list(&conn, &cfg).unwrap();
        assert_eq!(cards.len(), 1, "the settings question is there");
        assert_eq!(cards[0].shape, SHAPE_APP_SETTINGS);
        assert_eq!(cards[0].files, vec!["config.ini"]);
        assert_eq!(read(&in_lib), "size=9", "the user's file in place meanwhile");
    }

    /// Rule (§8.4): an update goes through when a file of the app is held open
    /// (the game running), and what the app wrote is still there.
    #[test]
    fn an_update_goes_through_with_a_file_of_the_app_held_open() {
        use std::os::windows::fs::OpenOptionsExt;
        let (base, conn, cfg) = setup("userfiles-open");
        import(&base, &conn, &cfg, "1.0", &[]);
        app_writes(&cfg, "data/laps.json", "[71.2]");
        // Readable by others, but neither deleted nor moved: the app folder
        // cannot be renamed while this is open.
        const FILE_SHARE_READ: u32 = 1;
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(in_library(&cfg, "data/laps.json"))
            .unwrap();

        let filed = import(&base, &conn, &cfg, "1.1", &[]);
        drop(held);

        assert_eq!(filed.imported.len(), 1, "the update is not dropped");
        assert_eq!(
            read(&in_library(&cfg, "Sidekick.lua")),
            "-- 1.1",
            "the update is in place"
        );
        assert_eq!(
            read(&in_library(&cfg, "data/laps.json")),
            "[71.2]",
            "the app's file survived"
        );
        assert!(
            !cfg.library_path
                .as_ref()
                .unwrap()
                .join("apps")
                .join(".Sidekick.previous")
                .exists(),
            "the copy set aside is gone"
        );
    }
}
