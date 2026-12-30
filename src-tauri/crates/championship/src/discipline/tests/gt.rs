//! The shipped GT formats and seasons (DISC§11).

use super::*;

/// DISC§11: the two GT formats, their classes and categories, and the
/// rules each event of the endurance season sets apart — judged at the
/// share of the race the player runs.
#[test]
fn the_gt_formats_are_shipped_with_their_events() {
    let g = |v: &str| builtin_by_id(&format!("builtin-gt-{v}")).unwrap();
    let sprint = g("sprint");
    assert_eq!(sprint.points[0], 16.5, "half points kept");
    assert_eq!(sprint.crew.map(|c| (c.min, c.max)), Some((2, 2)));
    assert_eq!(sprint.categories.len(), 4, "Pro to Bronze");
    assert_eq!(sprint.car_classes[0].id, "gt3");
    assert_eq!(sprint.judged.params.stop_min_category.as_deref(), Some("bronze"));
    let endurance = g("endurance");
    assert!(endurance.qualifying_by_driver, "one qualifying per driver");
    assert_eq!(
        endurance.recommended.as_ref().unwrap().grid(),
        crate::grid::GridRule::AverageOfQualifying
    );
    let h24 = endurance.judged_for(Some("24h"));
    assert_eq!(h24.params.stop_from_minute, Some(660), "the 24 h window");
    assert_eq!(h24.params.max_stint_minutes, Some(60), "its own stint");
    assert!(
        !endurance.judged_for(Some("6h")).mandatory_stop,
        "the 6 h has no stop of its own"
    );
    assert_eq!(
        endurance.judged_for(None).params.stop_count,
        Some(2),
        "outside its events, as a 3 h"
    );
    assert_eq!(endurance.reference_minutes(Some("24h")), Some(1440));
    assert_eq!(endurance.reference_minutes(None), Some(180), "the advised race");
    let mut s = crate::stewarding::sanctions(&h24, None);
    s.fit(60.0 / 1440.0);
    let stop = s.mandatory_stop.unwrap();
    assert_eq!(
        (stop.from_ms, stop.to_ms),
        (1_650_000, 3_300_000),
        "minutes 27.5 to 55 of an hour"
    );
    assert_eq!(stop.min_ms, 300_000, "a time in the pit lane does not shrink");
    assert_eq!(
        s.driving.unwrap().max_stint_ms,
        Some(150_000),
        "60 min of 24 h is 2.5 min of 1 h"
    );
    assert!(
        rulesets()
            .iter()
            .filter(|r| r.discipline.as_deref() == Some(GT))
            .all(|r| crate::recommended::ADVISED_FORMATS.contains(&r.recommended.as_ref().unwrap().format.as_str())),
        "every advised weekend is one the season knows"
    );
}

/// DISC§11: the 2003 season — ten rounds, its scale with half points on
/// the way at Spa, the length of each round and the field of each class.
#[test]
fn the_gt_world_season_of_2003_is_shipped_as_it_ran() {
    let r = builtin_by_id("builtin-gt-world-2003").unwrap();
    assert_eq!(r.season, Some(2003));
    assert_eq!(r.points, [10.0, 8.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0]);
    assert_eq!((r.pole_points, r.qualifying_points), (0, 0), "nothing for pole");
    assert!(!r.overall_classification, "each class has its title, no overall");
    let spa = r.event(Some("24h")).unwrap();
    let shares: Vec<f64> = spa.intermediate.iter().map(|i| i.at_share).collect();
    assert_eq!(shares, [0.25, 0.5], "after 6 and 12 hours");
    let half: Vec<f64> = r.points.iter().map(|p| p / 2.0).collect();
    assert!(spa.intermediate.iter().all(|i| i.points == half), "half points");

    let real = r.real.as_ref().unwrap();
    let lengths: Vec<(Option<u32>, Option<u32>)> = real.calendar.iter().map(|c| (c.race_km, c.race_minutes)).collect();
    let mut expected = [(Some(500), None); 10];
    expected[5] = (None, Some(1440));
    assert_eq!(lengths, expected, "500 km, but the 24 h of Spa");

    let field = real.field.as_ref().unwrap();
    let cars = |class: &str| {
        let c = &field.classes[class];
        c.teams * c.cars_per_team + c.others.values().sum::<u32>()
    };
    assert_eq!((cars("gt1"), cars("gt2")), (18, 19), "Barcelona's entry list");
}

