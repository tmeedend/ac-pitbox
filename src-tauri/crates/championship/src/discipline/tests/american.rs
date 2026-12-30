//! The shipped American series (DISC§15, DISC§16).

use super::*;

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
