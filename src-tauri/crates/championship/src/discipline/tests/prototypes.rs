//! The shipped prototype championships and Group C (DISC§12).

use super::*;

/// DISC§12: the three current championships, classed by car class with
/// no category table and a grid by class; the North American one scores
/// every place of qualifying.
#[test]
fn the_prototype_championships_are_shipped() {
    let world = builtin_by_id("builtin-proto-world").expect("shipped");
    assert_eq!(world.discipline.as_deref(), Some(PROTOTYPES));
    assert!(!world.overall_classification, "each class alone");
    assert_eq!(
        world.class_tables.as_deref(),
        Some(&["hypercar".to_string(), "gt3".to_string()][..])
    );
    assert_eq!(
        world.recommended.as_ref().unwrap().grid(),
        crate::grid::GridRule::ByClass
    );
    let le_mans = world.event(Some("24h")).expect("the 24 h");
    assert_eq!(le_mans.points.first(), Some(&50.0));
    let gt3 = world.car_classes.iter().find(|c| c.id == "gt3").unwrap();
    assert_eq!(
        gt3.qualifying_category.as_deref(),
        Some("bronze"),
        "the Bronze qualifies a GT3"
    );
    let na = builtin_by_id("builtin-proto-north_american").unwrap();
    assert_eq!(na.qualifying_scale.len(), 30, "a point at every place to the 30th");
    assert_eq!((na.points[0], na.points[29]), (350.0, 10.0));
    let eu = builtin_by_id("builtin-proto-european").unwrap();
    assert_eq!(
        eu.judged.params.min_driver_minutes,
        Some(40),
        "each driver 40 min at least"
    );
}

/// DISC§12: the world championship of 2014–2016, its four classes
/// apart, half a point past the 10th, the 24 h doubled by its factor,
/// and the cars AC ships for it.
#[test]
fn the_2014_2016_world_championship_is_shipped() {
    let r = builtin_by_id("builtin-proto-world_2014_2016").expect("shipped");
    assert_eq!(r.discipline.as_deref(), Some(PROTOTYPES));
    assert_eq!(r.season, None, "a format, named by its variant");
    let classes: Vec<&str> = r.car_classes.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(classes, ["lmp1", "lmp2", "gte_pro", "gte_am"], "fastest first");
    assert!(!r.overall_classification, "each class alone");
    assert_eq!(r.qualifying_points, 1, "a pole point per class");
    assert_eq!(r.reach, crate::ruleset::ScaleReach::RepeatLastFinishers);
    assert_eq!(r.points.last(), Some(&0.5), "half a point past the 10th");
    assert_eq!(r.event(Some("24h")).and_then(|e| e.points_factor), Some(2.0));
    assert!(r.judged.rolling_start, "a rolling start");
    let cars: Vec<&str> = r
        .suggested_cars
        .iter()
        .flat_map(|c| c.ids.iter().map(String::as_str))
        .collect();
    assert!(cars.contains(&"ks_toyota_ts040") && cars.contains(&"ks_corvette_c7r"));
    assert!(
        !cars.contains(&"lotus_evora_gte") && !cars.contains(&"ks_porsche_911_rsr_2017"),
        "a road car and a 2017 car are not of the period"
    );
}

/// DISC§17: seven periods, each sourced; the makes' title, at their best
/// car, everywhere but the Can-Am, a drivers' series; the start of each
/// period, Le Mans's: standing to 1971, rolling from 1972.
#[test]
fn the_sports_prototype_periods_are_shipped() {
    let all: Vec<&Ruleset> = rulesets()
        .iter()
        .filter(|r| r.discipline.as_deref() == Some(SPORT_PROTOTYPES))
        .collect();
    assert_eq!(all.len(), 7, "one per period");
    assert!(
        all.iter().all(|r| !r.sources.is_empty() && r.builtin),
        "built in, sourced"
    );
    let p = |id: &str| builtin_by_id(&format!("builtin-sport-prototypes-{id}")).unwrap();
    for id in [
        "gt_1962_1965",
        "prototypes_1966_1967",
        "prototypes_3l_1968_1969",
        "sport_5l_1970_1971",
        "sport_3l_1972_1975",
        "silhouettes_1976_1981",
    ] {
        let r = p(id);
        assert!(r.team.makes_title, "{id}: the makes' title");
        assert_eq!(r.team.best_per_session, Some(1), "{id}: the best car of a make");
        assert_eq!(
            r.judged.rolling_start,
            id.ends_with("1975") || id.ends_with("1981"),
            "{id}: start"
        );
    }
    let gt = p("gt_1962_1965");
    assert_eq!(gt.event(Some("1000km")).and_then(|e| e.points_factor), Some(1.6));
    assert!(!gt.overall_classification, "the divisions alone");
    assert_eq!(
        p("prototypes_3l_1968_1969")
            .event(Some("500km"))
            .and_then(|e| e.points_factor),
        Some(0.5)
    );
    assert_eq!(p("sport_3l_1972_1975").points[0], 20.0);
    assert!(
        p("sport_3l_1972_1975").suggested_cars.is_empty(),
        "no car: a ruleset all the same"
    );
    let group_7 = p("group_7_1966_1974");
    assert!(
        group_7.team.no_standings && !group_7.team.makes_title,
        "the drivers' title alone"
    );
    assert!(group_7.car_classes.is_empty(), "one class");
    assert!(group_7.judged.rolling_start);
    assert_eq!(group_7.points, [20.0, 15.0, 12.0, 10.0, 8.0, 6.0, 4.0, 3.0, 2.0, 1.0]);
    assert!(
        all.iter().all(|r| r
            .recommended
            .as_ref()
            .is_some_and(|a| crate::recommended::ADVISED_FORMATS.contains(&a.format.as_str()))),
        "every advised weekend is one the season knows"
    );
}

