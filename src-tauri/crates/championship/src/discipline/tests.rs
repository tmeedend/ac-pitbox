//! Each discipline's seasons in its own file; here, what holds for several.

use super::*;
use crate::ruleset::{builtin_by_id, Half};

mod american;
mod grand_prix;
mod gt;
mod prototypes;
mod touring;

/// CHAMP§14.1bis: a past period of no single season carries its years,
/// a season and a format of today none.
#[test]
fn a_past_period_carries_its_years_and_a_season_none() {
    let all = rulesets();
    let years = |id: &str| all.iter().find(|r| r.id.ends_with(id)).map(|r| r.years);
    assert_eq!(
        years("proto-world_2014_2016"),
        Some(Some([2014, 2016])),
        "a period of the world championship"
    );
    assert_eq!(
        years("stock-car-y2004_2006"),
        Some(Some([2004, 2006])),
        "a stock car period"
    );
    assert_eq!(
        years("formula-f2_2006"),
        Some(Some([2006, 2011])),
        "a historic Formula 2"
    );
    assert_eq!(years("formula-f2"), Some(None), "the Formula 2 of today");
    assert!(
        all.iter().filter(|r| r.season.is_some()).all(|r| r.years.is_none()),
        "a season is dated by its year alone"
    );
    assert!(
        all.iter().filter_map(|r| r.years).all(|[a, b]| a <= b),
        "years in order"
    );
}

/// DISC§10: the five cup formats, each with its own sources and the
/// rules that set it apart.
#[test]
fn the_cup_formats_are_shipped_with_their_rules() {
    let cups: Vec<&Ruleset> = rulesets()
        .iter()
        .filter(|r| r.discipline.as_deref() == Some(ONE_MAKE_CUP))
        .collect();
    assert_eq!(cups.len(), 5, "one per format");
    assert!(
        cups.iter().all(|r| !r.sources.is_empty() && r.season.is_none()),
        "sourced, no season"
    );
    let c = |v: &str| builtin_by_id(&format!("builtin-cup-{v}")).unwrap();
    assert_eq!(
        c("drawn_reverse_grid").points_by_race[0][0],
        12.0,
        "race 1 of a double header"
    );
    assert_eq!(c("drawn_reverse_grid").round_fastest_lap_points, 1);
    assert_eq!(c("points_for_all").most_laps_led_points, 10);
    assert!(c("mandatory_stop").judged.mandatory_stop);
    assert_eq!(
        c("mandatory_stop").car_families,
        ["cup", "gt"],
        "the shipped Huracán ST is a GT"
    );
    assert!(
        cups.iter().all(|r| r
            .recommended
            .as_ref()
            .is_some_and(|a| { crate::recommended::ADVISED_FORMATS.contains(&a.format.as_str()) })),
        "every advised weekend is one the season knows"
    );
}

/// The facts that set the eras apart (DISC§9.1), read back from the data.
#[test]
fn the_seasons_carry_their_rules() {
    let s = |y: u16| builtin_by_id(&format!("builtin-gp-{y}")).unwrap();
    assert_eq!(s(1955).fastest_lap_points, 1, "fastest lap scores in the fifties");
    assert!(s(1955).team.no_standings, "no constructors' title before 1958");
    assert_eq!(s(1970).team.best_per_session, Some(1), "best car only until 1978");
    assert_eq!(s(1979).team.best_per_session, None, "every car from 1979");
    assert_eq!(s(2014).last_round_factor, 2.0, "double points at the last race");
    assert_eq!(s(2021).sprint_points, [3.0, 2.0, 1.0]);
    assert_eq!(s(2020).fastest_lap_within, Some(10), "fastest lap within the ten");
    assert_eq!(s(2025).fastest_lap_points, 0, "no fastest lap point from 2025");
    assert!(s(1984).judged.refuelling_banned && !s(1994).judged.refuelling_banned);
    assert!(s(2011).judged.drs_one_second && !s(2026).judged.drs_one_second);
    let virtual_first = |r: &Ruleset| {
        crate::stewarding::sanctions(&r.judged, r.season)
            .safety_car
            .is_some_and(|c| c.virtual_first)
    };
    for y in 1993..=2027 {
        assert_eq!(virtual_first(&s(y)), y >= 2015, "{y}: the virtual safety car from 2015");
    }
    assert_eq!(
        s(1990).recommended.as_ref().unwrap().grid,
        "best_of_two_qualifying",
        "two qualifying sessions until 1995"
    );
    assert_eq!(s(2027).retained, Retained::All, "a season of unknown length keeps all");
}

