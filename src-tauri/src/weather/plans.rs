//! Weather plans of the library and their part in a launch (METEO§4, §11, §12).
//!
//! The plans live in `weather_plans.json` of the config folder — a file of
//! their own, written synchronously like every setting that must survive a
//! restart (golden rule 6), never in the browser's storage. Pure plans are not
//! stored here: they are read from Pure's folder and stay there (METEO§4.1).
//!
//! At launch, a plan reference is compiled ONCE, before anything is written:
//! the `WeatherId` it gives replaces the setup's simple weather, so the preset
//! CM receives and the one the journal keeps are the same draw.

use std::path::Path;

use pitbox_weather::archive::archive_plan;
use pitbox_weather::compile::{compile_for_launch, CompiledWeather};
use pitbox_weather::live::{live_preset, validate_live, LiveWeather};
use pitbox_weather::plan::{
    PlanContent, PlanOrigin, SessionSpan, WeatherPlan, WeatherPlanId, WeatherSeed, WeatherSlot,
};
use pitbox_weather::timeline::{length_unknown, session_timeline, with_open_length, LaunchShape};
use pitbox_weather::validate::{validate_weather_plan, PlanUsage, Severity, WeatherContext, WeatherPlanIssue};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::launch::{RaceSetup, SessionType};

const FILE: &str = "weather_plans.json";
/// Format of the file. Bumped only when an older Pit Box could no longer read it.
const VERSION: u32 = 1;

#[derive(Debug, Default, Serialize, Deserialize)]
struct PlansFile {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    plans: Vec<WeatherPlan>,
}

/// The file as it is, or an error when it exists but does not read — in which
/// case nothing may be written over it: an empty list saved on top would wipe
/// every plan the user made.
fn read_file(config_dir: &Path) -> Result<PlansFile, String> {
    let path = config_dir.join(FILE);
    match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| format!("{FILE} unreadable: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(PlansFile::default()),
        Err(e) => Err(format!("{FILE} unreadable: {e}")),
    }
}

fn write_file(config_dir: &Path, plans: Vec<WeatherPlan>) -> Result<(), String> {
    std::fs::create_dir_all(config_dir).map_err(|e| e.to_string())?;
    let file = PlansFile {
        version: VERSION,
        plans,
    };
    let text = serde_json::to_string_pretty(&file).map_err(|e| e.to_string())?;
    // Synchronous on purpose: the command returns once it is on disk. Written
    // aside then renamed over: a write cut short would otherwise leave a
    // truncated file, which lists nothing and refuses every save after it.
    let path = config_dir.join(FILE);
    let tmp = config_dir.join(format!("{FILE}.tmp"));
    std::fs::write(&tmp, text)
        .and_then(|()| std::fs::rename(&tmp, &path))
        .map_err(|e| e.to_string())
        .inspect_err(|e| log::warn!("{FILE} not saved: {e}"))
}

/// Every plan of the library. An unreadable file lists nothing, and says so in
/// the log; saving then refuses rather than overwrite it.
pub fn list(config_dir: &Path) -> Vec<WeatherPlan> {
    read_file(config_dir)
        .inspect_err(|e| log::warn!("{e}"))
        .map(|f| f.plans)
        .unwrap_or_default()
}

/// Creates (empty id) or replaces (same id) a plan, and returns it as stored.
///
/// Saved here, the plan is the user's: a mark of the AI connector it may
/// carry (MCP§9) is dropped, as a grid saved again from the session screen
/// loses its own. Only [`save_proposed`] writes one.
pub fn save(config_dir: &Path, mut plan: WeatherPlan) -> Result<WeatherPlan, String> {
    plan.proposed_by = None;
    store(config_dir, plan)
}

/// [`save`] for the AI connector (MCP§9): the plan is stored with the name of
/// the assistant that proposed it, which keeps it the connector's to rewrite.
pub fn save_proposed(config_dir: &Path, mut plan: WeatherPlan, client: &str) -> Result<WeatherPlan, String> {
    plan.proposed_by = Some(client.to_string());
    store(config_dir, plan)
}

fn store(config_dir: &Path, mut plan: WeatherPlan) -> Result<WeatherPlan, String> {
    if !matches!(plan.origin, PlanOrigin::PitBox) {
        return Err("a Pure plan is read from Pure's folder, never stored".into());
    }
    if matches!(&plan.content, PlanContent::Fixed(slots) if slots.is_empty()) {
        return Err("a weather plan has at least one slot (METEO§4)".into());
    }
    let mut plans = read_file(config_dir)?.plans;
    if plan.id.0.is_empty() {
        // Random rather than counted: an id is never reused after deletion,
        // and there is no counter to keep for that.
        plan.id = WeatherPlanId(format!("wp-{:016x}", fastrand::u64(..)));
    }
    match plans.iter_mut().find(|p| p.id == plan.id) {
        Some(existing) => *existing = plan.clone(),
        None => plans.push(plan.clone()),
    }
    write_file(config_dir, plans)?;
    Ok(plan)
}