/// DISC§12: a Group C season each from 1982 to 1992, classed overall
/// with its C2 cup apart, and the fuel the sources give.
#[test]
fn every_group_c_season_is_shipped() {
    let years: Vec<u16> = rulesets()
        .iter()
        .filter(|r| r.variant.as_deref() == Some(GROUP_C))
        .filter_map(|r| r.season)
        .collect();
    assert_eq!(years, (1982..=1992).collect::<Vec<_>>(), "one per season, in order");
    let y = |year| builtin_by_id(&format!("builtin-group-c-{year}")).unwrap();
    let s1982 = y(1982);
    assert!(s1982.overall_classification);
    assert_eq!(s1982.retained, Retained::Best { n: 6, of: 8 });
    let c1 = &s1982.fuel[0];
    assert_eq!(
        (c1.per_1000_km, c1.per_24h, c1.max_refuels_per_1000_km),
        (Some(600), Some(2600), Some(5)),
        "the 100 L tank and five refuels"
    );
    assert!(s1982.judged.fuel_allocation);
    assert_eq!(
        y(1985).class_tables.as_deref(),
        Some(&["c2".to_string()][..]),
        "the C2 cup"
    );
    assert!(!y(1990).judged.fuel_allocation, "no fuel formula from 1989");
    assert!(
        y(1986).event(Some("24h")).is_some_and(|e| e.points.is_empty()),
        "a 24 h to run its allocation, at the season's scale"
    );
    assert!(y(1990).events.is_empty(), "no allocation, no event added");
    assert_eq!(y(1990).points, [9.0, 6.0, 4.0, 3.0, 2.0, 1.0]);
    assert_eq!(
        y(1988).event(Some("24h")).unwrap().points[0],
        60.0,
        "the 24 h three times the sprint"
    );
}

/// DISC§12: a season of the world championship carries its year's scale,
/// events and pole, and takes the rest from the world format.
#[test]
fn a_world_championship_season_takes_the_world_format_but_its_scales() {
    let data: ProtoData = serde_json::from_str(PROTOTYPES_DATA).unwrap();
    let world = data.current.iter().find(|f| f.id == WORLD).unwrap().clone();
    let season: WorldSeason = serde_json::from_value(serde_json::json!({
        "year": 2024,
        "points": [25, 18, 15],
        "events": [
            { "id": "6h", "race_minutes": 360, "points": [25, 18, 15] },
            { "id": "24h", "race_minutes": 1440, "points": [50, 36, 30] }
        ],
        "qualifying_points": 1,
        "real": { "calendar": [{ "track": "Spa", "date": "2024-05-11", "race_minutes": 360 }] }
    }))
    .unwrap();
    let r = world_season_ruleset(season, &world, &data);
    assert_eq!(r.id, "builtin-proto-world-2024");
    assert_eq!(r.season, Some(2024), "a season, in the world band");
    assert_eq!(r.variant.as_deref(), Some(WORLD));
    assert_eq!(r.points, [25.0, 18.0, 15.0], "the year's scale");
    let events: Vec<_> = r.events.iter().map(|e| (e.id.as_str(), e.points.len())).collect();
    assert_eq!(
        events,
        [("6h", 3), ("24h", 3)],
        "only the year's events, each with its scale"
    );
    assert_eq!(r.qualifying_points, 1);
    let classes: Vec<_> = r.car_classes.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(classes, ["hypercar", "gt3"], "the world format's classes");
    assert!(!r.overall_classification, "each class classified apart");
    assert_eq!(
        r.crew,
        Some(crate::ruleset::CrewSize { min: 2, max: 3 }),
        "the world format's crews"
    );
    assert_eq!(
        r.real.unwrap().calendar[0].race_minutes,
        Some(360),
        "a round of its own length"
    );
}