/// DISC§6.4: a short incident brings the virtual safety car in the second and
/// third tiers whose regulations have one, a full course yellow at 80 km/h in
/// endurance and in the GT of today; none where no source gives it.
#[test]
fn the_virtual_safety_car_and_the_full_course_yellow_where_sourced() {
    let first = |id: &str| {
        let r = builtin_by_id(id).unwrap_or_else(|| panic!("{id}"));
        let car = crate::stewarding::sanctions(&r.judged, r.season).safety_car;
        car.filter(|c| c.virtual_first).map(|c| c.virtual_kmh)
    };
    for id in ["f2", "f3", "f2_2015", "f2_2017", "f3_2016", "f3_2021"] {
        assert_eq!(first(&format!("builtin-formula-{id}")), Some(None), "{id}: at a pace");
    }
    for id in ["f2_2006", "f2_2012", "regional", "f4"] {
        assert_eq!(first(&format!("builtin-formula-{id}")), None, "{id}: none");
    }
    for id in [
        "builtin-proto-world",
        "builtin-proto-world-2024",
        "builtin-proto-world_2014_2016",
        "builtin-proto-european",
        "builtin-gt-sprint",
        "builtin-gt-endurance",
    ] {
        assert_eq!(first(id), Some(Some(80)), "{id}: at 80 km/h");
    }
    for id in [
        "builtin-proto-north_american",
        "builtin-gt-europe-sprint-2016",
        "builtin-gt-europe-endurance-2016",
    ] {
        assert_eq!(first(id), None, "{id}: no speed sourced");
    }
}

/// DISC§6.4: the pit entry closed under the full course yellow in endurance
/// from 2023; open before, and in GT.
#[test]
fn the_pits_close_under_the_full_course_yellow_where_sourced() {
    let closed: Vec<String> = rulesets()
        .iter()
        .filter(|r| {
            crate::stewarding::sanctions(&r.judged, r.season)
                .safety_car
                .is_some_and(|c| c.virtual_pits_closed)
        })
        .map(|r| r.id.clone())
        .collect();
    assert_eq!(
        closed,
        [
            "builtin-proto-world",
            "builtin-proto-european",
            "builtin-proto-world-2024"
        ],
        "today's endurance and 2024; neither 2014-2016 nor GT"
    );
}

/// DISC§6.4: the safety car where the series had one, with its variant:
/// Grand Prix from 1993, endurance, American open-wheel, stock car; none
/// before, nor in karting; never both judged and listed as not judged.
#[test]
fn each_series_runs_its_own_safety_car() {
    use crate::stewarding::Lapped::{LuckyDog, Stay, Unlap};
    let id = |id: &str| builtin_by_id(id).unwrap_or_else(|| panic!("{id}"));
    let variant = |id_: &str| {
        let r = id(id_);
        let s = crate::stewarding::sanctions(&r.judged, r.season).safety_car;
        s.map(|s| (s.pits_closed, s.lapped))
    };
    assert_eq!(variant("builtin-gp-1992"), None, "none before 1993");
    assert_eq!(variant("builtin-gp-1993"), Some((false, Stay)));
    assert_eq!(
        variant("builtin-gp-2007"),
        Some((true, Unlap)),
        "pits closed in 2007–2008"
    );
    assert_eq!(
        variant("builtin-gp-2010"),
        Some((false, Stay)),
        "no unlapping in 2010–2011"
    );
    assert_eq!(variant("builtin-gp-2026"), Some((false, Unlap)));
    assert_eq!(variant("builtin-stock-car-y1975_2003"), Some((true, Stay)));
    assert_eq!(variant("builtin-stock-car-y2017_2025"), Some((true, LuckyDog)));
    assert_eq!(variant("builtin-american-indycar"), Some((true, Stay)));
    assert!(variant("builtin-group-c-1990").is_none(), "Group C: none");
    for r in rulesets() {
        assert!(
            !(r.judged.safety_car && r.unjudged.iter().any(|u| u == "safety_car")),
            "{}: judged and not judged",
            r.id
        );
        assert!(
            !(r.judged.params.virtual_safety_car == Some(true) && r.unjudged.iter().any(|u| u == "virtual_safety_car")),
            "{}: the virtual one judged and not judged",
            r.id
        );
        if r.id.starts_with("builtin-karting") || r.id.starts_with("builtin-sport-prototypes") {
            assert!(!r.judged.safety_car, "{}: none", r.id);
        }
    }
}

