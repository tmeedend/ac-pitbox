use super::*;
use crate::config::AppConfig;
use crate::overlay;
use crate::testutil::TempDir;
use rusqlite::Connection;

fn library() -> (TempDir, Connection) {
    let base = crate::testutil::temp_dir("mcp-grids");
    let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
    for (id, kind) in [("ks_ferrari_488_gt3", "Car"), ("ks_monza", "Track")] {
        overlay::upsert_mod(&conn, id, kind, None, Some(id), "h", None, "2026-01-01").unwrap();
    }
    (base, conn)
}

/// A context whose saved grids are read from the folder, as the façade does
/// at every call.
fn run<T>(base: &TempDir, conn: &Connection, f: impl FnOnce(&Context) -> T) -> T {
    let cfg = AppConfig::default();
    let grids = crate::saved_grids::load_from(&crate::saved_grids::file_in(base));
    let ctx = Context {
        conn,
        cfg: &cfg,
        config_dir: base,
        saved_grids: &grids,
        saved_sessions: &[],
        sessions_dir: std::path::Path::new("."),
        shown_language: "en",
    };
    f(&ctx)
}

fn input(name: &str) -> GridInput {
    serde_json::from_value(serde_json::json!({
        "name": name,
        "ai_level_min": 88,
        "opponents": [
            {"car_id": "ks_ferrari_488_gt3", "driver_name": "Rival", "ballast": 20},
            {"car_id": "ks_ferrari_488_gt3", "skin": "no_such_livery"}
        ]
    }))
    .unwrap()
}

fn saved(base: &TempDir) -> Value {
    crate::saved_grids::load_from(&crate::saved_grids::file_in(base))
}

/// MCP§9: a grid is saved beside the user's, in the frontend's shape, marked
/// as proposed; a missing livery is dropped with a warning, and a name taken
/// gets a number rather than overwriting.
#[test]
fn a_grid_is_saved_beside_the_users() {
    let (base, conn) = library();
    crate::saved_grids::save_to(
        &crate::saved_grids::file_in(&base),
        &serde_json::json!({ "GT3": { "name": "GT3", "opponents": [] } }),
    )
    .unwrap();
    let written = run(&base, &conn, |ctx| {
        create_saved_grid(ctx, "Claude", &input("GT3")).unwrap()
    });
    assert_eq!(written.name, "GT3 (2)", "the user's grid is not overwritten");
    assert_eq!(written.warnings[0].code, "SkinMissing", "the missing livery is said");
    let all = saved(&base);
    assert!(all["GT3"]["proposedBy"].is_null(), "the user's grid untouched");
    let g = &all["GT3 (2)"];
    assert_eq!(g["proposedBy"], "Claude", "marked");
    assert_eq!(g["aiLevelMin"], 88, "the band, in the frontend's names");
    assert_eq!(g["opponents"][0]["ballast"], 20, "an opponent as opponent.ts writes it");
    assert!(g["opponents"][1]["car_skin"].is_null(), "the missing livery dropped");
}

/// The ballast goes as far as a launch sends it (SESSION§3.2).
#[test]
fn a_ballast_past_the_bound_refuses_the_grid() {
    let (base, conn) = library();
    let mut grid = input("Heavy");
    grid.opponents[0].ballast = 200;
    run(&base, &conn, |ctx| create_saved_grid(ctx, "Claude", &grid).unwrap());
    grid.opponents[0].ballast = 201;
    let refused = run(&base, &conn, |ctx| create_saved_grid(ctx, "Claude", &grid).unwrap_err());
    assert_eq!(refused, ToolError::about("OutOfRange", "ks_ferrari_488_gt3"));
}

/// MCP§9: a car the library lacks refuses the grid, nothing written.
#[test]
fn a_missing_car_refuses_the_grid() {
    let (base, conn) = library();
    let mut i = input("Field");
    i.opponents[0].car_id = "not_installed".into();
    let err = run(&base, &conn, |ctx| create_saved_grid(ctx, "Claude", &i).unwrap_err());
    assert_eq!(err, ToolError::about("CarMissing", "not_installed"), "refused by id");
    assert!(saved(&base).get("Field").is_none(), "nothing written");
}

/// MCP§9: the connector rewrites its grid until the user saves it again —
/// the frontend rebuilds it without the mark, and it is then his.
#[test]
fn a_grid_saved_again_by_the_user_is_his() {
    let (base, conn) = library();
    let name = run(&base, &conn, |ctx| {
        create_saved_grid(ctx, "Claude", &input("Field")).unwrap()
    })
    .name;
    let mut again = input("Field");
    again.ai_level_min = Some(95);
    run(&base, &conn, |ctx| {
        update_saved_grid(ctx, "Claude", &name, &again).unwrap()
    });
    assert_eq!(saved(&base)["Field"]["aiLevelMin"], 95, "rewritten");

    let mut all = saved(&base);
    all["Field"]["opponents"][0]["ballast"] = serde_json::json!(50);
    crate::saved_grids::save_to(&crate::saved_grids::file_in(&base), &all).unwrap();
    let err = run(&base, &conn, |ctx| {
        update_saved_grid(ctx, "Claude", &name, &again).unwrap_err()
    });
    assert_eq!(err.code, "NotEditableByConnector", "an edit hands it over");
}

/// MCP§9: a championship draft takes the opponents of a saved grid, beside
/// the entries it names itself.
#[test]
fn a_draft_takes_its_opponents_from_a_grid() {
    let (base, conn) = library();
    let name = run(&base, &conn, |ctx| {
        create_saved_grid(ctx, "Claude", &input("Field")).unwrap()
    })
    .name;
    let draft: super::super::drafts::DraftInput = serde_json::from_value(serde_json::json!({
        "name": "Cup",
        "grid": name,
        "rounds": [{"track_id": "ks_monza"}],
        "entries": [{"is_player": true, "car_id": "ks_ferrari_488_gt3"}]
    }))
    .unwrap();
    let written = run(&base, &conn, |ctx| {
        super::super::drafts::create_championship_draft(ctx, "Claude", &draft).unwrap()
    });
    let c = overlay::load_championship(&conn, &written.id.expect("written"))
        .unwrap()
        .unwrap();
    assert_eq!(c.entries.len(), 3, "the player and the grid's two opponents");
    assert_eq!(c.entries[1].driver_name, "Rival", "the opponent as the grid holds it");
    assert_eq!(c.entries[1].ballast, 20, "with its ballast");
}
