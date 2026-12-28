use super::*;
use crate::config::AppConfig;
use crate::testutil::TempDir;
use rusqlite::Connection;

fn library() -> (TempDir, Connection) {
    let base = crate::testutil::temp_dir("mcp-explain");
    let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
    overlay::upsert_mod(
        &conn,
        "a_car",
        "Car",
        Some("Ferrari"),
        Some("A car"),
        "h",
        None,
        "2026-01-01",
    )
    .unwrap();
    overlay::set_manual_tags(&conn, "a_car", &["#mine".to_string()]).unwrap();
    (base, conn)
}

fn run<T>(base: &TempDir, conn: &Connection, f: impl FnOnce(&Context) -> T) -> T {
    let cfg = AppConfig::default();
    let grids = serde_json::json!({});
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

/// MCP§9 (5.1): a mod whose files cannot be read gets its stored values only,
/// and the answer says so; a tag typed by hand is traced as the user's.
#[test]
fn a_mod_without_readable_files_is_explained_from_what_is_stored() {
    let (base, conn) = library();
    let e = run(&base, &conn, |ctx| explain_classification(ctx, "a_car").unwrap());
    assert!(!e.raw_available, "no file behind this mod");
    let brand = e.values.iter().find(|v| v.field == "brand").unwrap();
    assert_eq!(brand.value.as_deref(), Some("Ferrari"), "the stored brand");
    assert_eq!(brand.source, "stored", "said to be the stored one");
    assert_eq!(e.tags[0].source, "manual", "a tag the user typed");
}

/// SPEC-classes.md section 6: the class is traced by id and by name, and the
/// file's own `class` is the car's type.
#[test]
fn the_class_of_a_car_is_traced_with_its_name() {
    let (base, conn) = library();
    conn.execute("UPDATE mods SET class_id = 'gt3' WHERE id_interne = 'a_car'", [])
        .unwrap();
    let e = run(&base, &conn, |ctx| explain_classification(ctx, "a_car").unwrap());
    let class = e.values.iter().find(|v| v.field == "class").unwrap();
    assert_eq!(class.value.as_deref(), Some("gt3"), "the id");
    assert_eq!(class.label.as_deref(), Some("GT3"), "the name");
    assert!(e.values.iter().any(|v| v.field == "type"), "the type is told apart");
}

/// MCP§9 (5.1): an id the library does not know is refused with a code.
#[test]
fn an_unknown_id_is_refused() {
    let (base, conn) = library();
    let e = run(&base, &conn, |ctx| explain_classification(ctx, "nope").unwrap_err());
    assert_eq!(e.code, "UnknownId", "the assistant reads the code");
}

/// MCP§9 (5.1): the rules are listed section by section, shipped ones marked,
/// and a section outside the closed list is refused.
#[test]
fn the_rules_are_listed_by_section() {
    let (base, conn) = library();
    let page = run(&base, &conn, |ctx| {
        list_rules(
            ctx,
            &RulesQuery {
                section: Some("brand_fix".into()),
                page: PageRequest { offset: 0, limit: 200 },
            },
        )
        .unwrap()
    });
    assert!(page.total > 0, "the catalogue ships brand fixes");
    assert!(
        page.items
            .iter()
            .all(|l| l.section == "brand_fix" && l.origin == "catalog" && l.on),
        "shipped and on"
    );
    let e = run(&base, &conn, |ctx| {
        list_rules(
            ctx,
            &RulesQuery {
                section: Some("sorcery".into()),
                page: PageRequest::default(),
            },
        )
        .unwrap_err()
    });
    assert_eq!(e.code, "InvalidArguments", "a closed vocabulary");
}