/// DISC§12, CHAMP§7: the 2024 world championship is shipped with its eight
/// rounds, each of its own length, an event for each length, and a point
/// for the pole.
#[test]
fn the_2024_world_championship_has_eight_rounds_each_with_the_event_of_its_length() {
    let r = builtin_by_id("builtin-proto-world-2024").expect("2024 is shipped");
    let real = r.real.as_ref().expect("2024 is sourced");
    assert_eq!(real.calendar.len(), 8, "eight rounds");
    let scale_of = |track: &str| {
        let round = real.calendar.iter().find(|c| c.track == track).unwrap();
        let e = r
            .events
            .iter()
            .find(|e| {
                (round.race_minutes.is_some() && e.race_minutes == round.race_minutes)
                    || (round.race_km.is_some() && e.race_km == round.race_km)
            })
            .unwrap_or_else(|| panic!("{track}: no event of its length"));
        (e.id.as_str(), e.points[0])
    };
    assert_eq!(
        scale_of("Lusail International Circuit"),
        ("1812km", 38.0),
        "Qatar, 1812 km"
    );
    assert_eq!(scale_of("Circuit de la Sarthe"), ("24h", 50.0), "Le Mans, 24 h");
    assert_eq!(scale_of("Bahrain International Circuit"), ("8h", 38.0), "Bahrain, 8 h");
    assert_eq!(scale_of("Circuit de Spa-Francorchamps"), ("6h", 25.0), "Spa, 6 h");
    assert_eq!(r.qualifying_points, 1, "a point for the pole");
    assert_eq!(rulesets().iter().filter(|x| x.id == r.id).count(), 1, "shipped once");
}

/// DISC§12, DISC§4.5: every shipped season of the world championship
/// scores each event it ran at a scale of its own; the world format
/// stays shipped beside them.
#[test]
fn every_world_championship_season_scores_each_of_its_events() {
    let all = rulesets();
    assert!(
        builtin_by_id("builtin-proto-world").is_some(),
        "the format seasons use stays"
    );
    for r in all
        .iter()
        .filter(|r| r.variant.as_deref() == Some(WORLD) && r.season.is_some())
    {
        assert!(r.season.unwrap() >= 2024, "{}: from 2024", r.id);
        assert!(!r.events.is_empty(), "{}: its events", r.id);
        for e in &r.events {
            assert!(!e.points.is_empty(), "{}: {} has no scale", r.id, e.id);
            assert!(
                e.race_minutes.is_some() != e.race_km.is_some(),
                "{}: {} is a time or a distance",
                r.id,
                e.id
            );
        }
    }
}

/// DISC§12: the 2024 world championship's full-season entries.
#[test]
fn the_2024_real_field_is_18_hypercar_and_18_lmgt3() {
    let field = builtin_by_id("builtin-proto-world-2024")
        .unwrap()
        .real
        .and_then(|r| r.field)
        .expect("2024 field");
    let shape = |id: &str| {
        let c = &field.classes[id];
        let alone: u32 = c.others.values().sum();
        (c.teams, c.cars_per_team, alone, c.teams * c.cars_per_team + alone)
    };
    assert_eq!(shape("hypercar"), (7, 2, 4, 18), "seven pairs and four alone");
    assert_eq!(shape("gt3"), (6, 2, 6, 18), "six pairs and six alone");
    let world = builtin_by_id("builtin-proto-world-2024").unwrap();
    let named: Vec<_> = world.car_classes.iter().map(|c| c.name.as_deref()).collect();
    assert_eq!(named, [Some("Hypercar"), Some("LMGT3")], "as the recap calls them");
    let of_pairs = |id: &str| field.classes[id].category.as_deref();
    assert_eq!(
        (of_pairs("hypercar"), of_pairs("gt3")),
        (Some("platinum"), Some("bronze"))
    );
}

/// DISC§12: the 1989 world sports-prototype championship, 480 km races.
#[test]
fn the_1989_group_c_season_is_eight_races_of_480_km_from_suzuka_to_mexico() {
    let real = builtin_by_id("builtin-group-c-1989").unwrap().real.expect("1989");
    assert_eq!(real.calendar.len(), 8);
    assert!(
        real.calendar
            .iter()
            .all(|r| r.race_km.is_none() && r.race_minutes.is_none()),
        "every round takes the weekend's distance"
    );
    let race = real
        .weekend
        .iter()
        .find(|s| s.kind == crate::format::SessionKind::Race)
        .unwrap();
    assert_eq!(race.km, Some((480, 480)));
    let round = |i: usize| (real.calendar[i].track.as_str(), real.calendar[i].date.as_str());
    assert_eq!(round(0), ("Suzuka", "1989-04-09"));
    assert_eq!(round(7), ("Autódromo Hermanos Rodríguez", "1989-10-29"));
}

#[test]
fn the_1989_real_field_is_24_c1_and_11_c2() {
    let field = builtin_by_id("builtin-group-c-1989")
        .unwrap()
        .real
        .and_then(|r| r.field)
        .expect("1989 field");
    let shape = |id: &str| {
        let c = &field.classes[id];
        let alone: u32 = c.others.values().sum();
        (c.teams, alone, c.teams * c.cars_per_team + alone)
    };
    assert_eq!(shape("c1"), (5, 14, 24), "five pairs and fourteen alone");
    assert_eq!(shape("c2"), (1, 9, 11), "one pair and nine alone");
    assert!(field.classes.values().all(|c| c.cars_per_team == 2), "teams are pairs");
}
