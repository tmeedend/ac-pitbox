use super::*;
use crate::format::{SessionKind::*, Template};

fn real(kind: SessionKind) -> RealSession {
    RealSession {
        kind,
        minutes: None,
        km: None,
        day: None,
        start: None,
        grid: None,
    }
}

fn at(kind: SessionKind, day: i32, start: f32, minutes: u32) -> RealSession {
    RealSession {
        minutes: Some(minutes),
        day: Some(day),
        start: Some(start),
        ..real(kind)
    }
}

fn kinds(sessions: &[Session]) -> Vec<SessionKind> {
    sessions.iter().map(|s| s.kind).collect()
}

/// Every session's day and start, on the minute.
fn hours(sessions: &[Session]) -> Vec<(Option<i32>, Option<i32>)> {
    sessions
        .iter()
        .map(|s| (s.day, s.start_hours.map(|h| (h * 60.0).round() as i32)))
        .collect()
}

const fn hm(h: i32, m: i32) -> Option<i32> {
    Some(h * 60 + m)
}

fn shipped(id: &str) -> Ruleset {
    crate::ruleset::builtin_by_id(id).unwrap()
}

/// CHAMP§6.3: the source gives how many sessions and their order; a kind it
/// says nothing of stays where the template has it.
#[test]
fn the_source_gives_the_sessions_and_the_template_the_missing_kinds() {
    let endurance = Template::Endurance.sessions();
    let out = merge(&[real(Qualifying), real(Race)], &endurance, true, None);
    assert_eq!(
        kinds(&out),
        [Practice, Qualifying, Race],
        "no practice in the source: the template's"
    );
    let out = merge(&[real(Race)], &Template::Oval.sessions(), true, None);
    assert_eq!(
        kinds(&out),
        [Practice, QualifyingByExit, Race],
        "a source of the race alone"
    );
    let out = merge(&[real(Practice), real(Practice), real(Race)], &endurance, true, None);
    assert_eq!(
        kinds(&out),
        [Practice, Practice, Qualifying, Race],
        "two practices, the qualifying kept"
    );
    let out = merge(
        &[real(Practice), real(Qualifying), real(Race)],
        &Template::Oval.sessions(),
        true,
        None,
    );
    assert_eq!(
        kinds(&out),
        [Practice, QualifyingByExit, Race],
        "one qualifying, run as the template runs it"
    );
}

/// CHAMP§6.3: a grid read from a session follows it to its new rank, and two
/// races whose qualifyings both come first keep each its own.
#[test]
fn a_grid_follows_its_session() {
    let sprint = [
        real(Practice),
        real(Practice),
        real(Practice),
        real(Qualifying),
        real(SprintRace),
        real(Race),
    ];
    let out = merge(&sprint, &Template::SprintFeatureTop10.sessions(), true, None);
    assert_eq!(out[4].grid, Some(GridRule::ReverseTopOfSession { session: 3, n: 10 }));
    assert_eq!(out[5].grid, Some(GridRule::SessionResult { session: 3 }));

    let two = [real(Qualifying), real(Qualifying), real(Race), real(Race)];
    let out = merge(&two, &Template::OneMakeDouble.sessions(), true, None);
    assert_eq!(kinds(&out), [Practice, Qualifying, Qualifying, Race, Race]);
    assert_eq!(
        out[3].grid,
        Some(GridRule::SessionResult { session: 1 }),
        "the first race on the first qualifying, not on the latest"
    );
    assert_eq!(out[4].grid, None, "the second on the latest, as usual");

    let out = merge(
        &[real(Practice), real(Qualifying), real(Qualifying), real(Race)],
        &Template::Endurance.sessions(),
        true,
        None,
    );
    assert_eq!(
        out[3].grid, None,
        "more qualifyings than the template: the season's grid rule"
    );
}

