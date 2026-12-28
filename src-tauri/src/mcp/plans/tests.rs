use super::*;
use crate::config::AppConfig;
use crate::overlay;
use crate::testutil::TempDir;
use pitbox_weather::condition::WeatherCondition::{Clear, Rain};
use pitbox_weather::validate::IssueCode;
use rusqlite::Connection;
use std::path::{Path, PathBuf};

/// A library with one track, and an AC install beside it with CSP and the
/// controllers it ships.
fn library() -> (TempDir, Connection, PathBuf) {
    let base = crate::testutil::temp_dir("mcp-plans");
    let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
    overlay::upsert_mod(
        &conn,
        "ks_monza",
        "Track",
        None,
        Some("ks_monza"),
        "h",
        None,
        "2026-01-01",
    )
    .unwrap();
    let ac = base.join("ac");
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
    (base, conn, ac)
}

/// Pure installed, with the presets of the conditions the tests use: the
/// session plan can then be written (METEO§4.2).
fn install_pure(ac: &Path) {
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
}

fn run<T>(base: &Path, conn: &Connection, ac: Option<&Path>, f: impl FnOnce(&Context) -> T) -> T {
    let cfg = AppConfig {
        ac_install_path: ac.map(Path::to_path_buf),
        ..AppConfig::default()
    };
    let grids = serde_json::json!({});
    let ctx = Context {
        conn,
        cfg: &cfg,
        config_dir: base,
        saved_grids: &grids,
        saved_sessions: &[],
        sessions_dir: Path::new("."),
        shown_language: "en",
    };
    f(&ctx)
}

fn input(value: serde_json::Value) -> PlanInput {
    serde_json::from_value(value).expect("a plan input reads")
}

fn fixed(name: &str, slots: &[(&str, u16)]) -> PlanInput {
    let slots: Vec<_> = slots
        .iter()
        .map(|(c, m)| serde_json::json!({ "condition": c, "duration_min": m }))
        .collect();
    input(serde_json::json!({ "name": name, "slots": slots }))
}

fn codes(w: &PlanWritten) -> Vec<IssueCode> {
    w.issues.iter().map(|i| i.code).collect()
}

/// MCP§9: a plan is saved beside the user's, through the editor's store,
/// marked as proposed; a name taken gets a number rather than overwriting.
#[test]
fn a_plan_is_created_beside_the_users() {
    let (base, conn, ac) = library();
    let users = crate::weather::plans::save(
        &base,
        WeatherPlan {
            id: WeatherPlanId(String::new()),
            name: "Late shower".into(),
            description: None,
            origin: PlanOrigin::PitBox,
            content: PlanContent::Fixed(vec![WeatherSlot {
                condition: Clear,
                duration_min: 30,
            }]),
            loop_at_end: false,
            proposed_by: None,
        },
    )
    .unwrap();

    let written = run(&base, &conn, Some(&ac), |ctx| {
        create_weather_plan(ctx, "Claude", &fixed("Late shower", &[("clear", 20), ("rain", 20)])).unwrap()
    });
    assert_eq!(
        written.name.as_deref(),
        Some("Late shower (2)"),
        "the user's plan is not overwritten"
    );
    assert_eq!(
        written.played_by,
        Some("base_schedule"),
        "two equal slots: base-schedule"
    );
    assert!(written.issues.is_empty(), "nothing to say: {:?}", written.issues);

    let plans = crate::weather::plans::list(&base);
    assert_eq!(plans.len(), 2, "added, not replaced");
    let mine = plans.iter().find(|p| p.id == users.id).unwrap();
    assert_eq!(mine.proposed_by, None, "the user's plan untouched");
    let proposed = plans.iter().find(|p| Some(&p.id.0) == written.id.as_ref()).unwrap();
    assert_eq!(proposed.proposed_by.as_deref(), Some("Claude"), "marked");
    assert_eq!(
        proposed.content,
        PlanContent::Fixed(vec![
            WeatherSlot {
                condition: Clear,
                duration_min: 20
            },
            WeatherSlot {
                condition: Rain,
                duration_min: 20
            },
        ]),
        "the slots as asked"
    );
}