/// Removes a plan. An unknown id is not an error: it is already gone.
pub fn delete(config_dir: &Path, id: &str) -> Result<(), String> {
    let mut plans = read_file(config_dir)?.plans;
    let before = plans.len();
    plans.retain(|p| p.id.0 != id);
    if plans.len() == before {
        return Ok(());
    }
    write_file(config_dir, plans)
}

/// What the timeline needs from a session setup: a weekend runs practice and
/// qualifying in minutes, then the race in laps; the other modes have no set
/// length in Quick Drive. Practice exists only in a weekend — a race without
/// qualifying is Quick Drive's Race mode, which has none (`mode_data_race`),
/// whatever `practice_enabled` says.
fn launch_shape(setup: &RaceSetup) -> LaunchShape {
    match setup.session_type {
        SessionType::Race => LaunchShape {
            practice_min: (setup.qualify_enabled && setup.practice_enabled).then_some(setup.practice_minutes),
            qualifying_min: setup.qualify_enabled.then_some(setup.qualify_minutes),
            race_laps: Some(setup.laps),
        },
        _ => LaunchShape::default(),
    }
}

/// METEO§2.2: this car's best on this layout, else anyone's.
fn best_lap_ms(conn: &Connection, setup: &RaceSetup) -> Option<u64> {
    let layout = setup.track_layout.as_deref().filter(|l| !l.is_empty());
    let lookup =
        crate::overlay::personal_best(conn, &setup.car_id, &setup.track_id, layout, None).and_then(|own| match own {
            Some(ms) => Ok(Some(ms)),
            None => crate::overlay::track_best_lap(conn, &setup.track_id, layout),
        });
    match lookup {
        Ok(best) => best.and_then(|ms| u64::try_from(ms).ok()),
        Err(e) => {
            log::warn!("weather plan: lap history unreadable — {e}");
            None
        }
    }
}

/// A plan by the id a session refers to it by: one of Pit Box's, or one of
/// Pure's, read from Pure's folder (METEO§4.1). A Pure plan whose file is gone
/// is missing like any other — the simple weather is kept (METEO§12).
pub(crate) fn find_plan(config_dir: &Path, ac_root: &Path, id: &WeatherPlanId) -> Option<WeatherPlan> {
    if id.0.starts_with(super::pure::ID_PREFIX) {
        return super::pure::find(ac_root, &id.0).map(|summary| summary.as_plan());
    }
    list(config_dir).into_iter().find(|p| p.id == *id)
}

/// The plan the setup runs, with its seed: the real weather it carries, made
/// into slots for its start and its sessions (CHAMP§5.5), else the plan it
/// names. `None` when it runs neither, or names a plan that is gone.
fn planned(
    config_dir: &Path,
    ac_root: &Path,
    setup: &RaceSetup,
    timeline: &[SessionSpan],
    ctx: &WeatherContext,
) -> Option<(WeatherPlan, WeatherSeed)> {
    if let Some(archive) = &setup.weather_archive {
        let multiplier = setup.time_multiplier.unwrap_or(1);
        // A fixed plan: the seed is never read.
        return archive_plan(archive, setup.time_hours, multiplier, timeline, ctx).map(|p| (p, WeatherSeed::Fixed(0)));
    }
    let reference = setup.weather_plan.as_ref()?;
    find_plan(config_dir, ac_root, &reference.id).map(|p| (p, reference.seed))
}

/// The sessions of this setup on the minutes axis, the race estimated from the
/// lap history, else from a lap simulated on the track's spline (METEO§2.2).
/// A lap actually driven always wins; the simulation is only asked for when
/// there is a race to estimate.
fn raw_timeline(conn: &Connection, ac_root: &Path, setup: &RaceSetup) -> Vec<SessionSpan> {
    let shape = launch_shape(setup);
    let lap = best_lap_ms(conn, setup).or_else(|| {
        shape.race_laps?;
        let layout = setup.track_layout.as_deref().filter(|l| !l.is_empty());
        super::laptime::simulated_lap_ms(conn, ac_root, &setup.car_id, &setup.track_id, layout)
    });
    session_timeline(&shape, lap)
}

/// The race of this setup, in minutes, as [`raw_timeline`] estimates it;
/// `None` when it cannot be (DISC§6.1 brings a regulation's minutes to it).
pub fn race_minutes(conn: &Connection, ac_root: &Path, setup: &RaceSetup) -> Option<f32> {
    raw_timeline(conn, ac_root, setup)
        .iter()
        .rfind(|s| s.kind == pitbox_weather::plan::SessionKind::Race)
        .map(|s| s.duration_min)
        .filter(|m| *m > 0.0)
}

/// [`raw_timeline`] with the length the driver gave a launch whose end is
/// unknown (METEO§2.2).
fn timeline_of(conn: &Connection, ac_root: &Path, setup: &RaceSetup) -> Vec<SessionSpan> {
    with_open_length(raw_timeline(conn, ac_root, setup), setup.weather_minutes)
}