/// CHAMP§6.3: hours come from the source, and are said typical otherwise.
#[test]
fn an_hour_is_sourced_or_said_typical() {
    let mut race = real(Race);
    (race.day, race.start) = (Some(0), Some(20.0));
    let out = merge(
        &[real(Practice), real(Qualifying), race],
        &Template::GrandPrix.sessions(),
        true,
        None,
    );
    assert_eq!(
        hours(&out),
        [(Some(-1), hm(11, 0)), (Some(-1), None), (Some(0), hm(20, 0))]
    );
    let placed: Vec<_> = out.iter().map(|s| s.placed).collect();
    assert_eq!(
        placed,
        [Some(Placed::Typical), Some(Placed::Typical), Some(Placed::Sourced)]
    );
}

/// CHAMP§6.3: an hour whose only source does not say it is the scheduled one
/// is kept, never moved, and said unconfirmed; it cannot be flagged alone.
#[test]
fn an_hour_from_a_single_vague_source_is_said_unconfirmed() {
    let mut rules = shipped("builtin-gp-1970");
    let zandvoort = round_weekends(&rules)
        .into_iter()
        .find(|r| r.date == "1970-06-21")
        .expect("Zandvoort 1970");
    let race = zandvoort.sessions.last().unwrap();
    assert_eq!((race.start_hours, race.placed), (Some(13.0), Some(Placed::Unconfirmed)));

    let real = rules.real.as_mut().unwrap();
    real.check_hours().expect("the shipped season holds");
    real.calendar[0].race_start_unconfirmed = true;
    real.calendar[0].race_start = None;
    assert!(real.check_hours().is_err(), "no hour to be unsure of");
}

/// CHAMP§6.3: Q2 and Q3 keep their distance from a sourced Q1, a typical hour
/// makes way for a sourced one, and a session without one runs after the last.
#[test]
fn typical_hours_fit_around_the_sourced_ones() {
    let mut race = at(Race, 0, 20.0, 0);
    race.minutes = None;
    let weekend = [
        at(Practice, -2, 12.5, 60),
        at(Practice, -2, 16.0, 60),
        at(Practice, -1, 12.5, 60),
        at(Qualifying, -1, 20.0, 18),
        real(Qualifying),
        real(Qualifying),
        race,
    ];
    let out = merge(&weekend, &Template::GrandPrixKnockout.sessions(), true, None);
    assert_eq!(
        hours(&out)[3..6],
        [(Some(-1), hm(20, 0)), (Some(-1), hm(20, 25)), (Some(-1), hm(20, 47))]
    );
    assert_eq!(out[4].placed, Some(Placed::Typical), "only Q1's hour is sourced");

    // The race moved to the morning: the qualifying of the same day before it.
    let double = [
        real(Practice),
        real(Qualifying),
        real(Race),
        RealSession {
            minutes: Some(30),
            ..real(Qualifying)
        },
        at(Race, 0, 9.5, 40),
    ];
    let out = merge(&double, &Template::OneMakeDouble.sessions(), true, None);
    assert_eq!(hours(&out)[3], (Some(0), hm(9, 0)), "ends as the race starts");

    // Three practices for the template's one: its hour, then one after another.
    let long = RealSession {
        minutes: Some(60),
        ..real(Practice)
    };
    let out = merge(
        &[long.clone(), long.clone(), long, real(Qualifying), real(Race)],
        &Template::GrandPrix.sessions(),
        true,
        None,
    );
    assert_eq!(
        hours(&out)[..4],
        [
            (Some(-1), hm(11, 0)),
            (Some(-1), hm(12, 15)),
            (Some(-1), hm(13, 30)),
            (Some(-1), None)
        ],
        "the qualifying stays chained to the last practice"
    );

    // An oval has no hours: a sourced race leaves its practice before it.
    let mut practice = real(Practice);
    practice.minutes = Some(60);
    let mut qualifying = real(Qualifying);
    qualifying.minutes = Some(30);
    let out = merge(
        &[practice, qualifying, real(Race)],
        &Template::Oval.sessions(),
        true,
        Some((14.0, Placed::Sourced)),
    );
    assert_eq!(out[0].start_hours, Some(12.5));
}

