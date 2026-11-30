//! A skin stored apart across versions of its car (§8.3): every version that
//! becomes the active one carries the projections of the skins attached to
//! the car.
//!
//! The projection is a junction laid inside the `skins/` of ONE version
//! folder, and `content/` is deployed from the active version. A version made
//! active by an update, the sheet's history or a profile had none of them, so
//! the skin left the game, and only the general repair brought it back. The
//! tests of a version made active, of a reinstall and of a car arriving after
//! its pack were red on the code before the fix; the others guard what the fix
//! must not change.

use super::test_library::{lib, write, Lib};
use super::*;

/// The skin of the pack, stored apart from the car.
const PACK_SKIN: &str = "blue_pack";

impl Lib {
    /// Imports a pack of one skin for `dup_car`, as a skin-only archive is,
    /// and says whether it was projected.
    fn import_skin_pack(&self) -> bool {
        let src = self.base.join("pack");
        write(&src.join("skins/dup_car").join(PACK_SKIN), "preview.jpg", "BLUE");
        let subs = crate::modscan::scan_subs(&src);
        let out = crate::submods::import_subs(
            &self.conn,
            &self.cfg,
            &self.library,
            "pack.zip",
            &subs,
            true,
            crate::resources::ExtractionMode::InfoOnly,
        );
        assert_eq!(out.len(), 1, "one skin in the pack: {out:?}");
        out[0].projected
    }

    /// The pack's skin in the version `label`, in the library.
    fn projection_in(&self, label: &str) -> PathBuf {
        let v = self.version(label);
        crate::libpath::resolve(self.cfg.library_path.as_deref(), &v.library_path)
            .unwrap()
            .join("skins")
            .join(PACK_SKIN)
    }

    /// The skin as the game sees it.
    fn skin_in_game(&self) -> PathBuf {
        self.base
            .join("ac/content/cars/dup_car/skins")
            .join(PACK_SKIN)
            .join("preview.jpg")
    }
}

/// A library with a game folder, and nothing in it yet.
fn lib_with_a_game() -> Lib {
    let mut l = lib();
    l.cfg.ac_install_path = Some(l.base.join("ac"));
    l
}

/// The car of version 1.0 in the game, with the pack's skin in it.
fn car_with_a_pack_skin() -> Lib {
    let l = lib_with_a_game();
    l.first();
    crate::activation::activate(&l.conn, &l.cfg, "dup_car", None).unwrap();
    assert!(l.import_skin_pack(), "precondition: the skin is projected");
    assert!(l.skin_in_game().is_file(), "precondition: the game has the skin");
    l
}

// An update imported: the game is redeployed from 1.1.
#[test]
fn an_update_keeps_the_pack_skin_in_the_game() {
    let l = car_with_a_pack_skin();
    l.update();
    assert!(
        l.active_folder().join("skins").join(PACK_SKIN).is_dir(),
        "1.1 carries the projection"
    );
    assert!(l.skin_in_game().is_file(), "and the game still has the skin");
}

// The sheet's history: back on 1.0, then on 1.1 again.
#[test]
fn switching_versions_keeps_the_pack_skin_in_the_game() {
    let l = car_with_a_pack_skin();
    l.update();
    l.switch_to("1.0");
    assert!(l.skin_in_game().is_file(), "on 1.0");
    l.switch_to("1.1");
    assert!(l.skin_in_game().is_file(), "on 1.1 again");
}

// A profile pinning a version the skin was never projected into: the pack
// came while 1.0 was active, the profile goes back to 1.1.
#[test]
fn a_profile_on_another_version_keeps_the_pack_skin_in_the_game() {
    let l = lib_with_a_game();
    l.first();
    l.update();
    let v2 = l.version("1.1").id;
    l.switch_to("1.0");
    assert!(l.import_skin_pack(), "precondition: projected into 1.0");
    let now = chrono::Local::now().to_rfc3339();
    crate::overlay::create_profile(&l.conn, "p", "New", &now).unwrap();
    crate::overlay::add_profile_entry(&l.conn, "p", "dup_car", &v2).unwrap();
    crate::profiles::apply(&l.conn, &l.cfg, "p").unwrap();
    assert!(l.projection_in("1.1").is_dir(), "1.1 carries the projection");
    assert!(l.skin_in_game().is_file(), "the game still has the skin");
}