/// What the session screen shows of the setup's plan before launching: the
/// sessions band, and what will not play as asked (METEO§2.2, §10). The same
/// timeline and validation as the launch, so the screen never promises what
/// the launch would refuse.
#[derive(Debug, Clone, Serialize)]
pub struct WeatherPreview {
    /// The setup names a plan the library still has.
    pub found: bool,
    pub timeline: Vec<SessionSpan>,
    /// The slots of a plan made for this launch — real weather (CHAMP§5.5) —,
    /// which no plan of the library holds for the band to draw.
    pub slots: Option<Vec<WeatherSlot>>,
    pub issues: Vec<WeatherPlanIssue>,
    /// The launch has no known end of its own (METEO§2.2): the screen asks
    /// how long its weather runs. Read before the driver's answer, so the
    /// field stays once filled.
    pub open_length: bool,
}

pub fn preview(conn: &Connection, ac_root: &Path, config_dir: &Path, setup: &RaceSetup) -> WeatherPreview {
    preview_for(conn, ac_root, config_dir, setup, PlanUsage::FreeSession)
}

/// [`preview`] for a given use: a championship launch validates its plan
/// under the stricter rules of a season (METEO§10, CHAMP§13).
pub fn preview_for(
    conn: &Connection,
    ac_root: &Path,
    config_dir: &Path,
    setup: &RaceSetup,
    usage: PlanUsage,
) -> WeatherPreview {
    let raw = raw_timeline(conn, ac_root, setup);
    let open_length = length_unknown(&raw);
    let timeline = with_open_length(raw, setup.weather_minutes);
    let ctx = super::context::collect_weather_context(ac_root, &setup.track_id);
    if let Some(live) = &setup.weather_live {
        return WeatherPreview {
            found: true,
            timeline,
            slots: None,
            issues: validate_live(live, &ctx),
            open_length,
        };
    }
    let Some((plan, seed)) = planned(config_dir, ac_root, setup, &timeline, &ctx) else {
        return WeatherPreview {
            found: false,
            timeline,
            slots: None,
            issues: Vec::new(),
            open_length,
        };
    };
    let issues = validate_weather_plan(&plan, &ctx, &timeline, usage, seed);
    let slots = match (&setup.weather_archive, &plan.content) {
        (Some(_), PlanContent::Fixed(slots)) => Some(slots.clone()),
        _ => None,
    };
    WeatherPreview {
        found: true,
        timeline,
        slots,
        issues,
        open_length,
    }
}

/// Whether the setup carries a weather the launch compiles — a plan, real
/// weather, a past day's weather — rather than a simple one sent as is. The
/// one gate before [`prepare_launch_weather`]: a weather left out of it
/// would launch silently under the simple weather.
pub fn compiles_weather(setup: &RaceSetup) -> bool {
    setup.weather_plan.is_some() || setup.weather_live.is_some() || setup.weather_archive.is_some()
}

/// Compiles the setup's plan, if it names one or carries a round's real
/// weather (CHAMP§5.5), and puts the result in the setup: `weather` becomes
/// the plan's `WeatherId`, `compiled_weather` what was drawn. A plan that no longer exists keeps the simple weather, with a
/// trace in the log (METEO§12). A plan that cannot be played as asked refuses
/// the launch (METEO§10.1, `Blocking`).
pub fn prepare_launch_weather(
    conn: &Connection,
    ac_root: &Path,
    config_dir: &Path,
    setup: &mut RaceSetup,
    usage: PlanUsage,
) -> Result<(), String> {
    setup.compiled_weather = None;
    // Real weather is a setting of the launch, not a plan (METEO§9): it wins
    // over a plan reference the setup may still carry.
    if let Some(live) = setup.weather_live {
        return prepare_live(ac_root, setup, &live);
    }
    let timeline = timeline_of(conn, ac_root, setup);
    let ctx = super::context::collect_weather_context(ac_root, &setup.track_id);
    let Some((plan, seed)) = planned(config_dir, ac_root, setup, &timeline, &ctx) else {
        if setup.weather_archive.is_some() {
            // Real weather is never replaced by an invented one (CHAMP§5.5).
            log::warn!("real weather of {} has no condition — launch refused", setup.track_id);
            return Err(crate::errors::REAL_WEATHER_MISSING.into());
        }
        if let Some(reference) = &setup.weather_plan {
            log::warn!(
                "weather plan {} ({}) missing — the simple weather is kept",
                reference.id.0,
                reference.last_known_name
            );
        }
        return Ok(());
    };

    let blocking: Vec<_> = validate_weather_plan(&plan, &ctx, &timeline, usage, seed)
        .into_iter()
        .filter(|i| i.severity == Severity::Blocking)
        .map(|i| i.code)
        .collect();
    if !blocking.is_empty() {
        log::warn!("weather plan {} refused: {blocking:?}", plan.id.0);
        return Err(crate::errors::WEATHER_PLAN_BLOCKED.into());
    }

    let seed = match seed {
        WeatherSeed::Fixed(seed) => seed,
        WeatherSeed::Fresh => fastrand::u64(..),
    };
    let compiled = compile_for_launch(&plan, seed, &timeline, &ctx, setup.weather_pure_start)
        .ok_or(crate::errors::WEATHER_PLAN_BLOCKED)?;
    // Written before CM starts, and only now: the slots are those of this
    // launch, the draw of a generated plan included (METEO§4.2).
    if compiled.plays_session_plan() {
        super::pure_session::write(ac_root, &compiled.resolved_slots, setup).map_err(|e| {
            log::warn!("Pure session plan not written — {e}");
            crate::errors::PURE_SESSION_PLAN_UNWRITABLE
        })?;
    }
    setup.weather = compiled.preset.to_weather_id();
    setup.compiled_weather = Some(compiled);
    Ok(())
}

