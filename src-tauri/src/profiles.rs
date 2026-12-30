//! Profils (§7) : ensembles nommés de mods/versions activés, **plus** l'état
//! des Autres mods et des Apps (§7.3/§8.4) capturés dans le même
//! instantané. Appliquer un profil = **réconcilier** chacun des trois :
//! désactiver ce qui n'y est pas, activer ce qui y est.
//!
//! Autres mods et Apps n'ont pas de notion de version (juste actif/inactif),
//! contrairement aux mods (voiture/circuit) qui portent une version précise —
//! d'où deux tables séparées côté overlay (`profile_entries` /
//! `profile_extra_entries`) plutôt qu'un `version_id` optionnel.

use std::collections::{HashMap, HashSet};

use chrono::Local;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::activation;
use crate::apps;
use crate::config::AppConfig;
use crate::modscan::ModKind;
use crate::others;
use crate::overlay;

#[derive(Debug, Clone, Serialize)]
pub struct ApplyReport {
    pub activated: usize,
    pub deactivated: usize,
    pub errors: Vec<String>,
    /// Mods, apps and "other" mods of the profile that are in the showcase
    /// (ESPACE§6, ESPACE§5.6): left out and named apart, never an error — the
    /// profile keeps them for when their files come back.
    pub skipped: Vec<String>,
    /// Cars the profile put on another version while a sound mod was on
    /// (§8.3): the mod came off the version left, and is named here - a
    /// profile is applied in one go, there is no one to ask per car.
    pub sounds_off: Vec<ProfileSoundOff>,
}

/// One entry of [`ApplyReport::sounds_off`].
#[derive(Debug, Clone, Serialize)]
pub struct ProfileSoundOff {
    pub car: String,
    pub sound: String,
}

/// Crée un profil à partir de l'état actif courant : mods (voiture/circuit),
/// Autres mods et Apps confondus.
pub fn create_from_active(conn: &Connection, cfg: &AppConfig, name: &str) -> Result<String, String> {
    let id = Uuid::new_v4().to_string();
    overlay::create_profile(conn, &id, name, &Local::now().to_rfc3339()).map_err(|e| e.to_string())?;

    for m in overlay::list_mods(conn).map_err(|e| e.to_string())? {
        let kind = ModKind::from_column(&m.kind);
        if let Some(vid) = &m.active_version_id {
            if activation::is_mod_active(cfg, kind, &m.id_interne) {
                overlay::add_profile_entry(conn, &id, &m.id_interne, vid).map_err(|e| e.to_string())?;
            }
        }
    }

    // Autres mods (§7.3) : is_active est un simple drapeau overlay, pas de version.
    for o in overlay::list_other_mods(conn).map_err(|e| e.to_string())? {
        if o.is_active {
            overlay::add_profile_extra_entry(conn, &id, "other", &o.id).map_err(|e| e.to_string())?;
        }
    }

    // Apps (§8.4) : état dérivé de la junction, pas de version non plus.
    for a in apps::list_apps(conn, cfg).map_err(|e| e.to_string())? {
        if a.active {
            overlay::add_profile_extra_entry(conn, &id, "app", &a.id).map_err(|e| e.to_string())?;
        }
    }

    Ok(id)
}

