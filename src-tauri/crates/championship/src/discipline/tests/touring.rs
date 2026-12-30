//! The shipped touring seasons (DISC§13).

use super::*;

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
