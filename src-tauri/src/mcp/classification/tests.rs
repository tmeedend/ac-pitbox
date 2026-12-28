use super::*;
use crate::config::AppConfig;
use crate::testutil::TempDir;
use rusqlite::Connection;

/// A library of cars under a config folder whose taxonomy overlay makes a
/// `hobby` family of the tag `#kart` (the shipped `kart` family is not the
/// user's, which is what these tests tell apart).
fn library() -> (TempDir, Connection) {
    let base = crate::testutil::temp_dir("mcp-classification");
    let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
    for (id, kind, brand, country) in [
        ("kart_one", "Car", "Birel", "Italy"),
        ("kart_two", "Car", "Birel", "Italy"),
        ("odd_car", "Car", "Zorg", "Atlantis"),
        ("ks_monza", "Track", "", "Italy"),
    ] {
        overlay::upsert_mod(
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
        overlay::set_mod_field(&conn, id, "country", Some(country)).unwrap();
    }
    for id in ["kart_one", "kart_two"] {
        overlay::set_manual_tags(&conn, id, &["#kart".to_string()]).unwrap();
    }
    let taxonomy = serde_json::json!({
        "format": 1,
        "families": { "created": [{ "id": "hobby", "icon": "kart" }], "tags": { "kart": "hobby" } },
        "ignored_brand_merges": ["birel>birel italia"]
    });
    std::fs::write(base.join("taxonomy.json"), taxonomy.to_string()).unwrap();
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

/// MCP§9 (5.1): a car counts in the family its tag reaches, the user's own
/// family included, and the overview says so.
#[test]
fn a_car_counts_in_the_family_its_tag_reaches() {
    let (base, conn) = library();
    let o = run(&base, &conn, |ctx| {
        super::super::catalog::library_overview(ctx).unwrap()
    });
    let kart = o
        .car_families
        .iter()
        .find(|f| f.id == "hobby")
        .expect("the user's family is listed");
    assert_eq!(kart.cars, 2, "both karts reach it, the odd car does not");
    assert_eq!(kart.name, "Hobby", "a family without a name shows its id, capitalised");
}

/// MCP§9 (5.1): the family table says what is the user's and what is
/// shipped, with the tags of each.
#[test]
fn the_family_table_tells_the_users_from_the_shipped() {
    let (base, conn) = library();
    let t = run(&base, &conn, |ctx| {
        get_taxonomy(
            ctx,
            &TaxonomyQuery {
                kind: "family".into(),
                page: PageRequest { offset: 0, limit: 200 },
            },
        )
        .unwrap()
    });
    let kart = t
        .entries
        .items
        .iter()
        .find(|e| e.id.as_deref() == Some("hobby"))
        .unwrap();
    assert_eq!(kart.origin, "user", "made by the user");
    assert_eq!(kart.tags, vec!["kart".to_string()], "its tags");
    assert!(
        t.entries.items.iter().any(|e| e.origin == "catalog"),
        "the shipped families are marked as such"
    );
}

/// MCP§9 (5.1): what the user chose to ignore comes back with the table, so
/// the assistant does not propose it again (TAXO§7.2).
#[test]
fn the_ignored_merges_come_back_with_the_brands() {
    let (base, conn) = library();
    let t = run(&base, &conn, |ctx| {
        get_taxonomy(
            ctx,
            &TaxonomyQuery {
                kind: "brand".into(),
                page: PageRequest::default(),
            },
        )
        .unwrap()
    });
    assert_eq!(
        t.ignored,
        vec!["birel>birel italia".to_string()],
        "the ignored pair is reported"
    );
    assert_eq!(t.entries.items[0].name, "Birel", "the most used brand first");
    assert_eq!(t.entries.items[0].mods, 2, "counted over the cars");
}

/// MCP§9 (5.1): a kind that is not one of the four is refused with a code.
#[test]
fn an_unknown_kind_is_refused() {
    let (base, conn) = library();
    let e = run(&base, &conn, |ctx| {
        get_taxonomy(
            ctx,
            &TaxonomyQuery {
                kind: "colour".into(),
                page: PageRequest::default(),
            },
        )
        .unwrap_err()
    });
    assert_eq!(e.code, "InvalidArguments", "a closed vocabulary");
}

/// MCP§9 (5.1): a car in no family is listed under the class that tells it
/// apart (TAXO§6.1), a tag in no family with the cars that carry it, and a
/// brand with one car as a suspect.
#[test]
fn what_no_family_reaches_is_listed_by_class() {
    let (base, conn) = library();
    overlay::set_manual_tags(&conn, "odd_car", &["#hovercraft".to_string()]).unwrap();
    overlay::set_mod_field(&conn, "odd_car", "car_class", Some("street")).unwrap();
    let u = run(&base, &conn, |ctx| {
        list_unresolved(ctx, PageRequest::default()).unwrap()
    });
    let ids = |p: &Page<CarRef>| p.items.iter().map(|c| c.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&u.other_road), ["odd_car"], "a road car no tag reaches");
    assert!(u.other_race.items.is_empty(), "no race car is left out");
    assert!(
        ids(&u.no_class).is_empty(),
        "the karts are in a family, odd_car has a class"
    );
    assert_eq!(u.tags_without_family[0].value, "hovercraft", "the tag, without its #");
    assert_eq!(u.single_car_brands, ["Zorg"], "a brand with one car");
}

/// TAXO§6.1: the class feeds no family any more - a car of class `race`
/// whose tags reach nothing is "Autres · course", not "in Race".
#[test]
fn the_class_alone_reaches_no_family() {
    let (base, conn) = library();
    overlay::set_mod_field(&conn, "odd_car", "car_class", Some("race")).unwrap();
    let u = run(&base, &conn, |ctx| {
        list_unresolved(ctx, PageRequest::default()).unwrap()
    });
    assert_eq!(u.other_race.items.len(), 1, "told apart by its class, in no family");
    assert_eq!(u.other_race.items[0].id, "odd_car", "the car");
}

/// MCP§9 (5.1): reading never writes — no file appears in the config folder.
#[test]
fn reading_the_classification_writes_nothing() {
    let (base, conn) = library();
    let count = || std::fs::read_dir(&*base).unwrap().count();
    let before = count();
    run(&base, &conn, |ctx| {
        let _ = get_taxonomy(
            ctx,
            &TaxonomyQuery {
                kind: "country".into(),
                page: PageRequest::default(),
            },
        );
        let _ = list_unresolved(ctx, PageRequest::default());
    });
    assert_eq!(before, count(), "no file created by a read");
}

/// TAXO§3.2: the families the catalogue ships catch their tags for everybody -
/// a car tagged `#kart`, `#bike` or `#suv` lands in its family with no overlay
/// of the user's at all - and Street and Race are no longer families.
#[test]
fn the_shipped_catalogue_files_a_tag_in_its_family() {
    let rules = crate::rules::default_rules();
    let family = |tag: &str| families_of(&rules, &[tag.to_string()]);
    for (tag, id) in [
        ("#kart", "kart"),
        ("#bike", "misc"),
        ("#suv", "offroad"),
        ("#nascar", "stockcar"),
        ("#cup", "cup"),
        ("#wangan", "tuner"),
        ("#trans am", "muscle"),
        ("#drm", "touring"),
        ("#group 4", "gt"),
        ("#hatchback", "hatchback"),
        ("#hypercars", "supercar"),
    ] {
        assert_eq!(family(tag), [id], "{tag} is filed in {id}");
    }
    for tag in ["#street", "#race", "#gt"] {
        assert!(family(tag).is_empty(), "{tag} alone belongs to no family");
    }
    let ids: Vec<&str> = rules.car.category_families.iter().map(|f| f.id.as_str()).collect();
    assert!(
        !ids.contains(&"street") && !ids.contains(&"race"),
        "Street and Race are retired: {ids:?}"
    );
}