/// DISC§6.6: an FIA series with no sanctions sourced of its own sanctions by
/// the Grand Prix's period of its year, every value starred; a ruleset
/// with a period of its own, and a series that is not the FIA's, keep theirs.
#[test]
fn a_series_with_no_sanctions_of_its_own_takes_the_grand_prixs_period_starred() {
    use crate::stewarding::{Cell, JumpStart};
    let of = |d: &'static str| rulesets().iter().filter(move |r| r.discipline.as_deref() == Some(d));
    let early = of(SPORT_PROTOTYPES)
        .next()
        .expect("a historic sports prototype")
        .judged
        .period;
    let early = early.expect("a period by default");
    assert_eq!(
        early.jump_start,
        Some(JumpStart::MinuteAdded),
        "a minute added before 1991, as the Grand Prix"
    );
    assert!(
        early.unsourced.has(Cell::JumpStart) && early.unsourced.has(Cell::PitLane),
        "starred"
    );
    assert!(
        !early.unsourced.has(Cell::Neutralised),
        "the safety car or flags are the ruleset's, sourced"
    );
    let sprint = of(GT).find(|r| r.season == Some(2016)).expect("GT 2016");
    assert!(
        sprint.judged.period.is_some_and(|p| p.track_limits_counted),
        "2016: the Grand Prix counts excursions"
    );
    let world = builtin_by_id("builtin-gt-world-1997")
        .expect("GT 1997")
        .judged
        .period
        .unwrap();
    assert_eq!(world.jump_start, Some(JumpStart::StopAndGo), "its own period is kept");
    assert!(
        of(KARTING).all(|r| r.judged.period.is_none()),
        "karting is not the FIA's: no period"
    );
}

/// CHAMP§7: every shipped real calendar is dated `YYYY-MM-DD`, in order.
#[test]
fn every_shipped_real_calendar_is_dated_in_order() {
    for r in rulesets() {
        let Some(real) = &r.real else { continue };
        let dates: Vec<_> = real
            .calendar
            .iter()
            .map(|c| {
                assert_eq!(c.date.len(), 10, "{}: {} is not YYYY-MM-DD", r.id, c.date);
                chrono::NaiveDate::parse_from_str(&c.date, "%Y-%m-%d")
                    .unwrap_or_else(|_| panic!("{}: {} is not a date", r.id, c.date))
            })
            .collect();
        assert!(dates.windows(2).all(|w| w[0] <= w[1]), "{}: dates out of order", r.id);
    }
}

/// DISC§14: the four current Formula tiers and the seven historic periods,
/// neutral names, sourced, with their bonuses race by race.
#[test]
fn the_formula_formats_are_shipped() {
    let all: Vec<&Ruleset> = rulesets()
        .iter()
        .filter(|r| r.discipline.as_deref() == Some(FORMULA))
        .collect();
    let ids: Vec<&str> = all.iter().filter_map(|r| r.variant.as_deref()).collect();
    assert_eq!(
        ids,
        ["f2", "f3", "regional", "f4", "f2_2005", "f2_2006", "f2_2012", "f2_2015", "f2_2017", "f3_2016", "f3_2021"],
        "four tiers, then one per period"
    );
    assert!(
        all.iter().all(|r| !r.sources.is_empty() && r.season.is_none()),
        "sourced, no season"
    );
    assert!(
        all.iter().all(|r| r
            .recommended
            .as_ref()
            .is_some_and(|a| crate::recommended::ADVISED_FORMATS.contains(&a.format.as_str()))),
        "every advised weekend is one the app knows"
    );
    let f = |v: &str| builtin_by_id(&format!("builtin-formula-{v}")).unwrap();
    assert_eq!(f("f2").race_bonuses[1].pole, 2, "the pole scores in the feature race");
    assert_eq!(f("f2").sprint_points[0], 10.0);
    assert!(f("f2").judged.two_dry_compounds);
    assert_eq!(f("f2_2006").fastest_lap_min_laps_percent, Some(90));
    assert!(f("f2_2005").judged.mandatory_stop);
    assert_eq!(f("f3_2021").race_bonuses.len(), 3, "three races");
    assert_eq!(f("regional").categories.len(), 2, "rookies apart");
    assert!(f("f2").categories.is_empty());
    let cars = |v: &str| f(v).suggested_cars.into_iter().flat_map(|c| c.ids).collect::<Vec<_>>();
    assert_eq!(cars("f4"), ["rss_formula_rss_4_2024", "tatuusfa1"]);
    assert!(cars("regional").is_empty(), "no car of that tier yet");
}