/// The cars of each class of a shipped multiclass field: its teams' and
/// the ones alone.
fn class_cars(r: &Ruleset) -> Vec<(String, u32)> {
    let field = r.real.as_ref().unwrap().field.as_ref().unwrap();
    field
        .classes
        .iter()
        .map(|(id, c)| (id.clone(), c.teams * c.cars_per_team + c.others.values().sum::<u32>()))
        .collect()
}

/// DISC§11.4: the 1997 season — eleven rounds timed in hours but Suzuka,
/// six places scored in each class, the cars entered in half the rounds.
#[test]
fn the_gt_world_season_of_1997_is_shipped_as_it_ran() {
    let r = builtin_by_id("builtin-gt-world-1997").unwrap();
    assert_eq!((r.season, r.variant.as_deref()), (Some(1997), Some("gt_world_gt1")));
    let classes: Vec<&str> = r.car_classes.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(classes, ["gt1", "gt2"], "GT1 and GT2");
    assert!(!r.overall_classification, "each class has its title, no overall");
    assert_eq!(r.points, [10.0, 6.0, 4.0, 3.0, 2.0, 1.0], "the first six");
    assert_eq!((r.pole_points, r.qualifying_points), (0, 0), "nothing for pole");
    assert_eq!(r.team.best_per_session, None, "every car of a team scores");
    let crew = r.crew.as_ref().unwrap();
    assert_eq!((crew.min, crew.max), (2, 3), "two or three drivers");

    let real = r.real.as_ref().unwrap();
    let race = real.weekend.iter().find(|s| s.kind.is_race()).unwrap();
    assert_eq!(race.minutes, Some(240), "four hours, the round's default");
    let own: Vec<(&str, Option<u32>, Option<u32>)> = real
        .calendar
        .iter()
        .filter(|c| c.race_km.is_some() || c.race_minutes.is_some())
        .map(|c| (c.track.as_str(), c.race_minutes, c.race_km))
        .collect();
    assert_eq!(
        own,
        [
            ("Helsinki Thunder", Some(180), None),
            ("Suzuka Circuit", None, Some(1000)),
            ("Sebring International Raceway", Some(180), None),
            ("Laguna Seca Raceway", Some(180), None),
        ],
        "three hours at three rounds, the Suzuka 1000 km"
    );
    assert_eq!(real.calendar.len(), 11, "eleven rounds");
    assert_eq!(
        class_cars(&r),
        [("gt1".to_string(), 24), ("gt2".to_string(), 18)],
        "the cars entered in at least six rounds"
    );
}

/// DISC§11.4: the 1998 season as its regulations ran it — 500 km but
/// Suzuka, two cars a team, a thin GT1 field left thin.
#[test]
fn the_gt_world_season_of_1998_is_shipped_as_it_ran() {
    let r = builtin_by_id("builtin-gt-world-1998").unwrap();
    assert_eq!((r.season, r.variant.as_deref()), (Some(1998), Some("gt_world_gt1")));
    let classes: Vec<&str> = r.car_classes.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(classes, ["gt1", "gt2"], "GT1 and GT2");
    assert!(!r.overall_classification, "each class has its title, no overall");
    assert_eq!(r.points, [10.0, 6.0, 4.0, 3.0, 2.0, 1.0], "art. 14");
    assert_eq!((r.pole_points, r.qualifying_points), (0, 0), "nothing for pole");
    assert_eq!(r.team.best_per_session, Some(2), "two cars a team, art. 13 b");
    let crew = r.crew.as_ref().unwrap();
    assert_eq!((crew.min, crew.max), (2, 3), "art. 46 and 48");
    assert!(r.judged.rolling_start, "art. 129");
    assert_eq!(r.recommended.as_ref().unwrap().grid, "best_of_two_qualifying");

    let real = r.real.as_ref().unwrap();
    let kinds: Vec<_> = real.weekend.iter().map(|s| (s.kind, s.minutes, s.km)).collect();
    assert_eq!(
        kinds,
        [
            (crate::format::SessionKind::Practice, Some(60), None),
            (crate::format::SessionKind::Practice, Some(60), None),
            (crate::format::SessionKind::Practice, Some(60), None),
            (crate::format::SessionKind::Qualifying, Some(45), None),
            (crate::format::SessionKind::Qualifying, Some(45), None),
            (crate::format::SessionKind::Race, None, Some((500, 500))),
        ],
        "three practices, two qualifyings, 500 km"
    );
    let own: Vec<(&str, Option<u32>)> = real
        .calendar
        .iter()
        .filter(|c| c.race_km.is_some() || c.race_minutes.is_some())
        .map(|c| (c.track.as_str(), c.race_km))
        .collect();
    assert_eq!(own, [("Suzuka Circuit", Some(1000))], "the Suzuka 1000 km alone");
    assert_eq!(real.calendar.len(), 10, "ten rounds");
    assert_eq!(
        class_cars(&r),
        [("gt1".to_string(), 10), ("gt2".to_string(), 16)],
        "the cars entered in at least five rounds"
    );
}