/// Applique un profil : réconciliation des junctions, sur les trois types.
pub fn apply(conn: &Connection, cfg: &AppConfig, profile_id: &str) -> Result<ApplyReport, String> {
    let entries = overlay::get_profile_entries(conn, profile_id).map_err(|e| e.to_string())?;
    let target: HashMap<String, String> = entries.into_iter().map(|e| (e.mod_id, e.version_id)).collect();

    let extra = overlay::get_profile_extra_entries(conn, profile_id).map_err(|e| e.to_string())?;
    let target_other: HashSet<String> = extra
        .iter()
        .filter(|e| e.kind == "other")
        .map(|e| e.entry_id.clone())
        .collect();
    let target_apps: HashSet<String> = extra
        .iter()
        .filter(|e| e.kind == "app")
        .map(|e| e.entry_id.clone())
        .collect();

    let mut report = ApplyReport {
        activated: 0,
        deactivated: 0,
        errors: Vec::new(),
        skipped: Vec::new(),
        sounds_off: Vec::new(),
    };

    // --- Mods (voiture/circuit) ---
    for m in overlay::list_mods(conn).map_err(|e| e.to_string())? {
        let kind = ModKind::from_column(&m.kind);
        if activation::is_mod_active(cfg, kind, &m.id_interne) && !target.contains_key(&m.id_interne) {
            match activation::deactivate(conn, cfg, &m.id_interne) {
                Ok(()) => report.deactivated += 1,
                Err(e) => report.errors.push(format!("{} : {e}", m.id_interne)),
            }
        }
    }
    for (mod_id, version_id) in &target {
        let sound_before = crate::submods::sound_on(conn, mod_id);
        match activation::activate(conn, cfg, mod_id, Some(version_id)) {
            Ok(()) => {
                report.activated += 1;
                if let Some(sound) = sound_before.filter(|_| crate::submods::sound_on(conn, mod_id).is_none()) {
                    let m = overlay::get_mod(conn, mod_id).ok().flatten();
                    report.sounds_off.push(ProfileSoundOff {
                        car: m
                            .and_then(|m| m.display_name_user.or(m.display_name))
                            .unwrap_or_else(|| mod_id.clone()),
                        sound: sound.name,
                    });
                }
            }
            Err(e) if e == crate::errors::CONTENT_FREED => report.skipped.push(mod_id.clone()),
            Err(e) => report.errors.push(format!("{mod_id} : {e}")),
        }
    }

    // --- Autres mods (§7.3) ---
    for o in overlay::list_other_mods(conn).map_err(|e| e.to_string())? {
        if o.is_active && !target_other.contains(&o.id) {
            match others::deactivate_other(conn, cfg, &o.id) {
                Ok(()) => report.deactivated += 1,
                Err(e) => report.errors.push(format!("{} : {e}", o.id)),
            }
        }
    }
    for id in &target_other {
        match others::activate_other(conn, cfg, id) {
            Ok(_) => report.activated += 1,
            Err(e) if e == crate::errors::CONTENT_FREED => report.skipped.push(id.clone()),
            Err(e) => report.errors.push(format!("{id} : {e}")),
        }
    }

    // --- Apps (§8.4) ---
    for a in apps::list_apps(conn, cfg).map_err(|e| e.to_string())? {
        if a.active && !target_apps.contains(&a.id) {
            match apps::deactivate_app(conn, cfg, &a.id) {
                Ok(()) => report.deactivated += 1,
                Err(e) => report.errors.push(format!("{} : {e}", a.id)),
            }
        }
    }
    for id in &target_apps {
        match apps::activate_app(conn, cfg, id) {
            Ok(()) => report.activated += 1,
            Err(e) if e == crate::errors::CONTENT_FREED => report.skipped.push(id.clone()),
            Err(e) => report.errors.push(format!("{id} : {e}")),
        }
    }

    Ok(report)
}

// --- A profile in a `.pitbox` (PITBOX§5.7) -----------------------------------

/// `item.json` of a profile: ids only. A version is this machine's, so the
/// profile names its mods and takes their active version wherever it lands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileItem {
    pub mods: Vec<String>,
    #[serde(default)]
    pub others: Vec<String>,
    #[serde(default)]
    pub apps: Vec<String>,
}

fn db(e: rusqlite::Error) -> String {
    e.to_string()
}

/// The profile `id` as it reads here, every list sorted.
fn item_of(conn: &Connection, id: &str) -> Result<ProfileItem, String> {
    let mut mods: Vec<String> = overlay::get_profile_entries(conn, id)
        .map_err(db)?
        .into_iter()
        .map(|e| e.mod_id)
        .collect();
    let extra = overlay::get_profile_extra_entries(conn, id).map_err(db)?;
    let of = |kind: &str| {
        let mut ids: Vec<String> = extra
            .iter()
            .filter(|e| e.kind == kind)
            .map(|e| e.entry_id.clone())
            .collect();
        ids.sort();
        ids
    };
    mods.sort();
    Ok(ProfileItem {
        mods,
        others: of("other"),
        apps: of("app"),
    })
}