/// Real weather through base-live (METEO§3.2): refused when CSP or base-live
/// is missing, sent with its settings and the track's real time and date
/// otherwise. Kept in the journal like
/// a plan — no slots, no seed, the preset says what ran.
fn prepare_live(ac_root: &Path, setup: &mut RaceSetup, live: &LiveWeather) -> Result<(), String> {
    let ctx = super::context::collect_weather_context(ac_root, &setup.track_id);
    let blocking: Vec<_> = validate_live(live, &ctx)
        .into_iter()
        .filter(|i| i.severity == Severity::Blocking)
        .map(|i| i.code)
        .collect();
    if !blocking.is_empty() {
        log::warn!("live weather refused: {blocking:?}");
        return Err(crate::errors::WEATHER_PLAN_BLOCKED.into());
    }
    let preset = live_preset(live, &ctx.controllers).ok_or(crate::errors::WEATHER_PLAN_BLOCKED)?;
    setup.weather = preset.to_weather_id();
    // Real weather runs on the real clock of the place (METEO§9.1): base-live
    // only feeds the sky, so the session's own time and date would put today's
    // weather under another day's sun. Taken at launch, not when the screen
    // showed it. A track with no known position keeps the session's.
    let layout = setup.track_layout.clone().filter(|l| !l.is_empty());
    match crate::sun::track_now(ac_root, &setup.track_id, layout.as_deref(), chrono::Utc::now()) {
        Some(now) => {
            setup.time_hours = now.time_hours as f32;
            setup.season_date = Some(now.date);
        }
        None => log::warn!(
            "live weather: no position for {}, the session's time is kept",
            setup.track_id
        ),
    }
    setup.compiled_weather = Some(CompiledWeather {
        preset,
        resolved_slots: Vec::new(),
        resolved_seed: None,
    });
    Ok(())
}

