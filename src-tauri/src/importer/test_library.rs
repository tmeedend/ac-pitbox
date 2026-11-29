//! A library of one car, `dup_car`, imported through the real pipeline: the
//! fixture of the tests that re-import that car (duplicates, updates, a sound or
//! a skin pack in between).

use super::*;

pub(super) struct Lib {
    pub(super) base: crate::testutil::TempDir,
    pub(super) library: PathBuf,
    pub(super) conn: Connection,
    pub(super) cfg: AppConfig,
    pub(super) rules: Rules,
}

pub(super) fn lib() -> Lib {
    let base = crate::testutil::temp_dir("duplicates");
    let library = base.join("library");
    std::fs::create_dir_all(&library).unwrap();
    let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
    let cfg = AppConfig {
        sevenzip_exe: Some(crate::testutil::sevenzip()),
        library_path: Some(library.clone()),
        ..Default::default()
    };
    Lib {
        base,
        library,
        conn,
        cfg,
        rules: crate::rules::default_rules(),
    }
}

/// The car as a modder ships it: model, unpacked physics, skins, a few more.
/// Each file's content is its own name, so a change is a deliberate edit.
const FILES: &[(&str, &str)] = &[
    (
        "ui/ui_car.json",
        r#"{"name":"Dup Car","brand":"B","tags":[],"version":"1.0"}"#,
    ),
    ("model.kn5", "KN5-MODEL-v1"),
    ("data/engine.ini", "[ENGINE_DATA]\nLIMITER=8300\n"),
    ("data/drivetrain.ini", "[TRACTION]\nTYPE=RWD\n"),
    ("skins/red/preview.jpg", "RED"),
    ("sfx/car.bank", "BANK"),
];

impl Lib {
    /// Writes (or rewrites) the source folder `src/dup_car` from `FILES`, then
    /// lets `edit` change it.
    pub(super) fn source(&self, edit: impl FnOnce(&Path)) -> PathBuf {
        let root = self.base.join("src");
        let dir = root.join("dup_car");
        let _ = std::fs::remove_dir_all(&dir);
        for (rel, content) in FILES {
            let p = dir.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, content).unwrap();
        }
        edit(&dir);
        root
    }

    /// Imports `root/dup_car` as one folder, and returns what became of it.
    pub(super) fn import_mod(&self, root: &Path) -> ImportedMod {
        let dir = root.join("dup_car");
        let ctx = ImportCtx::silent();
        let r = import_one_folder(&ctx, &self.conn, &self.cfg, &self.rules, 0, &dir, true, &[], None);
        assert!(r.error.is_none(), "{:?}", r.error);
        r.mods[0].clone()
    }

    pub(super) fn import(&self, root: &Path) -> String {
        self.import_mod(root).outcome
    }

    pub(super) fn versions(&self) -> usize {
        crate::overlay::get_versions(&self.conn, "dup_car").unwrap().len()
    }

    /// The first import of the car as it ships.
    pub(super) fn first(&self) -> PathBuf {
        let root = self.source(|_| {});
        assert_eq!(self.import(&root), "IMPORT");
        root
    }

    pub(super) fn version(&self, label: &str) -> crate::overlay::VersionRow {
        crate::overlay::get_versions(&self.conn, "dup_car")
            .unwrap()
            .into_iter()
            .find(|v| v.version_label.as_deref() == Some(label))
            .unwrap_or_else(|| panic!("no version {label}"))
    }

    /// The source of the update: version 1.1, with a sound of its own.
    pub(super) fn update_source(&self) -> PathBuf {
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
    pub(super) fn update(&self) -> ImportedMod {
        let m = self.import_mod(&self.update_source());
        assert_eq!(m.outcome, "UPDATE_REPLACE", "the update is filed as a new version");
        m
    }

    pub(super) fn switch_to(&self, label: &str) {
        let v = self.version(label);
        crate::activation::activate(&self.conn, &self.cfg, "dup_car", Some(&v.id)).unwrap();
    }

    /// The library folder of the active version.
    pub(super) fn active_folder(&self) -> PathBuf {
        let active = crate::overlay::active_library_path(&self.conn, "dup_car")
            .unwrap()
            .unwrap();
        crate::libpath::resolve(self.cfg.library_path.as_deref(), &active).unwrap()
    }
}

pub(super) fn write(dir: &Path, rel: &str, content: &str) {
    let p = dir.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

/// What the update [`Lib::update_source`] ships in its `sfx/`.
pub(super) const BANK_V2: &str = "BANK OF THE SECOND VERSION";

/// The bank of the sound mod [`switch_a_sound_on`] stores.
pub(super) const MOD_BANK: &str = "MODBANK, NOT THE SAME LENGTH";

/// Switches a sound mod on for the car, as the user does: the car's `sfx/` in
/// the library then holds the mod's files and the original is kept apart.
pub(super) fn switch_a_sound_on(l: &mut Lib) {
    l.cfg.ac_install_path = Some(l.base.join("ac"));
    let sound = l.library.join("sounds").join("dup_car").join("v8");
    write(&sound, "car.bank", MOD_BANK);
    write(&sound, "GUIDs.txt", "MOD");
    let now = chrono::Local::now().to_rfc3339();
    crate::overlay::insert_sub_mod(
        &l.conn,
        "s1",
        "SOUND",
        "dup_car",
        "v8",
        &sound.to_string_lossy(),
        None,
        &now,
    )
    .unwrap();
    crate::submods::activate_sound(&l.conn, &l.cfg, "s1").unwrap();
    assert_eq!(
        std::fs::read_to_string(l.active_folder().join("sfx/car.bank")).unwrap(),
        MOD_BANK,
        "the sound really is switched"
    );
}
