//! The one Pure plan Pit Box writes (METEO§4.2): `Plans/Stamp/pitbox-session.json`,
//! the stamp plan that has pureCtrl play Pit Box's own slots.
//!
//! A build output, like the settings CM writes for a controller: rewritten
//! before each launch that needs it, never listed as a plan of the user, never
//! read back. Not through `gamebackup.rs`: nothing of the game is replaced, so
//! there is nothing to back up nor restore — the file is Pit Box's own, beside
//! Pure's plans.
//!
//! The only file of `PurePlanner/` Pit Box ever writes, and it writes it only
//! when it is absent or carries Pit Box's mark: a plan the user saved under
//! that name in Pure Planner stays theirs. Every other file of the folder is
//! read only (METEO§4.1).

use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate};
use pitbox_weather::compile::PITBOX_SESSION_PLAN;
use pitbox_weather::condition::WeatherCondition;
use pitbox_weather::plan::{PurePlanKind, WeatherSlot};
use pitbox_weather::pure_plan::{is_pit_box_plan, stamp_plan_json, PurePresetTable, StampSession};

use super::pure::plans_dir;
use crate::launch::RaceSetup;

/// Same default as the Quick Drive preset when the session says nothing
/// (`quickdrive.rs`): the plan must not start colder than the session would.
const DEFAULT_AMBIENT_C: i32 = 22;

fn presets_path(ac_root: &Path) -> PathBuf {
    ac_root
        .join("extension")
        .join("config-ext")
        .join("PurePlanner")
        .join("WeatherPresets")
        .join("Default_WeatherPresets.json")
}

pub fn session_plan_path(ac_root: &Path) -> PathBuf {
    plans_dir(ac_root)
        .join(PurePlanKind::Stamp.folder())
        .join(format!("{PITBOX_SESSION_PLAN}.json"))
}

/// Pure's preset table, read at each launch, never copied. `None` when Pure
/// is not installed or its table does not read — then no plan is written.
fn read_presets(ac_root: &Path) -> Option<PurePresetTable> {
    let path = presets_path(ac_root);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(e) => {
            log::warn!("Pure presets {} unreadable — {e}", path.display());
            return None;
        }
    };
    let table = PurePresetTable::parse(&text);
    if table.is_none() {
        log::warn!("Pure presets {} not a preset table", path.display());
    }
    table
}

/// Whether the session plan's name is free for Pit Box: no file, or Pit Box's.
fn name_is_ours(path: &Path) -> bool {
    match std::fs::read_to_string(path) {
        Ok(text) => is_pit_box_plan(&text),
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    }
}

/// The conditions a launch can hand to pureCtrl in the session plan: those
/// Pure has a preset for, or none when the table does not read or the
/// reserved name is taken by a file Pit Box did not write. pureCtrl itself is
/// checked with the controllers. Silent: it runs for every preview of the
/// session screen, and the launch logs why it refuses (`write`).
pub fn plan_conditions(ac_root: &Path) -> Vec<WeatherCondition> {
    match read_presets(ac_root) {
        Some(presets) if name_is_ours(&session_plan_path(ac_root)) => presets.conditions(),
        _ => Vec::new(),
    }
}

/// What the plan takes from the session (METEO§4.2): its start — date and
/// hour, the hour that the plan would otherwise impose — its clock speed, its
/// temperatures and its wind direction.
fn stamp_session(setup: &RaceSetup, today: NaiveDate) -> StampSession {
    let date = setup
        .season_date
        .as_deref()
        .and_then(|d| NaiveDate::parse_from_str(d.get(..10)?, "%Y-%m-%d").ok())
        .unwrap_or(today);
    let midnight = date
        .and_hms_opt(0, 0, 0)
        .expect("midnight exists")
        .and_utc()
        .timestamp();
    let ambient = setup.ambient_c.unwrap_or(DEFAULT_AMBIENT_C);
    StampSession {
        start_timestamp: midnight + (f64::from(setup.time_hours) * 3600.0).round() as i64,
        time_multiplier: setup.time_multiplier.unwrap_or(1),
        air_c: ambient as f32,
        // Without a road temperature CM derives one; the air's is the closest
        // Pit Box knows.
        road_c: setup.road_c.unwrap_or(ambient) as f32,
        wind_direction_deg: setup.wind_direction_deg.unwrap_or(0) as f32,
    }
}

