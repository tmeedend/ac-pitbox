use super::*;
use crate::config::AppConfig;
use crate::harmonize;
use crate::rules::{default_rules, TagMerge};
use std::path::PathBuf;

// --- pure rules ---------------------------------------------------------------

/// A tag written from a name, the way the creation of a track category writes
/// it (TAXO§6.4): the same cases as `tagForName` in `trackCategoryNames.test.ts`.
#[test]
fn a_category_is_written_from_a_name_like_a_new_track_category() {
    assert_eq!(slug_tag("Côte d'Azur").as_deref(), Some("#cote_d_azur"));
    assert_eq!(slug_tag("  GT3 ").as_deref(), Some("#gt3"));
    assert_eq!(slug_tag("##Drift").as_deref(), Some("#drift"));
    assert_eq!(slug_tag("!!!"), None, "nothing to file under");
}

/// A tag the rules know keeps its own spelling: `#formula 1` is not
/// `#formula_1`, and picking it must name the category the rules compute.
#[test]
fn a_known_tag_keeps_its_spelling_and_a_new_one_is_slugged() {
    let known = vec!["#formula 1".to_string(), "#can-am".to_string()];
    assert_eq!(canonical("#Formula 1", &known).as_deref(), Some("#formula 1"));
    assert_eq!(canonical("can-am", &known).as_deref(), Some("#can-am"));
    assert_eq!(canonical("Hot Rods", &known).as_deref(), Some("#hot_rods"));
}

fn car_decision(id: &str, class: Option<&str>) -> CategoryDecision {
    CategoryDecision {
        class_forced: class.map(str::to_string),
        ..CategoryDecision::new(id)
    }
}

/// SPEC-classes.md section 6: filing a car under the class the rules compute
/// stores nothing - the car follows them again - and that clears a choice made
/// before.
#[test]
fn filing_a_car_under_its_computed_class_stores_nothing() {
    let auto = vec!["gt3".to_string()];
    let d = decide(
        true,
        &auto,
        car_decision("c", None),
        &CategoryOp::Force("GT3".into()),
        &["gt3".to_string()],
    )
    .unwrap();
    assert!(d.is_empty(), "the computed class is no decision");
    let d = decide(
        true,
        &auto,
        car_decision("c", Some("gt4")),
        &CategoryOp::Force("gt3".into()),
        &[],
    )
    .unwrap();
    assert!(d.is_empty(), "back to the computed class clears the choice");
    let d = decide(
        true,
        &auto,
        car_decision("c", None),
        &CategoryOp::Force("Hot Rods".into()),
        &[],
    )
    .unwrap();
    assert_eq!(
        d.class_forced.as_deref(),
        Some("hot_rods"),
        "a class nobody listed is a class of the user's once chosen"
    );
    let d = decide(true, &auto, d, &CategoryOp::Reset, &[]).unwrap();
    assert!(d.is_empty(), "reset forgets it");
    let d = decide(true, &auto, car_decision("c", Some("gt4")), &CategoryOp::Reset, &[]).unwrap();
    assert!(d.is_empty(), "back to computed forgets the choice");
}

/// A car takes a force, a track takes deltas: the wrong gesture is refused.
#[test]
fn a_gesture_of_the_other_kind_is_refused() {
    let d = CategoryDecision::new("x");
    assert!(decide(true, &[], d.clone(), &CategoryOp::Add("#a".into()), &[]).is_err());
    assert!(decide(false, &[], d, &CategoryOp::Force("#a".into()), &[]).is_err());
}

/// Adding a computed category does nothing, removing then adding it back
/// cancels, removing an added one forgets it.
#[test]
fn track_deltas_add_remove_and_cancel() {
    let auto = vec!["#touge".to_string(), "#drift".to_string()];
    let none = CategoryDecision::new("t");
    let d = decide(false, &auto, none.clone(), &CategoryOp::Add("#drift".into()), &[]).unwrap();
    assert!(d.is_empty(), "already computed: nothing to add");

    let d = decide(false, &auto, none.clone(), &CategoryOp::Remove("#touge".into()), &[]).unwrap();
    assert_eq!(d.removed, ["#touge"]);
    let d = decide(false, &auto, d, &CategoryOp::Add("#touge".into()), &[]).unwrap();
    assert!(d.is_empty(), "taking it off then putting it back cancels");

    let d = decide(false, &auto, none, &CategoryOp::Add("#rally".into()), &[]).unwrap();
    assert_eq!(d.added, ["#rally"]);
    let d = decide(false, &auto, d, &CategoryOp::Remove("#rally".into()), &[]).unwrap();
    assert!(d.is_empty(), "removing an added one only forgets it");
}