/// CHAMP§7: a round whose sessions differ has a weekend of its own, its grids
/// the source's; one that only has its hours follows the season's.
#[test]
fn a_sprint_round_has_its_own_weekend() {
    let rules = shipped("builtin-gp-2026");
    let rounds = round_weekends(&rules);
    assert_eq!(rounds.len(), 23, "one per real round");
    let suzuka = &rounds[2];
    assert!(!suzuka.own, "the season's sessions, at its own hours");
    assert_eq!(kinds(&suzuka.sessions), kinds(&advised_format(&rules)));
    assert_eq!(
        hours(&suzuka.sessions),
        [
            (Some(-2), hm(11, 30)),
            (Some(-2), hm(15, 0)),
            (Some(-1), hm(11, 30)),
            (Some(-1), hm(15, 0)),
            (Some(-1), hm(15, 25)),
            (Some(-1), hm(15, 47)),
            (Some(0), hm(14, 0)),
        ]
    );
    let shanghai = &rounds[1];
    assert!(shanghai.own);
    assert_eq!(
        kinds(&shanghai.sessions),
        [Practice, Qualifying, SprintRace, Qualifying, Qualifying, Qualifying, Race]
    );
    assert_eq!(
        shanghai.sessions[2].grid, None,
        "2026: the sprint on the sprint qualifying just before it"
    );
    assert_eq!(shanghai.sessions[6].grid, Some(GridRule::Knockout { last: 10 }));
    assert_eq!(shanghai.sessions[4].duration, Some(15), "Q2 at the season's length");

    let silverstone = &round_weekends(&shipped("builtin-gp-2021"))[9];
    assert!(silverstone.own);
    assert_eq!(
        kinds(&silverstone.sessions),
        [Practice, Qualifying, Qualifying, Qualifying, Practice, SprintRace, Race]
    );
    assert_eq!(silverstone.sessions[5].grid, Some(GridRule::Knockout { last: 10 }));
    assert_eq!(
        silverstone.sessions[6].grid,
        Some(GridRule::SessionResult { session: 5 }),
        "2021: the sprint sets the race's grid"
    );
}

/// CHAMP§7: every shipped weekend, the season's and each round's, runs its
/// sessions in order, none before the previous one ends, in launches the game
/// can start.
#[test]
fn every_real_weekend_holds_together() {
    for rules in crate::ruleset::builtins() {
        if rules.real.is_none() {
            continue;
        }
        let rounds = round_weekends(&rules);
        let all = std::iter::once((advised_format(&rules), Vec::new()))
            .chain(rounds.into_iter().map(|r| (r.sessions, r.real)));
        for (n, (sessions, _)) in all.enumerate() {
            let mut last = (i32::MIN, f32::MIN);
            for s in &sessions {
                let Some(h) = s.start_hours else { continue };
                let now = (s.day.unwrap_or(0), h);
                assert!(
                    (0.0..24.0).contains(&h) && now > last,
                    "{} R{n}: {:?}",
                    rules.id,
                    hours(&sessions)
                );
                last = now;
            }
            for l in crate::weekend::launches(&sessions, &|_| false) {
                let kinds: Vec<_> = l.sessions.iter().map(|r| sessions[*r].kind).collect();
                assert!(crate::format::quick_drive_shape(&kinds).is_some(), "{} R{n}", rules.id);
            }
        }
    }
}

/// CHAMP§7: a slip in a timetable stops the data from loading.
#[test]
fn a_timetable_out_of_order_is_refused() {
    let season = |weekend: Vec<RealSession>| RealSeason {
        weekend,
        field: None,
        calendar: Vec::new(),
    };
    assert!(season(vec![at(Practice, -1, 10.0, 60), at(Race, 0, 14.0, 90)])
        .check_hours()
        .is_ok());
    assert!(
        season(vec![at(Practice, 0, 10.0, 60), at(Race, -1, 14.0, 90)])
            .check_hours()
            .is_err(),
        "a day back"
    );
    assert!(
        season(vec![at(Race, 1, 14.0, 90)]).check_hours().is_err(),
        "after the race's day"
    );
    assert!(
        season(vec![at(Race, 0, 24.5, 90)]).check_hours().is_err(),
        "no such hour"
    );
    assert!(
        season(vec![at(Practice, 0, 10.0, 60), at(Qualifying, 0, 10.5, 20)])
            .check_hours()
            .is_err(),
        "before the practice ends"
    );
}

