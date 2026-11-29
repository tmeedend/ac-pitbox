//! A sound mod across versions of its car (§8.3): only the active version
//! carries a sound mod, and each version keeps its own original sound.
//!
//! The sound swap rewrites the `sfx/` of ONE version folder, while the active
//! sound and its kept original were per car. Every way of changing the version
//! (an update, the sheet's history, a profile, a reinstall) therefore left
//! a version with the mod's files, or wrote one version's original into
//! another, and the screen no longer said what played. Each test below is one
//! way it went wrong, all of them red on the code before the fix.

use super::bulk::{execute_bulk, BulkExecItem};
use super::test_library::{lib, switch_a_sound_on, write, Lib, MOD_BANK};
use super::*;

/// What the first version ships in its `sfx/` (`test_library::FILES`).
const BANK_V1: &str = "BANK";
/// What the update ships instead.
const BANK_V2: &str = "BANK OF THE SECOND VERSION";

impl Lib {
    fn version(&self, label: &str) -> crate::overlay::VersionRow {
        crate::overlay::get_versions(&self.conn, "dup_car")
            .unwrap()
            .into_iter()
            .find(|v| v.version_label.as_deref() == Some(label))
            .unwrap_or_else(|| panic!("no version {label}"))
    }

    /// The bank in the `sfx/` of version `label`, in the library.
    fn bank_of(&self, label: &str) -> String {
        let v = self.version(label);
        let dir = crate::libpath::resolve(self.cfg.library_path.as_deref(), &v.library_path).unwrap();
        std::fs::read_to_string(dir.join("sfx/car.bank")).unwrap()
    }

    /// The bank the game plays.
    fn game_bank(&self) -> String {
        let bank = self.base.join("ac/content/cars/dup_car/sfx/car.bank");
        std::fs::read_to_string(bank).unwrap()
    }

    fn active_sound(&self) -> Option<String> {
        crate::overlay::list_subs_for_parent(&self.conn, "dup_car")
            .unwrap()
            .into_iter()
            .find(|s| s.sub_type == "SOUND" && s.is_active)
            .map(|s| s.id)
    }

    /// The source of the update: version 1.1, with a sound of its own.
    fn update_source(&self) -> PathBuf {
        self.source(|d| {
            write(
                d,
                "ui/ui_car.json",
                r#"{"name":"Dup Car","brand":"B","tags":[],"version":"1.1"}"#,
            );
            write(d, "sfx/car.bank", BANK_V2);
        })
    }

    /// Imports the update, which becomes the active version.
    fn update(&self) -> ImportedMod {
        let m = self.import_mod(&self.update_source());
        assert_eq!(m.outcome, "UPDATE_REPLACE", "the update is filed as a new version");
        m
    }

    fn switch_to(&self, label: &str) {
        let v = self.version(label);
        crate::activation::activate(&self.conn, &self.cfg, "dup_car", Some(&v.id)).unwrap();
    }

    fn stock_sound(&self) {
        crate::submods::restore_sound(&self.conn, &self.cfg, "dup_car").unwrap();
    }

    fn sound_on(&self) {
        crate::submods::activate_sound(&self.conn, &self.cfg, "s1").unwrap();
    }
}

/// The car of version 1.0 in the game, with the sound mod `s1` switched on.
fn car_with_its_sound_on() -> Lib {
    let mut l = lib();
    l.first();
    switch_a_sound_on(&mut l);
    crate::activation::activate(&l.conn, &l.cfg, "dup_car", None).unwrap();
    assert_eq!(l.game_bank(), MOD_BANK, "precondition: the game plays the mod");
    l
}

// Case 1: the update laid its own sound, and the screen still said the mod
// was on.
#[test]
fn an_update_turns_the_sound_off_and_the_car_plays_its_new_sound() {
    let l = car_with_its_sound_on();
    let m = l.update();
    assert_eq!(
        m.sound_off,
        Some(crate::submods::SoundOff {
            sub_id: "s1".into(),
            name: "v8".into()
        }),
        "the report names the sound taken off, to offer it again"
    );
    assert_eq!(l.active_sound(), None, "the base says what plays: no sound mod");
    assert_eq!(l.bank_of("1.1"), BANK_V2, "the new version keeps its own sound");
    assert_eq!(l.game_bank(), BANK_V2, "and the game plays it");
}