// DISC§11.4: two seasons with a title each, their lengths, scales and fields.
#[test]
fn the_gt_europe_seasons_of_2016_are_shipped_as_they_ran() {
    let total = |r: &Ruleset| {
        let c = &r.real.as_ref().unwrap().field.as_ref().unwrap().classes["gt3"];
        c.teams * c.cars_per_team + c.others.values().sum::<u32>()
    };

    let sprint = builtin_by_id("builtin-gt-europe-sprint-2016").unwrap();
    assert_eq!(sprint.real.as_ref().unwrap().calendar.len(), 5, "five sprint rounds");
    assert_eq!(
        sprint.points_by_race[0],
        [8.0, 6.0, 4.0, 3.0, 2.0, 1.0],
        "qualifying race"
    );
    assert_eq!(sprint.points_by_race[1], sprint.points, "main race");
    assert_eq!(
        (sprint.pole_points, sprint.qualifying_points),
        (1, 0),
        "one pole point a round"
    );
    assert_eq!(sprint.recommended.as_ref().unwrap().format, "touring_two_races");
    assert_eq!(
        crate::format::Template::TouringTwoRaces.sessions()[3].grid,
        Some(crate::grid::GridRule::PreviousRaceOrder),
        "the main race starts on the qualifying race's finish"
    );
    assert_eq!(total(&sprint), 39, "Misano's entry list");
    // Unset, the judge would take 60 s, a figure no source gives.
    assert_eq!(sprint.judged.params.stop_min_seconds, Some(0), "no minimum stop time");

    let endurance = builtin_by_id("builtin-gt-europe-endurance-2016").unwrap();
    let calendar = &endurance.real.as_ref().unwrap().calendar;
    let events: Vec<&str> = calendar
        .iter()
        .map(|round| {
            let event = endurance.events.iter().find(|e| {
                (e.race_minutes.is_some() && e.race_minutes == round.race_minutes)
                    || (e.race_km.is_some() && e.race_km == round.race_km)
            });
            event.map(|e| e.id.as_str()).unwrap_or("none")
        })
        .collect();
    assert_eq!(events, ["3h", "3h", "1000km", "24h", "3h"], "each round has its event");
    assert_eq!(endurance.event(Some("1000km")).unwrap().points[0], 33.0);
    let spa = endurance.event(Some("24h")).unwrap();
    assert_eq!(
        spa.intermediate[0].points,
        [12.0, 9.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0]
    );
    assert_eq!(spa.intermediate.len(), 2, "after 6 and 12 hours");
    assert_eq!(total(&endurance), 57, "Monza's entry list");
    for r in [&sprint, &endurance] {
        assert!(r.overall_classification, "each season has its own title");
    }
}

// DISC§11.4: at Spa one technical stop of 5 minutes before the 22nd hour.
#[test]
fn the_2016_24_hours_of_spa_has_its_technical_stop() {
    let r = builtin_by_id("builtin-gt-europe-endurance-2016").unwrap();
    let spa = r.judged_for(Some("24h"));
    let p = &spa.params;
    assert!(spa.mandatory_stop, "judged at Spa");
    assert_eq!(
        (p.stop_count, p.stop_min_seconds),
        (Some(1), Some(300)),
        "once, 5 minutes"
    );
    assert_eq!(
        (p.stop_from_minute, p.stop_to_minute),
        (Some(0), Some(22 * 60)),
        "before the 22nd hour"
    );
    assert_eq!(p.stop_driver_change, Some(false), "for the brakes, not the driver");
    assert!(!r.judged_for(Some("3h")).mandatory_stop, "none sourced elsewhere");
}