/// CHAMP§6.3: no shipped weekend goes back in time, and each session of a
/// season that has days has one.
#[test]
fn every_shipped_weekend_runs_forward() {
    for rules in crate::ruleset::builtins().iter().filter(|r| r.real.is_some()) {
        let advised = advised_format(rules);
        let rounds = round_weekends(rules);
        let all = rounds.iter().map(|w| (w.date.as_str(), &w.sessions));
        for (at, sessions) in all.chain([("advised", &advised)]) {
            let days: Vec<_> = sessions.iter().map(|s| s.day).collect();
            assert!(
                days.iter().all(Option::is_some) || days.iter().all(Option::is_none),
                "{} {at}: a day is missing in {days:?}",
                rules.id
            );
            assert!(days.is_sorted(), "{} {at}: {days:?}", rules.id);
            let mut last = (None, 0.0);
            for s in sessions {
                let Some(h) = s.start_hours else { continue };
                assert!(
                    last.0 != s.day || h >= last.1,
                    "{} {at}: {:?} at {h} after {last:?}",
                    rules.id,
                    s.kind
                );
                last = (s.day, h);
            }
        }
    }
}

/// CHAMP§6.3: the source gives Q1 its day; Q2 and Q3 are the same evening.
#[test]
fn a_qualifying_moved_a_day_takes_its_stages_along() {
    let rules = shipped("builtin-gp-2021");
    let rounds = round_weekends(&rules);
    let silverstone = rounds.iter().find(|w| w.date == "2021-07-18").unwrap();
    assert!(silverstone.own);
    let qualifying: Vec<_> = silverstone.sessions.iter().filter(|s| s.kind.is_qualifying()).collect();
    assert_eq!(qualifying.len(), 3);
    assert!(
        qualifying.iter().all(|s| s.day == Some(-2)),
        "all on Friday: {:?}",
        hours(&silverstone.sessions)
    );
}

/// CHAMP§6.3: on an oval, whose template has no days, a race with a sourced
/// hour takes the sessions before it to its day, with room to run them.
#[test]
fn a_sourced_race_takes_an_undated_template_to_its_day() {
    let rounds = round_weekends(&shipped("builtin-stock-car-2021"));
    let homestead = rounds.iter().find(|w| w.date == "2021-02-28").unwrap();
    let s = &homestead.sessions;
    assert_eq!(kinds(s), [Practice, SessionKind::QualifyingByExit, Race]);
    assert!(s.iter().all(|s| s.day == Some(0)), "{:?}", hours(s));
    assert_eq!((s[2].start_hours, s[2].placed), (Some(15.8), Some(Placed::Sourced)));
    let practice = s[0].start_hours.expect("the first of the day has an hour");
    assert!(
        practice <= 15.8 - 0.5,
        "20 min of practice, 10 of qualifying: {practice}"
    );
}

/// CHAMP§7: the seasons whose timetable is known give every race its hour.
#[test]
fn every_race_of_a_season_with_a_known_timetable_has_its_hour() {
    for id in [
        "builtin-gp-2000",
        "builtin-gp-2004",
        "builtin-gp-2005",
        "builtin-gp-2010",
        "builtin-gp-2013",
        "builtin-gp-2021",
        "builtin-gp-2026",
        "builtin-stock-car-2021",
        "builtin-american-2021",
        "builtin-proto-world-2024",
        "builtin-gt-europe-sprint-2016",
        "builtin-gt-europe-endurance-2016",
    ] {
        for round in round_weekends(&shipped(id)) {
            let races = round.sessions.iter().filter(|s| s.kind.is_race());
            assert!(
                races.into_iter().all(|s| s.placed == Some(Placed::Sourced)),
                "{id} {}: {:?}",
                round.date,
                hours(&round.sessions)
            );
        }
    }
}
