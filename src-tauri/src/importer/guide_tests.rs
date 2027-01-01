//! Archives with a `pitbox.json` (PITBOX§6.2, PITBOX§7.1): what one library
//! exports, another imports without a guess, and recognises the next time.

use super::test_library::write;
use super::tests::import_folder_for_test;
use super::*;
use crate::layers::HostKind;
use crate::overlay;
use crate::share::pack::{self, Part};
use crate::share::{About, Kind, Manifest, Original};
use crate::usermeta::EntityKind;

/// A machine: a library, and a game when `cfg.ac_install_path` matters.
struct Pc {
    base: crate::testutil::TempDir,
    conn: Connection,
    cfg: AppConfig,
}

impl Pc {
    fn new() -> Self {
        let base = crate::testutil::temp_dir("guide");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content/cars")).unwrap();
        std::fs::create_dir_all(ac.join("content/tracks")).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library),
            ac_install_path: Some(ac),
            ..Default::default()
        };
        Self { base, conn, cfg }
    }

    fn import(&self, dir: &Path, decisions: &[ImportDecision]) -> ArchiveResult {
        import_folder_for_test(
            &self.conn,
            &self.cfg,
            &crate::rules::default_rules(),
            dir,
            true,
            decisions,
        )
    }

    /// `base/<name>/content/cars/car_x`, a car with its own sound and skin.
    fn car(&self, name: &str, physics: &str) -> PathBuf {
        let src = self.base.join(name);
        let dir = src.join("content/cars/car_x");
        write(
            &dir,
            "ui/ui_car.json",
            r#"{"name":"Car X","brand":"B","version":"1.0"}"#,
        );
        write(&dir, "car_x.kn5", "sc6969 model");
        write(&dir, "data/car.ini", physics);
        write(&dir, "data/driver3d.ini", "[MODEL]\nNAME=me\n");
        write(&dir, "sfx/car_x.bank", "OWN");
        write(&dir, "skins/red/livery.dds", "RED");
        src
    }

    fn layers(&self, host: &str, kind: HostKind) -> Vec<overlay::LayerRow> {
        overlay::list_layers(&self.conn, host, kind).unwrap()
    }

    fn part(&self, entity: EntityKind, id: &str, about: About) -> Part {
        let mut part = pack::locate(&self.conn, &self.cfg, entity, id).unwrap();
        part.identify(about);
        part.remember(&self.conn).unwrap();
        part
    }

    /// Exports `parts` as `name`, extracted: what the import receives.
    fn export(&self, name: &str, parts: &[(Part, bool)]) -> PathBuf {
        let zip = self.base.join(format!("{name}.zip"));
        pack::write_archive(&self.cfg, parts, &zip).unwrap();
        let out = self.base.join("out").join(name);
        zip::ZipArchive::new(std::fs::File::open(&zip).unwrap())
            .unwrap()
            .extract(&out)
            .unwrap();
        out
    }
}

fn by(author: &str) -> About {
    About {
        author: Some(author.into()),
        version: Some("2".into()),
        page_url: Some("https://example.org/mod".into()),
        update_url: Some("https://example.org/dl".into()),
    }
}

fn manifest(dir: &Path) -> Manifest {
    crate::share::parse_manifest(&std::fs::read_to_string(dir.join("pitbox.json")).unwrap()).unwrap()
}

fn answer(m: &ImportedMod, decision: &str) -> Vec<ImportDecision> {
    vec![ImportDecision {
        id: m.decision_key.clone().unwrap(),
        decision: decision.into(),
    }]
}