/// CHAMP§7: a field without classes reads as before.
#[test]
fn a_field_without_classes_reads_as_before() {
    let f: crate::ruleset::RealField =
        serde_json::from_str(r#"{ "teams": 6, "cars_per_team": 2, "others": { "independent": 5 } }"#).unwrap();
    assert_eq!((f.teams, f.cars_per_team, f.others["independent"]), (6, 2, 5));
    assert!(f.classes.is_empty());
    assert_eq!(f.check(&[], &[]), Ok(()));
}

/// CHAMP§7: a per-class field names its ruleset's classes, or the data
/// does not load.
#[test]
fn a_class_the_ruleset_lacks_is_refused_at_load() {
    let mut world = builtin_by_id("builtin-proto-world").unwrap();
    let field = |classes: &str| -> crate::ruleset::RealSeason {
        serde_json::from_str(&format!(r#"{{ "field": {{ "classes": {classes} }} }}"#)).unwrap()
    };
    world.real = Some(field(
        r#"{ "hypercar": { "teams": 8, "cars_per_team": 2 }, "gt3": { "teams": 9, "cars_per_team": 2 } }"#,
    ));
    assert_eq!(checked(vec![world.clone()]).len(), 1, "two known classes load");
    world.real = Some(field(r#"{ "lmgt3": { "teams": 9, "cars_per_team": 2 } }"#));
    let refused = std::panic::catch_unwind(|| checked(vec![world.clone()]));
    assert!(refused.is_err(), "lmgt3 is not the id of a class");
    world.real = Some(field(
        r#"{ "gt3": { "teams": 9, "cars_per_team": 2, "others": { "pro": 1 } } }"#,
    ));
    let f = world.real.clone().unwrap().field.unwrap();
    assert_eq!(
        f.check(&world.car_classes, &world.categories),
        Err("class gt3: unknown driver category pro".into())
    );
    let f = field(r#"{ "gt3": { "teams": 1, "cars_per_team": 2, "category": "bronz" } }"#)
        .field
        .unwrap();
    assert_eq!(
        f.check(&world.car_classes, &world.categories),
        Err("class gt3: unknown driver category bronz".into())
    );
}

/// DISC§6.3: every ruleset says how its races start, as its series does:
/// rolling for endurance, prototypes, GT, the American series and two
/// cups; standing for Grand Prix, the feeder series, touring in Europe.
#[test]
fn every_ruleset_starts_as_its_series() {
    let rolling = |r: &Ruleset| r.judged.rolling_start;
    let of = |d: &'static str| rulesets().iter().filter(move |r| r.discipline.as_deref() == Some(d));
    for d in [GT, PROTOTYPES, AMERICAN_OPENWHEEL, STOCK_CAR] {
        assert!(of(d).all(rolling), "{d}: rolling");
    }
    for d in [GRAND_PRIX, FORMULA] {
        assert!(!of(d).any(rolling), "{d}: standing");
    }
    assert!(
        of(TOURING).all(|r| rolling(r) == (r.variant.as_deref() == Some("ta2"))),
        "only the TA2 rolls"
    );
    let cup = |v: &str| rolling(&builtin_by_id(&format!("builtin-cup-{v}")).unwrap());
    assert!(
        cup("points_for_all") && cup("mandatory_stop"),
        "the cups that score every place, and with a mandatory stop"
    );
    assert!(!cup("support_race") && !cup("double_sprint") && !cup("drawn_reverse_grid"));
    assert!(
        rulesets()
            .iter()
            .all(|r| !r.unjudged.iter().any(|u| u == "rolling_start")),
        "no shipped ruleset starts standing in place of a rolling start any more"
    );
}

/// DISC§1: the AI connector offers every discipline a shipped ruleset has.
#[test]
fn every_shipped_discipline_is_offered() {
    for r in rulesets() {
        let d = r.discipline.as_deref().unwrap_or_default();
        assert!(ALL.contains(&d), "{}: discipline {d} missing from ALL", r.id);
    }
}

/// CHAMP§7: a dated season takes the whole of the ruleset it inherits —
/// scale, stages, final phase, years aside — and carries its own real
/// season, and the events of its year when it has some.
#[test]
fn a_dated_season_inherits_its_period_and_carries_what_its_year_changed() {
    let base = builtin_by_id("builtin-stock-car-y2017_2025").unwrap();
    let season: DatedSeason = serde_json::from_value(serde_json::json!({
        "year": 2021, "inherits": "y2017_2025", "id": "2021", "name": "Stock car — 2021",
        "sources": ["https://example.test/2021"],
        "events": [{ "id": "long", "race_km": 960 }],
        "real": { "calendar": [{ "track": "Somewhere", "date": "2021-02-14" }] }
    }))
    .unwrap();
    let r = dated_ruleset(&season, &base, "stock-car");
    assert_eq!(
        (r.id.as_str(), r.season, r.years),
        ("builtin-stock-car-2021", Some(2021), None)
    );
    assert_eq!(r.variant, base.variant, "filed under the period's band");
    assert_eq!(
        (&r.points, &r.stages, &r.playoffs, &r.recommended),
        (&base.points, &base.stages, &base.playoffs, &base.recommended),
        "scale, stages, final phase, advice"
    );
    assert_eq!(r.events.len(), 1, "the year's events replace the period's");
    assert!(r.sources.len() == base.sources.len() + 1 && r.sources.contains(&"https://example.test/2021".to_string()));
    assert_eq!(r.real.unwrap().calendar.len(), 1);
    let kept: DatedSeason = serde_json::from_value(serde_json::json!({
        "year": 2021, "inherits": "y2017_2025", "id": "2021", "name": "n", "real": {}
    }))
    .unwrap();
    assert_eq!(
        dated_ruleset(&kept, &base, "stock-car").events,
        base.events,
        "no events of its own: the period's"
    );
}

/// DISC§18: international karting in two rulesets, the direct-drive
/// categories on a rolling start and the gearbox one on a standing
/// start, and the one-make format; each advises its weekend and scores
/// its heats on a scale of their own.
#[test]
fn the_karting_rulesets_are_shipped() {
    let karting: Vec<&Ruleset> = rulesets()
        .iter()
        .filter(|r| r.discipline.as_deref() == Some(KARTING))
        .collect();
    let ids: Vec<&str> = karting.iter().filter_map(|r| r.variant.as_deref()).collect();
    assert_eq!(ids, ["international_ok", "international_kz", "monotype"]);
    let p = |id: &str| builtin_by_id(&format!("builtin-karting-{id}")).unwrap();
    assert!(p("international_ok").judged.rolling_start, "OK and Junior: rolling");
    assert!(!p("international_kz").judged.rolling_start, "KZ: standing");
    assert!(p("monotype").judged.rolling_start, "one-make: rolling");
    for r in &karting {
        let heats = r.heats.as_ref().expect("a heat scale");
        assert!(!heats.heat.is_empty() && !heats.classification.is_empty(), "{}", r.id);
        assert_eq!(r.car_families, ["kart"], "{}", r.id);
    }
    let ok = p("international_ok");
    assert_eq!(ok.points[..3], [50.0, 44.0, 38.0], "the final");
    assert_eq!(ok.heats.as_ref().unwrap().super_heat.len(), 36, "the super heats count");
    assert_eq!(
        ok.recommended.as_ref().unwrap().template(),
        crate::format::Template::KartingInternational
    );
    let one_make = p("monotype");
    assert!(one_make.heats.as_ref().unwrap().fewest_first, "penalty points");
    assert_eq!(
        one_make.recommended.as_ref().unwrap().template(),
        crate::format::Template::KartingMonotype
    );
}
