//! The author's `data.acd`, brought back to the library before the game's copy
//! goes (§2).
//!
//! Up to 0.12 `data.acd` was laid as a hardlink. Content Manager rewrites it in
//! place for a race (`VERSION=extended-…`), so through the link it rewrote the
//! library's too, then put a fresh copy of the original back in the game: the
//! only good one left is in the folder that laying the car again takes down.

use std::path::Path;

use rusqlite::Connection;

use crate::config::AppConfig;
use crate::{acd, cardata, deploy, extras, identity, overlay};

const ACD: &str = "data.acd";

/// To call before the deployment `link` of `mod_id` is taken down. Nothing is
/// written unless every one of these holds:
///
/// - the folder was laid when `data.acd` was still a hardlink: since then the
///   library's can only have been changed on purpose;
/// - the signature taken at the import of a version says the game's file is
///   that version's, and that the library's no longer is. Every version is
///   asked, not the active one: an import has already switched it;
/// - the two differ by the mark Content Manager leaves.
///
/// An error means the author's file was found but not saved: the caller stops
/// there, or the last good copy would go with the folder.
pub(crate) fn bring_back(conn: &Connection, cfg: &AppConfig, mod_id: &str, link: &Path) -> Result<(), String> {
    let in_game = link.join(ACD);
    if !deploy::laid_with_linked_acd(link) || !in_game.is_file() {
        return Ok(());
    }
    let size = std::fs::metadata(&in_game).map_err(|e| e.to_string())?.len();
    for v in overlay::get_versions(conn, mod_id).map_err(|e| e.to_string())? {
        let (Some(imported), Some(dir)) = (
            v.content_signature,
            crate::libpath::resolve(cfg.library_path.as_deref(), &v.library_path),
        ) else {
            continue;
        };
        let stored = dir.join(ACD);
        if stored.is_file()
            && !extras::is_still_ours(&stored, &in_game)
            && identity::content_signature(&dir) != imported
            && identity::content_signature_with(&dir, ACD, size) == imported
            && marked_by_cm(mod_id, &dir, link)
        {
            return replace(&stored, &in_game, mod_id);
        }
    }
    Ok(())
}

/// Beside, then renamed: the library never holds half a file.
fn replace(stored: &Path, in_game: &Path, mod_id: &str) -> Result<(), String> {
    let staged = stored.with_extension("acd.pitbox-tmp");
    if let Err(e) = std::fs::copy(in_game, &staged).and_then(|_| std::fs::rename(&staged, stored)) {
        log::warn!("{mod_id}: the author's data.acd not brought back: {e}");
        if let Err(e) = std::fs::remove_file(&staged) {
            log::warn!("{}: {e}", staged.display());
        }
        return Err(format!("{}: {e}", stored.display()));
    }
    log::warn!("{mod_id}: data.acd rewritten through its hardlink, the author's brought back from the game");
    Ok(())
}