// The active version reinstalled from its kept source: its folder is
// rewritten from the archive, which knows nothing of the pack. The store of
// the skin must survive the version folder being emptied.
#[test]
fn reinstalling_the_version_keeps_the_pack_skin() {
    let l = car_with_a_pack_skin();
    let kept = l.source(|_| {});
    crate::overlay::set_kept_archive(&l.conn, &l.version("1.0").id, &kept.to_string_lossy()).unwrap();
    crate::maintenance::reinstall_from_archive(&l.conn, &l.cfg, "dup_car").unwrap();
    let store = l.library.join("skins/dup_car").join(PACK_SKIN).join("preview.jpg");
    assert!(store.is_file(), "the skin's own store is untouched");
    assert!(
        crate::activation::is_junction(&l.projection_in("1.0")),
        "the reinstalled version carries the projection again"
    );
    crate::activation::activate(&l.conn, &l.cfg, "dup_car", None).unwrap();
    assert!(l.skin_in_game().is_file(), "and the game has the skin");
}

// A pack for a car not in the library yet waits under its id (§4.3bis), and
// plugs in when the car arrives.
#[test]
fn a_car_imported_after_its_pack_gets_the_skin() {
    let l = lib_with_a_game();
    assert!(!l.import_skin_pack(), "precondition: nothing projected without the car");
    l.first();
    assert!(l.projection_in("1.0").is_dir(), "1.0 carries the projection");
    assert!(l.skin_in_game().is_file(), "and the game has the skin");
}

// The projection is not a file of the version: the same update imported
// again is still a duplicate.
#[test]
fn the_same_update_imported_again_is_still_a_duplicate() {
    let l = car_with_a_pack_skin();
    l.update();
    assert_eq!(l.import(&l.update_source()), "DUPLICATE");
    assert_eq!(l.versions(), 2, "no third version");
}

// A version shipping a skin of the same name keeps its own: nothing is
// projected over it.
#[test]
fn a_version_shipping_a_skin_of_that_name_keeps_its_own() {
    let l = car_with_a_pack_skin();
    let root = l.source(|d| {
        write(
            d,
            "ui/ui_car.json",
            r#"{"name":"Dup Car","brand":"B","tags":[],"version":"1.1"}"#,
        );
        write(&d.join("skins").join(PACK_SKIN), "preview.jpg", "SHIPPED");
    });
    assert_eq!(l.import(&root), "UPDATE_REPLACE");
    let own = l.active_folder().join("skins").join(PACK_SKIN);
    assert!(
        !crate::activation::is_junction(&own),
        "1.1's own folder, not a projection"
    );
    assert_eq!(
        std::fs::read_to_string(l.skin_in_game()).unwrap(),
        "SHIPPED",
        "the game has the version's own skin"
    );
}

// Removed from the library, the skin leaves every version: a projection
// left in 1.0 would point at nothing once 1.0 is active again.
#[test]
fn a_removed_pack_skin_leaves_every_version() {
    let l = car_with_a_pack_skin();
    l.update();
    let sub = crate::overlay::list_subs_for_parent(&l.conn, "dup_car")
        .unwrap()
        .into_iter()
        .find(|s| s.name == PACK_SKIN)
        .unwrap();
    crate::submods::remove_sub(&l.conn, &l.cfg, &sub.id).unwrap();
    for label in ["1.0", "1.1"] {
        let dir = crate::libpath::resolve(l.cfg.library_path.as_deref(), &l.version(label).library_path).unwrap();
        let link = dir.join("skins").join(PACK_SKIN);
        assert!(
            std::fs::symlink_metadata(&link).is_err(),
            "no projection left in {label}"
        );
    }
    l.switch_to("1.0");
    assert!(!l.skin_in_game().exists(), "and the game no longer has it");
}

// A junction of that name which is not the skin's projection is not the
// skin's to take: removing the livery leaves it where it is.
#[test]
fn removing_the_pack_skin_leaves_a_junction_it_did_not_lay() {
    let l = car_with_a_pack_skin();
    l.update();
    let foreign = l.base.join("elsewhere");
    write(&foreign, "preview.jpg", "OTHER");
    let in_v1 = l.projection_in("1.0");
    crate::activation::remove_junction(&in_v1).unwrap();
    crate::activation::create_junction(&in_v1, &foreign).unwrap();
    let sub = crate::overlay::list_subs_for_parent(&l.conn, "dup_car")
        .unwrap()
        .into_iter()
        .find(|s| s.name == PACK_SKIN)
        .unwrap();
    crate::submods::remove_sub(&l.conn, &l.cfg, &sub.id).unwrap();
    assert!(
        crate::activation::is_junction(&in_v1),
        "the junction to another folder stays in 1.0"
    );
    assert!(
        std::fs::symlink_metadata(l.projection_in("1.1")).is_err(),
        "the skin's own projection left 1.1"
    );
}