/// METEO§6, §11, MCP§9: unequal durations are accepted — cut by their common
/// divisor for base-schedule when it fits, played by Pure through the session
/// plan when it does not and Pure is installed, refused only when nothing
/// installed plays them.
#[test]
fn unequal_durations_are_played_by_what_is_installed() {
    let (base, conn, ac) = library();
    let cut = run(&base, &conn, Some(&ac), |ctx| {
        create_weather_plan(ctx, "Claude", &fixed("Cut", &[("clear", 20), ("rain", 40)])).unwrap()
    });
    assert!(cut.id.is_some(), "20 + 40 cut by 20: three slots base-schedule plays");
    assert_eq!(cut.played_by, Some("base_schedule"));

    let long = fixed("Long shower", &[("clear", 7), ("rain", 45)]);
    let refused = run(&base, &conn, Some(&ac), |ctx| {
        create_weather_plan(ctx, "Claude", &long).unwrap()
    });
    assert_eq!(refused.id, None, "cut by 1, 52 slots: nothing here plays it");
    assert_eq!(refused.played_by, None);
    assert!(
        codes(&refused).contains(&IssueCode::UnequalSlotDurations),
        "the cause is said: {:?}",
        refused.issues
    );
    assert_eq!(
        crate::weather::plans::list(&base).len(),
        1,
        "nothing written for the refusal"
    );

    install_pure(&ac);
    let pure = run(&base, &conn, Some(&ac), |ctx| {
        create_weather_plan(ctx, "Claude", &long).unwrap()
    });
    assert!(
        pure.id.is_some(),
        "with Pure, the same plan is created: {:?}",
        pure.issues
    );
    assert_eq!(
        pure.played_by,
        Some("pure"),
        "played through the session plan (METEO§4.2)"
    );
}

/// MCP§5, METEO§10: issues come back as data. A warning passes, with the
/// plan written; a blocking issue refuses it, nothing written.
#[test]
fn issues_come_back_as_data() {
    let (base, conn, ac) = library();
    let mut short_plan = fixed("Short", &[("clear", 20), ("rain", 20)]);
    short_plan.launch_minutes = Some(90);
    let warned = run(&base, &conn, Some(&ac), |ctx| {
        create_weather_plan(ctx, "Claude", &short_plan).unwrap()
    });
    assert!(warned.id.is_some(), "a warning does not refuse");
    assert_eq!(
        codes(&warned),
        vec![IssueCode::PlanShorterThanLaunch],
        "40 min under a 90-min launch"
    );
    assert_eq!(warned.issues[0].severity, Severity::Warning);

    let mut rainy = fixed("Rain at Monza", &[("rain", 30)]);
    rainy.track_id = Some("ks_monza".into());
    let track = run(&base, &conn, Some(&ac), |ctx| {
        create_weather_plan(ctx, "Claude", &rainy).unwrap()
    });
    assert_eq!(
        codes(&track),
        vec![IssueCode::TrackConfigNotDownloaded],
        "the track asked is checked for rain"
    );

    let no_csp = crate::testutil::temp_dir("mcp-plans-no-csp");
    let refused = run(&base, &conn, Some(&no_csp), |ctx| {
        create_weather_plan(ctx, "Claude", &fixed("Dry", &[("clear", 30)])).unwrap()
    });
    assert_eq!(refused.id, None, "refused");
    assert_eq!(codes(&refused), vec![IssueCode::CspMissing], "and why");
    assert_eq!(
        crate::weather::plans::list(&base).len(),
        2,
        "only the two accepted plans"
    );
}

