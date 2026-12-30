use super::*;
use crate::ruleset::{builtin_by_id, Half};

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

/// DISC§9: every season from 1950 to 2027, one ruleset each, in order.
#[test]
fn every_grand_prix_season_is_shipped() {
    let years: Vec<u16> = rulesets()
        .iter()
        .filter(|r| r.discipline.as_deref() == Some(GRAND_PRIX))
        .filter_map(|r| r.season)
        .collect();
    assert_eq!(years.first(), Some(&1950));
    assert_eq!(years.last(), Some(&2027));
    assert_eq!(years.len(), 78, "one per season, none missing");
    assert!(years.windows(2).all(|w| w[1] == w[0] + 1), "consecutive seasons");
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
        if r.id.starts_with("builtin-karting") || r.id.starts_with("builtin-sport-prototypes") {
            assert!(!r.judged.safety_car, "{}: none", r.id);
        }
    }
}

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

/// DISC§13: a Super Touring season each from 1994 to 1999, with the
/// rules that set them apart.
/// DISC§2: the 2021 Grand Prix carries its real calendar and field, the
/// seasons not sourced yet none; a source under a year key is that
/// season's alone (CHAMP§7).
#[test]
fn the_2021_grand_prix_carries_its_real_calendar_and_field_the_2020_season_none() {
    let y = |year| builtin_by_id(&format!("builtin-gp-{year}")).unwrap();
    let gp = y(2021);
    let real = gp.real.as_ref().expect("2021 is sourced");
    assert_eq!(real.calendar.len(), 22, "twenty-two rounds");
    let first = &real.calendar[0];
    assert_eq!(
        (first.track.as_str(), first.date.as_str()),
        ("Bahrain International Circuit", "2021-03-28"),
        "Bahrain first"
    );
    let last = real.calendar.last().unwrap();
    assert_eq!(
        (last.track.as_str(), last.date.as_str()),
        ("Yas Marina Circuit", "2021-12-12"),
        "Abu Dhabi last"
    );
    let field = real.field.as_ref().expect("2021 field");
    assert_eq!((field.teams, field.cars_per_team), (10, 2), "ten teams of two cars");
    assert!(field.others.is_empty(), "no other category");
    let season_source = "https://en.wikipedia.org/wiki/2021_Formula_One_World_Championship";
    assert!(
        gp.sources.iter().any(|s| s == season_source),
        "2021 cites its own sources"
    );
    let before = y(2020);
    assert!(before.real.is_none(), "2020 is not sourced");
    assert!(
        !before.sources.iter().any(|s| s == season_source),
        "2020 does not cite the 2021 sources"
    );
    assert!(!before.sources.is_empty(), "2020 still cites the topic sources");
}

