use super::*;
use crate::config::AppConfig;
use crate::overlay;
use crate::testutil::TempDir;
use rusqlite::Connection;

fn library() -> (TempDir, Connection) {
    let base = crate::testutil::temp_dir("mcp-sessions");
    let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
    for (id, kind) in [("ks_ferrari_488_gt3", "Car"), ("ks_monza", "Track")] {
        overlay::upsert_mod(&conn, id, kind, None, Some(id), "h", None, "2026-01-01").unwrap();
    }
    (base, conn)
}

/// A context whose saved sessions go to a folder of the test — never the
/// user's Content Manager folder.
fn run<T>(base: &TempDir, conn: &Connection, f: impl FnOnce(&Context) -> T) -> T {
    let cfg = AppConfig::default();
    let grids = crate::saved_grids::load_from(&crate::saved_grids::file_in(base));
    let sessions = base.join("Pit Box");
    let ctx = Context {
        conn,
        cfg: &cfg,
        config_dir: base,
        saved_grids: &grids,
        saved_sessions: &[],
        sessions_dir: &sessions,
        shown_language: "en",
    };
    f(&ctx)
}

fn race(name: &str) -> SessionInput {
    serde_json::from_value(serde_json::json!({
        "name": name,
        "car_id": "ks_ferrari_488_gt3",
        "track_id": "ks_monza",
        "session_type": "race",
        "laps": 15,
        "qualify_minutes": 10,
        "opponents": [{"car_id": "ks_ferrari_488_gt3", "driver_name": "Rival"}]
    }))
    .unwrap()
}

fn snapshot(base: &TempDir, name: &str) -> Value {
    let preset =
        crate::sessionpreset::read_preset(&crate::sessionpreset::preset_path(&base.join("Pit Box"), name)).unwrap();
    crate::sessionpreset::pitbox_block(&preset).unwrap().clone()
}

/// MCP§9: a session is saved as one of our presets, its snapshot in the
/// screen's shape and marked as proposed; a name taken gets a number.
#[test]
fn a_session_is_saved_beside_the_users() {
    let (base, conn) = library();
    let first = run(&base, &conn, |ctx| {
        create_saved_session(ctx, "Claude", &race("Monza GT3")).unwrap()
    });
    let second = run(&base, &conn, |ctx| {
        create_saved_session(ctx, "Claude", &race("Monza GT3")).unwrap()
    });
    assert_eq!(
        (first.name.as_str(), second.name.as_str()),
        ("Monza GT3", "Monza GT3 (2)"),
        "never over one"
    );
    let s = snapshot(&base, "Monza GT3");
    assert_eq!(s["proposedBy"], "Claude", "marked");
    assert_eq!(s["setup"]["laps"], 15, "the setup the screen reloads");
    assert_eq!(s["setup"]["qualify_enabled"], true, "qualifying asked");
    assert_eq!(s["setup"]["practice_enabled"], false, "no practice asked");
    assert_eq!(s["opponentCount"], 1, "the field counted");
    assert!(connector_may_edit(&s), "still the connector's");
}

/// MCP§9: a car or a track the library lacks refuses the session, as an
/// opponent in a practice does — a practice has no field.
#[test]
fn what_cannot_run_refuses_the_session() {
    let (base, conn) = library();
    let mut r = race("X");
    r.track_id = "nordschleife_1967".into();
    let err = run(&base, &conn, |ctx| create_saved_session(ctx, "Claude", &r).unwrap_err());
    assert_eq!(
        err,
        ToolError::about("TrackMissing", "nordschleife_1967"),
        "refused by id"
    );
    let mut p = race("Y");
    p.session_type = SessionKind::Practice;
    let err = run(&base, &conn, |ctx| create_saved_session(ctx, "Claude", &p).unwrap_err());
    assert_eq!(err.code, "OpponentsOnlyInRaceOrTrackday", "no field in a practice");
    assert!(!base.join("Pit Box").join("X.cmpreset").exists(), "nothing written");
}

/// MCP§9: the connector rewrites its session until the user saves it again
/// from the screen, which writes a snapshot without the mark.
#[test]
fn a_session_saved_again_by_the_user_is_his() {
    let (base, conn) = library();
    run(&base, &conn, |ctx| {
        create_saved_session(ctx, "Claude", &race("Monza")).unwrap()
    });
    let mut again = race("Monza");
    again.laps = Some(20);
    run(&base, &conn, |ctx| {
        update_saved_session(ctx, "Claude", "Monza", &again).unwrap()
    });
    assert_eq!(snapshot(&base, "Monza")["setup"]["laps"], 20, "rewritten");

    let mut s = snapshot(&base, "Monza");
    s["setup"]["laps"] = serde_json::json!(5);
    s.as_object_mut().unwrap().remove("proposedBy");
    let setup: crate::launch::RaceSetup = serde_json::from_value(s["setup"].clone()).unwrap();
    crate::sessionpreset::save_in(&base.join("Pit Box"), "Monza", &setup, &s).unwrap();
    let err = run(&base, &conn, |ctx| {
        update_saved_session(ctx, "Claude", "Monza", &again).unwrap_err()
    });
    assert_eq!(err.code, "NotEditableByConnector", "saved again: the user's");
}

/// MCP§9: a session takes its field from a saved grid, as a championship does.
#[test]
fn a_session_takes_its_field_from_a_grid() {
    let (base, conn) = library();
    let grid: grids::GridInput = serde_json::from_value(serde_json::json!({
        "name": "Field",
        "opponents": [{"car_id": "ks_ferrari_488_gt3"}, {"car_id": "ks_ferrari_488_gt3"}]
    }))
    .unwrap();
    run(&base, &conn, |ctx| {
        grids::create_saved_grid(ctx, "Claude", &grid).unwrap()
    });
    let mut r = race("From grid");
    r.grid = Some("Field".into());
    run(&base, &conn, |ctx| create_saved_session(ctx, "Claude", &r).unwrap());
    assert_eq!(
        snapshot(&base, "From grid")["opponentCount"],
        3,
        "its own opponent and the grid's two"
    );
}