/// The categories added to a track fall in the order of Familles › Circuits;
/// the first stays the main one, and one the list does not know goes last.
#[test]
fn added_categories_follow_the_order_of_the_allowlist() {
    let order: Vec<String> = ["#rally", "#touge", "#drift", "#oval"].map(String::from).into();
    let auto = vec!["#touge".to_string(), "#drift".to_string()];
    let d = CategoryDecision {
        added: vec!["#oval".into(), "#rally".into(), "#hot_rods".into()],
        removed: vec!["#touge".into()],
        ..CategoryDecision::new("t")
    };
    let (main, all) = shown(false, None, &auto, Some(&d), &order);
    assert_eq!(all, ["#rally", "#drift", "#oval", "#hot_rods"]);
    assert_eq!(main.as_deref(), Some("#rally"), "rank 1 is the main category");
}

/// REGLES§13.5 at its smallest: with no decision the computed result goes
/// through untouched - its order and its spelling too, not a normalised copy.
#[test]
fn nothing_decided_nothing_touched() {
    let order: Vec<String> = ["#drift", "#rally"].map(String::from).into();
    let auto = vec!["#Rally".to_string(), "#drift".to_string()];
    let (main, all) = shown(false, Some("#Rally"), &auto, None, &order);
    assert_eq!(all, auto, "same order, same spelling");
    assert_eq!(main.as_deref(), Some("#Rally"));
    let (car, none) = shown(true, Some("#GT3"), &[], None, &order);
    assert_eq!(
        (car.as_deref(), none.len()),
        (None, 0),
        "a car has a class, no category"
    );
}

// --- on a base ----------------------------------------------------------------

struct Lib {
    _dir: crate::testutil::TempDir,
    lib: PathBuf,
    conn: rusqlite::Connection,
    cfg: AppConfig,
}

fn lib() -> Lib {
    let dir = crate::testutil::temp_dir("categories");
    let lib = dir.join("lib");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let cfg = AppConfig {
        sevenzip_exe: Some(crate::testutil::sevenzip()),
        library_path: Some(lib.clone()),
        ..Default::default()
    };
    Lib {
        _dir: dir,
        lib,
        conn,
        cfg,
    }
}