// Case 2: "stock sound" after the update wrote the sound of 1.0 into 1.1,
// destroying the one 1.1 shipped with.
#[test]
fn the_stock_sound_after_an_update_is_the_new_versions_own() {
    let l = car_with_its_sound_on();
    l.update();
    l.stock_sound();
    assert_eq!(l.bank_of("1.1"), BANK_V2, "1.1 keeps the sound it shipped with");
    assert_eq!(l.game_bank(), BANK_V2, "and the game plays it");
}

// Case 3: back on 1.0, its folder still held the mod, while the screen said
// "stock sound".
#[test]
fn going_back_to_the_first_version_gives_it_its_own_sound() {
    let l = car_with_its_sound_on();
    l.update();
    l.stock_sound();
    l.switch_to("1.0");
    assert_eq!(l.active_sound(), None, "no sound mod on");
    assert_eq!(l.bank_of("1.0"), BANK_V1, "1.0 is back to the sound it shipped with");
    assert_eq!(l.game_bank(), BANK_V1, "and the game plays it");
    assert_eq!(l.bank_of("1.1"), BANK_V2, "1.1 untouched");
}

// Case 4: a sound tried once and removed, before the update. The original
// kept then was 1.0's, and came back into 1.1 the next time the mod was
// switched off.
#[test]
fn a_sound_tried_before_an_update_gives_back_the_new_versions_sound() {
    let l = car_with_its_sound_on();
    l.stock_sound();
    l.update();
    l.sound_on();
    assert_eq!(l.bank_of("1.1"), MOD_BANK, "the mod is laid on 1.1");
    l.stock_sound();
    assert_eq!(l.bank_of("1.1"), BANK_V2, "1.1 gets its own sound back, not 1.0's");
    assert_eq!(l.bank_of("1.0"), BANK_V1, "1.0 untouched");
}

// Case 5: the same update imported again came back as a third version, being
// compared with the original sound of 1.0.
#[test]
fn the_same_update_imported_again_is_a_duplicate() {
    let l = car_with_its_sound_on();
    l.update();
    assert_eq!(l.import(&l.update_source()), "DUPLICATE");
    assert_eq!(l.versions(), 2, "no third version");
}

// The answer "keep the mod on the new version": it is laid on 1.1, and 1.1's
// own sound is what is kept aside - for the stock sound and for a re-import.
#[test]
fn keeping_the_sound_on_the_new_version_keeps_that_versions_original() {
    let l = car_with_its_sound_on();
    l.update();
    l.sound_on();
    assert_eq!(l.game_bank(), MOD_BANK, "the game plays the mod on 1.1");
    assert_eq!(
        l.import(&l.update_source()),
        "DUPLICATE",
        "compared with 1.1's own sound"
    );
    assert_eq!(l.versions(), 2, "no third version");
    l.stock_sound();
    assert_eq!(l.bank_of("1.1"), BANK_V2, "1.1's own sound back");
    assert_eq!(l.bank_of("1.0"), BANK_V1, "1.0 untouched");
}

// Without a question to ask (bulk import): same rule, the sound goes off.
#[test]
fn a_bulk_update_turns_the_sound_off_too() {
    let l = car_with_its_sound_on();
    let root = l.update_source();
    let db = crate::overlay::Db(std::sync::Mutex::new(
        crate::overlay::open(&l.base.join("overlay.sqlite")).unwrap(),
    ));
    let items = [BulkExecItem {
        path: root.to_string_lossy().into_owned(),
        skip_ids: vec![],
        replace_ids: vec![],
    }];
    let r = execute_bulk(&ImportCtx::silent(), &db, &l.cfg, &l.rules, &items, true).unwrap();
    assert_eq!(r[0].mods[0].outcome, "UPDATE_REPLACE", "filed as an update");
    assert!(r[0].mods[0].sound_off.is_some(), "the bulk report says so too");
    assert_eq!(l.active_sound(), None, "the sound is off");
    assert_eq!(l.bank_of("1.1"), BANK_V2, "1.1 plays its own sound");
    assert_eq!(l.bank_of("1.0"), BANK_V1, "the version left got its own sound back");
}

