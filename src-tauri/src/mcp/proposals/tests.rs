use super::*;
use crate::config::AppConfig;
use crate::testutil::TempDir;
use rusqlite::Connection;

/// A library with two spellings of a brand, a kart tag no family owns, and
/// two Classic-threshold cars. No game install: the country table is empty.
fn library() -> (TempDir, Connection) {
    let base = crate::testutil::temp_dir("mcp-proposals");
    let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
    for (id, kind, brand) in [
        ("alfa_a", "Car", "Alfa Romeo"),
        ("alfa_b", "Car", "Alfa"),
        ("alfa_c", "Car", "Alfa"),
        ("kart_one", "Car", "Birel"),
        ("old_car", "Car", "Fiat"),
        ("ks_monza", "Track", ""),
    ] {
        crate::overlay::upsert_mod(
            &conn,
            id,
            kind,
            (!brand.is_empty()).then_some(brand),
            Some(id),
            "h",
            None,
            "2026-01-01",
        )
        .unwrap();
    }
    crate::overlay::set_manual_tags(&conn, "kart_one", &["#zzmystery".to_string()]).unwrap();
    // Classic by its year (TAXO§7.3): stored 1985, with the tag the rule gave.
    conn.execute(
        "UPDATE mods SET year = 1985, tags_from_rule = '[\"#classic\"]' WHERE id_interne = 'old_car'",
        [],
    )
    .unwrap();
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
    };
    f(&ctx)
}

fn lines(v: Vec<LineKind>) -> ProposalInput {
    ProposalInput { lines: v }
}

fn brand_line(from: &str, to: &str) -> LineKind {
    LineKind::BrandAlias {
        from: from.into(),
        to: to.into(),
    }
}

/// MCP§9 (5.2): a proposal files a pending batch and changes nothing, and each
/// line says how many mods it would move.
#[test]
fn a_proposal_waits_and_measures_its_effect() {
    let (base, conn) = library();
    let p = run(&base, &conn, |ctx| {
        propose_classification(ctx, "Claude", &lines(vec![brand_line("alfa", "alfa romeo")])).unwrap()
    });
    assert_eq!((p.accepted, p.mods), (1, 2), "two cars carry the spelling Alfa");
    assert!(p.refused.is_empty(), "nothing refused");
    assert!(
        !base.join("taxonomy.json").exists(),
        "the user's decisions are untouched"
    );
    let store = load(&base);
    assert_eq!(store.batches.len(), 1, "one batch waits");
    assert_eq!(store.batches[0].proposed_by, "Claude", "marked with the client's name");
    // The stored line uses the library's own spellings.
    assert_eq!(store.batches[0].lines[0].kind, brand_line("Alfa", "Alfa Romeo"));
}

/// MCP§9 (5.2): closed vocabularies — a refused line is told with its code and
/// the others are kept.
#[test]
fn a_line_whose_target_does_not_exist_is_refused_alone() {
    let (base, conn) = library();
    let p = run(&base, &conn, |ctx| {
        propose_classification(
            ctx,
            "Claude",
            &lines(vec![
                brand_line("Alfa", "Alfa Romeo"),
                brand_line("Alfa", "Nonexistent"),
                brand_line("Alfa Romeo", "alfa romeo"),
                LineKind::FamilyTag {
                    tag: "zzmystery".into(),
                    family: "nofamily".into(),
                },
                LineKind::ModFix(ModFix {
                    mod_id: "ghost".into(),
                    year: Some(1990),
                    ..Default::default()
                }),
                LineKind::ModFix(ModFix {
                    mod_id: "alfa_a".into(),
                    country: Some("Italy".into()),
                    ..Default::default()
                }),
            ]),
        )
        .unwrap()
    });
    let codes: Vec<(usize, &str)> = p.refused.iter().map(|r| (r.index, r.code)).collect();
    assert_eq!(
        codes,
        vec![
            (1, "UnknownBrand"),
            (2, "SameValue"),
            (3, "UnknownFamily"),
            (4, "UnknownId"),
            (5, "CountryTableNotLoaded")
        ],
        "each refusal names its code, and the good line stays"
    );
    assert_eq!(p.accepted, 1, "the valid line is filed");
}