impl Lib {
    /// A version of a mod with its `ui_*.json`; the first one added is active.
    fn add(&self, kind: &str, id: &str, version: &str, tags: &[&str]) -> PathBuf {
        let dir: PathBuf = self.lib.join(kind).join(id).join(version);
        std::fs::create_dir_all(dir.join("ui")).unwrap();
        let file = if kind == "Car" { "ui_car.json" } else { "ui_track.json" };
        let json = serde_json::json!({ "name": id, "tags": tags });
        std::fs::write(dir.join("ui").join(file), json.to_string()).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(&self.conn, id, kind, None, Some(id), "h", None, &now).unwrap();
        let vid = format!("{id}_{version}");
        overlay::insert_version(
            &self.conn,
            &vid,
            id,
            Some(version),
            None,
            &now,
            &dir.to_string_lossy(),
            None,
            &vid,
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        if overlay::get_mod(&self.conn, id)
            .unwrap()
            .unwrap()
            .active_version_id
            .is_none()
        {
            overlay::set_active_version(&self.conn, id, &vid).unwrap();
        }
        dir
    }

    fn row(&self, id: &str) -> overlay::ModRow {
        overlay::get_mod(&self.conn, id).unwrap().expect("mod listed")
    }

    fn harmonize(&self, rules: &Rules) {
        harmonize::harmonize_all(&self.conn, &self.cfg, rules).unwrap();
    }

    fn op(&self, rules: &Rules, ids: &[&str], op: CategoryOp) {
        let ids: Vec<String> = ids.iter().map(|s| s.to_string()).collect();
        apply(&self.conn, rules, &ids, &op).unwrap();
    }
}

/// REGLES§3 level 4, the fourth trigger included: a decision wins over an
/// update of the mod (`store`), a change of active version (`harmonize_mod`),
/// and a re-application of the rules (`harmonize_all`) - the call the "reapply"
/// button, every edit of a rule and the startup pass for a new engine all make.
#[test]
fn a_decision_survives_every_recomputation() {
    let l = lib();
    let rules = default_rules();
    l.add("Car", "car", "v1", &["#gt3"]);
    l.add("Track", "track", "v1", &["drift", "touge"]);
    l.harmonize(&rules);
    assert_eq!(l.row("car").category, None, "a car has no category, it has a class");
    assert_eq!(l.row("track").categories, ["#touge", "#drift"]);

    l.op(&rules, &["car"], CategoryOp::Force("hot_rods".into()));
    l.op(&rules, &["track"], CategoryOp::Remove("#touge".into()));
    l.op(&rules, &["track"], CategoryOp::Add("#rally".into()));
    let car = l.row("car");
    assert_eq!(car.class_id.as_deref(), Some("hot_rods"));
    assert_eq!(car.category_source, "manual");
    assert_eq!(l.row("track").categories, ["#rally", "#drift"]);

    // An import or an update of the mod: the harmonisation stores a new result.
    let h = harmonize::compute(
        &rules,
        ModKind::Car,
        &["#gt4".to_string()],
        "car",
        "",
        harmonize::FileValues::default(),
    );
    harmonize::store(&l.conn, "car", &h, None, &rules).unwrap();
    let h = harmonize::compute(
        &rules,
        ModKind::Track,
        &["drift".to_string(), "rallycross".to_string()],
        "track",
        "",
        harmonize::FileValues::default(),
    );
    harmonize::store(&l.conn, "track", &h, None, &rules).unwrap();
    assert_eq!(l.row("car").class_id.as_deref(), Some("hot_rods"), "update");
    assert_eq!(l.row("track").categories, ["#rally", "#rallycross", "#drift"], "update");

    // Another version becomes the active one: its tags go through the rules.
    l.add("Car", "car", "v2", &["#lmp1"]);
    l.add("Track", "track", "v2", &["oval"]);
    for id in ["car", "track"] {
        overlay::set_active_version(&l.conn, id, &format!("{id}_v2")).unwrap();
        harmonize::harmonize_mod(&l.conn, &l.cfg, &rules, id).unwrap();
    }
    assert_eq!(l.row("car").class_id.as_deref(), Some("hot_rods"), "version change");
    assert_eq!(l.row("track").categories, ["#rally", "#oval"], "version change");

    // The rules change and are re-applied to the library.
    let mut other = rules.clone();
    other.car.tag_merge.push(TagMerge {
        id: Some("t.merge".into()),
        from: vec!["#lmp1".into()],
        to: vec!["#sportscars".into()],
    });
    l.harmonize(&other);
    assert_eq!(l.row("car").class_id.as_deref(), Some("hot_rods"), "re-applied rules");
    assert_eq!(l.row("track").categories, ["#rally", "#oval"], "re-applied rules");
}

/// Choosing the class the rules compute stores nothing, and forgets the one
/// filed before: the car is followed by the rules again.
#[test]
fn choosing_the_computed_class_puts_the_car_back_under_the_rules() {
    let l = lib();
    let rules = default_rules();
    l.add("Car", "car", "v1", &["#gt3", "race"]);
    l.harmonize(&rules);
    l.op(&rules, &["car"], CategoryOp::Force("hot_rods".into()));
    assert!(overlay::get_category_decision(&l.conn, "car").unwrap().is_some());

    l.op(&rules, &["car"], CategoryOp::Force("GT3".into()));
    assert!(
        overlay::get_category_decision(&l.conn, "car").unwrap().is_none(),
        "no row left"
    );
    let car = l.row("car");
    assert_eq!(
        (car.class_id.as_deref(), car.category_source.as_str()),
        (Some("gt3"), "rules")
    );
}

/// A class the catalogue does not know is a class once chosen: what the
/// pickers offer, so the Class filter and the grid pool find it.
#[test]
fn a_forced_unknown_category_is_offered_and_shown() {
    let l = lib();
    let rules = default_rules();
    l.add("Car", "car", "v1", &["#gt3"]);
    l.add("Track", "track", "v1", &["drift"]);
    l.harmonize(&rules);
    l.op(&rules, &["car"], CategoryOp::Force("Hot Rods".into()));
    l.op(&rules, &["track"], CategoryOp::Add("Hill Cars".into()));

    let cars = vocabulary(&l.conn, &rules, ModKind::Car).unwrap();
    assert_eq!(cars[0], "one_make_cup", "the catalogue first, in its order");
    assert_eq!(
        cars.last().map(String::as_str),
        Some("hot_rods"),
        "a class of the user's last"
    );
    assert!(cars.contains(&"gt3".to_string()), "what the catalogue holds");
    let tracks = vocabulary(&l.conn, &rules, ModKind::Track).unwrap();
    assert_eq!(tracks[0], "#rally", "the allowlist first, in its order");
    assert_eq!(tracks.last().map(String::as_str), Some("#hill_cars"));
    assert_eq!(
        l.row("car").class_id.as_deref(),
        Some("hot_rods"),
        "what the filter and the grid read"
    );
}

/// A bulk gesture reaches every mod of the selection and is all or nothing;
/// reset clears the decisions.
#[test]
fn a_bulk_gesture_reaches_every_track_and_can_be_reset() {
    let l = lib();
    let rules = default_rules();
    l.add("Track", "a", "v1", &["drift"]);
    l.add("Track", "b", "v1", &["touge"]);
    l.harmonize(&rules);

    l.op(&rules, &["a", "b"], CategoryOp::Add("#rally".into()));
    assert_eq!(l.row("a").categories, ["#rally", "#drift"]);
    assert_eq!(l.row("b").categories, ["#rally", "#touge"]);
    l.op(&rules, &["a", "b"], CategoryOp::Remove("#drift".into()));
    assert_eq!(l.row("a").categories, ["#rally"]);
    assert_eq!(l.row("b").categories, ["#rally", "#touge"], "nothing to take off there");

    let bad = ["a".to_string(), "ghost".to_string()];
    assert!(apply(&l.conn, &rules, &bad, &CategoryOp::Reset).is_err());
    assert_eq!(
        l.row("a").categories,
        ["#rally"],
        "a failure leaves the first one as it was"
    );

    l.op(&rules, &["a", "b"], CategoryOp::Reset);
    assert_eq!(l.row("a").categories, ["#drift"]);
    assert_eq!(l.row("b").categories, ["#touge"]);
    assert!(overlay::list_category_decisions(&l.conn).unwrap().is_empty());
}

/// REGLES§13.5: a library with no decision is classified exactly as before -
/// what is shown IS what the rules compute, mod by mod.
#[test]
fn a_library_without_decisions_is_classified_exactly_as_before() {
    let l = lib();
    let rules = default_rules();
    l.add("Car", "c1", "v1", &["#gt3"]);
    l.add("Car", "c2", "v1", &["vintage"]);
    l.add("Track", "t1", "v1", &["drift", "touge"]);
    l.add("Track", "t2", "v1", &[]);
    l.harmonize(&rules);
    for m in overlay::list_mods(&l.conn).unwrap() {
        let (_, h) = harmonize::read_and_compute(&l.conn, &l.cfg, &rules, &m).expect("files");
        assert_eq!(m.category, h.category, "{}", m.id_interne);
        assert_eq!(m.categories, h.categories, "{}", m.id_interne);
        assert_eq!(m.category, m.category_auto, "{}", m.id_interne);
        assert_eq!(m.category_source, "rules", "{}", m.id_interne);
    }
}

/// REGLES§8.3: a rule whose result a decision hides is counted apart, so an
/// overridden rule does not look useless. Only a track's categories are
/// hidden: a car has none.
#[test]
fn an_overridden_rule_counts_apart_the_mods_where_it_is_masked() {
    let l = lib();
    let mut rules = default_rules();
    rules.track.tag_merge.push(TagMerge {
        id: Some("t.merge".into()),
        from: vec!["driftish".into()],
        to: vec!["#drift".into()],
    });
    l.add("Track", "hidden", "v1", &["driftish"]);
    l.add("Track", "followed", "v1", &["driftish"]);
    l.harmonize(&rules);
    l.op(&rules, &["hidden"], CategoryOp::Remove("#drift".into()));

    let fx = harmonize::effects(&l.conn, &l.cfg, &rules).unwrap();
    assert_eq!(fx.get("t.merge").copied(), Some(2), "it acts on both");
    assert_eq!(fx.masked("t.merge"), 1, "and one of them has it hidden");

    // Putting the category back hides nothing.
    l.op(&rules, &["hidden"], CategoryOp::Add("#drift".into()));
    let fx = harmonize::effects(&l.conn, &l.cfg, &rules).unwrap();
    assert_eq!(fx.masked("t.merge"), 0);
}

/// FICHE§6.1's way: a decision has no foreign key, and only a complete
/// deletion of the mod removes it.
#[test]
fn a_complete_deletion_removes_the_decision() {
    let l = lib();
    let rules = default_rules();
    l.add("Car", "car", "v1", &["#gt3"]);
    l.harmonize(&rules);
    l.op(&rules, &["car"], CategoryOp::Force("hot_rods".into()));
    overlay::delete_mod(&l.conn, "car").unwrap();
    assert!(overlay::get_category_decision(&l.conn, "car").unwrap().is_none());
}

/// A base written before the decisions: the table appears, the computed
/// columns are copied from `category` once, and the rows read as before.
#[test]
fn an_older_base_gains_the_table_and_the_computed_columns() {
    let dir = crate::testutil::temp_dir("categories-old");
    let path = dir.join("overlay.sqlite");
    let now = chrono::Local::now().to_rfc3339();
    {
        let conn = overlay::open(&path).unwrap();
        overlay::upsert_mod(&conn, "car", "Car", None, Some("car"), "h", None, &now).unwrap();
        overlay::upsert_mod(&conn, "track", "Track", None, Some("track"), "h", None, &now).unwrap();
        overlay::update_harmonization(&conn, "car", None, None, Some("#gt3"), &[], None, &[]).unwrap();
        overlay::update_harmonization(
            &conn,
            "track",
            None,
            None,
            Some("#drift"),
            &["#drift".to_string()],
            None,
            &[],
        )
        .unwrap();
        conn.execute("DROP TABLE category_user", []).unwrap();
        conn.execute("ALTER TABLE mods DROP COLUMN category_auto", []).unwrap();
        conn.execute("ALTER TABLE mods DROP COLUMN categories_auto", [])
            .unwrap();
    }
    let conn = overlay::open(&path).expect("opening an older base");
    let car = overlay::get_mod(&conn, "car").unwrap().unwrap();
    assert_eq!(car.category_auto, None, "a car has no computed category to copy");
    let track = overlay::get_mod(&conn, "track").unwrap().unwrap();
    assert_eq!(track.categories_auto, ["#drift"]);
    assert_eq!(car.category_source, "rules");
    assert!(overlay::list_category_decisions(&conn).unwrap().is_empty());
}

/// REGLES§3 level 4, the first trigger as the importer fires it - a real
/// import of an update over a mod already in the library, not a call of
/// `store` standing in for it.
#[test]
fn a_decision_survives_the_real_import_of_an_update() {
    let dir = crate::testutil::temp_dir("categories-import");
    let lib = dir.join("lib");
    std::fs::create_dir_all(&lib).unwrap();
    let db = overlay::Db(std::sync::Mutex::new(
        overlay::open(&dir.join("overlay.sqlite")).unwrap(),
    ));
    let cfg = AppConfig {
        sevenzip_exe: Some(crate::testutil::sevenzip()),
        library_path: Some(lib),
        ..Default::default()
    };
    let rules = default_rules();
    let write_pack = |car_tags: &str, track_tags: &str, content: &str| {
        for (id, ui, json) in [
            (
                "rcar",
                "ui_car.json",
                format!(r#"{{"name":"rcar","version":"{content}","tags":{car_tags}}}"#),
            ),
            (
                "rtrack",
                "ui_track.json",
                format!(r#"{{"name":"rtrack","version":"{content}","tags":{track_tags}}}"#),
            ),
        ] {
            let root = dir.join("in").join(id);
            std::fs::create_dir_all(root.join("ui")).unwrap();
            std::fs::write(root.join("ui").join(ui), json).unwrap();
            std::fs::write(root.join("model.kn5"), content.as_bytes()).unwrap();
        }
    };
    let import = || -> Vec<String> {
        let ctx = crate::import_progress::ImportCtx::silent();
        let paths = [dir.join("in").to_string_lossy().into_owned()];
        crate::importer::import_folders(&ctx, &db, &cfg, &rules, &paths, true, &[])
            .unwrap()
            .into_iter()
            .flat_map(|r| r.mods)
            .map(|m| m.outcome)
            .collect()
    };

    write_pack(r##"["#gt3"]"##, r#"["drift","touge"]"#, "v1");
    assert_eq!(import(), ["IMPORT", "IMPORT"]);
    let conn = db.0.lock().unwrap();
    let row = |id: &str| overlay::get_mod(&conn, id).unwrap().unwrap();
    assert_eq!(row("rcar").category, None, "a car has no category, it has a class");
    apply(
        &conn,
        &rules,
        &["rcar".to_string()],
        &CategoryOp::Force("hot_rods".into()),
    )
    .unwrap();
    apply(
        &conn,
        &rules,
        &["rtrack".to_string()],
        &CategoryOp::Remove("#touge".into()),
    )
    .unwrap();
    apply(
        &conn,
        &rules,
        &["rtrack".to_string()],
        &CategoryOp::Add("#rally".into()),
    )
    .unwrap();
    assert_eq!(row("rtrack").categories, ["#rally", "#drift"]);
    drop(conn);

    write_pack(r##"["#gt4"]"##, r#"["drift","rallycross"]"#, "v2 updated");
    assert_eq!(
        import(),
        ["UPDATE_REPLACE", "UPDATE_REPLACE"],
        "the same two mods, updated"
    );
    let conn = db.0.lock().unwrap();
    let car = overlay::get_mod(&conn, "rcar").unwrap().unwrap();
    assert_eq!(car.class_id.as_deref(), Some("hot_rods"), "the class filed stays");
    let track = overlay::get_mod(&conn, "rtrack").unwrap().unwrap();
    assert_eq!(
        track.categories,
        ["#rally", "#rallycross", "#drift"],
        "the deltas stay on the new list"
    );
}

/// REGLES§3 level 4, the fourth trigger: the startup pass of a new engine
/// version. It runs once per version, only with a library to read, and leaves
/// the decisions where they are.
#[test]
fn a_decision_survives_the_pass_of_a_new_engine() {
    let l = lib();
    let rules = default_rules();
    l.add("Car", "car", "v1", &["#gt3"]);
    l.add("Track", "track", "v1", &["drift", "touge"]);
    l.harmonize(&rules);
    l.op(&rules, &["car"], CategoryOp::Force("hot_rods".into()));
    l.op(&rules, &["track"], CategoryOp::Remove("#touge".into()));
    let stamp = || overlay::get_meta(&l.conn, overlay::META_ENGINE_VERSION).unwrap();
    let mut changed = rules.clone();
    changed.car.tag_merge.push(TagMerge {
        id: Some("t.merge".into()),
        from: vec!["#gt3".into()],
        to: vec!["#gt4".into()],
    });

    overlay::set_meta(&l.conn, overlay::META_ENGINE_VERSION, "0").unwrap();
    assert_eq!(
        harmonize::catch_up_engine(&l.conn, &l.cfg, false, || changed.clone()).unwrap(),
        None,
        "no library to read, no pass"
    );
    assert_eq!(
        stamp().as_deref(),
        Some("0"),
        "and the stamp is not laid: it will run again"
    );

    assert_eq!(
        harmonize::catch_up_engine(&l.conn, &l.cfg, true, || changed.clone()).unwrap(),
        Some(2)
    );
    assert_eq!(
        stamp().as_deref(),
        Some(crate::rules::ENGINE_VERSION.to_string().as_str())
    );
    let car = l.row("car");
    assert_eq!(car.class_id.as_deref(), Some("hot_rods"), "the class filed stays");
    assert_eq!(
        l.row("track").categories,
        ["#drift"],
        "the taken-off category stays off"
    );

    assert_eq!(
        harmonize::catch_up_engine(&l.conn, &l.cfg, true, || changed.clone()).unwrap(),
        None,
        "once per version"
    );
}

/// Choosing what the rules compute already is no decision: no entry is
/// created, for a car as for a track.
#[test]
fn choosing_a_computed_value_creates_no_entry() {
    let l = lib();
    let rules = default_rules();
    l.add("Car", "car", "v1", &["#gt3", "race"]);
    l.add("Track", "track", "v1", &["drift", "touge"]);
    l.harmonize(&rules);
    l.op(&rules, &["car"], CategoryOp::Force("gt3".into()));
    l.op(&rules, &["track"], CategoryOp::Add("#drift".into()));
    l.op(&rules, &["track"], CategoryOp::Remove("#rally".into()));
    assert!(
        overlay::list_category_decisions(&l.conn).unwrap().is_empty(),
        "nothing stored: the car and the track are followed by the rules"
    );
    assert_eq!(l.row("car").category_source, "rules");
    assert_eq!(l.row("track").category_source, "rules");
}

/// SPEC-classes.md section 6, on a base written before the classes: the class
/// columns appear empty, and a category the user forced before classes existed
/// (`#formula 1`, a tag) is copied once into `class_forced` through the
/// catalogue's aliases - its class is Grand Prix - when the base opens, again
/// and again without change; `forced` itself is no longer read.
#[test]
fn a_category_forced_before_the_classes_becomes_its_class_once() {
    let l = lib();
    let rules = default_rules();
    l.add("Car", "car", "v1", &["race", "lmh"]);
    l.harmonize(&rules);
    // A decision of before the classes, written as that version wrote it.
    l.conn
        .execute(
            "INSERT INTO category_user (mod_id, forced, added, removed, edited_at)
             VALUES ('car', '#formula 1', '[]', '[]', '2026-01-01')",
            [],
        )
        .unwrap();
    l.conn.execute("ALTER TABLE mods DROP COLUMN class_id", []).unwrap();
    l.conn.execute("ALTER TABLE mods DROP COLUMN class_auto", []).unwrap();
    let path = l._dir.join("overlay.sqlite");
    let conn = overlay::open(&path).expect("opening a base without classes");
    let d = overlay::get_category_decision(&conn, "car").unwrap().expect("the row");
    assert_eq!(
        d.class_forced, None,
        "the computed class is not known yet: the harmonisation converts it"
    );

    harmonize::harmonize_all(&conn, &l.cfg, &rules).unwrap();
    let d = overlay::get_category_decision(&conn, "car").unwrap().expect("the row");
    assert_eq!(
        d.class_forced.as_deref(),
        Some("grand_prix"),
        "the forced tag, as its class"
    );
    let car = overlay::get_mod(&conn, "car").unwrap().unwrap();
    assert_eq!(
        car.class_id.as_deref(),
        Some("grand_prix"),
        "the conversion is what shows"
    );
    assert_eq!(
        car.class_auto.as_deref(),
        Some("hypercar"),
        "the computed class stays known"
    );

    // A second opening changes nothing, and the old column is left as it was.
    drop(conn);
    let conn = overlay::open(&path).unwrap();
    let kept: Option<String> = conn
        .query_row("SELECT forced FROM category_user WHERE mod_id = 'car'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(
        kept.as_deref(),
        Some("#formula 1"),
        "nothing dropped, nothing rewritten"
    );
    assert_eq!(
        overlay::get_category_decision(&conn, "car")
            .unwrap()
            .unwrap()
            .class_forced
            .as_deref(),
        Some("grand_prix")
    );

    // Back to the class computed forgets the choice for good: the old column
    // does not bring it back at the next start.
    apply(
        &conn,
        &rules,
        &["car".to_string()],
        &CategoryOp::Force("hypercar".into()),
    )
    .unwrap();
    let car = overlay::get_mod(&conn, "car").unwrap().unwrap();
    assert_eq!(car.class_id.as_deref(), Some("hypercar"), "back to the computed class");
    assert!(
        overlay::get_category_decision(&conn, "car").unwrap().is_none(),
        "no row left"
    );
    drop(conn);
    let conn = overlay::open(&path).unwrap();
    assert!(
        overlay::get_category_decision(&conn, "car").unwrap().is_none(),
        "not converted again"
    );
}

/// SPEC-classes.md section 6: a base whose `category_user` has no `class_forced`
/// yet gains it, and its rows read as the class they meant.
#[test]
fn a_base_from_before_the_class_column_reads_its_decisions() {
    let dir = crate::testutil::temp_dir("categories-class-column");
    let path = dir.join("overlay.sqlite");
    let now = chrono::Local::now().to_rfc3339();
    {
        let conn = overlay::open(&path).unwrap();
        overlay::upsert_mod(&conn, "car", "Car", None, Some("car"), "h", None, &now).unwrap();
        overlay::set_class(&conn, "car", Some("hypercar"), Some("hypercar")).unwrap();
        conn.execute(
            "INSERT INTO category_user (mod_id, forced, added, removed, edited_at)
             VALUES ('car', '#formula 1', '[]', '[]', ?1)",
            [&now],
        )
        .unwrap();
        conn.execute("ALTER TABLE category_user DROP COLUMN class_forced", [])
            .unwrap();
    }
    let conn = overlay::open(&path).expect("opening a base without the class column");
    let d = overlay::get_category_decision(&conn, "car").unwrap().expect("the row");
    assert_eq!(
        d.class_forced.as_deref(),
        Some("grand_prix"),
        "what was decided, as its class"
    );
    let car = overlay::get_mod(&conn, "car").unwrap().unwrap();
    assert_eq!(car.category_source, "manual");
}

/// SPEC-classes.md section 6, step 4: a class deduced from power and weight is
/// "to confirm"; confirming it is a decision (even on the same class), after
/// which it is an ordinary class, and going back to the computed one makes it
/// a guess again.
#[test]
fn confirming_a_deduced_class_makes_it_an_ordinary_one() {
    let dir = crate::testutil::temp_dir("categories-deduced");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let now = chrono::Local::now().to_rfc3339();
    overlay::upsert_mod(&conn, "car", "Car", None, Some("car"), "h", None, &now).unwrap();
    overlay::set_class(&conn, "car", Some("road_sports"), Some("road_sports")).unwrap();
    overlay::set_class_deduced(&conn, "car", true).unwrap();
    let rules = default_rules();
    let ids = ["car".to_string()];
    let shown = |conn: &Connection| overlay::get_mod(conn, "car").unwrap().unwrap();

    assert!(shown(&conn).class_deduced, "the computed class is a guess");
    assert_eq!(shown(&conn).class_family, None, "a guess adds no family");
    apply(&conn, &rules, &ids, &CategoryOp::Force("road_sports".into())).unwrap();
    let m = shown(&conn);
    assert!(!m.class_deduced, "confirmed, it is no guess");
    assert_eq!(
        m.class_forced.as_deref(),
        Some("road_sports"),
        "confirming is a decision"
    );
    assert_eq!(m.class_id.as_deref(), Some("road_sports"), "the class is the same");
    assert_eq!(
        m.class_family.as_deref(),
        Some("sportscars"),
        "confirmed, it adds its family"
    );
    apply(&conn, &rules, &ids, &CategoryOp::Reset).unwrap();
    let m = shown(&conn);
    assert!(m.class_deduced, "back to the computed class, a guess again");
    assert_eq!(m.class_family, None, "and no family again");
    assert_eq!(m.class_forced, None, "nothing decided");
}

/// SPEC-classes.md section 6, step 4: confirming a selection files every car
/// whose class is a guess under it, and leaves the others as they are.
#[test]
fn confirming_a_selection_touches_only_the_cars_to_confirm() {
    let dir = crate::testutil::temp_dir("categories-confirm-group");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let now = chrono::Local::now().to_rfc3339();
    for id in ["guess", "proven", "other"] {
        overlay::upsert_mod(&conn, id, "Car", None, Some(id), "h", None, &now).unwrap();
    }
    overlay::set_class(&conn, "guess", Some("road_sports"), Some("road_sports")).unwrap();
    overlay::set_class_deduced(&conn, "guess", true).unwrap();
    overlay::set_class(&conn, "proven", Some("road_super"), Some("road_super")).unwrap();
    // A car the player already filed under another class is no guess any more.
    overlay::set_class(&conn, "other", Some("road_sports"), Some("road_sports")).unwrap();
    overlay::set_class_deduced(&conn, "other", true).unwrap();
    let rules = default_rules();
    apply(
        &conn,
        &rules,
        &["other".to_string()],
        &CategoryOp::Force("road_super".into()),
    )
    .unwrap();

    let ids = ["guess".to_string(), "proven".to_string(), "other".to_string()];
    apply(&conn, &rules, &ids, &CategoryOp::Confirm).unwrap();
    let get = |id: &str| overlay::get_mod(&conn, id).unwrap().unwrap();
    assert_eq!(
        get("guess").class_forced.as_deref(),
        Some("road_sports"),
        "the guess is confirmed"
    );
    assert!(!get("guess").class_deduced, "and no guess any more");
    assert_eq!(get("proven").class_forced, None, "a proven class is left alone");
    assert_eq!(
        get("other").class_forced.as_deref(),
        Some("road_super"),
        "a decision is left alone"
    );
}