/// A profile as an item; its cars and tracks are its requirements.
pub fn export_item(conn: &Connection, id: &str) -> Result<crate::share::Outgoing, String> {
    use crate::share::{CarNeed, Kind, Outgoing, TrackNeed};
    let row = overlay::list_profiles(conn)
        .map_err(db)?
        .into_iter()
        .find(|p| p.id == id)
        .ok_or_else(|| crate::errors::SHARE_NOT_EXPORTABLE.to_string())?;
    let item = item_of(conn, id)?;
    let mut o = Outgoing::new(Kind::Profile, id, &row.name, &item)?;
    for m in &item.mods {
        match overlay::get_mod(conn, m)
            .map_err(db)?
            .map(|m| ModKind::from_column(&m.kind))
        {
            Some(ModKind::Track) => o.item.requires.tracks.push(TrackNeed {
                id: m.clone(),
                layout: None,
            }),
            Some(_) => o.item.requires.cars.push(CarNeed {
                id: m.clone(),
                skins: Vec::new(),
            }),
            // Gone from the library: what it was is no longer known.
            None => {}
        }
    }
    Ok(o)
}

/// Brings profiles in, never replacing one (PITBOX§6). A mod the library does
/// not hold is left out — a profile entry needs a version of this machine —
/// so a profile is compared on what it would hold here.
pub fn land(
    conn: &Connection,
    profiles: Vec<(String, String, ProfileItem)>,
) -> Result<Vec<crate::share::Landed>, String> {
    use crate::share::{Kind, Landed, Outcome};
    let here = overlay::list_profiles(conn).map_err(db)?;
    let mut names: Vec<String> = here.iter().map(|p| p.name.clone()).collect();
    let now = Local::now().to_rfc3339();
    let mut landed = Vec::new();
    for (id, name, mut item) in profiles {
        let mut versions = Vec::new();
        for m in std::mem::take(&mut item.mods) {
            if let Some(v) = overlay::get_mod(conn, &m)
                .map_err(db)?
                .and_then(|r| r.active_version_id)
            {
                versions.push(v);
                item.mods.push(m);
            }
        }
        let outcome = if here.iter().any(|p| p.id == id) {
            if item_of(conn, &id)? == item {
                Outcome::AlreadyHere
            } else {
                Outcome::Copied
            }
        } else {
            Outcome::Added
        };
        let (id, name) = match outcome {
            Outcome::Copied => (
                Uuid::new_v4().to_string(),
                crate::naming::numbered(&name, |n| names.iter().any(|x| x == n)),
            ),
            _ => (id, name),
        };
        if outcome != Outcome::AlreadyHere {
            overlay::in_savepoint(conn, || {
                overlay::create_profile(conn, &id, &name, &now)?;
                for (m, v) in item.mods.iter().zip(&versions) {
                    overlay::add_profile_entry(conn, &id, m, v)?;
                }
                for o in &item.others {
                    overlay::add_profile_extra_entry(conn, &id, "other", o)?;
                }
                for a in &item.apps {
                    overlay::add_profile_extra_entry(conn, &id, "app", a)?;
                }
                Ok(())
            })
            .map_err(db)?;
            names.push(name.clone());
        }
        landed.push(Landed {
            kind: Kind::Profile,
            id,
            name,
            outcome,
        });
    }
    Ok(landed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un profil doit rétablir les trois types capturés : mod (voiture),
    /// Autre mod et App — pas seulement les mods, qui étaient jusque-là les
    /// seuls réellement sauvegardés (Autres mods et Apps ignorés en silence).
    #[test]
    fn profile_round_trips_mod_other_and_app() {
        if !cfg!(windows) {
            return;
        }
        let base = crate::testutil::temp_dir("profile-extra");
        let ac = base.join("ac");
        let library = base.join("library");
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        std::fs::create_dir_all(ac.join("extension").join("config").join("tracks")).unwrap();
        let carv = library.join("cars").join("test_car").join("v1");
        std::fs::create_dir_all(&carv).unwrap();
        let other_src = library.join("other").join("MyShaderMod");
        std::fs::create_dir_all(
            other_src
                .join("extension")
                .join("config")
                .join("tracks")
                .join("newtrack"),
        )
        .unwrap();
        std::fs::write(
            other_src
                .join("extension")
                .join("config")
                .join("tracks")
                .join("newtrack")
                .join("track.ini"),
            b"x",
        )
        .unwrap();
        let app_dir = library.join("apps").join("MyApp");
        std::fs::create_dir_all(&app_dir).unwrap();
        std::fs::write(app_dir.join("MyApp.py"), b"# app").unwrap();

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let now = chrono::Local::now().to_rfc3339();

        overlay::upsert_mod(&conn, "test_car", "Car", Some("B"), Some("Test"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "test_car",
            Some("1.0"),
            None,
            &now,
            &carv.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "test_car", "v1").unwrap();
        overlay::insert_other_mod(&conn, "MyShaderMod", &other_src.to_string_lossy(), None, &now).unwrap();
        overlay::insert_app(&conn, "MyApp", &app_dir.to_string_lossy(), None, &now).unwrap();

        // Active les trois avant la capture.
        activation::activate(&conn, &cfg, "test_car", None).unwrap();
        others::activate_other(&conn, &cfg, "MyShaderMod").unwrap();
        apps::activate_app(&conn, &cfg, "MyApp").unwrap();

        let profile_id = create_from_active(&conn, &cfg, "Tout actif").unwrap();
        let row = overlay::list_profiles(&conn)
            .unwrap()
            .into_iter()
            .find(|p| p.id == profile_id)
            .unwrap();
        assert_eq!(
            row.entry_count, 3,
            "les 3 types comptent dans le profil, pas seulement le mod"
        );

        // Désactive tout, comme sur une machine fraîche après un simple
        // copiage de fichiers (aucune junction ne survit).
        activation::deactivate(&conn, &cfg, "test_car").unwrap();
        others::deactivate_other(&conn, &cfg, "MyShaderMod").unwrap();
        apps::deactivate_app(&conn, &cfg, "MyApp").unwrap();
        assert!(!activation::is_mod_active(&cfg, ModKind::Car, "test_car"));
        assert!(!overlay::list_other_mods(&conn).unwrap()[0].is_active);
        assert!(!apps::list_apps(&conn, &cfg).unwrap()[0].active);

        let report = apply(&conn, &cfg, &profile_id).unwrap();
        assert!(report.errors.is_empty(), "erreurs inattendues : {:?}", report.errors);
        assert_eq!(report.activated, 3);

        assert!(
            activation::is_mod_active(&cfg, ModKind::Car, "test_car"),
            "mod réactivé"
        );
        assert!(
            overlay::list_other_mods(&conn).unwrap()[0].is_active,
            "autre mod réactivé"
        );
        assert!(apps::list_apps(&conn, &cfg).unwrap()[0].active, "app réactivée");
    }

    /// Rule (ESPACE§5.6): an app or an "other" mod without its files is
    /// skipped by a profile, named apart — never an error, and the profile
    /// keeps it for when its files come back.
    #[test]
    fn a_profile_skips_an_app_and_an_other_mod_without_their_files() {
        let base = crate::testutil::temp_dir("profile-freed");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&ac).unwrap();
        let other_dir = library.join("others").join("Hud");
        std::fs::create_dir_all(other_dir.join("content").join("gui")).unwrap();
        std::fs::write(other_dir.join("content").join("gui").join("hud.png"), b"x").unwrap();
        let app_dir = library.join("apps").join("MyApp");
        std::fs::create_dir_all(&app_dir).unwrap();
        std::fs::write(app_dir.join("MyApp.py"), b"# app").unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let now = chrono::Local::now().to_rfc3339();
        overlay::insert_other_mod(&conn, "Hud", "others/Hud", None, &now).unwrap();
        overlay::insert_app(&conn, "MyApp", "apps/MyApp", None, &now).unwrap();
        overlay::create_profile(&conn, "p", "Both", &now).unwrap();
        overlay::add_profile_extra_entry(&conn, "p", "other", "Hud").unwrap();
        overlay::add_profile_extra_entry(&conn, "p", "app", "MyApp").unwrap();
        crate::testutil::free_addon(&conn, "other_mods", "Hud", &other_dir, None);
        crate::testutil::free_addon(&conn, "apps", "MyApp", &app_dir, None);

        let report = apply(&conn, &cfg, "p").unwrap();
        assert!(report.errors.is_empty(), "not an error: {:?}", report.errors);
        assert_eq!(report.activated, 0, "nothing laid");
        let mut skipped = report.skipped.clone();
        skipped.sort();
        assert_eq!(skipped, vec!["Hud", "MyApp"], "both named apart");
        assert!(!ac.join("apps").join("python").join("MyApp").exists());
        assert_eq!(
            overlay::get_profile_extra_entries(&conn, "p").unwrap().len(),
            2,
            "the profile keeps them"
        );
    }

    fn add_car(conn: &Connection, id: &str, kind: &str, version: &str) {
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(conn, id, kind, Some("B"), Some("Test"), "h", None, &now).unwrap();
        overlay::insert_version(
            conn,
            version,
            id,
            Some("1.0"),
            None,
            &now,
            "lib/x",
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(conn, id, version).unwrap();
    }

    /// PITBOX§5.7 and §6: a profile travels as ids, takes the active version
    /// of each mod where it lands, leaves out a mod the library lacks, comes
    /// back already here, and a different one arrives as a numbered copy.
    #[test]
    fn a_profile_travels_by_ids_and_never_replaces_one() {
        let base = crate::testutil::temp_dir("share-profile");
        let a = overlay::open(&base.join("a.sqlite")).unwrap();
        let b = overlay::open(&base.join("b.sqlite")).unwrap();
        add_car(&a, "test_car", "Car", "v1");
        add_car(&a, "test_track", "Track", "v2");
        add_car(&b, "test_car", "Car", "here");
        let now = chrono::Local::now().to_rfc3339();
        overlay::create_profile(&a, "p1", "Mine", &now).unwrap();
        overlay::add_profile_entry(&a, "p1", "test_car", "v1").unwrap();
        overlay::add_profile_entry(&a, "p1", "test_track", "v2").unwrap();
        overlay::add_profile_extra_entry(&a, "p1", "app", "MyApp").unwrap();

        let out = export_item(&a, "p1").unwrap();
        assert_eq!(out.item.requires.cars[0].id, "test_car");
        assert_eq!(out.item.requires.tracks[0].id, "test_track");
        let item: ProfileItem = out.body();

        let first = land(&b, vec![("p1".into(), "Mine".into(), item.clone())]).unwrap();
        assert_eq!(first[0].outcome, crate::share::Outcome::Added);
        let entries = overlay::get_profile_entries(&b, "p1").unwrap();
        assert_eq!(entries.len(), 1, "the track this library lacks is left out");
        assert_eq!(entries[0].version_id, "here", "the version of this machine");
        let again = land(&b, vec![("p1".into(), "Mine".into(), item.clone())]).unwrap();
        assert_eq!(again[0].outcome, crate::share::Outcome::AlreadyHere);

        let mut other = item;
        other.apps.push("Another".into());
        let copied = land(&b, vec![("p1".into(), "Mine".into(), other)]).unwrap();
        assert_eq!(
            (copied[0].outcome, copied[0].name.as_str()),
            (crate::share::Outcome::Copied, "Mine (2)")
        );
        assert_ne!(copied[0].id, "p1");
    }
}