/// MCP§9 (5.2): a line twice — in one batch or against one already waiting —
/// is refused as a duplicate.
#[test]
fn a_duplicate_line_is_refused() {
    let (base, conn) = library();
    run(&base, &conn, |ctx| {
        propose_classification(ctx, "Claude", &lines(vec![brand_line("Alfa", "Alfa Romeo")])).unwrap();
        let again = propose_classification(ctx, "Claude", &lines(vec![brand_line("Alfa", "Alfa Romeo")])).unwrap();
        assert_eq!(again.id, None, "nothing left to file");
        assert_eq!(again.refused[0].code, "Duplicate", "already waiting in another batch");
    });
}

/// MCP§9 (5.2), lesson of the surveys: a tag a family owns is not moved by a
/// proposal — a tag belongs to one family (TAXO§7.3).
#[test]
fn a_tag_owned_by_another_family_is_not_moved() {
    let (base, conn) = library();
    crate::overlay::set_manual_tags(&conn, "kart_one", &["#kart".to_string()]).unwrap();
    let p = run(&base, &conn, |ctx| {
        propose_classification(
            ctx,
            "Claude",
            &lines(vec![LineKind::FamilyTag {
                tag: "#kart".into(),
                family: "muscle".into(),
            }]),
        )
        .unwrap()
    });
    assert_eq!(p.refused[0].code, "TagOwned", "kart already belongs to the Kart family");
    assert_eq!(
        p.refused[0].subject.as_deref(),
        Some("kart"),
        "and the answer says which"
    );
}

/// MCP§9 (5.2): a tag no family owns joins one, naming the cars it brings in.
#[test]
fn a_tag_joins_a_family_and_says_which_cars_enter() {
    let (base, conn) = library();
    let p = run(&base, &conn, |ctx| {
        propose_classification(
            ctx,
            "Claude",
            &lines(vec![LineKind::FamilyTag {
                tag: "zzmystery".into(),
                family: "muscle".into(),
            }]),
        )
        .unwrap()
    });
    assert_eq!(p.mods, 1, "one car carries the tag");
    let store = load(&base);
    assert_eq!(
        store.batches[0].lines[0].effect.sample,
        vec!["kart_one"],
        "the line names it"
    );
}

/// MCP§9 (5.2) and TAXO§7.3: a year corrected across the Classic threshold
/// says the car leaves Classic.
#[test]
fn a_year_across_the_classic_threshold_announces_the_family() {
    let (base, conn) = library();
    run(&base, &conn, |ctx| {
        propose_classification(
            ctx,
            "Claude",
            &lines(vec![LineKind::ModFix(ModFix {
                mod_id: "old_car".into(),
                year: Some(1995),
                ..Default::default()
            })]),
        )
        .unwrap();
    });
    let effect = &load(&base).batches[0].lines[0].effect;
    assert_eq!(effect.leaves, vec!["classic"], "1995 is not Classic any more");
    assert!(effect.enters.is_empty(), "and it enters nothing");
}

/// MCP§5: the connector rewrites a batch only until the user answered a line.
#[test]
fn a_batch_is_rewritable_until_the_user_answers() {
    let (base, conn) = library();
    let id = run(&base, &conn, |ctx| {
        propose_classification(ctx, "Claude", &lines(vec![brand_line("Alfa", "Alfa Romeo")]))
            .unwrap()
            .id
            .unwrap()
    });
    run(&base, &conn, |ctx| {
        let r = update_classification_proposal(ctx, &id, &lines(vec![brand_line("Alfa", "Alfa Romeo")])).unwrap();
        assert_eq!(
            r.accepted, 1,
            "rewritten while untouched, its own lines not counted as duplicates"
        );
    });
    apply::ignore(&base, &id, &[1]).unwrap();
    run(&base, &conn, |ctx| {
        let e = update_classification_proposal(ctx, &id, &lines(vec![brand_line("Alfa", "Alfa Romeo")])).unwrap_err();
        assert_eq!(e.code, "NotEditableByConnector", "the user answered: hands off");
    });
}

/// TAXO§7.2: an ignored line is remembered — the brand merge is in the user's
/// ignored list, and the same proposal does not come back.
#[test]
fn an_ignored_line_does_not_come_back() {
    let (base, conn) = library();
    let id = run(&base, &conn, |ctx| {
        propose_classification(ctx, "Claude", &lines(vec![brand_line("Alfa", "Alfa Romeo")]))
            .unwrap()
            .id
            .unwrap()
    });
    apply::ignore(&base, &id, &[1]).unwrap();
    assert_eq!(
        crate::rules::load_taxonomy_in(&base).ignored_brand_merges,
        vec!["Alfa → Alfa Romeo"],
        "remembered the way the Brands tab remembers it"
    );
    let again = run(&base, &conn, |ctx| {
        propose_classification(ctx, "Claude", &lines(vec![brand_line("Alfa", "Alfa Romeo")])).unwrap()
    });
    assert_eq!(again.refused[0].code, "Ignored", "refused, and the answer says why");
}