/// Writes the session plan for these slots, before CM starts. Fails — and
/// the launch with it — rather than letting pureCtrl play a plan of another
/// launch: the file is rewritten whole, aside then renamed over.
pub fn write(ac_root: &Path, slots: &[WeatherSlot], setup: &RaceSetup) -> Result<(), String> {
    let presets = read_presets(ac_root).ok_or("Pure presets unreadable")?;
    let path = session_plan_path(ac_root);
    if !name_is_ours(&path) {
        return Err(format!("{} was not written by Pit Box", path.display()));
    }
    let json = stamp_plan_json(slots, &stamp_session(setup, Local::now().date_naive()), &presets)
        .ok_or("a condition has no Pure preset")?;
    let dir = path.parent().expect("the plan has a folder");
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let aside = path.with_extension("json.tmp");
    std::fs::write(&aside, json).map_err(|e| format!("{}: {e}", aside.display()))?;
    std::fs::rename(&aside, &path).map_err(|e| {
        // Nothing of Pit Box's is left lying in the game's folder.
        if let Err(removal) = std::fs::remove_file(&aside) {
            log::warn!("{} not removed — {removal}", aside.display());
        }
        format!("{}: {e}", path.display())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::temp_dir;
    use pitbox_weather::condition::WeatherCondition::{Clear, Rain};

    const PRESETS: &str = r#"[
        ["rain", 7, 0.125, 0.8, 0.6, 0.125, 0.6, 20, 0.7, 0, 0.05, -4, -6],
        ["clear", 15, 0, 0, 0, 0, 0, 5, 0.5, 0, 1, 4, 8]
    ]"#;

    fn install_pure(ac: &Path) {
        let path = presets_path(ac);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, PRESETS).unwrap();
    }

    fn slots() -> Vec<WeatherSlot> {
        vec![
            WeatherSlot {
                condition: Clear,
                duration_min: 7,
            },
            WeatherSlot {
                condition: Rain,
                duration_min: 30,
            },
        ]
    }

    fn setup() -> RaceSetup {
        let mut s: RaceSetup = serde_json::from_value(serde_json::json!({
            "car_id": "ks_praga_r1",
            "track_id": "spa",
            "session_type": "practice",
        }))
        .expect("a minimal setup reads");
        s.time_hours = 14.5;
        s.season_date = Some("2026-06-20".into());
        s.time_multiplier = Some(2);
        s.ambient_c = Some(24);
        s.wind_direction_deg = Some(225);
        s
    }

    /// METEO§4.2: the session plan is written where pureCtrl's PLAN points,
    /// from the session's start, clock, temperatures and wind.
    #[test]
    fn the_session_plan_is_written_from_the_session() {
        let ac = temp_dir("pure-session-write");
        install_pure(&ac);
        assert!(!plan_conditions(&ac).is_empty(), "Pure installed, the name free");
        write(&ac, &slots(), &setup()).expect("written");
        let text = std::fs::read_to_string(session_plan_path(&ac)).expect("the plan is there");
        let plan: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            plan["container"][0]["data"]["timestamp"], 1_781_965_800,
            "2026-06-20 14:30, the session's start"
        );
        assert_eq!(plan["control"]["timemulti"], 2, "the session's clock");
        assert_eq!(plan["container"][0]["data"]["duration"], 840, "7 minutes at ×2");
        let weather = &plan["container"][1]["data"]["weather"];
        assert_eq!(weather["temp_air"], 24.0, "the session's air");
        assert_eq!(weather["temp_road"], 24.0, "no road temperature: the air's");
        assert_eq!(weather["wind_direction"], 225.0, "the session's wind");
        assert!(
            !session_plan_path(&ac).with_extension("json.tmp").exists(),
            "nothing left aside"
        );
    }

    /// METEO§4.2: a file of the reserved name that Pit Box did not write — a
    /// plan the user saved in Pure Planner — is never written over.
    #[test]
    fn a_plan_of_the_user_under_the_reserved_name_is_left_alone() {
        let ac = temp_dir("pure-session-theirs");
        install_pure(&ac);
        let path = session_plan_path(&ac);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let theirs = r#"{"container":[],"control":{"type":3,"loop":true,"timemulti":17}}"#;
        std::fs::write(&path, theirs).unwrap();
        assert!(plan_conditions(&ac).is_empty(), "the name is taken");
        assert!(write(&ac, &slots(), &setup()).is_err(), "the launch refuses");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), theirs, "their plan untouched");
    }

    /// METEO§4.2: Pit Box's own plan of a previous launch is rewritten whole.
    #[test]
    fn the_previous_session_plan_is_rewritten() {
        let ac = temp_dir("pure-session-again");
        install_pure(&ac);
        write(&ac, &slots(), &setup()).expect("first launch");
        let mut later = setup();
        later.time_hours = 9.0;
        write(&ac, &slots()[..1], &later).expect("second launch");
        let plan: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(session_plan_path(&ac)).unwrap()).unwrap();
        assert_eq!(
            plan["container"].as_array().unwrap().len(),
            1,
            "the second launch's slots only"
        );
    }

    /// METEO§4.2: without Pure's preset table, nothing is written — the values
    /// a rain segment needs are not invented.
    #[test]
    fn without_pure_s_presets_nothing_is_written() {
        let ac = temp_dir("pure-session-none");
        assert!(plan_conditions(&ac).is_empty(), "no Pure");
        assert!(write(&ac, &slots(), &setup()).is_err(), "nothing to write with");
        assert!(!session_plan_path(&ac).exists(), "no file");
    }

    /// METEO§4.2: a session without a date starts the plan today, at its hour.
    #[test]
    fn a_session_without_a_date_starts_today() {
        let mut s = setup();
        s.season_date = None;
        let today = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        assert_eq!(
            stamp_session(&s, today).start_timestamp,
            1_796_049_000,
            "2026-11-30 14:30"
        );
    }
}