/// DISC§2: the 2026 Grand Prix carries the season as run (CHAMP§7):
/// Bahrain's round moved to Sepang, eleven teams with Cadillac.
#[test]
fn the_2026_grand_prix_has_twenty_three_rounds_from_albert_park_to_abu_dhabi_and_eleven_teams_of_two() {
    let real = builtin_by_id("builtin-gp-2026").unwrap().real.expect("2026 is sourced");
    let rounds: Vec<_> = real
        .calendar
        .iter()
        .map(|c| (c.track.as_str(), c.date.as_str()))
        .collect();
    assert_eq!(rounds.len(), 23, "twenty-three rounds");
    assert_eq!(rounds[0], ("Albert Park Circuit", "2026-03-08"), "Albert Park first");
    assert!(
        rounds.contains(&("Sepang International Circuit", "2026-10-04")),
        "Bahrain's round run at Sepang"
    );
    assert_eq!(rounds[22], ("Yas Marina Circuit", "2026-12-06"), "Abu Dhabi last");
    let field = real.field.expect("2026 field");
    assert_eq!((field.teams, field.cars_per_team), (11, 2), "eleven teams of two cars");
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

/// DISC§2: the 1990 and 1991 Grand Prix carry their seasons as run
/// (CHAMP§7): sixteen rounds from Phoenix to Adelaide, sixteen two-car
/// teams, two one-hour qualifyings.
#[test]
fn the_1990_and_1991_grand_prix_have_sixteen_rounds_from_phoenix_to_adelaide_and_two_hour_long_qualifyings() {
    use crate::format::SessionKind::*;
    for (year, only) in [(1990, "Circuito de Jerez"), (1991, "Circuit de Nevers Magny-Cours")] {
        let real = builtin_by_id(&format!("builtin-gp-{year}"))
            .unwrap()
            .real
            .unwrap_or_else(|| panic!("{year} is sourced"));
        let tracks: Vec<_> = real.calendar.iter().map(|c| c.track.as_str()).collect();
        assert_eq!(tracks.len(), 16, "{year}: sixteen rounds");
        assert_eq!(tracks[0], "Phoenix Street Circuit", "{year}: Phoenix first");
        assert_eq!(tracks[15], "Adelaide Street Circuit", "{year}: Adelaide last");
        assert!(tracks.contains(&only), "{year}: {only} on the calendar");
        let field = real.field.expect("field");
        assert_eq!(
            (field.teams, field.cars_per_team),
            (16, 2),
            "{year}: sixteen teams of two"
        );
        let qualifyings: Vec<_> = real
            .weekend
            .iter()
            .filter(|s| s.kind == Qualifying)
            .map(|s| s.minutes)
            .collect();
        assert_eq!(qualifyings, [Some(60), Some(60)], "{year}: two one-hour qualifyings");
    }
    let calendar = |year: u32| {
        builtin_by_id(&format!("builtin-gp-{year}"))
            .unwrap()
            .real
            .unwrap()
            .calendar
            .into_iter()
            .map(|c| c.track)
            .collect::<Vec<_>>()
    };
    assert!(
        !calendar(1991).contains(&"Circuito de Jerez".to_string()),
        "no Jerez in 1991"
    );
    assert!(
        !calendar(1990).contains(&"Circuit de Nevers Magny-Cours".to_string()),
        "no Magny-Cours in 1990"
    );
}

/// A Grand Prix season's real part, which the test expects shipped.
fn gp_real(year: u32) -> crate::ruleset::RealSeason {
    builtin_by_id(&format!("builtin-gp-{year}"))
        .unwrap()
        .real
        .unwrap_or_else(|| panic!("{year} is sourced"))
}

/// A real session as (kind, minutes, km range).
type Row = (crate::format::SessionKind, Option<u32>, Option<(u32, u32)>);

/// The real weekend, session by session.
fn weekend_of(real: &crate::ruleset::RealSeason) -> Vec<Row> {
    real.weekend.iter().map(|s| (s.kind, s.minutes, s.km)).collect()
}

/// CHAMP§7, DISC§2: the 2000 Grand Prix ran four free practices (two
/// hours on Friday, two 45 minutes on Saturday), a one-hour qualifying
/// and 17 rounds, Hockenheim still on its old circuit and Indianapolis on
/// its road course; eleven teams of two cars.
#[test]
fn the_2000_grand_prix_has_four_practices_an_hour_of_qualifying_and_the_old_hockenheim() {
    use crate::format::SessionKind::*;
    let real = gp_real(2000);
    assert_eq!(
        weekend_of(&real),
        [
            (Practice, Some(60), None),
            (Practice, Some(60), None),
            (Practice, Some(45), None),
            (Practice, Some(45), None),
            (Qualifying, Some(60), None),
            (Race, None, Some((305, 305))),
        ],
        "the weekend as read"
    );
    let rounds: Vec<_> = real
        .calendar
        .iter()
        .map(|c| (c.track.as_str(), c.layout.as_deref(), c.date.as_str()))
        .collect();
    assert_eq!(rounds.len(), 17, "seventeen rounds");
    assert_eq!(
        rounds[0],
        ("Albert Park Circuit", None, "2000-03-12"),
        "Melbourne first"
    );
    assert_eq!(
        rounds[16],
        ("Sepang International Circuit", None, "2000-10-22"),
        "Sepang last"
    );
    assert_eq!(
        rounds
            .iter()
            .filter(|r| r.1.is_some())
            .map(|r| (r.0, r.1))
            .collect::<Vec<_>>(),
        [
            ("Hockenheimring", Some("Old")),
            ("Indianapolis Motor Speedway", Some("Road"))
        ],
        "the two rounds whose circuit the source tells apart"
    );
    assert!(
        rounds.iter().any(|r| r.0 == "A1-Ring"),
        "the A1-Ring, not the Red Bull Ring"
    );
    let field = real.field.expect("field");
    assert_eq!((field.teams, field.cars_per_team), (11, 2), "eleven teams of two");
    let gp = builtin_by_id("builtin-gp-2000").unwrap();
    let own = "https://en.wikipedia.org/wiki/2000_Formula_One_World_Championship";
    assert!(gp.sources.iter().any(|s| s == own), "2000 cites its own sources");
    assert!(
        !builtin_by_id("builtin-gp-2001")
            .unwrap()
            .sources
            .iter()
            .any(|s| s == own),
        "2001 does not"
    );
}

/// CHAMP§7: Hockenheim ran through the forest until 2001, in 1990 and 1991 as
/// in 1986 and 2000.
#[test]
fn hockenheim_is_the_old_one_in_every_real_season_before_2002() {
    for year in [1986, 1990, 1991, 2000] {
        let real = gp_real(year);
        let round = real.calendar.iter().find(|c| c.track == "Hockenheimring");
        let layout = round.expect("a German round").layout.as_deref();
        assert_eq!(layout, Some("Old"), "{year}");
    }
}

/// CHAMP§7, DISC§2: the 2004 Grand Prix ran four free practices and a
/// single-lap qualifying in two parts, read as ONE qualifying without a
/// length (none is sourced); 18 rounds, ten teams of two cars.
#[test]
fn the_2004_grand_prix_reads_its_two_part_single_lap_qualifying_as_one_without_a_length() {
    use crate::format::SessionKind::*;
    let real = gp_real(2004);
    assert_eq!(
        weekend_of(&real),
        [
            (Practice, Some(60), None),
            (Practice, Some(60), None),
            (Practice, Some(45), None),
            (Practice, Some(45), None),
            (Qualifying, None, None),
            (Race, None, Some((305, 305))),
        ],
        "the weekend as read"
    );
    let tracks: Vec<_> = real.calendar.iter().map(|c| c.track.as_str()).collect();
    assert_eq!(tracks.len(), 18, "eighteen rounds");
    assert_eq!(tracks[0], "Albert Park Circuit", "Melbourne first");
    assert_eq!(tracks[17], "Autódromo José Carlos Pace", "Interlagos last");
    for new in ["Bahrain International Circuit", "Shanghai International Circuit"] {
        assert!(tracks.contains(&new), "{new} is on the calendar");
    }
    assert!(real.calendar.iter().all(|c| c.layout.is_none()), "no layout named");
    let field = real.field.expect("field");
    assert_eq!(
        (field.teams, field.cars_per_team),
        (10, 2),
        "ten teams of two, no Friday driver"
    );
    assert!(field.others.is_empty(), "no other category");
    let ruleset = builtin_by_id("builtin-gp-2004").unwrap();
    assert!(
        ruleset.unjudged.iter().any(|u| u == "single_lap_qualifying"),
        "the single lap stays unjudged"
    );
}

/// CHAMP§7, DISC§2: the 2005 Grand Prix carries the weekend of its last
/// 13 rounds (one lap on Saturday), its 19 rounds from Melbourne to
/// Shanghai with Istanbul Park, ten teams of two cars, and its one set of
/// tyres, told by its sheet.
#[test]
fn the_2005_grand_prix_carries_the_single_saturday_lap_and_nineteen_rounds() {
    use crate::format::SessionKind::*;
    let real = gp_real(2005);
    assert_eq!(
        weekend_of(&real),
        [
            (Practice, Some(60), None),
            (Practice, Some(60), None),
            (Practice, Some(45), None),
            (Practice, Some(45), None),
            (Qualifying, None, None),
            (Race, None, Some((305, 305))),
        ],
        "the weekend of the European Grand Prix on"
    );
    let rounds: Vec<_> = real
        .calendar
        .iter()
        .map(|c| (c.track.as_str(), c.date.as_str()))
        .collect();
    assert_eq!(rounds.len(), 19, "nineteen rounds");
    assert_eq!(rounds[0], ("Albert Park Circuit", "2005-03-06"), "Melbourne first");
    assert_eq!(
        rounds[6],
        ("Nürburgring", "2005-05-29"),
        "the European Grand Prix, round 7"
    );
    assert_eq!(
        rounds[18],
        ("Shanghai International Circuit", "2005-10-16"),
        "Shanghai last"
    );
    assert!(rounds.iter().any(|r| r.0 == "Istanbul Park"), "Istanbul Park is new");
    let field = real.field.expect("field");
    assert_eq!((field.teams, field.cars_per_team), (10, 2), "ten teams of two");
    let ruleset = builtin_by_id("builtin-gp-2005").unwrap();
    assert!(
        ruleset.judged.tyre_change_banned && ruleset.has_note,
        "one set of tyres, and the sheet says so"
    );
}

/// CHAMP§7, DISC§2: the 2013 Grand Prix ran two 90-minute and one
/// 60-minute practice, a knockout qualifying of 20 + 15 + 10 minutes,
/// one session each, 19 rounds with the three a modern library lacks, 22 cars.
#[test]
fn the_2013_grand_prix_has_a_three_part_knockout_and_nineteen_rounds() {
    use crate::format::SessionKind::*;
    let real = gp_real(2013);
    assert_eq!(
        weekend_of(&real),
        [
            (Practice, Some(90), None),
            (Practice, Some(90), None),
            (Practice, Some(60), None),
            (Qualifying, Some(20), None),
            (Qualifying, Some(15), None),
            (Qualifying, Some(10), None),
            (Race, None, Some((305, 305))),
        ],
        "the weekend as read"
    );
    let rounds: Vec<_> = real
        .calendar
        .iter()
        .map(|c| (c.track.as_str(), c.layout.as_deref()))
        .collect();
    assert_eq!(rounds.len(), 19, "nineteen rounds");
    assert_eq!(rounds[0].0, "Albert Park Circuit", "Melbourne first");
    assert_eq!(rounds[18].0, "Autódromo José Carlos Pace", "Interlagos last");
    for far in ["Buddh International Circuit", "Korea International Circuit"] {
        assert!(rounds.iter().any(|r| r.0 == far), "{far} is on the calendar");
    }
    assert_eq!(
        rounds[8],
        ("Nürburgring", Some("Grand Prix")),
        "the German round on the GP-Strecke"
    );
    let field = real.field.expect("field");
    assert_eq!((field.teams, field.cars_per_team), (11, 2), "eleven teams of two");
}

/// CHAMP§7, DISC§9: 2010 ran the weekend of 2013 over nineteen rounds, on
/// the longer loop at Bahrain, and qualified on race morning at Suzuka.
#[test]
fn the_2010_grand_prix_ships_its_calendar_and_its_timetable() {
    use crate::format::SessionKind::Qualifying;
    let real = gp_real(2010);
    assert_eq!(weekend_of(&real), weekend_of(&gp_real(2013)), "the same sessions");
    assert!(real.field.is_none(), "the field is left to the player");
    assert_eq!(real.calendar.len(), 19);
    let first = &real.calendar[0];
    assert_eq!(
        (first.date.as_str(), first.layout.as_deref()),
        ("2010-03-14", Some("Endurance"))
    );
    let day = |track: &str| {
        let round = real.calendar.iter().find(|c| c.track == track).unwrap();
        let q = round.weekend.iter().find(|s| s.kind == Qualifying).unwrap();
        (q.day, q.start)
    };
    assert_eq!(day("Suzuka Circuit"), (Some(0), Some(10.0)), "put off to Sunday");
    assert_eq!(day("Circuit de Monaco"), (Some(-1), Some(14.0)));
    let r = builtin_by_id("builtin-gp-2010").unwrap();
    assert!(r.judged.two_dry_compounds && r.judged.refuelling_banned && r.judged.safety_car);
}

/// DISC§9.4: a knockout qualifying is three sessions, each of its own length:
/// a single one gave Q1 the whole knockout.
#[test]
fn a_real_knockout_ships_its_three_lengths() {
    use crate::format::SessionKind::Qualifying;
    for (year, lengths) in [(2013, [20, 15, 10]), (2021, [18, 15, 12]), (2026, [18, 15, 13])] {
        let got: Vec<_> = gp_real(year)
            .weekend
            .iter()
            .filter(|s| s.kind == Qualifying)
            .map(|s| s.minutes)
            .collect();
        assert_eq!(got, lengths.map(Some), "{year}");
    }
}

/// CHAMP§7, DISC§2: the 1967 Grand Prix ships its 11 rounds with the race
/// length of each, the circuits that no longer exist as they were told
/// apart, and neither a weekend nor a field: no source says them.
#[test]
fn the_1967_grand_prix_has_eleven_rounds_of_their_own_length_and_no_weekend_or_field() {
    let real = gp_real(1967);
    assert!(real.weekend.is_empty(), "the practice sessions are not sourced");
    assert!(real.field.is_none(), "the field is not sourced as a shape");
    let rounds: Vec<_> = real
        .calendar
        .iter()
        .map(|c| (c.track.as_str(), c.layout.as_deref(), c.date.as_str(), c.race_km))
        .collect();
    assert_eq!(rounds.len(), 11, "eleven rounds");
    assert_eq!(rounds[0].0, "Kyalami Grand Prix Circuit", "Kyalami first");
    assert_eq!(rounds[0].2, "1967-01-02", "on 2 January");
    assert_eq!(rounds[10].2, "1967-10-22", "Mexico City last");
    assert!(
        rounds.iter().all(|r| r.3.is_some_and(|km| km != 300)),
        "none ran the regulations' 300 km: each carries its own"
    );
    assert_eq!(rounds[1].3, Some(315), "Monaco, 100 laps of 3.145 km");
    assert_eq!(
        rounds[6],
        ("Nordschleife", None, "1967-08-06", Some(343)),
        "15 laps of the Nordschleife"
    );
    let layouts: Vec<_> = rounds.iter().filter(|r| r.1.is_some()).map(|r| (r.0, r.1)).collect();
    assert_eq!(
        layouts,
        [
            ("Circuit de Spa-Francorchamps", Some("Old")),
            ("Circuit de la Sarthe", Some("Bugatti")),
        ],
        "the circuits the sources tell apart"
    );
    assert!(
        builtin_by_id("builtin-gp-1967")
            .unwrap()
            .sources
            .iter()
            .any(|s| s.ends_with("1967_Formula_One_season")),
        "1967 cites its own sources"
    );
}

/// CHAMP§7, DISC§9: 1962, 1970, 1975 and 1986 ship their rounds with the length
/// and, where sourced, the start of each race, the scale and dropped results
/// the sources give, and no weekend or field.
#[test]
fn the_period_grands_prix_ship_their_sourced_calendar_and_scale() {
    let halves = |a: (u32, u32), b: (u32, u32)| Retained::Halves {
        first: Half { rounds: a.0, kept: a.1 },
        second: Half { rounds: b.0, kept: b.1 },
    };
    for (year, rounds, hours, retained) in [
        (1962, 9, 4, Retained::Best { n: 5, of: 9 }),
        (1970, 13, 12, halves((7, 6), (6, 5))),
        (1975, 14, 9, halves((7, 6), (7, 6))),
        (1979, 15, 11, halves((7, 4), (8, 4))),
        (1986, 16, 2, Retained::Best { n: 11, of: 16 }),
    ] {
        let r = builtin_by_id(&format!("builtin-gp-{year}")).unwrap();
        assert_eq!(r.points, [9.0, 6.0, 4.0, 3.0, 2.0, 1.0], "{year}: the scale");
        assert_eq!(r.retained, retained, "{year}: the results that count");
        assert!(
            r.sources
                .iter()
                .any(|s| s.ends_with(&format!("{year}_Formula_One_season"))),
            "{year} cites its own sources"
        );
        let real = gp_real(year);
        assert!(
            real.weekend.is_empty() && real.field.is_none(),
            "{year}: neither is sourced"
        );
        assert_eq!(real.calendar.len(), rounds, "{year}: rounds");
        assert!(
            real.calendar.iter().all(|c| c.race_km.is_some()),
            "{year}: a length each"
        );
        assert_eq!(
            real.calendar.iter().filter(|c| c.race_start.is_some()).count(),
            hours,
            "{year}: only the sourced starts"
        );
    }
    let km = |year, name: &str| {
        let round = gp_real(year).calendar.into_iter().find(|c| c.track == name);
        round.and_then(|c| c.race_km)
    };
    assert_eq!(km(1970, "Circuit Zandvoort"), Some(335), "80 laps run, not 90");
    assert_eq!(
        km(1975, "Montjuïc Circuit"),
        Some(284),
        "the 75 laps scheduled, not the 29 run"
    );
    assert_eq!(km(1975, "Silverstone Circuit"), Some(316), "67 laps, not 56");
    assert_eq!(
        km(1986, "Circuit de Spa-Francorchamps"),
        Some(298),
        "43 laps of 6.940 km"
    );
    assert_eq!(
        km(1979, "Autodromo Nazionale di Monza"),
        Some(290),
        "cut to 50 laps before the start"
    );
    assert_eq!(
        km(1979, "Autódromo de Buenos Aires"),
        Some(316),
        "53 laps of the No. 15 circuit"
    );
    let detroit = gp_real(1986)
        .calendar
        .into_iter()
        .find(|c| c.track == "Detroit Street Circuit");
    assert!(
        detroit.is_some_and(|c| c.race_start == Some(15.0) && c.race_start_unconfirmed),
        "Racing Sports Cars alone gives this hour"
    );
}

/// CHAMP§7: 1994 has its two qualifyings and 1997 its four practices; a
/// length of its own only where the fewest laps past 305 km are not the laps
/// that were scheduled; the hours, only the sourced ones.
#[test]
fn the_grands_prix_of_1994_and_1997_ship_their_sourced_weekend_and_calendar() {
    use crate::format::SessionKind::*;
    for (year, rounds, hours, lengths) in [
        (
            1994,
            16,
            11,
            vec![
                ("Circuit de Monaco", 260),
                ("Silverstone Circuit", 303),
                ("Autódromo do Estoril", 310),
            ],
        ),
        (1997, 17, 17, vec![("Circuit de Monaco", 262)]),
    ] {
        let r = builtin_by_id(&format!("builtin-gp-{year}")).unwrap();
        assert_eq!(r.points, [10.0, 6.0, 4.0, 3.0, 2.0, 1.0], "{year}: the scale");
        assert_eq!(r.retained, Retained::All, "{year}: every result counts");
        let real = gp_real(year);
        assert!(real.field.is_none(), "{year}: the field is left to the player");
        assert_eq!(real.calendar.len(), rounds, "{year}: rounds");
        let race_hour = |c: &crate::ruleset::RealRound| {
            c.race_start
                .or(c.weekend.iter().find(|s| s.kind == Race).and_then(|s| s.start))
        };
        assert_eq!(
            real.calendar.iter().filter(|c| race_hour(c).is_some()).count(),
            hours,
            "{year}: only the sourced starts"
        );
        let own: Vec<_> = real
            .calendar
            .iter()
            .filter_map(|c| Some((c.track.as_str(), c.race_km?)))
            .collect();
        assert_eq!(own, lengths, "{year}: the rounds off the 305 km");
        let kinds: Vec<_> = real.weekend.iter().map(|s| (s.kind, s.minutes)).collect();
        let expected = if year == 1994 {
            vec![
                (Practice, None),
                (Qualifying, Some(60)),
                (Practice, None),
                (Qualifying, Some(60)),
                (Race, None),
            ]
        } else {
            vec![
                (Practice, Some(60)),
                (Practice, Some(60)),
                (Practice, Some(45)),
                (Practice, Some(45)),
                (Qualifying, Some(60)),
                (Race, None),
            ]
        };
        assert_eq!(kinds, expected, "{year}: the weekend");
    }
}

/// DISC§9: a season of the period cars of the official content advises them,
/// by their folder.
#[test]
fn the_period_grands_prix_advise_the_official_cars_of_their_year() {
    let ids = |year: u16| -> Vec<String> {
        let r = builtin_by_id(&format!("builtin-gp-{year}")).unwrap();
        r.suggested_cars.into_iter().flat_map(|c| c.ids).collect()
    };
    assert_eq!(ids(1967), ["ks_ferrari_312_67", "lotus_49"]);
    assert_eq!(ids(1970), ["ks_lotus_72d"]);
    assert_eq!(ids(1962), ["ks_lotus_25"]);
    assert_eq!(ids(1975), ["ferrari_312t"]);
    assert_eq!(ids(1979), ["rss_formula_79"]);
    assert_eq!(ids(1986), ["lotus_98t"]);
    assert_eq!(ids(2010), ["rss_formula_2010"]);
    assert!(ids(1968).is_empty(), "none for a season not filled in yet");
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

/// CHAMP§7: a Grand Prix season that ships its calendar ships as many
/// rounds as the season ran (`races`), no more, no fewer.
#[test]
fn every_shipped_grand_prix_calendar_has_as_many_rounds_as_the_season_ran() {
    let data: serde_json::Value = serde_json::from_str(GRAND_PRIX_DATA).unwrap();
    let mut sourced = 0;
    for s in data["seasons"].as_array().unwrap() {
        let Some(calendar) = s["real"]["calendar"].as_array().filter(|c| !c.is_empty()) else {
            continue;
        };
        sourced += 1;
        assert_eq!(
            Some(calendar.len() as u64),
            s["races"].as_u64(),
            "{}: rounds of the calendar against `races`",
            s["year"]
        );
    }
    assert!(sourced >= 4, "the calendars were read");
}

/// DISC§2: a season's real weekend, field and calendar are shipped
/// sourced, or not at all (CHAMP§7): the 1997 to 1999 Super Touring have
/// them, the seasons before none.
#[test]
fn the_late_super_touring_seasons_carry_their_real_weekend_field_and_calendar() {
    use crate::format::SessionKind::*;
    let y = |year| builtin_by_id(&format!("builtin-touring-{year}")).unwrap();
    let real = y(1999).real.expect("1999 is sourced");
    let weekend: Vec<_> = real.weekend.iter().map(|s| (s.kind, s.minutes, s.km)).collect();
    assert_eq!(
        weekend,
        vec![
            (Qualifying, Some(30), None),
            (OneLapQualifying, None, None),
            (SprintRace, None, Some((50, 60))),
            (Race, None, Some((100, 140))),
        ],
        "two qualifyings, the second one lap each, a sprint of 50 to 60 km, a feature of 100 to 140 km"
    );
    let field = real.field.expect("1999 field");
    assert_eq!(
        (field.teams, field.cars_per_team),
        (6, 2),
        "six works teams of two cars"
    );
    assert_eq!(field.others.get("independent"), Some(&5), "five independent cars raced");
    assert_eq!(real.calendar.len(), 13, "thirteen rounds");
    assert_eq!(real.calendar[0].date, "1999-04-05", "Donington first");
    assert_eq!(real.calendar[0].layout.as_deref(), Some("National"));
    let field_1998 = y(1998).real.and_then(|r| r.field).expect("1998 field");
    assert_eq!(
        (field_1998.teams, field_1998.cars_per_team),
        (8, 2),
        "eight works teams"
    );
    assert!(y(1996).real.is_none(), "1996 is not sourced");
}

/// DISC§13, CHAMP§7: 1997, the last season of two equal races a round,
/// each from its own qualifying; a round per `rounds`, each on the layout
/// the season page names (the Grand Prix course at the first Donington,
/// the National at the second).
#[test]
fn the_1997_super_touring_season_carries_its_real_weekend_field_and_calendar() {
    use crate::format::SessionKind::*;
    let ruleset = builtin_by_id("builtin-touring-1997").unwrap();
    let real = ruleset.real.expect("1997 is sourced");
    let weekend: Vec<_> = real.weekend.iter().map(|s| (s.kind, s.minutes, s.km)).collect();
    assert_eq!(
        weekend,
        vec![
            (Qualifying, Some(30), None),
            (Qualifying, Some(30), None),
            (Race, None, None),
            (Race, None, None),
        ],
        "a 30-minute qualifying per race, two races of no sourced length"
    );
    let field = real.field.expect("1997 field");
    assert_eq!(
        (field.teams, field.cars_per_team),
        (8, 2),
        "eight works teams of two cars"
    );
    assert_eq!(
        field.others.get("independent"),
        Some(&7),
        "seven independent cars raced"
    );
    let Retained::Best { of, .. } = ruleset.retained else {
        panic!("1997 retains its best rounds")
    };
    assert_eq!(
        real.calendar.len() as u32,
        of,
        "one real round per round of the ruleset"
    );
    let layouts: Vec<_> = real
        .calendar
        .iter()
        .map(|r| (r.track.as_str(), r.layout.as_deref(), r.date.as_str()))
        .collect();
    assert_eq!(
        layouts[0],
        ("Donington Park", Some("Grand Prix"), "1997-03-31"),
        "Donington first, on the GP course"
    );
    assert_eq!(
        layouts[3],
        ("Brands Hatch", Some("Indy"), "1997-05-18"),
        "Brands Hatch on the Indy"
    );
    assert_eq!(layouts[5].1, Some("National"), "the second Donington on the National");
    assert_eq!(
        layouts[11],
        ("Silverstone", Some("International"), "1997-09-21"),
        "Silverstone last"
    );
    assert_eq!(layouts[6].1, None, "no layout where the source names none");
    // The shipped list has one car of 1997, none of 1995-1996, four of 1998.
    assert_eq!(
        ruleset.suggested_cars.len(),
        1,
        "the cars of 1995 to 1997, none of 1998"
    );
}

#[test]
fn every_super_touring_season_is_shipped() {
    let years: Vec<u16> = rulesets()
        .iter()
        .filter(|r| r.variant.as_deref() == Some(SUPER_TOURING))
        .filter_map(|r| r.season)
        .collect();
    assert_eq!(years, (1994..=1999).collect::<Vec<_>>(), "one per season, in order");
    let y = |year| builtin_by_id(&format!("builtin-touring-{year}")).unwrap();
    assert_eq!(y(1994).points[0], 24.0);
    assert_eq!(y(1994).qualifying_points, 0, "no pole point before 1996");
    assert_eq!(y(1996).qualifying_points, 1, "a pole point per race");
    assert_eq!(
        y(1997).retained,
        Retained::Best { n: 10, of: 12 },
        "20 races of 24, as rounds"
    );
    assert_eq!(y(1998).retained, Retained::All, "not sourced: every result");
    assert_eq!(y(1998).lap_led_points, 1);
    let stop = y(1998).judged;
    assert!(
        stop.mandatory_stop && !y(1997).judged.mandatory_stop,
        "a stop from 1998"
    );
    assert_eq!(
        (
            stop.params.stop_from_percent,
            stop.params.stop_to_percent,
            stop.params.stop_min_tyres
        ),
        (Some(15), Some(70), Some(2)),
        "two tyres between 15 and 70 %"
    );
    assert_eq!(y(1999).team.best_per_session, Some(2), "two best cars per make in 1999");
    assert_eq!(y(1998).team.best_per_session, None);
    assert_eq!(y(1999).categories.len(), 2, "works and independents");
    assert_eq!(
        y(1994).recommended.unwrap().template(),
        crate::format::Template::TouringTwoRaces
    );
    assert_eq!(
        y(1999).recommended.unwrap().template(),
        crate::format::Template::TouringSprintFeature
    );
    let names = |r: Ruleset| r.suggested_cars.into_iter().map(|c| c.name).collect::<Vec<_>>();
    assert_eq!(names(y(1994)), ["VRC ERC - Vokker 85"], "the cars of its year");
    assert_eq!(names(y(1996)), ["VRC ERC - Vokker 85"], "and of the two before");
    assert_eq!(names(y(1999)).len(), 8, "1997 to 1999");
    assert!(
        rulesets()
            .iter()
            .filter(|r| r.discipline.as_deref() == Some(TOURING))
            .all(|r| !r.name.contains("VRC") && !r.sources.is_empty()),
        "a neutral name, sourced"
    );
}

/// DISC§14: the four current Formula tiers and the six historic periods,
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
        ["f2", "f3", "regional", "f4", "f2_2005", "f2_2006", "f2_2012", "f2_2017", "f3_2016", "f3_2021"],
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

/// DISC§13: a German season each from 1984 to 1996, in three eras, with
/// the rules that set them apart.
#[test]
fn every_german_touring_season_is_shipped() {
    let german: Vec<&Ruleset> = rulesets()
        .iter()
        .filter(|r| r.variant.as_deref().is_some_and(|v| v.starts_with(GERMAN)))
        .collect();
    let years: Vec<u16> = german.iter().filter_map(|r| r.season).collect();
    assert_eq!(years, (1984..=1996).collect::<Vec<_>>(), "one per season, in order");
    assert!(
        german.iter().all(|r| {
            let advised = &r.recommended.as_ref().unwrap().format;
            !r.sources.is_empty() && crate::recommended::ADVISED_FORMATS.contains(&advised.as_str())
        }),
        "sourced, on a weekend the season knows"
    );
    let y = |year| builtin_by_id(&format!("builtin-german-touring-{year}")).unwrap();
    assert_eq!((y(1984).points[0], y(1984).points.len()), (20.0, 18));
    assert_eq!(y(1984).points_by_race[1][0], 10.0, "half points in a round of two");
    assert_eq!(
        y(1984).finish_points(crate::format::SessionKind::Race, None, 0, 1, 1, 20),
        20.0,
        "whole in a round of one"
    );
    assert_eq!(y(1988).retained, Retained::Best { n: 10, of: 12 });
    assert_eq!(
        y(1989).finish_points(crate::format::SessionKind::SprintRace, None, 0, 1, 1, 20),
        0.0,
        "the qualifying race scores nothing"
    );
    assert_eq!(
        y(1990).recommended.unwrap().template(),
        crate::format::Template::TouringTwoStage
    );
    assert_eq!(y(1991).points, [20.0, 15.0, 12.0, 10.0, 8.0, 6.0, 4.0, 3.0, 2.0, 1.0]);
    assert_eq!(
        (y(1991).team.best_per_session, y(1992).team.best_per_session),
        (None, Some(1))
    );
    assert!(y(1987).success_ballast.is_none() && y(1991).success_ballast.is_none());
    assert_eq!(y(1990).success_ballast.unwrap().max_kg, Some(100));
    let last = y(1996).recommended.unwrap();
    assert_eq!((last.rule_107, last.qualifying_percent), (true, Some(105)));
    let names = |r: Ruleset| r.suggested_cars.into_iter().map(|c| c.name).collect::<Vec<_>>();
    assert_eq!(names(y(1988)), ["BMW M3 E30 Group A"]);
    assert_eq!(names(y(1993)), ["Alfa Romeo 155 TI V6"]);
    assert!(names(y(1985)).is_empty(), "no shipped car: mods");
}

/// DISC§13.3: the 1992 German season ran twelve rounds of two 100 km
/// races, two of them on a layout of their own.
#[test]
fn german_1992_ran_twelve_rounds_of_two_100_km_races() {
    use crate::format::SessionKind::Race;
    let real = builtin_by_id("builtin-german-touring-1992")
        .unwrap()
        .real
        .expect("1992 is sourced");
    let races: Vec<_> = real.weekend.iter().filter(|s| s.kind == Race).map(|s| s.km).collect();
    assert_eq!(races, [Some((100, 100)); 2], "two races of 100 km");
    assert_eq!(real.calendar.len(), 12, "twelve rounds");
    let round = |i: usize| (real.calendar[i].track.as_str(), real.calendar[i].layout.as_deref());
    assert_eq!(round(4), ("Hockenheimring", Some("Short")), "fifth round");
    assert_eq!(round(5), ("Nordschleife", Some("Endurance")), "sixth round");
    let field = real.field.expect("1992 field");
    assert_eq!((field.teams, field.cars_per_team), (7, 2), "seven pairs");
    assert_eq!(field.others.get("independent"), Some(&8), "eight independents");
}

/// DISC§13.3: Brno and Donington 1991 counted for the ITR cup only, so
/// the season has ten rounds.
#[test]
fn german_1991_ran_ten_rounds_from_zolder_to_hockenheim() {
    let real = builtin_by_id("builtin-german-touring-1991")
        .unwrap()
        .real
        .expect("1991 is sourced");
    assert_eq!(real.calendar.len(), 10, "ten rounds");
    let ends = [&real.calendar[0], real.calendar.last().unwrap()].map(|r| (r.track.as_str(), r.date.as_str()));
    assert_eq!(ends, [("Zolder", "1991-03-31"), ("Hockenheimring", "1991-09-29")]);
    let field = real.field.expect("1991 field");
    assert_eq!((field.teams, field.cars_per_team), (14, 2), "fourteen pairs");
    assert_eq!(field.others.get("independent"), Some(&11), "eleven independents");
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

/// DISC§15, DISC§16: the American series, sourced, named without a
/// trademark nor the draft's working title.
#[test]
fn the_american_series_are_shipped_without_a_trademark() {
    let ours: Vec<&Ruleset> = rulesets()
        .iter()
        .filter(|r| matches!(r.discipline.as_deref(), Some(AMERICAN_OPENWHEEL | STOCK_CAR)))
        .collect();
    assert_eq!(
        ours.len(),
        2 + 8 + 2,
        "season, 500 miles; short oval, seven periods; the two 2021 seasons"
    );
    for r in ours
        .iter()
        .copied()
        .chain(builtin_by_id("builtin-touring-ta2").as_ref())
    {
        assert!(!r.sources.is_empty(), "{}: sourced", r.id);
        // DISC§2: no series, no mark — nor the draft's working title.
        let name = r.name.to_lowercase();
        for word in [
            "nascar",
            "indycar",
            "indianapolis",
            "trans-am",
            "legends",
            "american racing",
        ] {
            assert!(!name.contains(word), "{}: {}", r.id, r.name);
        }
    }
}

/// DISC§15: the season scores every starter, 5 from the 25th; the 500 miles
/// scores the twelve first of its qualifying, with no pole point.
#[test]
fn american_open_wheel_scores_every_starter() {
    use crate::format::SessionKind::Race;
    let indy = builtin_by_id("builtin-american-indycar").unwrap();
    assert_eq!(indy.finish_points(Race, None, 0, 1, 33, 33), 5.0, "the 33rd scores");
    assert_eq!(indy.event(Some("indianapolis")).unwrap().qualifying_scale[0], 12.0);
    let five = builtin_by_id("builtin-american-indianapolis").unwrap();
    assert_eq!((five.pole_points, five.qualifying_scale.len()), (0, 12));
    assert_eq!(five.recommended.unwrap().template(), crate::format::Template::Oval);
}

/// DISC§15.2, CHAMP§7: the 2021 open-wheel season is the season's ruleset
/// with the 500 miles of its year (finish points doubled, bonuses not,
/// the Fast Nine in place of the pole), and the 16 rounds that were run.
#[test]
fn the_2021_open_wheel_season_doubles_the_500_miles_finish_and_ships_its_calendar() {
    use crate::format::SessionKind::Race;
    let period = builtin_by_id("builtin-american-indycar").unwrap();
    let season = builtin_by_id("builtin-american-2021").unwrap();
    assert_eq!(
        (season.season, season.variant.as_deref()),
        (Some(2021), Some("indycar_2021"))
    );
    assert_eq!(
        (
            &season.points,
            season.pole_points,
            season.lap_led_points,
            season.most_laps_led_points,
            &season.reach
        ),
        (
            &period.points,
            period.pole_points,
            period.lap_led_points,
            period.most_laps_led_points,
            &period.reach
        ),
        "the season's scale and bonuses are the ruleset's"
    );
    let indy = season.event(Some("indianapolis")).unwrap();
    assert_eq!(indy.race_km, Some(805));
    assert_eq!(
        season.finish_points(Race, Some(indy), 0, 1, 1, 33),
        100.0,
        "the winner of the 500"
    );
    assert_eq!(season.finish_points(Race, Some(indy), 0, 1, 25, 33), 10.0, "the 25th");
    assert_eq!(
        season.finish_points(Race, Some(indy), 0, 1, 33, 33),
        10.0,
        "the 33rd keeps the last value"
    );
    assert_eq!(
        season.finish_points(Race, None, 0, 1, 1, 24),
        50.0,
        "an ordinary round: the season's scale"
    );
    assert_eq!(
        indy.qualifying_scale,
        [9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0],
        "the Fast Nine"
    );
    assert!(
        indy.points_factor.is_none(),
        "a factor would double the laps-led bonuses too"
    );
    // Whoever does not choose 2021 finds the ruleset of 2023 on as it was.
    let kept = period.event(Some("indianapolis")).unwrap();
    assert_eq!((kept.points.is_empty(), kept.qualifying_scale.len()), (true, 12));

    let real = season.real.as_ref().unwrap();
    let cal = &real.calendar;
    assert_eq!(cal.len(), 16, "Toronto was cancelled");
    assert!(
        cal.iter().all(|r| r.race_km.is_some()),
        "every round carries its distance"
    );
    assert!(cal.windows(2).all(|w| w[0].date <= w[1].date), "in date order");
    let km = |track: &str, layout: Option<&str>| -> Vec<u32> {
        cal.iter()
            .filter(|r| r.track == track && r.layout.as_deref() == layout)
            .map(|r| r.race_km.unwrap())
            .collect()
    };
    assert_eq!(
        km("Indianapolis Motor Speedway", Some("Oval")),
        [805],
        "the round that finds the event"
    );
    assert_eq!(km("Indianapolis Motor Speedway", Some("Road")), [334, 334]);
    assert_eq!(
        km("Texas Motor Speedway", None),
        [483, 604],
        "a doubleheader is two rounds"
    );
    assert_eq!(km("Belle Isle Street Circuit", None), [265, 265]);
    let field = real.field.as_ref().unwrap();
    assert_eq!(
        field.teams * field.cars_per_team + field.others.values().sum::<u32>(),
        25
    );
    let ids: Vec<&str> = season
        .suggested_cars
        .iter()
        .flat_map(|c| c.ids.iter().map(String::as_str))
        .collect();
    assert_eq!(
        ids,
        ["rss_formula_americas_2020", "rss_formula_americas_2020_oval"],
        "the ruleset's suggested cars"
    );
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

/// DISC§16, CHAMP§7: the 2021 stock-car season is its period's ruleset and
/// a sourced calendar, nothing else; the period itself stays as it was.
#[test]
fn the_2021_stock_car_season_inherits_its_period_and_ships_its_real_calendar() {
    let period = builtin_by_id("builtin-stock-car-y2017_2025").unwrap();
    let season = builtin_by_id("builtin-stock-car-2021").unwrap();
    assert_eq!(
        (season.season, season.years, season.variant.as_deref()),
        (Some(2021), None, Some("y2017_2025")),
        "a season of the 2017-2025 band"
    );
    assert_eq!(
        (
            &season.points,
            &season.stages,
            &season.playoffs,
            &season.reach,
            &season.recommended
        ),
        (
            &period.points,
            &period.stages,
            &period.playoffs,
            &period.reach,
            &period.recommended
        ),
        "its scale, stages and final phase are its period's"
    );
    assert!(
        period.real.is_none() && period.season.is_none(),
        "the period is unchanged for whoever does not choose 2021"
    );

    let real = season.real.as_ref().unwrap();
    let cal = &real.calendar;
    assert_eq!(cal.len(), 36, "the 36 points races");
    assert_eq!(
        season.playoffs.as_ref().unwrap().regular_rounds,
        26,
        "26 regular rounds of 36"
    );
    assert!(
        cal.iter().all(|r| r.race_km.is_some() && r.race_minutes.is_none()),
        "every round carries its distance"
    );
    assert!(cal.windows(2).all(|w| w[0].date <= w[1].date), "in date order");
    let at = |track: &str| -> Vec<(&str, Option<&str>, u32)> {
        cal.iter()
            .filter(|r| r.track == track)
            .map(|r| (r.date.as_str(), r.layout.as_deref(), r.race_km.unwrap()))
            .collect()
    };
    assert_eq!(
        at("Daytona International Speedway"),
        [
            ("2021-02-14", Some("Oval"), 805),
            ("2021-02-21", Some("Road"), 407),
            ("2021-08-28", Some("Oval"), 644)
        ],
        "the 500 miles, the road course, the 400 miles"
    );
    assert_eq!(
        at("Charlotte Motor Speedway"),
        [("2021-05-30", Some("Oval"), 966), ("2021-10-10", Some("Roval"), 400)]
    );
    assert_eq!(
        at("Bristol Motor Speedway"),
        [("2021-03-29", Some("Dirt"), 214), ("2021-09-18", Some("Oval"), 429)]
    );
    assert_eq!(
        at("Phoenix Raceway").iter().map(|r| r.2).collect::<Vec<_>>(),
        [499, 499],
        "one figure for the two 312-lap races"
    );
    assert_eq!(at("Pocono Raceway").len(), 2, "the doubleheader is two rounds");
    let field = real.field.as_ref().unwrap();
    assert_eq!(
        field.teams * field.cars_per_team + field.others.values().sum::<u32>(),
        38,
        "the cars that ran at least half the races"
    );
    assert_eq!(real.weekend.len(), 1, "a race: the source gives no session length");
    let ids: Vec<&str> = season
        .suggested_cars
        .iter()
        .flat_map(|c| c.ids.iter().map(String::as_str))
        .collect();
    assert_eq!(
        ids,
        ["rss_hyperion_2020"],
        "the period's suggested car, so an installed one comes first"
    );
}

/// DISC§16: the scale of each period, and its final phase.
#[test]
fn each_stock_car_period_has_its_scale_and_its_final_phase() {
    use crate::format::SessionKind::Race;
    let p = |id: &str| builtin_by_id(&format!("builtin-stock-car-{id}")).unwrap();
    let old = p("y1975_2003");
    assert_eq!(
        (old.points[0], old.points[42]),
        (175.0, 34.0),
        "175 to the winner, 34 to the 43rd"
    );
    assert!(old.playoffs.is_none(), "the whole season decides");
    assert_eq!(p("y2004_2006").win_points, 5, "180 to the winner");
    assert_eq!(p("y2011_2013").finish_points(Race, None, 0, 1, 1, 43), 43.0, "43 to 1");
    let modern = p("y2017_2025");
    assert_eq!(modern.stages.len(), 2);
    let phase = modern.playoffs.unwrap();
    assert_eq!((phase.qualified, phase.cuts.len(), phase.final_race), (16, 3, true));
    assert_eq!(p("y2026").points[0], 55.0);
    assert!(p("y2026").playoffs.unwrap().cuts.is_empty(), "2026: no elimination");
    let legends = p("legends");
    assert_eq!(legends.back_of_grid.as_deref(), Some("rookie"));
    assert_eq!(
        legends.recommended.unwrap().template(),
        crate::format::Template::OvalHeatsAndFinal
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