// The sheet's history: switching versions while the mod is on 1.1 takes it
// off 1.1 first; the sheet lays it again on 1.0 if asked to.
#[test]
fn switching_versions_takes_the_sound_off_the_version_left() {
    let l = car_with_its_sound_on();
    l.update();
    l.sound_on();
    l.switch_to("1.0");
    assert_eq!(l.active_sound(), None, "the mod is off after the switch");
    assert_eq!(l.bank_of("1.1"), BANK_V2, "1.1 got its own sound back");
    assert_eq!(l.bank_of("1.0"), BANK_V1, "1.0 plays its own sound");
    assert_eq!(l.game_bank(), BANK_V1, "and the game plays it");
    l.sound_on();
    assert_eq!(l.game_bank(), MOD_BANK, "laid again on 1.0 when the user keeps it");
    l.stock_sound();
    assert_eq!(l.bank_of("1.0"), BANK_V1, "and 1.0's own sound comes back");
}

// The active version reinstalled from its kept source: its `sfx/` is
// rewritten with the original. The version does not change, so the mod made
// for it is laid again, and the original kept is the reinstalled one.
#[test]
fn reinstalling_the_version_keeps_its_sound_mod_on() {
    let l = car_with_its_sound_on();
    let kept = l.source(|_| {});
    crate::overlay::set_kept_archive(&l.conn, &l.version("1.0").id, &kept.to_string_lossy()).unwrap();
    crate::maintenance::reinstall_from_archive(&l.conn, &l.cfg, "dup_car").unwrap();
    assert_eq!(l.active_sound().as_deref(), Some("s1"), "still on");
    assert_eq!(l.bank_of("1.0"), MOD_BANK, "and still what the version holds");
    l.stock_sound();
    assert_eq!(l.bank_of("1.0"), BANK_V1, "the reinstalled original comes back");
}

// A profile pins another version: no one to ask per car, the sound goes off
// and the profile's report names it.
#[test]
fn a_profile_on_another_version_turns_the_sound_off_and_says_so() {
    let l = car_with_its_sound_on();
    let v1 = l.version("1.0").id;
    l.update();
    l.sound_on();
    let now = chrono::Local::now().to_rfc3339();
    crate::overlay::create_profile(&l.conn, "p", "Old", &now).unwrap();
    crate::overlay::add_profile_entry(&l.conn, "p", "dup_car", &v1).unwrap();
    let r = crate::profiles::apply(&l.conn, &l.cfg, "p").unwrap();
    assert_eq!(r.sounds_off.len(), 1, "one sound named");
    assert_eq!(r.sounds_off[0].sound, "v8", "named by the sound's name");
    assert_eq!(l.active_sound(), None, "the sound is off");
    assert_eq!(l.bank_of("1.1"), BANK_V2, "1.1 got its own sound back");
    assert_eq!(l.game_bank(), BANK_V1, "the game plays 1.0's own sound");
}

// The same profile applied with nothing to switch says nothing of sounds.
#[test]
fn a_profile_on_the_same_version_leaves_the_sound_on() {
    let l = car_with_its_sound_on();
    let v1 = l.version("1.0").id;
    let now = chrono::Local::now().to_rfc3339();
    crate::overlay::create_profile(&l.conn, "p", "Same", &now).unwrap();
    crate::overlay::add_profile_entry(&l.conn, "p", "dup_car", &v1).unwrap();
    let r = crate::profiles::apply(&l.conn, &l.cfg, "p").unwrap();
    assert!(r.sounds_off.is_empty(), "nothing to name");
    assert_eq!(l.active_sound().as_deref(), Some("s1"), "still on");
    assert_eq!(l.game_bank(), MOD_BANK, "and in the game");
}
