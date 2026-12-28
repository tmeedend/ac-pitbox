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
        shown_language: "en",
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

/// SPEC-classes.md section 6: a correction files a car under a class of the
/// catalogue; accepting writes the user's own choice, cancelling puts it back,
/// and an unknown class or a track is refused. A batch written before the
/// classes, which carried the category forced, still reads.
#[test]
fn a_fix_files_a_car_under_a_class_and_can_be_cancelled() {
    let (base, conn) = library();
    let fix = |mod_id: &str, class: &str| {
        lines(vec![LineKind::ModFix(ModFix {
            mod_id: mod_id.into(),
            class: Some(class.into()),
            ..Default::default()
        })])
    };
    run(&base, &conn, |ctx| {
        let r = propose_classification(ctx, "Claude", &fix("old_car", "nosuchclass")).unwrap();
        assert_eq!(r.refused[0].code, "UnknownClass");
        let r = propose_classification(ctx, "Claude", &fix("ks_monza", "gt3")).unwrap();
        assert_eq!(r.refused[0].code, "NotACar");
    });
    let id = run(&base, &conn, |ctx| {
        propose_classification(ctx, "Claude", &fix("old_car", "hypercar"))
            .unwrap()
            .id
            .unwrap()
    });
    let cfg = AppConfig::default();
    assert_eq!(apply::accept(&base, &conn, &cfg, &id, None).unwrap(), 1);
    let d = crate::overlay::get_category_decision(&conn, "old_car")
        .unwrap()
        .expect("a decision");
    assert_eq!(d.class_forced.as_deref(), Some("hypercar"), "the car is filed under it");
    apply::cancel(&base, &conn, &cfg, &id).unwrap();
    assert!(
        crate::overlay::get_category_decision(&conn, "old_car")
            .unwrap()
            .is_none(),
        "back to the computed class"
    );
    let old: CategoryState =
        serde_json::from_str(r##"{"forced":"#gt3","added":[],"removed":[]}"##).expect("an older batch reads");
    assert_eq!(old.class_forced, None, "the old category is not carried over");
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

fn name_rule(text: &str, whole_word: bool, add: &[&str]) -> LineKind {
    LineKind::NameRule {
        name_contains: text.into(),
        whole_word,
        add: add.iter().map(|s| s.to_string()).collect(),
    }
}

/// MCP§9 (5.3), lesson of the surveys: a short text must stand as a word, the
/// tags are the vocabulary's, and a brand has no rule at all.
#[test]
fn a_name_rule_is_held_to_the_lessons_of_the_surveys() {
    let (base, conn) = library();
    let p = run(&base, &conn, |ctx| {
        propose_classification(
            ctx,
            "Claude",
            &lines(vec![
                name_rule("gra", false, &["#classic"]),
                name_rule("al", true, &["#classic"]),
                name_rule("alfa", true, &["#nonsense"]),
                name_rule("alfa", true, &[]),
            ]),
        )
        .unwrap()
    });
    let codes: Vec<&str> = p.refused.iter().map(|r| r.code).collect();
    assert_eq!(
        codes,
        vec!["WholeWordRequired", "TooShort", "UnknownTag", "NothingToChange"],
        "four letters or fewer need a word; the tag must exist"
    );
}

/// MCP§9 (5.3): `preview_rule` measures without writing, and says the families
/// the cars enter.
#[test]
fn a_rule_preview_measures_and_writes_nothing() {
    let (base, conn) = library();
    let r = run(&base, &conn, |ctx| {
        preview_rule(
            ctx,
            &RulePreviewInput {
                name_contains: "ALFA_".into(),
                whole_word: false,
                add: vec!["classic".into()],
            },
        )
        .unwrap()
    });
    assert_eq!(r.effect.mods, 3, "the three alfa cars");
    assert_eq!(r.effect.enters, vec!["classic"], "and they would enter Classic");
    assert_eq!(
        (r.name_contains.as_str(), r.add.clone()),
        ("alfa_", vec!["#classic".to_string()]),
        "stored form"
    );
    assert!(
        !base.join(FILE).exists() && !base.join("rules-overlay.json").exists(),
        "nothing written"
    );
}

/// MCP§9 (5.3): an accepted rule joins the user's own rules, and cancelling
/// the batch removes exactly that rule; a new family is created and removed
/// the same way.
#[test]
fn an_accepted_rule_and_family_are_the_users_and_can_be_taken_back() {
    let (base, conn) = library();
    let id = run(&base, &conn, |ctx| {
        propose_classification(
            ctx,
            "Claude",
            &lines(vec![
                name_rule("alfa_", false, &["#classic"]),
                LineKind::NewFamily {
                    family_id: "birel-karts".into(),
                    name: "Birel karts".into(),
                    icon: "kart".into(),
                    tags: vec!["zzmystery".into()],
                },
            ]),
        )
        .unwrap()
        .id
        .unwrap()
    });
    let cfg = AppConfig::default();
    assert_eq!(apply::accept(&base, &conn, &cfg, &id, None).unwrap(), 2, "both written");
    let rules = crate::rules::load_from_dir(&base);
    assert!(
        rules
            .car
            .name_to_tag
            .iter()
            .any(|r| r.name_contains == "alfa_" && r.id.as_deref().is_some_and(|i| i.starts_with("own-"))),
        "the rule applies, under an own- id"
    );
    assert!(
        rules.car.category_families.iter().any(|f| f.id == "birel-karts"),
        "the family exists"
    );
    apply::cancel(&base, &conn, &cfg, &id).unwrap();
    let rules = crate::rules::load_from_dir(&base);
    assert!(
        !rules.car.name_to_tag.iter().any(|r| r.name_contains == "alfa_"),
        "rule gone"
    );
    assert!(
        !rules.car.category_families.iter().any(|f| f.id == "birel-karts"),
        "family gone"
    );
}

/// MCP§9 (5.3): a family needs a free slug, an icon of the set, and tags no
/// family owns.
#[test]
fn a_new_family_is_checked() {
    let (base, conn) = library();
    let fam = |id: &str, icon: &str, tags: &[&str]| LineKind::NewFamily {
        family_id: id.into(),
        name: "X".into(),
        icon: icon.into(),
        tags: tags.iter().map(|s| s.to_string()).collect(),
    };
    let p = run(&base, &conn, |ctx| {
        propose_classification(
            ctx,
            "Claude",
            &lines(vec![
                fam("Bad Id!", "kart", &["a"]),
                fam("muscle", "kart", &["a"]),
                fam("fine", "nope", &["a"]),
                fam("fine", "kart", &["kart"]),
            ]),
        )
        .unwrap()
    });
    let codes: Vec<&str> = p.refused.iter().map(|r| r.code).collect();
    assert_eq!(
        codes,
        vec!["InvalidId", "FamilyExists", "UnknownIcon", "TagOwned"],
        "each refusal says why"
    );
}

/// The icons a proposal may name are the ones the family editor draws: the
/// list of the backend is the keys of `familyIcons.ts`.
#[test]
fn the_proposable_icons_are_the_editors() {
    let ts = include_str!("../../../../src/lib/library/familyIcons.ts");
    let keys: Vec<&str> = ts
        .lines()
        .filter_map(|l| l.strip_prefix("  ")?.strip_suffix(':'))
        .filter(|k| k.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
        .collect();
    assert_eq!(keys, check::FAMILY_ICONS, "same icons, same order");
}

/// A line flattens its kind into one object: a kind with a field named like a
/// field of the line (`id`, `status`…) would write two keys of the same name
/// and the whole file would read as "no batch". Every kind round-trips.
#[test]
fn every_kind_of_line_survives_the_file() {
    let kinds = vec![
        brand_line("a", "b"),
        LineKind::CountryAlias {
            from: "a".into(),
            to: "b".into(),
        },
        LineKind::FamilyTag {
            tag: "t".into(),
            family: "f".into(),
        },
        LineKind::ModFix(ModFix {
            mod_id: "m".into(),
            year: Some(1990),
            ..Default::default()
        }),
        name_rule("abc", true, &["#x"]),
        LineKind::NewFamily {
            family_id: "f".into(),
            name: "F".into(),
            icon: "kart".into(),
            tags: vec!["t".into()],
        },
    ];
    for kind in kinds {
        let line = Line {
            id: 7,
            kind: kind.clone(),
            status: Status::Pending,
            effect: Effect::default(),
            undo: None,
        };
        let text = serde_json::to_string(&line).unwrap();
        let back: Line = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{kind:?} does not read back: {e}"));
        assert_eq!(back, line, "{kind:?} comes back as it left");
    }
}