/// The whole journey: a car, its driver, a layer left as an option, a sound
/// and a skin come out of one library and land in another, each in its place.
#[test]
fn a_car_travels_with_what_attaches_to_it() {
    let a = Pc::new();
    write(
        a.cfg.ac_install_path.as_ref().unwrap(),
        "content/driver/me.kn5",
        "sc6969 driver",
    );
    a.import(&a.car("car", "A"), &[]);

    let layer = a.base.join("Night pack");
    write(&layer, "content/cars/car_x/ui/ui_car.json", r#"{"name":"Car X"}"#);
    write(&layer, "content/cars/car_x/extension/night.ini", "N");
    a.import(&layer, &[]);
    let layer = &a.layers("car_x", HostKind::Car)[0];

    let sound = a.base.join("Loud");
    write(&sound, "content/cars/car_x/sfx/car_x.bank", "LOUD");
    write(&sound, "content/cars/car_x/sfx/GUIDs.txt", "G");
    a.import(&sound, &[]);
    let skin = a.base.join("Blue skin");
    write(&skin, "content/cars/car_x/skins/blue/livery.dds", "BLUE");
    write(&skin, "content/cars/car_x/skins/blue/ui_skin.json", "{}");
    a.import(&skin, &[]);
    let subs = overlay::list_subs_for_parent(&a.conn, "car_x").unwrap();
    let sub = |t: &str| {
        subs.iter()
            .find(|s| s.sub_type == t && s.removable)
            .unwrap_or_else(|| panic!("{t}"))
    };

    let out = a.export(
        "all",
        &[
            (a.part(EntityKind::Mod, "car_x", by("Ann")), false),
            (a.part(EntityKind::Layer, &layer.id, by("Bob")), true),
            (a.part(EntityKind::SubMod, &sub("SOUND").id, by("Cid")), false),
            (a.part(EntityKind::SubMod, &sub("SKIN").id, by("Dee")), false),
        ],
    );
    assert!(
        out.join("content/cars/car_x/car_x.kn5").is_file(),
        "at its place in the game"
    );
    assert!(out.join("content/driver/me.kn5").is_file(), "with its driver");
    let m = manifest(&out);
    assert_eq!(m.items[1].path, "Options/Night pack/content/cars/car_x/");
    assert_eq!(m.items[1].original.as_ref().unwrap().name, "Car X");

    let b = Pc::new();
    let r = b.import(&out, &[]);
    assert!(r.error.is_none(), "{:?}", r.error);
    let outcomes: Vec<_> = r.mods.iter().map(|m| (m.outcome.as_str(), m.optional)).collect();
    assert_eq!(outcomes, [("IMPORT", false), ("EXTENSION", true)]);
    assert!(
        !b.layers("car_x", HostKind::Car)[0].is_active,
        "an option waits for its answer"
    );
    assert_eq!(
        b.layers("car_x", HostKind::Car)[0].source_archive.as_deref(),
        Some("Night pack")
    );
    assert_eq!(
        r.subs.iter().map(|s| s.sub_type.as_str()).collect::<Vec<_>>(),
        ["SOUND", "SKIN"]
    );
    assert!(r.others.is_empty(), "the driver is the car's: {:?}", r.others.len());
    let driver = crate::extras::library_copy(
        b.cfg.library_path.as_ref().unwrap(),
        crate::extras::OwnerKind::Car,
        "car_x",
        Path::new("content/driver/me.kn5"),
    );
    assert!(driver.is_file(), "{}", driver.display());
    let about = overlay::content_about(&b.conn, EntityKind::Mod, "car_x").unwrap();
    assert_eq!(about.about, by("Ann"));

    // The same archive again: nothing moves, nothing is asked.
    let r = b.import(&out, &[]);
    let outcomes: Vec<_> = r.mods.iter().map(|m| m.outcome.as_str()).collect();
    assert_eq!(outcomes, ["DUPLICATE", "LAYER_DUPLICATE"]);
    assert!(r
        .subs
        .iter()
        .all(|s| s.change == crate::submods::SubChange::AlreadyHere));
}

/// Two layers of one host in one archive are two layers: they share the folder
/// name `spa`, which used to be all a layer was known by.
#[test]
fn a_new_version_of_a_declared_layer_replaces_it_without_asking() {
    let a = Pc::new();
    a.import(&a.car("car", "A"), &[]);
    let src = a.base.join("Night pack");
    write(&src, "content/cars/car_x/ui/ui_car.json", r#"{"name":"Car X"}"#);
    write(&src, "content/cars/car_x/extension/night.ini", "1");
    a.import(&src, &[]);
    let id = a.layers("car_x", HostKind::Car)[0].id.clone();
    let v1 = a.export("night", &[(a.part(EntityKind::Layer, &id, by("Bob")), false)]);

    let b = Pc::new();
    b.import(&b.car("car", "A"), &[]);
    b.import(&v1, &[]);
    let row = b.layers("car_x", HostKind::Car)[0].clone();
    overlay::set_layer_active(&b.conn, &row.id, false).unwrap();

    // Everything about it changed but its identifier.
    let folder = crate::libpath::resolve(
        a.cfg.library_path.as_deref(),
        &a.layers("car_x", HostKind::Car)[0].library_path,
    )
    .unwrap();
    std::fs::remove_dir_all(folder.join("extension")).unwrap();
    write(&folder, "extension/dusk.ini", "2");
    let v2 = a.export("renamed", &[(a.part(EntityKind::Layer, &id, by("Bob")), false)]);
    let r = b.import(&v2, &[]);
    assert_eq!(r.mods[0].outcome, "LAYER_REPLACE");
    let after = b.layers("car_x", HostKind::Car);
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].id, row.id, "the same row, so its notes and rank stay");
    assert!(!after[0].is_active, "still off");

    // Someone else signs it: not a new version of Bob's.
    let mut stolen = manifest(&v2);
    stolen.items[0].about.author = Some("Eve".into());
    std::fs::write(v2.join("pitbox.json"), serde_json::to_vec(&stolen).unwrap()).unwrap();
    write(&v2.join("content/cars/car_x"), "extension/dusk.ini", "3");
    let r = b.import(&v2, &[]);
    assert_ne!(r.mods[0].outcome, "LAYER_REPLACE", "another author asks or adds");
}