/// Writes what was compiled into the setup the journal keeps, so the archive
/// tells the weather that really ran, not the plan as it may read later
/// (METEO§12: live reference in the configuration, frozen capture in the
/// history).
pub fn record_compiled(setup_json: &mut serde_json::Value, setup: &RaceSetup) {
    let (Some(compiled), Some(object)) = (&setup.compiled_weather, setup_json.as_object_mut()) else {
        return;
    };
    object.insert("weather".into(), serde_json::Value::String(setup.weather.clone()));
    match serde_json::to_value::<&CompiledWeather>(compiled) {
        Ok(value) => {
            object.insert("compiled_weather".into(), value);
        }
        Err(e) => log::warn!("compiled weather not journaled: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitbox_weather::condition::WeatherCondition::{Clear, Rain};
    use pitbox_weather::plan::{WeatherPlanRef, WeatherSlot};

    fn slot(condition: pitbox_weather::condition::WeatherCondition, duration_min: u16) -> WeatherSlot {
        WeatherSlot {
            condition,
            duration_min,
        }
    }

    fn plan(name: &str, slots: Vec<WeatherSlot>) -> WeatherPlan {
        WeatherPlan {
            id: WeatherPlanId(String::new()),
            name: name.into(),
            description: None,
            origin: PlanOrigin::PitBox,
            content: PlanContent::Fixed(slots),
            loop_at_end: false,
            proposed_by: None,
        }
    }

    /// A practice setup on Spa, as the screen would send it.
    fn setup(weather_plan: Option<WeatherPlanRef>) -> RaceSetup {
        let mut setup: RaceSetup = serde_json::from_value(serde_json::json!({
            "car_id": "ks_praga_r1",
            "car_skin": null,
            "track_id": "spa",
            "track_layout": null,
            "session_type": "practice",
            "weather": "sol_01_clear",
        }))
        .expect("a minimal setup reads");
        setup.weather_plan = weather_plan;
        setup
    }

    /// An AC install with CSP and the controllers it ships.
    fn csp_install(ac: &Path) {
        let config = ac.join("extension").join("config");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(
            config.join("data_manifest.ini"),
            "[VERSION]\nSHADERS_PATCH_BUILD=4305\n",
        )
        .unwrap();
        for (id, name) in [("base", "Default"), ("base-schedule", "Schedule")] {
            let dir = ac.join("extension").join("weather-controllers").join(id);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("manifest.ini"), format!("[ABOUT]\nNAME = {name}\n")).unwrap();
        }
    }

    fn reference(plan: &WeatherPlan) -> WeatherPlanRef {
        WeatherPlanRef {
            id: plan.id.clone(),
            last_known_name: plan.name.clone(),
            seed: WeatherSeed::Fresh,
        }
    }

    /// Golden rule 6, METEO§4: a plan is stored with a fresh id, replaced under
    /// the same id, removed — and the file reads back after each step.
    #[test]
    fn plans_are_created_replaced_and_removed() {
        let dir = crate::testutil::temp_dir("weather-plans-crud");
        let stored = save(&dir, plan("Late shower", vec![slot(Clear, 20), slot(Rain, 20)])).unwrap();
        assert!(stored.id.0.starts_with("wp-"), "an id is given: {}", stored.id.0);

        let renamed = WeatherPlan {
            name: "Late rain".into(),
            ..stored.clone()
        };
        save(&dir, renamed).unwrap();
        let plans = list(&dir);
        assert_eq!(plans.len(), 1, "replaced, not added");
        assert_eq!(plans[0].name, "Late rain", "the new version is kept");

        delete(&dir, &stored.id.0).unwrap();
        assert!(list(&dir).is_empty(), "removed");
        delete(&dir, "wp-gone").expect("an unknown id is already gone");
    }

    /// An unreadable file is never overwritten: saving on top of it would
    /// wipe every plan it holds.
    #[test]
    fn an_unreadable_file_is_not_overwritten() {
        let dir = crate::testutil::temp_dir("weather-plans-corrupt");
        std::fs::write(dir.join(FILE), "{ not json").unwrap();
        assert!(list(&dir).is_empty(), "nothing listed");
        assert!(
            save(&dir, plan("Dry", vec![slot(Clear, 30)])).is_err(),
            "saving refuses"
        );
        assert_eq!(
            std::fs::read_to_string(dir.join(FILE)).unwrap(),
            "{ not json",
            "the file is left as it was"
        );
    }

    /// METEO§4.2, METEO§11: slots base-schedule cannot play, even cut, go to
    /// pureCtrl when Pure is installed — the launch writes the session plan
    /// and names it in the preset.
    #[test]
    fn a_launch_beyond_base_schedule_writes_the_session_plan_for_pure() {
        let base = crate::testutil::temp_dir("weather-plans-pure-session");
        let (ac, config) = (base.join("ac"), base.join("config"));
        csp_install(&ac);
        let pure_ctrl = ac.join("extension").join("weather-controllers").join("pureCtrl");
        std::fs::create_dir_all(&pure_ctrl).unwrap();
        std::fs::write(pure_ctrl.join("manifest.ini"), "[ABOUT]\nNAME = Pure\n").unwrap();
        let presets = ac.join("extension/config-ext/PurePlanner/WeatherPresets");
        std::fs::create_dir_all(&presets).unwrap();
        std::fs::write(
            presets.join("Default_WeatherPresets.json"),
            r#"[["rain", 7, 0.125, 0.8, 0.6, 0.125, 0.6, 20, 0.7, 0], ["clear", 15, 0, 0, 0, 0, 0, 5, 0.5, 0]]"#,
        )
        .unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let stored = save(&config, plan("Long shower", vec![slot(Clear, 7), slot(Rain, 45)])).unwrap();

        let mut s = setup(Some(reference(&stored)));
        prepare_launch_weather(&conn, &ac, &config, &mut s, PlanUsage::FreeSession).unwrap();
        assert!(
            s.weather
                .starts_with("*$pureCtrl\tPure\t[SETTINGS]\nPLAN=Stamp/pitbox-session\n"),
            "the preset names the session plan: {}",
            s.weather
        );
        let written = super::super::pure_session::session_plan_path(&ac);
        let plan: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(written).unwrap()).unwrap();
        assert_eq!(
            plan["container"][1]["data"]["weather"]["index"], 7,
            "the rain slot is in the plan"
        );
    }

    /// METEO§11, §12: a launch naming a plan sends the plan's WeatherId and
    /// keeps what it sent; the journal gets both.
    #[test]
    fn a_launch_with_a_plan_sends_and_records_its_weather() {
        let base = crate::testutil::temp_dir("weather-plans-launch");
        let (ac, config) = (base.join("ac"), base.join("config"));
        csp_install(&ac);
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let stored = save(&config, plan("Late shower", vec![slot(Clear, 20), slot(Rain, 20)])).unwrap();

        let mut s = setup(Some(reference(&stored)));
        prepare_launch_weather(&conn, &ac, &config, &mut s, PlanUsage::FreeSession).unwrap();
        assert_eq!(
            s.weather,
            "*$base-schedule\tSchedule\t[SETTINGS]\nSLOTS=2\nSLOT_0=15\nSLOT_1=7\nRANDOM=0\nTIME_PER_SLOT=20",
            "the preset gets the schedule"
        );
        assert!(s.compiled_weather.is_some(), "what was sent is kept");

        let mut journal = serde_json::json!({ "car_id": "ks_praga_r1", "weather": "sol_01_clear" });
        record_compiled(&mut journal, &s);
        assert_eq!(
            journal["weather"],
            serde_json::Value::String(s.weather.clone()),
            "the journal has the sent weather"
        );
        assert_eq!(
            journal["compiled_weather"]["resolved_slots"][1]["condition"], "rain",
            "and the slots"
        );
    }

    /// Every weather the launch compiles passes the gate, the simple weather
    /// alone does not: a past day's weather once launched under the simple
    /// one, because the gate only knew plans and real weather.
    #[test]
    fn every_compiled_weather_passes_the_gate() {
        let simple = setup(None);
        assert!(!compiles_weather(&simple), "the simple weather is sent as is");
        let stored = plan("Dry", vec![slot(Clear, 30)]);
        assert!(compiles_weather(&setup(Some(reference(&stored)))), "a plan");
        let mut live = setup(None);
        live.weather_live = Some(LiveWeather::default());
        assert!(compiles_weather(&live), "real weather now");
        let mut past = setup(None);
        past.weather_archive = Some(pitbox_weather::archive::WeatherArchive {
            track_id: "spa".into(),
            track_layout: None,
            date: "1998-08-30".into(),
            days_before: 0,
            hours: Vec::new(),
        });
        assert!(compiles_weather(&past), "a past day's weather");
    }

    /// CHAMP§5.5: a round's real weather becomes, at launch, the schedule of
    /// its start and its sessions — wins over a plan still in the setup, shown
    /// as slots before the launch — and an archive without any condition
    /// refuses the launch rather than run another weather.
    #[test]
    fn a_past_day_s_weather_is_sent_as_a_schedule() {
        use pitbox_weather::archive::{ArchiveHour, WeatherArchive};
        let base = crate::testutil::temp_dir("weather-plans-archive");
        let (ac, config) = (base.join("ac"), base.join("config"));
        csp_install(&ac);
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let stored = save(&config, plan("Dry", vec![slot(Clear, 30)])).unwrap();
        let hour = |code| ArchiveHour {
            code: Some(code),
            temperature_c: 15.0,
            wind_kmh: 10.0,
            wind_direction_deg: 90.0,
        };
        // Clear until 14:00, then rain.
        let archive = WeatherArchive {
            track_id: "spa".into(),
            track_layout: None,
            date: "1998-08-30".into(),
            days_before: 0,
            hours: (0..24).map(|h| hour(if h < 14 { 0 } else { 63 })).collect(),
        };

        let mut s = setup(Some(reference(&stored)));
        s.session_type = SessionType::Race;
        s.laps = 10;
        s.qualify_enabled = false;
        s.time_hours = 13.5;
        s.weather_archive = Some(archive.clone());
        let preview = preview_for(&conn, &ac, &config, &s, PlanUsage::Championship);
        assert_eq!(
            preview.slots,
            Some(vec![slot(Clear, 30), slot(Rain, 30)]),
            "an unknown race counts for an hour: 13:45 clear, 14:15 rain"
        );
        prepare_launch_weather(&conn, &ac, &config, &mut s, PlanUsage::Championship).unwrap();
        assert_eq!(
            s.weather,
            "*$base-schedule\tSchedule\t[SETTINGS]\nSLOTS=2\nSLOT_0=15\nSLOT_1=7\nRANDOM=0\nTIME_PER_SLOT=30",
            "the archive's schedule, not the plan's single slot"
        );

        let mut empty = archive;
        for h in &mut empty.hours {
            h.code = None;
        }
        s.weather_archive = Some(empty);
        assert_eq!(
            prepare_launch_weather(&conn, &ac, &config, &mut s, PlanUsage::Championship),
            Err(crate::errors::REAL_WEATHER_MISSING.to_string()),
            "no condition, no launch"
        );
    }

    /// METEO§3.2, §9: real weather goes to base-live with its four settings,
    /// wins over a plan still in the setup, is journaled like a plan, and is
    /// refused when base-live is not installed.
    #[test]
    fn real_weather_is_sent_to_base_live() {
        let base = crate::testutil::temp_dir("weather-plans-live");
        let (ac, config) = (base.join("ac"), base.join("config"));
        csp_install(&ac);
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let stored = save(&config, plan("Late shower", vec![slot(Clear, 20), slot(Rain, 20)])).unwrap();

        let mut s = setup(Some(reference(&stored)));
        s.weather_live = Some(LiveWeather::default());
        assert_eq!(
            prepare_launch_weather(&conn, &ac, &config, &mut s, PlanUsage::FreeSession),
            Err(crate::errors::WEATHER_PLAN_BLOCKED.to_string()),
            "no base-live in this install: refused, not silently replaced by the plan"
        );

        let live_dir = ac.join("extension").join("weather-controllers").join("base-live");
        std::fs::create_dir_all(&live_dir).unwrap();
        std::fs::write(live_dir.join("manifest.ini"), "[ABOUT]\nNAME = Live\n").unwrap();
        prepare_launch_weather(&conn, &ac, &config, &mut s, PlanUsage::FreeSession).unwrap();
        assert_eq!(
            s.weather,
            "*$base-live\tLive\t[SETTINGS]\nPROVIDER=OPENWEATHER\nREAL_TEMPERATURE=1\nREAL_WIND=1\nREAL_RAIN=1",
            "live wins over the plan"
        );
        assert!(s.compiled_weather.is_some(), "journaled like a plan");
        // With the track's position known, the session takes its real clock.
        // (Without one is not tested: `sun` also reads Content Manager's own
        // table of tracks, which depends on the machine.)
        std::fs::write(
            ac.join("extension/config/data_track_params.ini"),
            "[spa]
LATITUDE=50.4552
LONGITUDE=5.95238
TIMEZONE=Europe/Brussels
",
        )
        .unwrap();
        s.weather_plan = None;
        prepare_launch_weather(&conn, &ac, &config, &mut s, PlanUsage::FreeSession).unwrap();
        let date = s.season_date.as_deref().expect("today's date at the track");
        assert!(
            chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok(),
            "a real date: {date}"
        );
    }

    /// METEO§4.1, §11: a Pure plan is found by its `pure:` id in Pure's folder
    /// and sent to pureCtrl by name, with the start options of the session;
    /// its file gone, it is missing like any other plan.
    #[test]
    fn a_pure_plan_is_launched_by_name() {
        let base = crate::testutil::temp_dir("weather-plans-pure");
        let (ac, config) = (base.join("ac"), base.join("config"));
        csp_install(&ac);
        let pure_ctrl = ac.join("extension").join("weather-controllers").join("pureCtrl");
        std::fs::create_dir_all(&pure_ctrl).unwrap();
        std::fs::write(pure_ctrl.join("manifest.ini"), "[ABOUT]\nNAME = Pure\n").unwrap();
        let stamp = ac.join("extension/config-ext/PurePlanner/Plans/Stamp");
        std::fs::create_dir_all(&stamp).unwrap();
        std::fs::write(
            stamp.join("LeMans.json"),
            r#"{"container":[{"data":{"timestamp":0,"duration":3600,"weather":{}}}],"control":{"type":3}}"#,
        )
        .unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let pure_ref = WeatherPlanRef {
            id: WeatherPlanId("pure:Stamp/LeMans".into()),
            last_known_name: "LeMans".into(),
            seed: WeatherSeed::Fresh,
        };

        let mut s = setup(Some(pure_ref.clone()));
        s.weather_pure_start.wetness = pitbox_weather::controller::StartWetness::Wet;
        prepare_launch_weather(&conn, &ac, &config, &mut s, PlanUsage::FreeSession).unwrap();
        assert!(
            s.weather
                .starts_with("*$pureCtrl\tPure\t[SETTINGS]\nPLAN=Stamp/LeMans\nLAST_USED=0"),
            "sent to pureCtrl by name: {}",
            s.weather
        );
        assert!(
            s.weather.contains("START_WETNESS=4"),
            "with the session's start wetness"
        );

        std::fs::remove_file(stamp.join("LeMans.json")).unwrap();
        let mut gone = setup(Some(pure_ref));
        prepare_launch_weather(&conn, &ac, &config, &mut gone, PlanUsage::FreeSession).unwrap();
        assert_eq!(gone.weather, "sol_01_clear", "its file gone, the simple weather stays");
    }

    /// METEO§12: a plan that has disappeared keeps the simple weather and
    /// blocks nothing; a setup without a plan is left untouched.
    #[test]
    fn a_missing_plan_keeps_the_simple_weather() {
        let base = crate::testutil::temp_dir("weather-plans-missing");
        let (ac, config) = (base.join("ac"), base.join("config"));
        csp_install(&ac);
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let gone = WeatherPlanRef {
            id: WeatherPlanId("wp-gone".into()),
            last_known_name: "Gone".into(),
            seed: WeatherSeed::Fresh,
        };
        for reference in [Some(gone), None] {
            let mut s = setup(reference);
            prepare_launch_weather(&conn, &ac, &config, &mut s, PlanUsage::FreeSession).unwrap();
            assert_eq!(s.weather, "sol_01_clear", "the simple weather stays");
            assert!(s.compiled_weather.is_none(), "nothing compiled");
        }
    }

    /// METEO§10.1: unequal durations have no controller — the launch is
    /// refused with a key the screen can translate.
    #[test]
    fn an_unplayable_plan_refuses_the_launch() {
        let base = crate::testutil::temp_dir("weather-plans-blocked");
        let (ac, config) = (base.join("ac"), base.join("config"));
        csp_install(&ac);
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let stored = save(&config, plan("Uneven", vec![slot(Clear, 10), slot(Rain, 25)])).unwrap();
        let mut s = setup(Some(reference(&stored)));
        assert_eq!(
            prepare_launch_weather(&conn, &ac, &config, &mut s, PlanUsage::FreeSession),
            Err(crate::errors::WEATHER_PLAN_BLOCKED.to_string())
        );
        assert_eq!(s.weather, "sol_01_clear", "nothing changed on refusal");
    }

    /// METEO§10: the screen sees the same issues the launch would act on — an
    /// unplayable plan is flagged before launching, a missing one says so.
    #[test]
    fn the_preview_shows_what_the_launch_would_refuse() {
        let base = crate::testutil::temp_dir("weather-plans-preview");
        let (ac, config) = (base.join("ac"), base.join("config"));
        csp_install(&ac);
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let stored = save(&config, plan("Uneven", vec![slot(Clear, 10), slot(Rain, 25)])).unwrap();

        let shown = preview(&conn, &ac, &config, &setup(Some(reference(&stored))));
        assert!(shown.found, "the plan is found");
        assert!(
            shown.issues.iter().any(|i| i.severity == Severity::Blocking),
            "the refusal is shown before launching: {:?}",
            shown.issues
        );
        let gone = WeatherPlanRef {
            id: WeatherPlanId("wp-gone".into()),
            last_known_name: "Gone".into(),
            seed: WeatherSeed::Fresh,
        };
        let missing = preview(&conn, &ac, &config, &setup(Some(gone)));
        assert!(
            !missing.found && missing.issues.is_empty(),
            "missing, and nothing to validate"
        );
    }

    /// METEO§2.2: a weekend lays practice, qualifying and race end to end; a
    /// race without qualifying runs no practice, even with practice switched on.
    #[test]
    fn only_a_weekend_runs_practice() {
        let mut s = setup(None);
        s.session_type = SessionType::Race;
        s.laps = 5;
        s.practice_enabled = true;
        s.practice_minutes = 20;
        s.qualify_minutes = 10;
        s.qualify_enabled = true;
        let weekend = launch_shape(&s);
        assert_eq!(
            (weekend.practice_min, weekend.qualifying_min),
            (Some(20), Some(10)),
            "a weekend"
        );
        s.qualify_enabled = false;
        let race = launch_shape(&s);
        assert_eq!(
            (race.practice_min, race.qualifying_min, race.race_laps),
            (None, None, Some(5)),
            "the race alone"
        );
    }

    /// A save leaves no temporary file behind.
    #[test]
    fn a_save_leaves_only_the_plans_file() {
        let dir = crate::testutil::temp_dir("weather-plans-tmp");
        save(&dir, plan("Dry", vec![slot(Clear, 30)])).unwrap();
        save(&dir, plan("Wet", vec![slot(Rain, 30)])).unwrap();
        let names: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec![FILE.to_string()], "the file, renamed over itself");
        assert_eq!(list(&dir).len(), 2, "both plans read back");
    }

    /// METEO§2.2: the race is estimated from this car's best on the layout,
    /// else from anyone's on it.
    #[test]
    fn the_race_estimate_falls_back_on_the_track_record() {
        let base = crate::testutil::temp_dir("weather-plans-best");
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let mut s = setup(None);
        assert_eq!(best_lap_ms(&conn, &s), None, "no history");

        let record = crate::overlay::SessionRecord {
            id: 0,
            launch_id: None,
            cm_file: None,
            origin: "game".into(),
            started_at: None,
            ended_at: 1,
            mode: "race".into(),
            car_id: "other_car".into(),
            skin: String::new(),
            track_id: "spa".into(),
            track_layout: None,
            best_lap_ms: Some(140_000),
            laps: 3,
            result: String::new(),
            quick_drive: None,
            car_name: None,
            track_name: None,
            car_known: false,
            track_known: false,
        };
        crate::overlay::insert_session(&conn, &record).unwrap();
        assert_eq!(best_lap_ms(&conn, &s), Some(140_000), "anyone's lap on the track");

        crate::overlay::insert_session(
            &conn,
            &crate::overlay::SessionRecord {
                car_id: "ks_praga_r1".into(),
                best_lap_ms: Some(150_000),
                ..record
            },
        )
        .unwrap();
        assert_eq!(
            best_lap_ms(&conn, &s),
            Some(150_000),
            "the car's own lap first, even slower"
        );
        s.track_layout = Some("gp".into());
        assert_eq!(best_lap_ms(&conn, &s), None, "another layout is another track");
    }
}