fn marked_by_cm(mod_id: &str, stored: &Path, in_game: &Path) -> bool {
    let version = |dir: &Path| {
        let ini = acd::read_text(dir, mod_id, "car.ini", "[HEADER]")?;
        cardata::ini_value(&ini, "[HEADER]", "VERSION").map(str::to_string)
    };
    match (version(stored), version(in_game)) {
        (Some(s), Some(g)) => s == format!("extended-{g}"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::activation;
    use crate::layers::HostKind;
    use std::path::PathBuf;

    const CAR: &str = "rss_test_car";

    struct Bench {
        _base: crate::testutil::TempDir,
        conn: Connection,
        cfg: AppConfig,
        stored: PathBuf,
        link: PathBuf,
    }

    fn container(version: &str) -> Vec<u8> {
        let ini = format!("[HEADER]\nVERSION={version}\n\n[INFO]\nSCREEN_NAME=Test\n");
        acd::tests::container(CAR, &[("car.ini", &ini)])
    }

    /// A version of the car imported from `dir`, made the active one.
    fn version(conn: &Connection, cfg: &AppConfig, id: &str, dir: &Path) {
        overlay::insert_version(
            conn,
            id,
            CAR,
            Some(id),
            None,
            "2026-08-22T16:54:00+02:00",
            &crate::libpath::to_relative(cfg.library_path.as_deref(), dir),
            None,
            &identity::content_signature(dir),
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(conn, CAR, id).unwrap();
    }

    /// A car imported and laid by 0.12, then raced: the library holds what
    /// `library` says, the game a fresh copy of the author's file.
    fn raced(tag: &str, library: &[u8]) -> Bench {
        let base = crate::testutil::temp_dir(tag);
        let (lib, ac) = (base.join("library"), base.join("ac"));
        let dir = lib.join("cars").join(CAR).join("v1");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::create_dir_all(ac.join("content/cars")).unwrap();
        std::fs::write(dir.join("model.kn5"), b"kn5").unwrap();
        std::fs::write(dir.join(ACD), container("2")).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(lib),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let now = "2026-08-22T16:54:00+02:00";
        overlay::upsert_mod(&conn, CAR, "Car", Some("B"), Some(CAR), "h", None, now).unwrap();
        version(&conn, &cfg, "v1", &dir);
        activation::activate(&conn, &cfg, CAR, None).unwrap();

        let link = ac.join("content/cars").join(CAR);
        // The marker as 0.12 wrote it.
        std::fs::write(
            link.join(deploy::MARKER_FILE),
            format!(r#"{{"mod_id":"{CAR}","kind":"Car","deployed_at":"{now}"}}"#),
        )
        .unwrap();
        let stored = dir.join(ACD);
        std::fs::write(&stored, library).unwrap();
        Bench {
            _base: base,
            conn,
            cfg,
            stored,
            link,
        }
    }

    fn read(p: &Path) -> Vec<u8> {
        std::fs::read(p).unwrap()
    }

    /// §2: laying the car again, as "Repair" does, keeps the author's file.
    #[test]
    fn laying_again_brings_the_author_file_back_first() {
        let b = raced("acd-again", &container("extended-2"));
        activation::activate(&b.conn, &b.cfg, CAR, None).unwrap();
        assert_eq!(read(&b.stored), container("2"), "library");
        assert_eq!(read(&b.link.join(ACD)), container("2"), "game");
    }

    /// Switched off, the game's copy goes for good: same rule.
    #[test]
    fn switching_off_brings_the_author_file_back_first() {
        let b = raced("acd-off", &container("extended-2"));
        activation::deactivate(&b.conn, &b.cfg, CAR).unwrap();
        assert!(!b.link.exists());
        assert_eq!(read(&b.stored), container("2"), "library");
    }

    /// A layer switched on composes the folder again without an activation.
    #[test]
    fn composing_again_brings_the_author_file_back_first() {
        let b = raced("acd-layer", &container("extended-2"));
        crate::compose::recompose(&b.conn, &b.cfg, CAR).unwrap();
        assert_eq!(read(&b.stored), container("2"), "library");
    }

    /// An import makes the version coming in the active one before the folder
    /// of the old one leaves the game: the file goes back to the old one.
    #[test]
    fn an_update_brings_the_file_back_to_the_version_it_came_from() {
        let b = raced("acd-update", &container("extended-2"));
        let v1 = b.stored.parent().unwrap();
        let v2 = v1.with_file_name("v2");
        std::fs::create_dir_all(&v2).unwrap();
        std::fs::write(v2.join("model.kn5"), b"kn5 v2").unwrap();
        std::fs::write(v2.join(ACD), container("555")).unwrap();
        version(&b.conn, &b.cfg, "v2", &v2);

        activation::activate(&b.conn, &b.cfg, CAR, None).unwrap();
        assert_eq!(read(&b.stored), container("2"), "the old version");
        assert_eq!(read(&v2.join(ACD)), container("555"), "the new one untouched");
        assert_eq!(read(&b.link.join(ACD)), container("555"), "in the game");
    }

    /// Laid since `data.acd` is a copy: the library was changed on purpose,
    /// even with the same mark.
    #[test]
    fn a_library_changed_since_the_copies_is_left_alone() {
        let b = raced("acd-new", &container("extended-2"));
        deploy::remove_deployment(&b.link).unwrap();
        deploy::deploy_tree(b.stored.parent().unwrap(), &b.link, CAR, HostKind::Car).unwrap();
        std::fs::write(b.link.join(ACD), container("2")).unwrap();
        activation::activate(&b.conn, &b.cfg, CAR, None).unwrap();
        assert_eq!(read(&b.stored), container("extended-2"));
    }

    /// Without Content Manager's mark, or without the import's signature for
    /// the game's file, nothing proves which one is the author's.
    #[test]
    fn without_proof_the_library_is_left_alone() {
        let b = raced("acd-mark", &container("33"));
        activation::activate(&b.conn, &b.cfg, CAR, None).unwrap();
        assert_eq!(read(&b.stored), container("33"), "no mark");

        let b = raced("acd-sig", &container("extended-44"));
        std::fs::write(b.link.join(ACD), container("44")).unwrap();
        activation::activate(&b.conn, &b.cfg, CAR, None).unwrap();
        assert_eq!(read(&b.stored), container("extended-44"), "not the imported file");
    }
}
