//! What a car needs outside its own folder, for its export (§10): 3D drivers
//! (`content/driver/*.kn5`), fonts (`content/fonts/*`), crews
//! (`content/texture/crew_*`), extension config. Ported from `drivers.py`/
//! `fonts.py`/`cars.py::modFiles`. The archive itself is `share::pack`'s.
//!
//! The dependencies are read in `data/driver3d.ini` and
//! `data/digital_instruments.ini`. A car with only a packed `data.acd` has it
//! extracted by QuickBMS + `acd.bms` **when both are configured**; otherwise
//! the report says some may be missing. The game's own files are left out
//! ([[kunos]]).

use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use walkdir::WalkDir;

use crate::config::AppConfig;
use crate::kunos;
use crate::share::pack::Warning;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// What is found of a car's dependencies: files of the game by their path from
/// its root, and what could not be found.
struct Deps<'a> {
    ac: &'a Path,
    files: Vec<(String, PathBuf)>,
    warnings: Vec<Warning>,
}

impl Deps<'_> {
    /// Takes the file `rel` of the game; false when it is not there.
    fn file(&mut self, rel: String) -> bool {
        let Some(rel) = inside_game(&rel) else { return false };
        let src = self.ac.join(&rel);
        let there = src.is_file();
        if there {
            self.files.push((rel, src));
        }
        there
    }

    fn dir(&mut self, rel: &str) -> bool {
        let Some(rel) = inside_game(rel) else { return false };
        let src = self.ac.join(&rel);
        for e in WalkDir::new(&src).into_iter().filter_map(Result::ok) {
            if let (true, Ok(inside)) = (e.file_type().is_file(), e.path().strip_prefix(&src)) {
                let inside = inside.to_string_lossy().replace('\\', "/");
                self.files.push((format!("{rel}/{inside}"), e.path().to_path_buf()));
            }
        }
        src.is_dir()
    }

    fn missing(&mut self, key: &'static str, name: impl Into<String>) {
        self.warnings.push(Warning { key, name: name.into() });
    }
}

/// `rel` as an archive names it, `/` between its folders. `None` when it leaves
/// the game: the names come from the mod's own files, and `..` would hand on
/// whatever it points at.
fn inside_game(rel: &str) -> Option<String> {
    let parts: Vec<&str> = rel.split(['/', '\\']).filter(|p| !p.is_empty()).collect();
    parts.iter().all(|p| crate::share::plain_id(p)).then(|| parts.join("/"))
}

/// The dependencies of the car stored in `lib_car`. Best-effort: one that is
/// not there is a warning, never an error.
pub fn car_deps(cfg: &AppConfig, lib_car: &Path, car_id: &str) -> (Vec<(String, PathBuf)>, Vec<Warning>) {
    let mut deps = Deps {
        ac: cfg.ac_install_path.as_deref().unwrap_or(Path::new("")),
        files: Vec::new(),
        warnings: Vec::new(),
    };
    if cfg.ac_install_path.is_none() {
        deps.missing("noGame", "");
        return (deps.files, deps.warnings);
    }

    // The .ini: the mod's unpacked `data/` first, else its `data.acd`.
    let data_dir = lib_car.join("data");
    let packed = lib_car.join("data.acd");
    let mut extracted = None;
    let ini_dir = if data_dir.join("driver3d.ini").is_file() || data_dir.join("digital_instruments.ini").is_file() {
        Some(data_dir)
    } else if packed.is_file() {
        extracted = extract_acd(cfg, &packed);
        if extracted.is_none() {
            deps.missing("packedData", "data.acd");
        }
        extracted.clone()
    } else {
        None
    };

    // --- 3D drivers (driver3d.ini [MODEL] NAME + skins [DRIVER3D_MODEL] NAME) ---
    let mut drivers: Vec<String> = Vec::new();
    if let Some(ini) = ini_dir.as_ref().and_then(|dir| read_ini(&dir.join("driver3d.ini"))) {
        drivers.extend(ini.get("MODEL", "NAME").map(String::from));
    }
    // A skin's ext_config.ini may ask for a driver of its own.
    if let Ok(entries) = std::fs::read_dir(lib_car.join("skins")) {
        for skin in entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
            if let Some(ini) = read_ini(&skin.join("ext_config.ini")) {
                drivers.extend(ini.get("DRIVER3D_MODEL", "NAME").map(String::from));
            }
            collect_crews(&mut deps, &skin);
        }
    }
    for name in dedup(drivers) {
        if !kunos::is_kunos_driver(&name) && !deps.file(format!("content/driver/{name}.kn5")) {
            deps.missing("driver", format!("{name}.kn5"));
        }
    }

    // --- Fonts (digital_instruments.ini ITEM_n FONT) ---
    let mut fonts: Vec<String> = Vec::new();
    if let Some(ini) = ini_dir.and_then(|dir| read_ini(&dir.join("digital_instruments.ini"))) {
        for sec in ini.section_names() {
            if sec.to_ascii_uppercase().starts_with("ITEM_") {
                fonts.extend(ini.get(&sec, "FONT").map(String::from));
            }
        }
    }
    for name in dedup(fonts) {
        if !kunos::is_kunos_font(&name) {
            for ext in ["png", "txt", "ttf"] {
                deps.file(format!("content/fonts/{name}.{ext}"));
            }
        }
    }

    // --- The car's extension config (CSP) ---
    for rel in [
        format!("extension/config/cars/{car_id}.ini"),
        format!("extension/config/cars/loaded/{car_id}.ini"),
        format!("extension/config/cars/{car_id}.ini.blm"),
    ] {
        deps.file(rel);
    }
    if let Some(dir) = extracted {
        if let Err(e) = std::fs::remove_dir_all(&dir) {
            log::warn!("export: {} not removed: {e}", dir.display());
        }
    }
    (deps.files, deps.warnings)
}