/// MCP§9 (5.2): accepting writes the user's own decisions, and cancelling the
/// batch puts every one back.
#[test]
fn accepting_writes_decisions_and_cancelling_takes_them_back() {
    let (base, conn) = library();
    let id = run(&base, &conn, |ctx| {
        propose_classification(
            ctx,
            "Claude",
            &lines(vec![
                brand_line("Alfa", "Alfa Romeo"),
                LineKind::FamilyTag {
                    tag: "zzmystery".into(),
                    family: "muscle".into(),
                },
                LineKind::ModFix(ModFix {
                    mod_id: "old_car".into(),
                    year: Some(1995),
                    brand: Some("Alfa Romeo".into()),
                    ..Default::default()
                }),
            ]),
        )
        .unwrap()
        .id
        .unwrap()
    });
    let cfg = AppConfig::default();
    assert_eq!(
        apply::accept(&base, &conn, &cfg, &id, None).unwrap(),
        3,
        "three decisions written"
    );

    let tax = crate::rules::load_taxonomy_in(&base);
    assert_eq!(
        tax.brand_aliases.set.get("alfa").map(String::as_str),
        Some("Alfa Romeo"),
        "the alias"
    );
    assert_eq!(
        tax.families.tags.get("zzmystery").map(String::as_str),
        Some("muscle"),
        "the tag in its family"
    );
    let row = crate::overlay::get_mod(&conn, "old_car").unwrap().unwrap();
    assert_eq!(row.brand_user.as_deref(), Some("Alfa Romeo"), "the brand on the mod");
    assert_eq!(
        crate::techsheet::user_decision(&conn, "old_car", "year").unwrap(),
        Some(serde_json::json!(1995)),
        "the year on the sheet"
    );
    assert!(load(&base).batches[0].touched, "the batch is the user's now");

    assert_eq!(apply::cancel(&base, &conn, &cfg, &id).unwrap(), 3, "three lines undone");
    let tax = crate::rules::load_taxonomy_in(&base);
    assert!(tax.brand_aliases.set.is_empty(), "alias gone");
    assert!(tax.families.tags.is_empty(), "tag back where it was");
    let row = crate::overlay::get_mod(&conn, "old_car").unwrap().unwrap();
    assert_eq!(row.brand_user, None, "mod brand back");
    assert_eq!(
        crate::techsheet::user_decision(&conn, "old_car", "year").unwrap(),
        None,
        "year decision gone"
    );
    assert!(load(&base).batches.is_empty(), "the batch left the file");
}

/// MCP§9 (5.2): at most 200 lines.
#[test]
fn a_batch_is_capped() {
    let (base, conn) = library();
    let many = (0..=MAX_LINES).map(|i| brand_line(&format!("a{i}"), "Alfa")).collect();
    let e = run(&base, &conn, |ctx| {
        propose_classification(ctx, "Claude", &lines(many)).unwrap_err()
    });
    assert_eq!(e.code, "TooManyLines", "refused whole");
}

/// CLAUDE.md, formats: a store written by an older version reads, and a
/// missing or unreadable one is "no batch".
#[test]
fn the_store_reads_leniently() {
    let base = crate::testutil::temp_dir("mcp-proposals-store");
    assert!(load(&base).batches.is_empty(), "no file, no batch");
    std::fs::write(base.join(FILE), "not json").unwrap();
    assert!(load(&base).batches.is_empty(), "garbage, no batch");
    std::fs::write(
        base.join(FILE),
        r#"{"batches":[{"id":"b","proposed_by":"x","created_at":"t","lines":[{"id":1,"type":"brand_alias","from":"a","to":"b","status":"pending"}]}]}"#,
    )
    .unwrap();
    let s = load(&base);
    assert_eq!(
        s.batches[0].lines[0].effect,
        Effect::default(),
        "a field added later takes its default"
    );
    assert!(!s.batches[0].touched, "so does the touched flag");
}