/// MCP§1: what the model refuses is refused with a code, before anything
/// is judged or written.
#[test]
fn a_malformed_plan_is_refused_with_a_code() {
    let (base, conn, ac) = library();
    let refuse =
        |i: &PlanInput, ac: Option<&Path>| run(&base, &conn, ac, |ctx| create_weather_plan(ctx, "C", i).unwrap_err());
    assert_eq!(
        refuse(&input(serde_json::json!({ "name": "Nothing" })), Some(&ac)).code,
        "PlanContent"
    );
    assert_eq!(refuse(&fixed("", &[("clear", 30)]), Some(&ac)).code, "NameMissing");
    assert_eq!(
        refuse(&fixed("Zero", &[("clear", 30), ("rain", 0)]), Some(&ac)),
        ToolError::about("OutOfRange", "slots[1].duration_min"),
        "a slot of no length"
    );
    assert_eq!(refuse(&fixed("Empty", &[]), Some(&ac)).code, "SlotCount");
    let mut elsewhere = fixed("Spa", &[("clear", 30)]);
    elsewhere.track_id = Some("spa".into());
    assert_eq!(refuse(&elsewhere, Some(&ac)), ToolError::about("TrackMissing", "spa"));
    assert_eq!(refuse(&fixed("Dry", &[("clear", 30)]), None).code, "AcNotConfigured");
    let wild = input(serde_json::json!({
        "name": "Wild", "recipe": { "intent": "wet", "volatility": 3.0 }
    }));
    assert_eq!(
        refuse(&wild, Some(&ac)),
        ToolError::about("OutOfRange", "recipe.volatility")
    );
    assert!(crate::weather::plans::list(&base).is_empty(), "nothing written");
}

/// METEO§5: a recipe is stored as one, drawn at every launch.
#[test]
fn a_generated_plan_is_created() {
    let (base, conn, ac) = library();
    let recipe = input(serde_json::json!({
        "name": "Wet weekend", "recipe": { "intent": "wet", "volatility": 0.6 }
    }));
    let written = run(&base, &conn, Some(&ac), |ctx| {
        create_weather_plan(ctx, "Claude", &recipe).unwrap()
    });
    assert!(written.id.is_some(), "created: {:?}", written.issues);
    assert_eq!(written.played_by, Some("base_schedule"));
    let plan = &crate::weather::plans::list(&base)[0];
    assert!(
        matches!(plan.content, PlanContent::Generated(r) if r.volatility == 0.6),
        "a recipe, not slots"
    );
}

/// MCP§9: the connector rewrites its own plan under the same id, until the
/// user saves it — the editor's store drops the mark, and the plan is his.
#[test]
fn only_an_untouched_proposed_plan_is_rewritten() {
    let (base, conn, ac) = library();
    let id = run(&base, &conn, Some(&ac), |ctx| {
        create_weather_plan(ctx, "Claude", &fixed("Shower", &[("clear", 30)]))
            .unwrap()
            .id
            .unwrap()
    });
    let rewritten = run(&base, &conn, Some(&ac), |ctx| {
        update_weather_plan(ctx, "Claude", &id, &fixed("Shower", &[("rain", 30)])).unwrap()
    });
    assert_eq!(rewritten.id.as_ref(), Some(&id), "same id");
    assert_eq!(
        rewritten.name.as_deref(),
        Some("Shower"),
        "its own name is not taken from itself"
    );
    let plans = crate::weather::plans::list(&base);
    assert_eq!(plans.len(), 1, "replaced, not added");

    // The user saves it from the editor.
    crate::weather::plans::save(&base, plans[0].clone()).unwrap();
    let err = run(&base, &conn, Some(&ac), |ctx| {
        update_weather_plan(ctx, "Claude", &id, &fixed("Shower", &[("clear", 30)])).unwrap_err()
    });
    assert_eq!(err, ToolError::about("NotEditableByConnector", id.as_str()), "his now");
    let err = run(&base, &conn, Some(&ac), |ctx| {
        update_weather_plan(ctx, "Claude", "wp-gone", &fixed("X", &[("clear", 30)])).unwrap_err()
    });
    assert_eq!(err.code, "PlanNotFound");
}