/// The crews a `skin.ini` names ([CREW] SUIT/HELMET/BRAND): texture folders.
fn collect_crews(deps: &mut Deps, skin: &Path) {
    let Some(ini) = read_ini(&skin.join("skin.ini")) else {
        return;
    };
    for crew_type in ["SUIT", "HELMET", "BRAND"] {
        let Some(name) = ini.get("CREW", crew_type) else {
            continue;
        };
        if name.is_empty() || kunos::is_kunos_crew(name, crew_type) {
            continue;
        }
        // content/texture/crew_<type><name> (the name starts with a backslash).
        let rel = format!("content/texture/crew_{}{}", crew_type.to_lowercase(), name).replace('\\', "/");
        if !deps.dir(&rel) {
            deps.missing("crew", rel);
        }
    }
}

/// Extrait `data.acd` via QuickBMS + `acd.bms` si configurés (§10). La clé de
/// déchiffrement dérive du nom de dossier : l'`.acd` est lu dans son emplacement.
fn extract_acd(cfg: &AppConfig, acd: &Path) -> Option<PathBuf> {
    let quickbms = cfg.quickbms_exe.as_ref()?;
    let script = cfg.acd_bms_script.as_ref()?;
    let dest = std::env::temp_dir().join(format!("pitbox-acd-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dest).ok()?;

    let mut cmd = Command::new(quickbms);
    cmd.arg(script).arg(acd).arg(&dest);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let ok = cmd.output().map(|o| o.status.success()).unwrap_or(false);
    if ok {
        Some(dest)
    } else {
        let _ = std::fs::remove_dir_all(&dest);
        None
    }
}

fn dedup(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v.dedup();
    v
}

// --- Mini-lecteur INI (sections + clés, insensible à la casse) --------------

struct Ini {
    sections: Vec<(String, Vec<(String, String)>)>,
}

impl Ini {
    fn parse(text: &str) -> Ini {
        let mut sections: Vec<(String, Vec<(String, String)>)> = Vec::new();
        let mut current = String::new();
        sections.push((current.clone(), Vec::new()));
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                current = name.trim().to_string();
                sections.push((current.clone(), Vec::new()));
            } else if let Some((k, v)) = line.split_once('=') {
                // Coupe un éventuel commentaire en fin de valeur.
                let v = v.split(';').next().unwrap_or(v);
                if let Some(last) = sections.last_mut() {
                    last.1.push((k.trim().to_string(), v.trim().to_string()));
                }
            }
        }
        Ini { sections }
    }

    fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.sections
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(section))
            .and_then(|(_, kvs)| {
                kvs.iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(key))
                    .map(|(_, v)| v.as_str())
            })
    }

    fn section_names(&self) -> Vec<String> {
        self.sections.iter().map(|(n, _)| n.clone()).collect()
    }
}

fn read_ini(path: &Path) -> Option<Ini> {
    let text = std::fs::read_to_string(path).ok()?;
    Some(Ini::parse(text.trim_start_matches('\u{feff}')))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ini_parse_and_lookup() {
        let ini = Ini::parse("[MODEL]\nNAME=custom_driver ; comment\n\n[ITEM_0]\nFONT=myfont\n[ITEM_1]\nFONT=arial\n");
        assert_eq!(ini.get("model", "name"), Some("custom_driver"));
        assert_eq!(ini.get("ITEM_0", "FONT"), Some("myfont"));
        let items: Vec<String> = ini
            .section_names()
            .into_iter()
            .filter(|s| s.to_ascii_uppercase().starts_with("ITEM_"))
            .collect();
        assert_eq!(items.len(), 2);
    }

    /// §10: a car's own driver travels with it, the game's never.
    #[test]
    fn a_car_brings_its_driver_and_not_the_games() {
        let base = crate::testutil::temp_dir("exp");
        let ac = base.join("ac");
        let car = base.join("mycar");
        std::fs::create_dir_all(car.join("data")).unwrap();
        std::fs::create_dir_all(ac.join("content").join("driver")).unwrap();
        for name in ["custom_driver", "driver"] {
            std::fs::write(ac.join("content").join("driver").join(format!("{name}.kn5")), b"x").unwrap();
        }
        let cfg = AppConfig {
            ac_install_path: Some(ac),
            ..Default::default()
        };
        let brought = |name: &str| {
            std::fs::write(car.join("data").join("driver3d.ini"), format!("[MODEL]\nNAME={name}\n")).unwrap();
            let (files, warnings) = car_deps(&cfg, &car, "mycar");
            (files.into_iter().map(|(rel, _)| rel).collect::<Vec<_>>(), warnings)
        };
        assert_eq!(brought("custom_driver").0, ["content/driver/custom_driver.kn5"]);
        assert!(brought("driver").0.is_empty(), "the game has its own");
        assert_eq!(brought("ghost").1[0].key, "driver", "a missing one is said");

        // Names as mods write them: tidied, and never out of the game.
        let suit = |suit: &str, file: PathBuf| {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, b"x").unwrap();
            std::fs::create_dir_all(car.join("skins/red")).unwrap();
            std::fs::write(car.join("skins/red/skin.ini"), format!("[CREW]\nSUIT={suit}\n")).unwrap();
            brought("driver").0
        };
        let ac = cfg.ac_install_path.clone().unwrap();
        assert_eq!(
            suit("\\mine\\", ac.join("content/texture/crew_suit/mine/a.dds")),
            ["content/texture/crew_suit/mine/a.dds"]
        );
        assert!(suit("\\..\\..\\..\\..\\private", base.join("private/a.txt")).is_empty());
    }
}
