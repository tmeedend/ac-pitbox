//! The shipped Grand Prix seasons (DISC§9).

use super::*;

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
/// one-lap qualifying in two parts on Saturday, the second making the grid
/// (DISC§9.5); 18 rounds, ten teams of two cars.
#[test]
fn the_2004_grand_prix_runs_its_one_lap_qualifying_in_two_parts() {
    use crate::format::SessionKind::*;
    let real = gp_real(2004);
    assert_eq!(
        weekend_of(&real),
        [
            (Practice, Some(60), None),
            (Practice, Some(60), None),
            (Practice, Some(45), None),
            (Practice, Some(45), None),
            (OneLapQualifying, None, None),
            (OneLapQualifying, None, None),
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
        ruleset.unjudged.is_empty() && ruleset.one_lap.is_some(),
        "the one lap is run, its running order said"
    );
    let days: Vec<_> = real.weekend.iter().map(|s| s.day).collect();
    assert_eq!(days[4..6], [Some(-1), Some(-1)], "both parts on Saturday");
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
            (OneLapQualifying, None, None),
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

/// DISC§9.5: the first six rounds of 2005 added a lap on Saturday and one on
/// Sunday morning; from the European Grand Prix, the single Saturday lap.
#[test]
fn the_2005_grand_prix_adds_two_laps_for_six_rounds_then_runs_one() {
    use crate::format::SessionKind::OneLapQualifying;
    use crate::grid::GridRule;
    let ruleset = builtin_by_id("builtin-gp-2005").unwrap();
    let rounds = crate::real_weekend::round_weekends(&ruleset);
    for (i, r) in rounds.iter().enumerate() {
        let laps: Vec<_> = r.sessions.iter().filter(|s| s.kind == OneLapQualifying).collect();
        let days: Vec<_> = laps.iter().map(|s| (s.day, s.start_hours)).collect();
        let grid = &r.sessions.last().unwrap().grid;
        if i < 6 {
            let expected = [(Some(-1), Some(13.0)), (Some(0), Some(10.0))];
            assert_eq!(days, expected, "round {}: Saturday, then Sunday morning", i + 1);
            assert_eq!(*grid, Some(GridRule::AverageOfQualifying), "the two added");
        } else {
            assert_eq!(days, [(Some(-1), Some(13.0))], "round {}: one lap", i + 1);
            assert_eq!(*grid, None, "the season's: the qualifying");
        }
    }
}

/// DISC§9.5: 2003 to 2005 advise a one-lap weekend; a season made before,
/// on a single ordinary qualifying, is not told it drifts.
#[test]
fn the_one_lap_seasons_advise_it_and_leave_the_older_ones_alone() {
    use crate::format::{SessionKind, Template};
    use crate::recommended::{advised, drift};
    for (year, laps) in [(2002, 0), (2003, 2), (2004, 2), (2005, 1), (2006, 0)] {
        let rules = builtin_by_id(&format!("builtin-gp-{year}")).unwrap();
        let mut season = advised(&rules);
        let one_laps = season.format.iter().filter(|s| s.kind == SessionKind::OneLapQualifying);
        assert_eq!(one_laps.count(), laps, "{year}");
        assert!(drift(&season, &rules).is_empty(), "{year}: as advised");
        if laps > 0 {
            season.format = Template::GrandPrix.sessions();
            assert!(drift(&season, &rules).is_empty(), "{year}: as made before");
        }
    }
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