/// A layer whose host is not here says which, whatever its folder looks like.
#[test]
fn a_declared_layer_names_the_mod_it_lacks() {
    let a = Pc::new();
    a.import(&a.car("car", "A"), &[]);
    let src = a.base.join("Night pack");
    write(&src, "content/cars/car_x/ui/ui_car.json", r#"{"name":"Car X"}"#);
    write(&src, "content/cars/car_x/extension/night.ini", "1");
    a.import(&src, &[]);
    let id = a.layers("car_x", HostKind::Car)[0].id.clone();
    let out = a.export("night", &[(a.part(EntityKind::Layer, &id, by("Bob")), false)]);

    let b = Pc::new();
    let r = b.import(&out, &[]);
    assert_eq!(r.mods[0].id_interne, "car_x");
    assert!(b.layers("car_x", HostKind::Car).is_empty(), "asked first");
    let r = b.import(&out, &answer(&r.mods[0], "park"));
    assert_eq!(b.layers("car_x", HostKind::Car).len(), 1, "{}", r.mods[0].outcome);

    // Its next version, the car still missing: it takes its place.
    write(&out, "content/cars/car_x/extension/night.ini", "2");
    let r = b.import(&out, &[]);
    assert_eq!(r.mods[0].outcome, "PARKED");
    let layers = b.layers("car_x", HostKind::Car);
    assert_eq!(layers.len(), 1, "one layer waits, not two");
    let dir = b.cfg.library_path.as_ref().unwrap().join(&layers[0].library_path);
    assert_eq!(std::fs::read_to_string(dir.join("extension/night.ini")).unwrap(), "2");
}

/// A declared car is that car's next version, by the same author; another
/// author's is asked.
#[test]
fn a_declared_car_updates_unless_someone_else_signs_it() {
    let a = Pc::new();
    a.import(&a.car("car", "A"), &[]);
    let v1 = a.export("v1", &[(a.part(EntityKind::Mod, "car_x", by("Ann")), false)]);
    let b = Pc::new();
    b.import(&v1, &[]);

    write(&v1.join("content/cars/car_x"), "data/car.ini", "B");
    write(&v1.join("content/cars/car_x"), "car_x.kn5", "sc6969 longer model");
    assert_eq!(b.import(&v1, &[]).mods[0].outcome, "UPDATE_REPLACE");

    let mut m = manifest(&v1);
    m.items[0].about.author = Some("Eve".into());
    std::fs::write(v1.join("pitbox.json"), serde_json::to_vec(&m).unwrap()).unwrap();
    write(&v1.join("content/cars/car_x"), "data/car.ini", "C, longer");
    let r = b.import(&v1, &[]);
    assert_eq!(r.mods[0].outcome, "AMBIGUOUS");
    assert_eq!(
        overlay::get_versions(&b.conn, "car_x").unwrap().len(),
        2,
        "nothing written yet"
    );
}

/// The sound of a mod that is switched on lies in the car's folder: what
/// travels is the car's own.
#[test]
fn a_car_travels_with_its_own_sound_and_never_protected() {
    let a = Pc::new();
    a.import(&a.car("car", "A"), &[]);
    let sound = a.base.join("Loud");
    write(&sound, "content/cars/car_x/sfx/car_x.bank", "LOUD");
    write(&sound, "content/cars/car_x/sfx/GUIDs.txt", "G");
    a.import(&sound, &[]);
    let id = overlay::list_subs_for_parent(&a.conn, "car_x")
        .unwrap()
        .into_iter()
        .find(|s| s.sub_type == "SOUND" && s.removable)
        .unwrap()
        .id;
    crate::submods::activate_sound(&a.conn, &a.cfg, &id).unwrap();
    let out = a.export("car", &[(a.part(EntityKind::Mod, "car_x", by("Ann")), false)]);
    assert_eq!(
        std::fs::read_to_string(out.join("content/cars/car_x/sfx/car_x.bank")).unwrap(),
        "OWN"
    );
    assert!(!out.join("content/cars/car_x/sfx/GUIDs.txt").exists());

    let folder = overlay::active_library_path(&a.conn, "car_x").unwrap().unwrap();
    let folder = crate::libpath::resolve(a.cfg.library_path.as_deref(), &folder).unwrap();
    write(&folder, "car_x.kn5", "encrypted");
    let err = pack::export_to_dir(&a.conn, &a.cfg, "car_x", &a.base).unwrap_err();
    assert_eq!(err, crate::errors::SHARE_PROTECTED);
}

/// An "other" mod is its archive: the manifest beside it stays out of the
/// game, and its next version takes the same row.
#[test]
fn a_declared_other_mod_is_recognised_and_its_manifest_left_out() {
    let a = Pc::new();
    let src = a.base.join("Flags");
    write(&src, "content/texture/flags/fr.png", "1");
    a.import(&src, &[]);
    let id = overlay::list_other_mods(&a.conn).unwrap()[0].id.clone();
    let out = a.export("flags", &[(a.part(EntityKind::Other, &id, by("Fay")), false)]);

    let b = Pc::new();
    let game = b.cfg.ac_install_path.clone().unwrap();
    write(&game, "content/texture/clouds/a.dds", "GAME");
    let r = b.import(&out, &[]);
    assert_eq!(r.others.len(), 1, "{:?}", r.error);
    assert!(game.join("content/texture/flags/fr.png").is_file(), "laid");
    assert!(!game.join("pitbox.json").exists());

    write(&out, "content/texture/flags/fr.png", "22");
    write(&out, "content/texture/flags/it.png", "3");
    let first = overlay::list_other_mods(&b.conn).unwrap()[0].imported_at.clone();
    let r = b.import(&out, &[]);
    assert!(r.others[0].updated);
    let now = overlay::list_other_mods(&b.conn).unwrap()[0].imported_at.clone();
    assert!(now > first, "dated from its latest files (§7bis)");
    assert_eq!(overlay::list_other_mods(&b.conn).unwrap().len(), 1);
    assert!(
        game.join("content/texture/flags/it.png").is_file(),
        "the new files are laid"
    );
    assert_eq!(
        std::fs::read_to_string(game.join("content/texture/flags/fr.png")).unwrap(),
        "22"
    );
    assert!(b.import(&out, &[]).others[0].already_here);

    // A version that now replaces a file of the game waits for the answer.
    write(&out, "content/texture/clouds/a.dds", "MOD");
    let r = b.import(&out, &[]);
    assert_eq!((r.others[0].optional, r.others[0].game_files_replaced), (true, 1));
    let in_game = || std::fs::read_to_string(game.join("content/texture/clouds/a.dds")).unwrap();
    assert_eq!(in_game(), "GAME");

    // Once accepted, the next version is not asked about again.
    crate::others::activate_other(&b.conn, &b.cfg, &r.others[0].id).unwrap();
    write(&out, "content/texture/clouds/a.dds", "MOD 2");
    assert!(!b.import(&out, &[]).others[0].optional);
    assert_eq!(in_game(), "MOD 2");
}

/// The name and the address come from a file anyone can edit (PITBOX§2.2): the
/// name never leads out of its folder, nor into another mod's, whatever its
/// case; an address that is not a web page is dropped.
#[test]
fn a_manifest_cannot_name_its_way_into_another_folder() {
    let pc = Pc::new();
    let declare = |archive: &str, item: serde_json::Value, file: &str, content: &str| {
        let src = pc.base.join(archive);
        write(&src, file, content);
        let manifest = serde_json::json!({ "format": 1, "app_version": "1", "exported_at": "", "items": [item] });
        write(&src, "pitbox.json", &manifest.to_string());
        pc.import(&src, &[])
    };
    let other = |name: &str| serde_json::json!({ "kind": "other", "id": name, "name": name, "version": 1, "path": "" });
    let library = pc.cfg.library_path.clone().unwrap();
    for (i, name) in ["..", "", "...zip"].iter().enumerate() {
        declare(&format!("o{i}"), other(name), "content/texture/x/a.png", name);
    }
    for row in overlay::list_other_mods(&pc.conn).unwrap() {
        let dir = library.join(&row.library_path);
        assert_eq!(dir.parent().unwrap(), library.join("others"), "{}", row.id);
        assert!(row.id.starts_with("Pit Box"), "{}", row.id);
    }

    let skin = |uid: &str, name: &str| {
        serde_json::json!({
            "kind": "skin", "id": uid, "name": name, "version": 1,
            "path": format!("content/cars/car_x/skins/{name}/"),
            "original": { "kind": "car", "id": "car_x", "name": "Car X", "url": "file:///c:/x" },
        })
    };
    declare(
        "s1",
        skin("u1", "Red"),
        "content/cars/car_x/skins/Red/livery.dds",
        "ONE",
    );
    declare(
        "s2",
        skin("u2", "red"),
        "content/cars/car_x/skins/red/livery.dds",
        "TWO",
    );
    let subs = overlay::list_subs_for_parent(&pc.conn, "car_x").unwrap();
    let files: std::collections::BTreeSet<_> = subs
        .iter()
        .map(|s| std::fs::read_to_string(library.join(&s.library_path).join("livery.dds")).unwrap())
        .collect();
    assert_eq!(files.len(), 2, "each keeps its own files: {files:?}");
    let about = overlay::content_about(&pc.conn, EntityKind::SubMod, &subs[0].id).unwrap();
    assert_eq!(about.original.unwrap().url, None);
}

/// A car whose own sound was lost is exported, and the report says it is mute.
#[test]
fn a_car_exported_without_its_sound_says_so() {
    let a = Pc::new();
    a.import(&a.car("car", "A"), &[]);
    let mut part = a.part(EntityKind::Mod, "car_x", by("Ann"));
    part.lose_original_sound();
    let report = pack::write_archive(&a.cfg, &[(part, false)], &a.base.join("mute.zip")).unwrap();
    assert!(
        report.warnings.iter().any(|w| w.key == "sound"),
        "{:?}",
        report.warnings
    );
}

/// A sound replaced by its next version stays the one the car plays.
#[test]
fn a_new_version_of_a_declared_sound_keeps_its_switch() {
    let a = Pc::new();
    a.import(&a.car("car", "A"), &[]);
    let sound = a.base.join("Loud");
    write(&sound, "content/cars/car_x/sfx/car_x.bank", "LOUD");
    write(&sound, "content/cars/car_x/sfx/GUIDs.txt", "G");
    a.import(&sound, &[]);
    let find = |pc: &Pc| {
        overlay::list_subs_for_parent(&pc.conn, "car_x")
            .unwrap()
            .into_iter()
            .find(|s| s.sub_type == "SOUND" && s.removable)
            .unwrap()
    };
    a.part(EntityKind::SubMod, &find(&a).id, by("Sid"));
    let out = a.export("loud", &[(a.part(EntityKind::SubMod, &find(&a).id, by("Cid")), false)]);
    let again = pack::locate(&a.conn, &a.cfg, EntityKind::SubMod, &find(&a).id).unwrap();
    assert_eq!(
        again.about.about.author.as_deref(),
        Some("Cid"),
        "the last author said is proposed again"
    );

    let b = Pc::new();
    b.import(&b.car("car", "A"), &[]);
    b.import(&out, &[]);
    let id = find(&b).id;
    crate::submods::activate_sound(&b.conn, &b.cfg, &id).unwrap();
    write(&out, "content/cars/car_x/sfx/car_x.bank", "LOUDER");
    let first = overlay::list_all_subs(&b.conn).unwrap()[0].imported_at.clone();
    let r = b.import(&out, &[]);
    assert_eq!(r.subs[0].change, crate::submods::SubChange::Updated);
    let now = overlay::list_all_subs(&b.conn).unwrap()[0].imported_at.clone();
    assert!(now > first, "dated from its latest files (§7bis)");
    assert_eq!(find(&b).id, id);
    assert!(find(&b).is_active);
    let folder = overlay::active_library_path(&b.conn, "car_x").unwrap().unwrap();
    let folder = crate::libpath::resolve(b.cfg.library_path.as_deref(), &folder).unwrap();
    assert_eq!(
        std::fs::read_to_string(folder.join("sfx/car_x.bank")).unwrap(),
        "LOUDER"
    );
}

/// What the manifest says this import cannot do is refused before anything is
/// written; a `pitbox.json` that is not ours changes nothing.
#[test]
fn a_manifest_this_import_cannot_follow_is_refused_whole() {
    let pc = Pc::new();
    let src = pc.car("car", "A");
    let original = Original {
        kind: Kind::Car,
        id: "car_x".into(),
        name: "Car X".into(),
        author: None,
        version: None,
        url: None,
    };
    let item = |kind: &str, version: u32| {
        let path = if kind == "grid" {
            "items/grid-g/"
        } else {
            "content/cars/car_x/"
        };
        serde_json::json!({
            "format": 1, "app_version": "1", "exported_at": "", "items": [{
                "kind": kind, "id": "car_x", "name": "X", "version": version,
                "path": path, "original": original,
            }]
        })
        .to_string()
    };
    for (raw, key) in [
        (item("grid", 1), crate::errors::ARCHIVE_IS_PITBOX),
        (item("car", 99), crate::errors::SHARE_TOO_NEW),
        (item("hologram", 1), crate::errors::SHARE_TOO_NEW),
    ] {
        std::fs::write(src.join("pitbox.json"), raw).unwrap();
        assert_eq!(pc.import(&src, &[]).error.as_deref(), Some(key));
        assert!(
            !overlay::mod_exists(&pc.conn, "car_x").unwrap(),
            "{key}: nothing written"
        );
    }
    std::fs::write(src.join("pitbox.json"), r#"{"pizza": true}"#).unwrap();
    assert_eq!(pc.import(&src, &[]).mods[0].outcome, "IMPORT");
}

/// §4.3bis: "keep it for later" on a skin whose car is missing files it. The
/// answer comes back as a resumed import, which used to stop before the skins.
#[test]
fn a_skin_kept_for_a_missing_car_is_filed() {
    let pc = Pc::new();
    let src = pc.base.join("Blue skin");
    write(&src, "content/cars/ghost/skins/blue/livery.dds", "BLUE");
    write(&src, "content/cars/ghost/skins/blue/ui_skin.json", "{}");
    let r = pc.import(&src, &[]);
    assert!(r.subs[0].awaiting_decision, "asked first");
    let id = format!("{}/{}", r.subs[0].parent_id, r.subs[0].name);
    pc.import(
        &src,
        &[ImportDecision {
            id,
            decision: "park".into(),
        }],
    );
    assert_eq!(overlay::list_subs_for_parent(&pc.conn, "ghost").unwrap().len(), 1);
}

/// PITBOX§2.2: the translations of a description travel with the mod. One
/// already here stays, as long as it is of the text the mod gives.
#[test]
fn the_translations_travel_with_the_mod() {
    let describe = |src: &Path, text: &str| {
        let ui = serde_json::json!({ "name": "Car X", "brand": "B", "description": text });
        write(&src.join("content/cars/car_x"), "ui/ui_car.json", &ui.to_string());
    };
    let set = |pc: &Pc, lang: &str, source: &str, text: Option<&str>| {
        let t = overlay::DescriptionTranslation {
            lang: lang.into(),
            source: source.into(),
            text: text.map(Into::into),
        };
        overlay::set_description_translation(&pc.conn, "car_x", &t).unwrap();
    };
    let shown = |pc: &Pc| {
        crate::library::detail(&pc.conn, &pc.cfg, "car_x")
            .unwrap()
            .unwrap()
            .card
            .translations
    };
    let some = |t: &str| Some(t.to_string());

    let a = Pc::new();
    let src = a.car("car", "A");
    describe(&src, "A fast car.");
    a.import(&src, &[]);
    let none = a.export("none", &[(a.part(EntityKind::Mod, "car_x", by("Ann")), false)]);
    assert!(manifest(&none).items[0].translations.is_none(), "nothing translated");
    set(&a, "en", "A fast car.", None);
    set(&a, "fr", "A fast car.", Some("Une voiture rapide."));
    set(&a, "nl", "A fast car.", Some("Een snelle auto."));
    set(&a, "de", "An older text.", Some("Alt."));
    let v1 = a.export("v1", &[(a.part(EntityKind::Mod, "car_x", by("Ann")), false)]);
    let said = manifest(&v1).items[0].translations.clone().expect("translations");
    assert_eq!(said.source, "A fast car.");
    assert_eq!(
        said.texts.keys().collect::<Vec<_>>(),
        ["en", "fr", "nl"],
        "not the one of a text the mod no longer gives"
    );

    // An archive without them, as an older Pit Box writes it, then with them.
    let b = Pc::new();
    b.import(&none, &[]);
    assert!(shown(&b).is_empty(), "nothing came");
    set(&b, "fr", "A fast car.", Some("La mienne."));
    b.import(&v1, &[]);
    let here = shown(&b);
    assert_eq!(here["fr"], some("La mienne."), "the one of this library stays");
    assert_eq!(
        here["nl"],
        some("Een snelle auto."),
        "a language Pit Box does not speak too"
    );
    assert_eq!(here["en"], None, "already in English");

    // The next version says something else, and brings its own translation.
    let v2 = v1;
    describe(&v2, "A faster car.");
    write(&v2.join("content/cars/car_x"), "data/car.ini", "B");
    let mut m = manifest(&v2);
    m.items[0].translations = Some(crate::share::Translations {
        source: "A faster car.".into(),
        texts: [
            ("fr", some("Plus rapide.")),
            ("system", some("?")),
            ("it", some("  ")),
            ("es", Some("x".repeat(overlay::MAX_TRANSLATION + 1))),
        ]
        .map(|(l, t)| (l.to_string(), t))
        .into(),
    });
    std::fs::write(v2.join("pitbox.json"), serde_json::to_vec(&m).unwrap()).unwrap();
    assert_eq!(b.import(&v2, &[]).mods[0].outcome, "UPDATE_REPLACE");
    let here = shown(&b);
    assert_eq!(here["fr"], some("Plus rapide."), "over the one of the old text");
    for lang in ["it", "es", "system"] {
        assert!(!here.contains_key(lang), "{lang}: nothing fit to show");
    }
}
