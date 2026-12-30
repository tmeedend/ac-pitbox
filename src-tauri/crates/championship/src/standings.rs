//! Standings (CHAMP§9.3): computed from the results and the penalties every
//! time, never stored. A penalty added afterwards changes the standings
//! without anything being run again.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::classes::{tables, ClassKey};
use crate::format::{Determines, SessionKind};
use crate::grid::Tables;
use crate::model::{Championship, Penalty, PenaltyKind, ResultLine};
use crate::ruleset::{RetainedRounds, Ruleset};
use crate::scoring::{counted_sessions, score_sessions, ScoredSession};

/// A driver's score in one round.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoundScore {
    pub round_id: String,
    pub points: f64,
    /// Best finish of the round's races, if the driver finished one.
    pub best_position: Option<u32>,
    /// The same among its main races alone: a sprint won is no win (CHAMP§9.3).
    #[serde(default)]
    pub main_position: Option<u32>,
    /// Dropped from the total at the end of the season (CHAMP§9.1).
    pub dropped: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DriverStanding {
    pub entry_id: String,
    pub position: u32,
    /// Total after dropped rounds and deductions; can go below zero.
    pub points: f64,
    pub wins: u32,
    pub rounds: Vec<RoundScore>,
    /// The penalties of this driver, for the line under its name (CHAMP§10.2).
    pub penalties: Vec<Penalty>,
    /// Where it stands in the final phase, once it has begun (DISC§4.9).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playoff: Option<crate::playoffs::PlayoffMark>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeamStanding {
    pub team_id: String,
    pub position: u32,
    pub points: f64,
    pub wins: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Standings {
    pub drivers: Vec<DriverStanding>,
    pub teams: Vec<TeamStanding>,
    pub sessions: Vec<ScoredSession>,
    /// Rounds with at least one points session run.
    pub rounds_run: usize,
    /// One table per class of a multiclass season, coarsest first
    /// (CHAMP§9.3); empty without classes.
    #[serde(default)]
    pub classes: Vec<ClassStandings>,
}

/// The standings of one class: its cars alone, placed among themselves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassStandings {
    pub key: ClassKey,
    pub drivers: Vec<DriverStanding>,
    pub teams: Vec<TeamStanding>,
}

fn deducted(penalties: &[Penalty], entry: &str) -> u32 {
    penalties
        .iter()
        .filter(|p| p.entry_id == entry)
        .map(|p| match p.kind {
            PenaltyKind::PointsDeducted { points } => points,
            _ => 0,
        })
        .sum()
}

/// Drivers' and teams' standings (CHAMP§9.3). `season_over` applies the
/// ruleset's dropped results — only once every round is run.
///
/// Ties: most wins, then most second places, and so on; then the best result
/// in the most recent round where the two differ.
pub fn standings(
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
    season_over: bool,
) -> Standings {
    standings_with(&Tables::default(), champ, results, penalties, ruleset, season_over)
}

/// `standings`, sharing the standings already worked out for this season.
pub(crate) fn standings_with(
    tables: &Tables,
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
    season_over: bool,
) -> Standings {
    let sessions = score_sessions(tables, champ, results, penalties, ruleset);
    let counted = counted_sessions(tables, champ, results, penalties, ruleset);
    let mut drivers: Vec<DriverStanding> = champ
        .entries
        .iter()
        .map(|e| {
            let mut rounds: Vec<RoundScore> = champ
                .rounds
                .iter()
                .map(|r| round_score(&counted, &r.id, &e.id))
                .collect();
            if season_over {
                retain(&mut rounds, ruleset.retained_rounds(champ.rounds.len() as u32));
            }
            let kept: f64 = rounds.iter().filter(|r| !r.dropped).map(|r| r.points).sum();
            DriverStanding {
                entry_id: e.id.clone(),
                position: 0,
                points: crate::scoring::round_points(kept - f64::from(deducted(penalties, &e.id))),
                wins: finishes(&counted, &e.id, 1),
                rounds,
                penalties: penalties.iter().filter(|p| p.entry_id == e.id).cloned().collect(),
                playoff: None,
            }
        })
        .collect();
    rank_drivers(champ, &counted, &mut drivers);
    if let Some(p) = &ruleset.playoffs {
        let deducted = |id: &str| f64::from(deducted(penalties, id));
        crate::playoffs::apply(p, ruleset, champ, &counted, deducted, &mut drivers);
    }
    let teams = team_standings(champ, &counted, penalties, ruleset, season_over);
    let rounds_run = champ
        .rounds
        .iter()
        .filter(|r| {
            sessions
                .iter()
                .any(|s| s.round_id == r.id && s.kind.determines() == Determines::Points)
        })
        .count();
    let mut table = Standings {
        drivers,
        teams,
        sessions,
        rounds_run,
        classes: Vec::new(),
    };
    if !ruleset.car_classes.is_empty() || !ruleset.categories.is_empty() {
        add_classes(&mut table, champ, results, penalties, ruleset, season_over);
    }
    table
}

/// The standings as they were before the last round run, whose results and
/// penalties are left out: what the evolution of each line is counted from
/// (CHAMP§14.2). `None` until a second round is run. Without its sessions:
/// those of the full standings say them already.
pub fn before_last_round(
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
) -> Option<Standings> {
    let mut run = champ.rounds.iter().rev().filter(|r| {
        results
            .iter()
            .any(|l| l.round_id == r.id && l.kind.determines() == Determines::Points)
    });
    let last = &run.next()?.id;
    run.next()?;
    let lines: Vec<ResultLine> = results.iter().filter(|l| l.round_id != *last).cloned().collect();
    let given: Vec<Penalty> = penalties.iter().filter(|p| p.round_id != *last).cloned().collect();
    Some(Standings {
        sessions: Vec::new(),
        ..standings(champ, &lines, &given, ruleset, false)
    })
}

/// The class tables (CHAMP§9.3): each class scored alone, its cars placed
/// among themselves in the overall result, with the same ruleset. Each car's
/// place and points in the finest class it is in are copied onto its overall
/// lines.
fn add_classes(
    table: &mut Standings,
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
    season_over: bool,
) {
    let plain = Ruleset {
        car_classes: Vec::new(),
        categories: Vec::new(),
        class_tables: None,
        // The final phase decides the overall title only.
        playoffs: None,
        ..ruleset.clone()
    };
    let keys = match &ruleset.class_tables {
        Some(ids) => ids
            .iter()
            .map(|id| ClassKey {
                car_class: Some(id.clone()),
                category: None,
            })
            .filter(|k| champ.entries.iter().any(|e| k.holds(e)))
            .collect(),
        None => tables(&ruleset.car_classes, &ruleset.categories, &champ.entries),
    };
    for key in keys {
        // DISC§4.1: a table may retain its own results (the muscle cars' Pro/Am).
        let id = key.category.as_ref().or(key.car_class.as_ref());
        let plain = Ruleset {
            retained: id
                .and_then(|id| ruleset.retained_by_table.get(id))
                .copied()
                .unwrap_or(ruleset.retained),
            ..plain.clone()
        };
        let entries: Vec<_> = champ.entries.iter().filter(|e| key.holds(e)).cloned().collect();
        // Only the teams running in the class are on its table.
        let runs = |id: &String| entries.iter().any(|e| e.team_id.as_ref() == Some(id));
        let sub = Championship {
            team_ids: champ.team_ids.iter().filter(|id| runs(id)).cloned().collect(),
            entries,
            ..champ.clone()
        };
        let s = standings(&sub, &within_class(results, &sub), penalties, &plain, season_over);
        for scored in &s.sessions {
            let Some(overall) = table
                .sessions
                .iter_mut()
                .find(|o| o.round_id == scored.round_id && o.session == scored.session)
            else {
                continue;
            };
            for c in &scored.cars {
                if let Some(o) = overall.cars.iter_mut().find(|o| o.entry_id == c.entry_id) {
                    o.class_position = Some(c.position);
                    o.class_points = c.points;
                }
            }
        }
        table.classes.push(ClassStandings {
            key,
            drivers: s.drivers,
            teams: s.teams,
        });
    }
}

/// The lines of a class's cars, placed among themselves session by session,
/// in the order of the overall result.
pub(crate) fn within_class(results: &[ResultLine], class: &Championship) -> Vec<ResultLine> {
    let mut lines: Vec<ResultLine> = results
        .iter()
        .filter(|l| class.entries.iter().any(|e| e.id == l.entry_id))
        .cloned()
        .collect();
    lines.sort_by(|a, b| (&a.round_id, a.session, a.position).cmp(&(&b.round_id, b.session, b.position)));
    let mut place = 0;
    for i in 0..lines.len() {
        let first = i == 0 || (&lines[i - 1].round_id, lines[i - 1].session) != (&lines[i].round_id, lines[i].session);
        place = if first { 1 } else { place + 1 };
        lines[i].position = place;
    }
    lines
}

/// A driver's points and best finish in one round.
fn round_score(sessions: &[ScoredSession], round_id: &str, entry_id: &str) -> RoundScore {
    let mut points = 0.0;
    let mut best = None::<u32>;
    let mut main = None::<u32>;
    for s in sessions.iter().filter(|s| s.round_id == round_id) {
        for c in s.cars.iter().filter(|c| c.entry_id == entry_id) {
            points += c.points;
            if s.kind.is_race() && !c.dnf && !c.disqualified {
                best = Some(best.map_or(c.position, |b| b.min(c.position)));
                if s.kind == SessionKind::Race {
                    main = Some(main.map_or(c.position, |b| b.min(c.position)));
                }
            }
        }
    }
    RoundScore {
        round_id: round_id.to_string(),
        points: crate::scoring::round_points(points),
        best_position: best,
        main_position: main,
        dropped: false,
    }
}

/// Marks as dropped the round scores the ruleset does not retain, the rounds
/// in the calendar's order (CHAMP§9.1, DISC§4.1).
fn retain(rounds: &mut [RoundScore], rule: RetainedRounds) {
    match rule {
        RetainedRounds::All { dropped } => drop_worst(rounds, dropped as usize),
        RetainedRounds::Best { n } => {
            let len = rounds.len();
            drop_worst(rounds, len.saturating_sub(n as usize));
        }
        RetainedRounds::Halves { first, second } => {
            let (a, b) = rounds.split_at_mut((first.rounds as usize).min(rounds.len()));
            for (half, kept) in [(a, first.kept), (b, second.kept)] {
                let len = half.len();
                drop_worst(half, len.saturating_sub(kept as usize));
            }
        }
    }
}

/// Marks the `n` lowest round scores as dropped (CHAMP§9.1).
fn drop_worst(rounds: &mut [RoundScore], n: usize) {
    let mut order: Vec<usize> = (0..rounds.len()).collect();
    order.sort_by(|a, b| rounds[*a].points.total_cmp(&rounds[*b].points));
    for i in order.into_iter().take(n) {
        rounds[i].dropped = true;
    }
}

/// Points, then wins, second places and so on, then the most recent better
/// result, then the entry order.
fn rank_drivers(champ: &Championship, sessions: &[ScoredSession], drivers: &mut [DriverStanding]) {
    let counts: HashMap<String, Vec<u32>> = drivers
        .iter()
        .map(|d| {
            let per_place = (1..=champ.entries.len() as u32)
                .map(|p| finishes(sessions, &d.entry_id, p))
                .collect();
            (d.entry_id.clone(), per_place)
        })
        .collect();
    let entry_rank: HashMap<&str, usize> = champ
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| (e.id.as_str(), i))
        .collect();
    let guest = |id: &str| champ.entry(id).is_some_and(|e| e.guest);
    drivers.sort_by(|a, b| {
        guest(&a.entry_id)
            .cmp(&guest(&b.entry_id))
            .then_with(|| b.points.total_cmp(&a.points))
            .then_with(|| counts[&b.entry_id].cmp(&counts[&a.entry_id]))
            .then_with(|| recent_best(a, b))
            .then_with(|| entry_rank[a.entry_id.as_str()].cmp(&entry_rank[b.entry_id.as_str()]))
    });
    for (i, d) in drivers.iter_mut().enumerate() {
        d.position = i as u32 + 1;
    }
}

/// How many times `entry` finished `position` in a full race (sprints are not
/// wins).
fn finishes(sessions: &[ScoredSession], entry: &str, position: u32) -> u32 {
    sessions
        .iter()
        .filter(|s| s.kind == SessionKind::Race)
        .filter(|s| {
            s.cars
                .iter()
                .any(|c| c.entry_id == entry && c.position == position && !c.disqualified && !c.dnf)
        })
        .count() as u32
}

/// The better result in the most recent round where the two differ.
fn recent_best(a: &DriverStanding, b: &DriverStanding) -> std::cmp::Ordering {
    for (ra, rb) in a.rounds.iter().zip(&b.rounds).rev() {
        let pa = ra.best_position.unwrap_or(u32::MAX);
        let pb = rb.best_position.unwrap_or(u32::MAX);
        if pa != pb {
            return pa.cmp(&pb);
        }
    }
    std::cmp::Ordering::Equal
}

/// CHAMP§4.1: the sum of its drivers' points, or of its N best per session.
/// Every round counts (DISC§4.1), unless the title is the makes' (DISC§17.2):
/// their table then retains its results as the drivers' do.
fn team_standings(
    champ: &Championship,
    sessions: &[ScoredSession],
    penalties: &[Penalty],
    ruleset: &Ruleset,
    season_over: bool,
) -> Vec<TeamStanding> {
    if ruleset.team.no_standings {
        return Vec::new();
    }
    // The championship's list first, then a team set on an entry but missing
    // from it, which still counts — in entry order, so the result never
    // depends on a hash.
    let mut ids: Vec<&str> = champ.team_ids.iter().map(String::as_str).collect();
    for t in champ.entries.iter().filter_map(|e| e.team_id.as_deref()) {
        if !ids.contains(&t) {
            ids.push(t);
        }
    }
    let mut teams: Vec<TeamStanding> = ids
        .iter()
        .map(|team| {
            let (mut rounds, wins) = team_rounds(champ, team, sessions, ruleset);
            if season_over && ruleset.team.makes_title {
                retain(&mut rounds, ruleset.retained_rounds(champ.rounds.len() as u32));
            }
            let points = crate::scoring::round_points(rounds.iter().filter(|r| !r.dropped).map(|r| r.points).sum());
            let deductions: u32 = champ
                .entries
                .iter()
                .filter(|e| e.team_id.as_deref() == Some(team))
                .map(|e| deducted(penalties, &e.id))
                .sum();
            TeamStanding {
                team_id: (*team).to_string(),
                position: 0,
                points: points - f64::from(deductions),
                wins,
            }
        })
        .collect();
    // Points, wins, then the order of the championship's list.
    teams.sort_by(|a, b| b.points.total_cmp(&a.points).then(b.wins.cmp(&a.wins)));
    for (i, t) in teams.iter_mut().enumerate() {
        t.position = i as u32 + 1;
    }
    teams
}

/// A team's points in each round of the calendar, and its race wins. Its
/// N best cars of a session score (`best_per_session`), each at its own
/// place: a car left out frees no place for the next make (DISC§4.2).
fn team_rounds(
    champ: &Championship,
    team: &str,
    sessions: &[ScoredSession],
    ruleset: &Ruleset,
) -> (Vec<RoundScore>, u32) {
    let in_team = |entry: &str| champ.entry(entry).and_then(|e| e.team_id.as_deref()) == Some(team);
    let mut rounds: Vec<RoundScore> = champ
        .rounds
        .iter()
        .map(|r| RoundScore {
            round_id: r.id.clone(),
            points: 0.0,
            best_position: None,
            main_position: None,
            dropped: false,
        })
        .collect();
    let mut wins = 0;
    for s in sessions {
        let mut scores: Vec<f64> = s
            .cars
            .iter()
            .filter(|c| in_team(&c.entry_id))
            .map(|c| c.points)
            .collect();
        scores.sort_unstable_by(|a, b| b.total_cmp(a));
        if let Some(n) = ruleset.team.best_per_session {
            scores.truncate(n as usize);
        }
        if let Some(r) = rounds.iter_mut().find(|r| r.round_id == s.round_id) {
            r.points = crate::scoring::round_points(r.points + scores.iter().sum::<f64>());
        }
        let won = s
            .cars
            .iter()
            .any(|c| c.position == 1 && !c.disqualified && !c.dnf && in_team(&c.entry_id));
        if s.kind == SessionKind::Race && won {
            wins += 1;
        }
    }
    (rounds, wins)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::model::{Entry, PenaltySource, Round, SeasonSettings};
    use crate::ruleset::{builtin_by_id, EventScale, ScaleReach};

    pub(crate) fn entry(id: &str, team: Option<&str>) -> Entry {
        Entry {
            id: id.into(),
            is_player: id == "me",
            driver_name: id.into(),
            nationality: None,
            car_id: "car".into(),
            skin: None,
            team_id: team.map(str::to_string),
            ballast: 0,
            restrictor: 0,
            ai_level: None,
            aggression: None,
            hand_edited: Vec::new(),
            car_class: None,
            category: None,
            crew: Vec::new(),
            guest: false,
        }
    }

    pub(crate) fn round(id: &str) -> Round {
        Round {
            id: id.into(),
            track_id: "spa".into(),
            track_layout: None,
            date: None,
            date_note: None,
            name: None,
            overrides: Default::default(),
            weather_seed: 1,
            real_weather: None,
            real_date: None,
            format_overridden: false,
            days: Default::default(),
            sessions: crate::format::Template::GrandPrix.sessions(),
            event: None,
            teammate_qualifying: None,
            points_factor: None,
        }
    }

    pub(crate) fn champ(entries: Vec<Entry>, rounds: Vec<Round>) -> Championship {
        let mut team_ids: Vec<String> = entries.iter().filter_map(|e| e.team_id.clone()).collect();
        team_ids.dedup();
        Championship {
            id: "c".into(),
            name: "c".into(),
            description: String::new(),
            notes: String::new(),
            author: String::new(),
            state: Default::default(),
            ruleset_id: "builtin-gp-2025".into(),
            team_ids,
            settings: SeasonSettings::default(),
            generator: None,
            source: None,
            rounds,
            entries,
        }
    }

    /// A race finish in order: `ids[0]` won.
    pub(crate) fn race(round: &str, ids: &[&str]) -> Vec<ResultLine> {
        ids.iter()
            .enumerate()
            .map(|(i, id)| ResultLine {
                round_id: round.into(),
                session: 2,
                kind: SessionKind::Race,
                entry_id: (*id).into(),
                position: i as u32 + 1,
                laps: 10,
                best_lap_ms: Some(90_000 + i as u32),
                total_ms: 900_000 + i as u64 * 1000,
                dnf: false,
                laps_led: 0,
                lap_ends_ms: Vec::new(),
                second_best_lap_ms: None,
                stage_laps: Vec::new(),
                absent: false,
            })
            .collect()
    }

    pub(crate) fn penalty(entry: &str, round: &str, kind: PenaltyKind) -> Penalty {
        Penalty {
            id: format!("p-{entry}"),
            entry_id: entry.into(),
            round_id: round.into(),
            session: 2,
            kind,
            reason: "contact".into(),
            source: PenaltySource::Manual,
        }
    }

    fn f1() -> Ruleset {
        builtin_by_id("builtin-gp-2025").unwrap()
    }

    /// DISC§4.7: a guest races and scores nothing, for itself or its team;
    /// every point it would have had goes to the next car.
    #[test]
    fn a_guest_s_points_go_to_the_next_car() {
        let mut c = champ(
            vec![entry("g", Some("x")), entry("a", Some("y")), entry("b", Some("y"))],
            vec![round("r1")],
        );
        c.entries[0].guest = true;
        let mut rules = f1();
        rules.fastest_lap_points = 1;
        let s = standings(&c, &race("r1", &["g", "a", "b"]), &[], &rules, false);
        let points: Vec<(&str, f64)> = s.drivers.iter().map(|d| (d.entry_id.as_str(), d.points)).collect();
        assert_eq!(
            points,
            [("a", 26.0), ("b", 18.0), ("g", 0.0)],
            "the win's points to the second"
        );
        assert_eq!(s.sessions[0].cars[0].entry_id, "g", "it still finished first");
        assert_eq!(s.drivers[0].wins, 1, "the win counts for the first classified car");
        let theirs = s.teams.iter().find(|t| t.team_id == "y").unwrap();
        assert_eq!(theirs.wins, 1, "and for its team");
        let team = s.teams.iter().find(|t| t.team_id == "x").unwrap();
        assert_eq!((team.points, team.wins), (0.0, 0));
    }

    /// CHAMP§9.3: points by position, summed over the rounds.
    #[test]
    fn points_add_up_over_the_rounds() {
        let c = champ(vec![entry("a", None), entry("b", None)], vec![round("r1"), round("r2")]);
        let mut results = race("r1", &["a", "b"]);
        results.extend(race("r2", &["b", "a"]));
        let s = standings(&c, &results, &[], &f1(), false);
        assert_eq!(s.drivers[0].points, 43.0, "25 + 18");
        assert_eq!(s.rounds_run, 2);
    }

    /// Ties: most wins, then most second places; then the most recent better result.
    #[test]
    fn ties_go_to_wins_then_the_most_recent_result() {
        let c = champ(
            vec![entry("a", None), entry("b", None), entry("x", None)],
            vec![round("r1"), round("r2")],
        );
        // a: 1st then 3rd = 40; b: 2nd twice = 36; equal points need a
        // custom scale.
        let ruleset = Ruleset {
            points: vec![10.0, 5.0, 0.0],
            ..f1()
        };
        let mut results = race("r1", &["a", "b", "x"]);
        results.extend(race("r2", &["x", "b", "a"]));
        // a 10, b 10, x 10: a and x have a win each, b none.
        let s = standings(&c, &results, &[], &ruleset, false);
        let order: Vec<&str> = s.drivers.iter().map(|d| d.entry_id.as_str()).collect();
        assert_eq!(s.drivers[0].points, 10.0);
        assert_eq!(order[2], "b", "no win comes last");
        assert_eq!(
            order[0], "x",
            "x and a have one win and no second; x won the most recent round"
        );
    }

    /// CHAMP§10.2: a time penalty reorders the cars on the same lap, a points
    /// deduction lowers the total, a disqualification scores nothing.
    #[test]
    fn penalties_change_the_standings_without_running_again() {
        let c = champ(
            vec![entry("a", None), entry("b", None), entry("c", None)],
            vec![round("r1")],
        );
        let results = race("r1", &["a", "b", "c"]);
        let s = standings(
            &c,
            &results,
            &[penalty("a", "r1", PenaltyKind::TimeAdded { seconds: 5 })],
            &f1(),
            false,
        );
        let order: Vec<&str> = s.drivers.iter().map(|d| d.entry_id.as_str()).collect();
        assert_eq!(order, ["b", "c", "a"], "5 s behind two cars one second apart");

        let s = standings(
            &c,
            &results,
            &[penalty("a", "r1", PenaltyKind::Disqualified)],
            &f1(),
            false,
        );
        let a = s.drivers.iter().find(|d| d.entry_id == "a").unwrap();
        assert_eq!(a.points, 0.0, "disqualified");
        assert_eq!(s.drivers[0].entry_id, "b", "b inherits the win");
        assert_eq!(s.drivers[0].points, 25.0);

        let s = standings(
            &c,
            &results,
            &[penalty("a", "r1", PenaltyKind::PointsDeducted { points: 10 })],
            &f1(),
            false,
        );
        let a = s.drivers.iter().find(|d| d.entry_id == "a").unwrap();
        assert_eq!(a.points, 15.0, "25 - 10");
        assert_eq!(a.penalties.len(), 1, "the reason travels with the line");
    }

    /// Teams: the sum of their drivers, or of the N best per session.
    #[test]
    fn teams_sum_their_drivers_or_their_best() {
        let c = champ(
            vec![entry("a", Some("t1")), entry("b", Some("t1")), entry("c", Some("t2"))],
            vec![round("r1")],
        );
        let results = race("r1", &["a", "c", "b"]);
        let s = standings(&c, &results, &[], &f1(), false);
        assert_eq!(s.teams[0].team_id, "t1");
        assert_eq!(s.teams[0].points, 40.0, "25 + 15");
        let best_one = Ruleset {
            team: crate::ruleset::TeamScoring {
                best_per_session: Some(1),
                ..Default::default()
            },
            ..f1()
        };
        let s = standings(&c, &results, &[], &best_one, false);
        assert_eq!(s.teams[0].points, 25.0, "only the best result counts");
    }

    /// Dropped results apply only at the end of the season.
    #[test]
    fn dropped_results_wait_for_the_end_of_the_season() {
        let c = champ(vec![entry("a", None), entry("b", None)], vec![round("r1"), round("r2")]);
        let mut results = race("r1", &["a", "b"]);
        results.extend(race("r2", &["b", "a"]));
        let drop_one = Ruleset {
            dropped_results: 1,
            ..f1()
        };
        assert_eq!(standings(&c, &results, &[], &drop_one, false).drivers[0].points, 43.0);
        let over = standings(&c, &results, &[], &drop_one, true);
        assert_eq!(over.drivers[0].points, 25.0, "the 18 is dropped");
        assert!(over.drivers[0].rounds.iter().any(|r| r.dropped));
    }

    /// DISC§4.1 against the real thing: in 1988 Prost scored 105 points and
    /// Senna 94, but only the 11 best of 16 counted — 87 against 90, and
    /// Senna was champion.
    #[test]
    fn grand_prix_1988_crowns_senna_on_his_eleven_best() {
        // Each round: the finishing order down to the last of the two who
        // scored; `f` fills a place neither of them took. A retirement or a
        // disqualification (Senna in Brazil, both at Monza) is an absence.
        let rounds: [&[&str]; 16] = [
            &["prost"],                                  // Brazil
            &["senna", "prost"],                         // San Marino
            &["prost"],                                  // Monaco
            &["prost", "senna"],                         // Mexico
            &["senna", "prost"],                         // Canada
            &["senna", "prost"],                         // Detroit
            &["prost", "senna"],                         // France
            &["senna"],                                  // Britain
            &["senna", "prost"],                         // Germany
            &["senna", "prost"],                         // Hungary
            &["senna", "prost"],                         // Belgium
            &["f1"],                                     // Italy
            &["prost", "f1", "f2", "f3", "f4", "senna"], // Portugal
            &["prost", "f1", "f2", "senna"],             // Spain
            &["senna", "prost"],                         // Japan
            &["prost", "senna"],                         // Australia
        ];
        let ids: Vec<String> = (1..=16).map(|i| format!("r{i}")).collect();
        let entries = ["prost", "senna", "f1", "f2", "f3", "f4"]
            .map(|e| entry(e, None))
            .to_vec();
        let c = champ(entries, ids.iter().map(|r| round(r)).collect());
        let results: Vec<ResultLine> = rounds.iter().zip(&ids).flat_map(|(o, r)| race(r, o)).collect();
        let r = builtin_by_id("builtin-gp-1988").unwrap();
        let points = |s: &Standings, who: &str| s.drivers.iter().find(|d| d.entry_id == who).unwrap().points;

        let running = standings(&c, &results, &[], &r, false);
        assert_eq!(
            (points(&running, "prost"), points(&running, "senna")),
            (105.0, 94.0),
            "gross"
        );
        assert_eq!(running.drivers[0].entry_id, "prost", "ahead before the drops");

        let over = standings(&c, &results, &[], &r, true);
        assert_eq!(
            (points(&over, "prost"), points(&over, "senna")),
            (87.0, 90.0),
            "the 11 best"
        );
        assert_eq!(over.drivers[0].entry_id, "senna", "Senna is champion");
    }

    /// DISC§4.1: a season cut in two retains the best of each half, in the
    /// calendar's order.
    #[test]
    fn halves_retain_within_each_half() {
        let ids: Vec<String> = (1..=4).map(|i| format!("r{i}")).collect();
        let c = champ(
            vec![entry("a", None), entry("b", None)],
            ids.iter().map(|r| round(r)).collect(),
        );
        // a wins r1, r2 and r4 and is second in r3.
        let order: [&[&str]; 4] = [&["a", "b"], &["a", "b"], &["b", "a"], &["a", "b"]];
        let results: Vec<ResultLine> = order.iter().zip(&ids).flat_map(|(o, r)| race(r, o)).collect();
        let r = Ruleset {
            retained: crate::ruleset::Retained::Halves {
                first: crate::ruleset::Half { rounds: 2, kept: 1 },
                second: crate::ruleset::Half { rounds: 2, kept: 1 },
            },
            ..f1()
        };
        let s = standings(&c, &results, &[], &r, true);
        let a = s.drivers.iter().find(|d| d.entry_id == "a").unwrap();
        assert_eq!(a.points, 50.0, "one win per half, the second place of r3 dropped");
        let dropped: Vec<bool> = a.rounds.iter().map(|r| r.dropped).collect();
        assert_eq!(dropped, [true, false, true, false], "one dropped in each half");
    }

    /// DISC§4.2: under a condition, the fastest lap scores only within the
    /// first N, and nobody takes it in its place.
    #[test]
    fn the_fastest_lap_scores_only_within_the_ten() {
        let ids: Vec<String> = (1..=11).map(|i| format!("e{i}")).collect();
        let c = champ(ids.iter().map(|e| entry(e, None)).collect(), vec![round("r1")]);
        let order: Vec<&str> = ids.iter().map(String::as_str).collect();
        let mut results = race("r1", &order);
        results[10].best_lap_ms = Some(1); // the eleventh sets it
        let r = builtin_by_id("builtin-gp-2020").unwrap();
        let s = standings(&c, &results, &[], &r, false);
        let total: f64 = s.drivers.iter().map(|d| d.points).sum();
        assert_eq!(total, 101.0, "the scale alone: no point for the fastest lap");
        results[10].best_lap_ms = Some(90_010);
        results[9].best_lap_ms = Some(1); // now the tenth
        let s = standings(&c, &results, &[], &r, false);
        let tenth = s.drivers.iter().find(|d| d.entry_id == "e10").unwrap();
        assert_eq!(tenth.points, 2.0, "1 + the fastest lap");
    }

    /// DISC§4.2: the last round of the calendar counts double in 2014, and a
    /// season without a constructors' title has no teams' standings.
    #[test]
    fn the_last_round_counts_double_and_early_seasons_have_no_teams() {
        let c = champ(
            vec![entry("a", Some("t")), entry("b", Some("t"))],
            vec![round("r1"), round("r2")],
        );
        let mut results = race("r1", &["a", "b"]);
        results.extend(race("r2", &["a", "b"]));
        let s = standings(&c, &results, &[], &builtin_by_id("builtin-gp-2014").unwrap(), false);
        assert_eq!(s.drivers[0].points, 75.0, "25 + 2 × 25");
        let s = standings(&c, &results, &[], &builtin_by_id("builtin-gp-1955").unwrap(), false);
        assert!(s.teams.is_empty(), "no constructors' title before 1958");
    }

    /// The pole and the fastest lap score on top of the finish.
    #[test]
    fn pole_and_fastest_lap_score() {
        let c = champ(vec![entry("a", None), entry("b", None)], vec![round("r1")]);
        let mut results = race("r1", &["a", "b"]);
        // b qualified first and set the fastest lap.
        results[1].best_lap_ms = Some(80_000);
        for (i, id) in ["b", "a"].iter().enumerate() {
            results.push(ResultLine {
                round_id: "r1".into(),
                session: 1,
                kind: SessionKind::Qualifying,
                entry_id: (*id).into(),
                position: i as u32 + 1,
                laps: 3,
                best_lap_ms: Some(85_000),
                total_ms: 0,
                dnf: false,
                laps_led: 0,
                lap_ends_ms: Vec::new(),
                second_best_lap_ms: None,
                stage_laps: Vec::new(),
                absent: false,
            });
        }
        let r = Ruleset {
            pole_points: 1,
            fastest_lap_points: 1,
            ..f1()
        };
        let s = standings(&c, &results, &[], &r, false);
        let b = s.drivers.iter().find(|d| d.entry_id == "b").unwrap();
        assert_eq!(b.points, 20.0, "18 + pole + fastest lap");
    }

    /// A round of the drawn-reverse-grid cup: one qualifying (rank 1), race 1
    /// (rank 2) and race 2 (rank 3).
    fn cup_round() -> (Championship, Vec<ResultLine>) {
        let mut r = round("r1");
        r.sessions = crate::format::Template::OneMakeReverseGrid.sessions();
        let c = champ(vec![entry("a", None), entry("b", None), entry("c", None)], vec![r]);
        let mut results = race("r1", &["a", "b", "c"]);
        results.extend(race("r1", &["b", "a", "c"]).into_iter().map(|mut l| {
            l.session = 3;
            l
        }));
        results.extend(race("r1", &["c", "a", "b"]).into_iter().map(|mut l| {
            l.session = 1;
            l.kind = SessionKind::Qualifying;
            l
        }));
        (c, results)
    }

    /// CHAMP§14.2: the evolution is counted from before the last round run,
    /// whatever rounds are still to come; one round alone has none.
    #[test]
    fn the_standings_before_the_last_round_leave_it_out() {
        let c = champ(
            vec![entry("a", None), entry("b", None)],
            vec![round("r1"), round("r2"), round("r3")],
        );
        let r = Ruleset {
            points: vec![10.0, 6.0],
            ..Ruleset::default()
        };
        let mut results = race("r1", &["a", "b"]);
        assert!(before_last_round(&c, &results, &[], &r).is_none(), "nothing before it");
        results.extend(race("r2", &["b", "a"]));
        let before = before_last_round(&c, &results, &[], &r).expect("a round before");
        assert_eq!((points_of(&before, "a"), points_of(&before, "b")), (10.0, 6.0));
        assert_eq!(before.rounds_run, 1);
    }

    /// CHAMP§9.3: a sprint won is not a win, on the line of a round either.
    #[test]
    fn a_sprint_won_is_no_main_race_won() {
        let c = champ(vec![entry("a", None), entry("b", None)], vec![round("r1")]);
        let mut results = race("r1", &["b", "a"]);
        results.extend(race("r1", &["a", "b"]).into_iter().map(|mut l| {
            l.session = 1;
            l.kind = SessionKind::SprintRace;
            l
        }));
        let s = standings(&c, &results, &[], &Ruleset::default(), false);
        let a = &s.drivers.iter().find(|d| d.entry_id == "a").unwrap().rounds[0];
        assert_eq!((a.best_position, a.main_position), (Some(1), Some(2)));
    }

    fn points_of(s: &Standings, id: &str) -> f64 {
        s.drivers.iter().find(|d| d.entry_id == id).unwrap().points
    }

    /// DISC§10.2: each race of a round its own scale, the fastest of each
    /// qualifying its points, and the fastest lap of the round's races one
    /// point, once.
    #[test]
    fn a_cup_round_scores_each_race_on_its_scale() {
        let (c, mut results) = cup_round();
        // c sets the fastest lap of race 2, quicker than anything in race 1.
        results
            .iter_mut()
            .find(|l| l.session == 3 && l.entry_id == "c")
            .unwrap()
            .best_lap_ms = Some(70_000);
        let r = Ruleset {
            points: vec![10.0, 8.0, 6.0],
            points_by_race: vec![vec![12.0, 10.0, 8.0], vec![]],
            qualifying_points: 2,
            round_fastest_lap_points: 1,
            ..Ruleset::default()
        };
        let s = standings(&c, &results, &[], &r, false);
        assert_eq!(
            points_of(&s, "a"),
            12.0 + 8.0,
            "race 1 on its own scale, race 2 on the usual"
        );
        assert_eq!(points_of(&s, "b"), 10.0 + 10.0);
        assert_eq!(
            points_of(&s, "c"),
            8.0 + 6.0 + 2.0 + 1.0,
            "qualifying first and the round's fastest lap"
        );
        let single = Ruleset {
            points_by_race: vec![vec![99.0, 99.0, 99.0]],
            ..r
        };
        let mut one = round("r2");
        one.sessions = crate::format::Template::GrandPrix.sessions();
        let c1 = champ(vec![entry("a", None), entry("b", None)], vec![one]);
        let s1 = standings(&c1, &race("r2", &["a", "b"]), &[], &single, false);
        assert_eq!(
            points_of(&s1, "a"),
            10.0 + 1.0,
            "a round of one race takes the usual scale"
        );
    }

    /// DISC§11.3: qualifying by driver, the qualifying points go once to
    /// the best average of the round's sessions, not to the fastest of each.
    #[test]
    fn by_driver_the_qualifying_point_goes_to_the_best_average() {
        use crate::model::Session;
        let mut r = round("r1");
        r.sessions = vec![
            Session::new(SessionKind::Qualifying, None),
            Session::new(SessionKind::Qualifying, None),
            Session::new(SessionKind::Race, None),
        ];
        let c = champ(vec![entry("a", None), entry("b", None)], vec![r]);
        let quali = |session, times: [u32; 2]| {
            race("r1", &["a", "b"]).into_iter().zip(times).map(move |(mut l, ms)| {
                l.session = session;
                l.kind = SessionKind::Qualifying;
                l.best_lap_ms = Some(ms);
                l
            })
        };
        // a is fastest in the first session, b on average.
        let mut results: Vec<ResultLine> = quali(0, [90_000, 92_000]).chain(quali(1, [99_000, 93_000])).collect();
        results.extend(race("r1", &["a", "b"]));
        let r = Ruleset {
            points: vec![0.0],
            qualifying_points: 1,
            qualifying_by_driver: true,
            ..Ruleset::default()
        };
        let s = standings(&c, &results, &[], &r, false);
        assert_eq!(
            (points_of(&s, "a"), points_of(&s, "b")),
            (0.0, 1.0),
            "the best average only"
        );
    }

    /// DISC§11.4: by driver, a pole point goes to the car the grid puts first,
    /// the best lap of all the sessions, not to the fastest of the last one.
    #[test]
    fn by_driver_the_pole_point_goes_to_the_best_lap_of_the_sessions() {
        use crate::model::Session;
        let mut r = round("r1");
        r.sessions = vec![
            Session::new(SessionKind::Qualifying, None),
            Session::new(SessionKind::Qualifying, None),
            Session::new(SessionKind::Race, None),
        ];
        let c = champ(vec![entry("a", None), entry("b", None)], vec![r]);
        let quali = |session, times: [u32; 2]| {
            race("r1", &["a", "b"]).into_iter().zip(times).map(move |(mut l, ms)| {
                l.session = session;
                l.kind = SessionKind::Qualifying;
                l.best_lap_ms = Some(ms);
                l
            })
        };
        // b is fastest in the last session, a over the two.
        let mut results: Vec<ResultLine> = quali(0, [90_000, 92_000]).chain(quali(1, [99_000, 93_000])).collect();
        results.extend(race("r1", &["a", "b"]));
        let r = Ruleset {
            points: vec![0.0],
            pole_points: 1,
            qualifying_by_driver: true,
            ..Ruleset::default()
        };
        let s = standings(&c, &results, &[], &r, false);
        assert_eq!(
            (points_of(&s, "a"), points_of(&s, "b")),
            (1.0, 0.0),
            "the car on pole only"
        );
    }

    /// DISC§10.2: the most laps led of a race scores, at equal laps the better
    /// placed; nobody when no lap was counted.
    #[test]
    fn the_most_laps_led_score() {
        let (c, mut results) = cup_round();
        let r = Ruleset {
            points: vec![1.0],
            most_laps_led_points: 10,
            ..Ruleset::default()
        };
        assert_eq!(
            points_of(&standings(&c, &results, &[], &r, false), "c"),
            0.0,
            "no lap counted"
        );
        for (session, id, led) in [(2, "b", 6), (2, "c", 4), (3, "a", 5), (3, "c", 5)] {
            results
                .iter_mut()
                .find(|l| l.session == session && l.entry_id == id)
                .unwrap()
                .laps_led = led;
        }
        let s = standings(&c, &results, &[], &r, false);
        assert_eq!(points_of(&s, "b"), 10.0 + 1.0, "most laps in race 1, winner of race 2");
        assert_eq!(
            points_of(&s, "a"),
            1.0 + 10.0,
            "winner of race 1, tie in race 2 won by placing"
        );
        assert_eq!(points_of(&s, "c"), 0.0);
    }

    /// DISC§4.2: every car that led a lap of a race scores the point once,
    /// whatever the laps; a sprint race gives none.
    #[test]
    fn a_lap_led_scores_once_and_never_in_a_sprint() {
        let (c, mut results) = cup_round();
        let r = Ruleset {
            points: vec![1.0],
            lap_led_points: 1,
            ..Ruleset::default()
        };
        for (session, id, led) in [(2, "a", 3), (2, "b", 1), (3, "b", 5)] {
            results
                .iter_mut()
                .find(|l| l.session == session && l.entry_id == id)
                .unwrap()
                .laps_led = led;
        }
        let s = standings(&c, &results, &[], &r, false);
        assert_eq!(
            points_of(&s, "a"),
            1.0 + 1.0,
            "winner of race 1, one lap point however many laps"
        );
        assert_eq!(
            points_of(&s, "b"),
            1.0 + 1.0 + 1.0,
            "a lap point in each race, winner of race 2"
        );
        assert_eq!(points_of(&s, "c"), 0.0, "never led");
        for l in results.iter_mut().filter(|l| l.session == 3) {
            l.kind = SessionKind::SprintRace;
        }
        let s = standings(&c, &results, &[], &r, false);
        assert_eq!(points_of(&s, "b"), 1.0 + 1.0, "the sprint's lap led gives nothing");
    }

    /// DISC§4.5: the round's event chooses the scale, and its points on the
    /// way go to the order when the leader first crosses the line past that
    /// share of its race: by laps completed, then by when.
    #[test]
    fn an_event_scores_its_own_scale_and_its_points_on_the_way() {
        let mut r1 = round("r1");
        r1.event = Some("24h".into());
        let c = champ(vec![entry("a", None), entry("b", None), entry("c", None)], vec![r1]);
        let mut lines = race("r1", &["a", "b", "c"]);
        // a: laps of 100 s; b led early then slowed; c a lap down from the start.
        lines[0].lap_ends_ms = vec![100_000, 200_000, 300_000, 400_000];
        lines[1].lap_ends_ms = vec![90_000, 180_000, 330_000, 480_000];
        lines[2].lap_ends_ms = vec![150_000, 300_000, 450_000];
        let r = Ruleset {
            points: vec![1.0, 1.0, 1.0],
            events: vec![EventScale {
                id: "24h".into(),
                name: None,
                race_minutes: Some(1440),
                race_km: None,
                points: vec![25.0, 18.0, 15.0],
                intermediate: vec![crate::ruleset::Intermediate {
                    at_share: 0.5,
                    points: vec![12.0, 9.0, 7.0],
                }],
                mandatory_stop: None,
                qualifying_scale: Vec::new(),
                params: Default::default(),
                points_factor: None,
            }],
            ..Ruleset::default()
        };
        let s = standings(&c, &lines, &[], &r, false);
        // Half of a's 400 s is 200 s: a crosses then with 2 laps, b had its 2
        // at 180 s, c 1 lap.
        assert_eq!(points_of(&s, "b"), 18.0 + 12.0, "ahead at half distance");
        assert_eq!(points_of(&s, "a"), 25.0 + 9.0);
        assert_eq!(points_of(&s, "c"), 15.0 + 7.0);
    }

    /// CHAMP§9.3: each category scored alone, its cars placed among
    /// themselves with the same scale; the overall table stays, and each
    /// overall line carries its place and points in its class.
    #[test]
    fn each_class_has_its_own_standings() {
        let mut entries: Vec<Entry> = ["a", "b", "c", "d"].iter().map(|id| entry(id, None)).collect();
        for (e, cat) in entries.iter_mut().zip(["pro", "bronze", "pro", "bronze"]) {
            e.category = Some(cat.into());
        }
        let c = champ(entries, vec![round("r1")]);
        let r = Ruleset {
            points: vec![10.0, 8.0, 6.0, 4.0],
            categories: ["pro", "gold", "bronze"]
                .map(|id| crate::classes::DriverCategory {
                    id: id.into(),
                    name: None,
                    ai_level: [0, 100],
                })
                .to_vec(),
            ..Ruleset::default()
        };
        let s = standings(&c, &race("r1", &["a", "b", "c", "d"]), &[], &r, false);
        assert_eq!(points_of(&s, "b"), 8.0, "overall untouched");
        let keys: Vec<Option<&str>> = s.classes.iter().map(|t| t.key.category.as_deref()).collect();
        assert_eq!(
            keys,
            [Some("pro"), Some("bronze")],
            "the categories some car is in, in the ruleset's order"
        );
        let bronze = &s.classes[1].drivers;
        assert_eq!(
            (bronze[0].entry_id.as_str(), bronze[0].points),
            ("b", 10.0),
            "first of its class"
        );
        assert_eq!((bronze[1].entry_id.as_str(), bronze[1].points), ("d", 8.0));
        let line = s.sessions[0].cars.iter().find(|x| x.entry_id == "d").unwrap();
        assert_eq!(
            (line.class_position, line.class_points),
            (Some(2), 8.0),
            "the class on the overall line"
        );
    }

    /// DISC§12.2: a full qualifying scale scores every place, not only the
    /// fastest.
    #[test]
    fn a_full_qualifying_scale_scores_every_place() {
        let (c, results) = cup_round();
        let r = Ruleset {
            points: vec![0.0],
            qualifying_points: 9,
            qualifying_scale: vec![35.0, 32.0],
            ..Ruleset::default()
        };
        let s = standings(&c, &results, &[], &r, false);
        assert_eq!(
            (points_of(&s, "c"), points_of(&s, "a"), points_of(&s, "b")),
            (35.0, 32.0, 0.0),
            "each place its points, past the scale nothing, the single point unused"
        );
    }

    /// DISC§12.2: a ruleset may class only the car classes it names, without
    /// category tables (Group C: the C2 cup, never a C1 table).
    #[test]
    fn only_the_named_classes_get_a_table() {
        let mut entries: Vec<Entry> = ["a", "b", "c"].iter().map(|id| entry(id, None)).collect();
        for (e, class) in entries.iter_mut().zip(["c1", "c2", "c2"]) {
            e.car_class = Some(class.into());
            e.category = Some("bronze".into());
        }
        let c = champ(entries, vec![round("r1")]);
        let class = |id: &str| crate::classes::CarClass {
            id: id.into(),
            name: None,
            classes: Vec::new(),
            years: None,
            tags: Vec::new(),
            families: Vec::new(),
            qualifying_category: None,
            crew_requires: None,
        };
        let r = Ruleset {
            points: vec![10.0, 8.0, 6.0],
            car_classes: vec![class("c1"), class("c2")],
            categories: vec![crate::classes::DriverCategory {
                id: "bronze".into(),
                name: None,
                ai_level: [0, 100],
            }],
            class_tables: Some(vec!["c2".into()]),
            ..Ruleset::default()
        };
        let s = standings(&c, &race("r1", &["a", "b", "c"]), &[], &r, false);
        let keys: Vec<_> = s.classes.iter().map(|t| t.key.clone()).collect();
        assert_eq!(
            keys,
            [ClassKey {
                car_class: Some("c2".into()),
                category: None
            }],
            "the C2 table alone"
        );
        assert_eq!(s.classes[0].drivers[0].points, 10.0, "b wins its class");
        assert_eq!(points_of(&s, "b"), 8.0, "and is second overall");
    }

    /// CHAMP§9.3: a class's teams table holds the teams running in that class.
    #[test]
    fn a_class_table_lists_its_own_teams_only() {
        let mut entries: Vec<Entry> = [("a", "one"), ("b", "two")]
            .iter()
            .map(|(id, team)| entry(id, Some(team)))
            .collect();
        for (e, class) in entries.iter_mut().zip(["c1", "c2"]) {
            e.car_class = Some(class.into());
        }
        let mut c = champ(entries, vec![round("r1")]);
        c.team_ids = vec!["one".into(), "two".into()];
        let class = |id: &str| crate::classes::CarClass {
            id: id.into(),
            name: None,
            classes: Vec::new(),
            years: None,
            tags: Vec::new(),
            families: Vec::new(),
            qualifying_category: None,
            crew_requires: None,
        };
        let r = Ruleset {
            points: vec![10.0, 8.0],
            car_classes: vec![class("c1"), class("c2")],
            ..Ruleset::default()
        };
        let s = standings(&c, &race("r1", &["a", "b"]), &[], &r, false);
        let teams: Vec<Vec<&str>> = s
            .classes
            .iter()
            .map(|t| t.teams.iter().map(|x| x.team_id.as_str()).collect())
            .collect();
        assert_eq!(teams, [vec!["one"], vec!["two"]], "each class its own teams");
        assert_eq!(s.teams.len(), 2, "the overall table keeps them all");
    }

    /// A round of three races (the 2021 tier 3): one qualifying (rank 1),
    /// two sprints (ranks 2, 3) and the feature race (rank 4), each won by
    /// `wins[k]`, the qualifying topped by `pole`.
    fn three_races(pole: &str, wins: [&str; 3]) -> (Championship, Vec<ResultLine>) {
        let mut r = round("r1");
        r.sessions = crate::format::Template::ThreeRacesReversed.sessions();
        let c = champ(vec![entry("a", None), entry("b", None)], vec![r]);
        let other = |w: &str| if w == "a" { "b" } else { "a" };
        let mut results: Vec<ResultLine> = race("r1", &[pole, other(pole)])
            .into_iter()
            .map(|mut l| {
                l.session = 1;
                l.kind = SessionKind::Qualifying;
                l
            })
            .collect();
        for (k, w) in wins.iter().enumerate() {
            results.extend(race("r1", &[w, other(w)]).into_iter().map(|mut l| {
                l.session = k + 2;
                l.kind = if k < 2 {
                    SessionKind::SprintRace
                } else {
                    SessionKind::Race
                };
                l
            }));
        }
        (c, results)
    }

    /// DISC§14.2: race bonuses score race by race — the fastest lap of a
    /// sprint too — and the pole only in the race the ruleset names.
    #[test]
    fn the_bonuses_score_race_by_race() {
        let (c, mut results) = three_races("b", ["a", "a", "a"]);
        // The winner sets the fastest lap of each race (`race` gives it the
        // smallest best lap).
        let r = builtin_by_id("builtin-formula-f3_2021").unwrap();
        let s = standings(&c, &results, &[], &r, false);
        assert_eq!(
            points_of(&s, "a"),
            15.0 + 15.0 + 25.0 + 3.0 * 2.0,
            "three wins, three fastest laps"
        );
        assert_eq!(
            points_of(&s, "b"),
            12.0 + 12.0 + 18.0 + 4.0,
            "the pole, given in the feature race"
        );
        // b sets the fastest lap of race 1.
        results
            .iter_mut()
            .find(|l| l.session == 2 && l.entry_id == "b")
            .unwrap()
            .best_lap_ms = Some(1);
        let s = standings(&c, &results, &[], &r, false);
        assert_eq!(points_of(&s, "b"), 12.0 + 12.0 + 18.0 + 4.0 + 2.0);
    }

    /// DISC§14.2: a race's bonuses are its own by its place in the round,
    /// not by how many races have run — a sprint left unrun leaves the
    /// feature race its pole.
    #[test]
    fn a_race_keeps_its_bonuses_when_an_earlier_one_did_not_run() {
        let (c, results) = three_races("b", ["a", "a", "a"]);
        let without_race_1: Vec<ResultLine> = results.into_iter().filter(|l| l.session != 2).collect();
        let r = builtin_by_id("builtin-formula-f3_2021").unwrap();
        let s = standings(&c, &without_race_1, &[], &r, false);
        assert_eq!(
            points_of(&s, "b"),
            12.0 + 18.0 + 4.0,
            "race 2, then race 3 with the pole"
        );
    }

    /// DISC§14.2: the fastest lap of the 2005-2011 tier 2 scores only for a
    /// driver who covered 90 % of the winner's laps, and nobody gets it in
    /// their place.
    #[test]
    fn the_fastest_lap_needs_ninety_percent_of_the_laps() {
        let c = champ(vec![entry("a", None), entry("b", None)], vec![round("r1")]);
        let mut results = race("r1", &["a", "b"]);
        results[1].best_lap_ms = Some(1);
        results[1].laps = 8; // 80 % of the winner's 10
        let r = Ruleset {
            race_bonuses: vec![crate::ruleset::RaceBonus {
                pole: 0,
                fastest_lap: 2,
            }],
            fastest_lap_min_laps_percent: Some(90),
            ..f1()
        };
        let s = standings(&c, &results, &[], &r, false);
        assert_eq!(points_of(&s, "b"), 18.0, "no fastest lap at 80 %");
        assert_eq!(points_of(&s, "a"), 25.0, "nor for anyone else");
        results[1].laps = 9;
        let s = standings(&c, &results, &[], &r, false);
        assert_eq!(points_of(&s, "b"), 20.0, "90 % is enough");
    }

    /// DISC§14.2: a round may count its points several times, in place of
    /// the ruleset's last-round factor.
    #[test]
    fn a_round_counts_its_points_by_its_own_factor() {
        let mut double = round("r1");
        double.points_factor = Some(2.0);
        let mut single = round("r2");
        single.points_factor = Some(1.0);
        let c = champ(vec![entry("a", None), entry("b", None)], vec![double, single]);
        let mut results = race("r1", &["a", "b"]);
        results.extend(race("r2", &["a", "b"]));
        let s = standings(&c, &results, &[], &builtin_by_id("builtin-gp-2014").unwrap(), false);
        assert_eq!(
            points_of(&s, "a"),
            75.0,
            "2 × 25, then 25: the round's own 1 beats the double last"
        );
    }

    fn scored(lines: &[ResultLine], r: &Ruleset) -> Standings {
        let c = champ(
            lines.iter().map(|l| entry(&l.entry_id, None)).collect(),
            vec![round("r1")],
        );
        standings(&c, lines, &[], r, false)
    }

    /// CHAMP§14.4bis: a player who skipped the round scores nothing, even
    /// where every starter does, a participation is paid, or heats give a
    /// classification of their own.
    #[test]
    fn a_driver_absent_from_a_race_scores_nothing() {
        let mut lines = race("r1", &["a", "b", "c"]);
        (lines[2].dnf, lines[2].absent) = (true, true);
        for reach in [ScaleReach::RepeatLast, ScaleReach::FieldSize] {
            let r = Ruleset {
                points: vec![50.0, 40.0],
                participation_points: 1,
                reach,
                ..Ruleset::default()
            };
            assert_eq!(points_of(&scored(&lines, &r), "c"), 0.0, "{reach:?}");
        }
    }

    /// DISC§4.2: when every starter scores, a place past the scale takes its
    /// last value, and a car that retired scores the place it was classified.
    #[test]
    fn every_starter_scores_its_place_when_the_scale_says_so() {
        let mut lines = race("r1", &["a", "b", "c", "d", "e"]);
        lines[4].dnf = true;
        let repeat = Ruleset {
            points: vec![50.0, 40.0, 35.0],
            reach: ScaleReach::RepeatLast,
            ..Ruleset::default()
        };
        let s = scored(&lines, &repeat);
        assert_eq!(points_of(&s, "d"), 35.0, "past the scale: its last value");
        assert_eq!(points_of(&s, "e"), 35.0, "retired, it still scores its place");
        let field = Ruleset {
            reach: ScaleReach::FieldSize,
            ..Ruleset::default()
        };
        let s = scored(&lines, &field);
        assert_eq!(points_of(&s, "a"), 5.0, "five cars: five to the winner");
        assert_eq!(points_of(&s, "e"), 1.0, "one to the last");
        let listed = Ruleset {
            points: vec![50.0, 40.0, 35.0, 30.0, 25.0],
            ..Ruleset::default()
        };
        assert_eq!(
            points_of(&scored(&lines, &listed), "e"),
            0.0,
            "as written, a retirement scores nothing"
        );
    }

    /// DISC§4.2: the winner of a race scores its bonus; a sprint's does not.
    #[test]
    fn a_win_scores_its_bonus_in_a_race_only() {
        let r = Ruleset {
            points: vec![10.0, 5.0],
            win_points: 3,
            ..Ruleset::default()
        };
        let lines = race("r1", &["a", "b"]);
        assert_eq!(points_of(&scored(&lines, &r), "a"), 13.0);
        let sprint: Vec<ResultLine> = lines
            .into_iter()
            .map(|l| ResultLine {
                kind: SessionKind::SprintRace,
                ..l
            })
            .collect();
        assert_eq!(points_of(&scored(&sprint, &r), "a"), 10.0, "no bonus in a sprint");
    }

    /// DISC§4.8: a stage scores the order as the leader completes its lap,
    /// and its first is named for the final phase.
    #[test]
    fn a_stage_scores_the_order_on_its_lap() {
        let mut lines = race("r1", &["a", "b", "c"]);
        // Four laps: at the end of the second, b was ahead on its own times.
        lines[0].lap_ends_ms = vec![100_000, 200_000, 300_000, 400_000];
        lines[1].lap_ends_ms = vec![90_000, 180_000, 330_000, 480_000];
        lines[2].lap_ends_ms = vec![150_000, 300_000, 450_000];
        let r = Ruleset {
            points: vec![1.0, 1.0, 1.0],
            stages: vec![crate::ruleset::Intermediate {
                at_share: 0.5,
                points: vec![10.0, 9.0, 8.0],
            }],
            ..Ruleset::default()
        };
        let s = scored(&lines, &r);
        assert_eq!(points_of(&s, "b"), 11.0, "first at the end of lap 2");
        assert_eq!(points_of(&s, "a"), 10.0);
        assert_eq!(points_of(&s, "c"), 9.0, "a lap down, third");
        assert_eq!(s.sessions[0].stage_winners, ["b"], "the stage's first named");
    }

    /// DISC§4.8: a stage ended by a caution on the first racing lap, before any
    /// was completed, goes by the order at the end of that lap; it once stopped
    /// the whole championship from being scored.
    #[test]
    fn a_stage_ended_on_the_first_lap_scores_the_order_at_its_end() {
        let mut lines = race("r1", &["a", "b"]);
        lines[0].lap_ends_ms = vec![100_000, 200_000, 300_000];
        lines[1].lap_ends_ms = vec![90_000, 210_000, 310_000];
        lines[0].stage_laps = vec![0];
        let r = Ruleset {
            stages: vec![crate::ruleset::Intermediate {
                at_share: 0.5,
                points: vec![10.0, 9.0],
            }],
            ..Ruleset::default()
        };
        assert_eq!(scored(&lines, &r).sessions[0].stage_winners, ["b"]);
    }

    /// DISC§6.6: laps lost unscored cost the car its place, its laps led and
    /// the stage it was first of.
    #[test]
    fn laps_lost_unscored_cost_the_place_the_laps_led_and_the_stage() {
        let mut lines = race("r1", &["a", "b"]);
        for (l, ends) in lines.iter_mut().zip([
            [100_000, 200_000, 300_000, 400_000],
            [110_000, 210_000, 310_000, 410_000],
        ]) {
            (l.laps, l.total_ms, l.lap_ends_ms) = (4, ends[3], ends.to_vec());
        }
        lines[0].laps_led = 4;
        let r = Ruleset {
            points: vec![5.0, 1.0],
            lap_led_points: 1,
            stages: vec![crate::ruleset::Intermediate {
                at_share: 0.5,
                points: vec![10.0, 9.0],
            }],
            ..Ruleset::default()
        };
        let lost = penalty("a", "r1", PenaltyKind::LapsLost { laps: 1, after: 1 });
        let c = champ(vec![entry("a", None), entry("b", None)], vec![round("r1")]);
        let s = standings(&c, &lines, &[lost], &r, false);
        assert_eq!(
            s.sessions[0].stage_winners,
            ["b"],
            "the stage's second lap: a had one scored"
        );
        assert_eq!(points_of(&s, "b"), 16.0, "the race, the stage and a lap led");
        assert_eq!(points_of(&s, "a"), 11.0, "second of both, its first lap led");
    }

    /// DISC§4.8: a stage a caution ended early scores the order at that lap, not
    /// at the scheduled one.
    #[test]
    fn a_stage_ended_early_scores_the_order_on_the_lap_the_caution_ended_it() {
        let mut lines = race("r1", &["a", "b", "c"]);
        lines[0].lap_ends_ms = vec![100_000, 200_000, 300_000, 400_000];
        lines[1].lap_ends_ms = vec![90_000, 180_000, 330_000, 480_000];
        lines[2].lap_ends_ms = vec![150_000, 300_000, 450_000];
        let r = Ruleset {
            points: vec![1.0, 1.0, 1.0],
            stages: vec![crate::ruleset::Intermediate {
                at_share: 0.5,
                points: vec![10.0, 9.0, 8.0],
            }],
            ..Ruleset::default()
        };
        for l in &mut lines {
            l.stage_laps = vec![3];
        }
        let s = scored(&lines, &r);
        assert_eq!(
            s.sessions[0].stage_winners,
            ["a"],
            "the stage ended on lap 3, not on the scheduled lap 2"
        );
        assert_eq!(points_of(&s, "a"), 11.0, "first at the end of lap 3");
        assert_eq!(points_of(&s, "b"), 10.0, "then b, a lap down, who finished lap 2 first");
        assert_eq!(points_of(&s, "c"), 9.0);
        for l in &mut lines {
            l.stage_laps = Vec::new();
        }
        assert_eq!(
            scored(&lines, &r).sessions[0].stage_winners,
            ["b"],
            "no lap from the referee: the scheduled one"
        );
    }

    /// DISC§15.2: an event that scores every place of its qualifying gives no
    /// pole point on top; another round keeps it.
    #[test]
    fn an_event_scores_its_qualifying_in_place_of_the_pole() {
        let mut indy = round("r1");
        indy.event = Some("500".into());
        let c = champ(vec![entry("a", None), entry("b", None)], vec![indy, round("r2")]);
        let mut lines = Vec::new();
        for r in ["r1", "r2"] {
            for (kind, session) in [(SessionKind::Qualifying, 1), (SessionKind::Race, 2)] {
                lines.extend(
                    race(r, &["a", "b"])
                        .into_iter()
                        .map(|l| ResultLine { kind, session, ..l }),
                );
            }
        }
        let r = Ruleset {
            points: vec![0.0],
            pole_points: 1,
            events: vec![EventScale {
                id: "500".into(),
                qualifying_scale: vec![12.0, 11.0],
                ..EventScale::default()
            }],
            ..Ruleset::default()
        };
        let s = standings(&c, &lines, &[], &r, false);
        assert_eq!(s.drivers[0].rounds[0].points, 12.0, "its qualifying, no pole point");
        assert_eq!(s.drivers[0].rounds[1].points, 1.0, "another round: the pole");
        assert_eq!(points_of(&s, "b"), 11.0);
    }

    /// DISC§4.1: a class table retains its own best results, the overall
    /// table all of them.
    #[test]
    fn a_class_table_retains_its_own_results() {
        let mut a = entry("a", None);
        a.category = Some("pro_am".into());
        let c = champ(vec![a, entry("b", None)], vec![round("r1"), round("r2")]);
        let lines = [race("r1", &["a", "b"]), race("r2", &["b", "a"])].concat();
        let r: Ruleset = serde_json::from_value(serde_json::json!({
            "id": "x", "name": "x", "points": [10, 5],
            "categories": [{ "id": "pro_am", "ai_level": [80, 90] }],
            "retained_by_table": { "pro_am": { "kind": "best", "n": 1, "of": 2 } }
        }))
        .expect("reads");
        let s = standings(&c, &lines, &[], &r, true);
        assert_eq!(points_of(&s, "a"), 15.0, "overall: every round");
        assert_eq!(s.classes[0].drivers[0].points, 10.0, "Pro/Am: its best round alone");
    }

    /// The qualifying of round `round`, in order: `ids[0]` on pole.
    fn qualifying(round: &str, ids: &[&str]) -> Vec<ResultLine> {
        race(round, ids)
            .into_iter()
            .map(|mut l| {
                l.session = 1;
                l.kind = SessionKind::Qualifying;
                l
            })
            .collect()
    }

    /// DISC§12, DISC§4.2: the 24 h of 2014–2016 doubles its race points to
    /// the last classified car (1 point past the 10th, half a point in a
    /// 6 h), never its pole point; a car that retired scores nothing.
    #[test]
    fn the_doubled_24_hours_of_2014_2016_doubles_the_race_but_not_the_pole() {
        let ids = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"];
        let mut le_mans = round("r1");
        le_mans.event = Some("24h".into());
        let c = champ(
            ids.iter().map(|id| entry(id, None)).collect(),
            vec![le_mans, round("r2")],
        );
        let mut results = qualifying("r1", &ids);
        let mut finish = race("r1", &ids);
        finish[11].dnf = true;
        results.extend(finish);
        results.extend(race("r2", &ids));
        let r = builtin_by_id("builtin-proto-world_2014_2016").expect("shipped");
        let s = standings(&c, &results, &[], &r, false);
        let round_of = |id: &str, n: usize| s.drivers.iter().find(|d| d.entry_id == id).unwrap().rounds[n].points;
        assert_eq!(round_of("a", 0), 51.0, "50 for the win, the pole's 1 not doubled");
        assert_eq!(round_of("j", 0), 2.0, "the 10th: 1 doubled");
        assert_eq!(round_of("k", 0), 1.0, "past the 10th: half a point, doubled");
        assert_eq!(round_of("l", 0), 0.0, "retired: nothing");
        assert_eq!(round_of("k", 1), 0.5, "past the 10th of a 6 h: half a point");
        assert_eq!(round_of("a", 1), 25.0, "the 6 h counts once");
    }

    /// DISC§4.2: a round's own factor can halve its points (a race stopped
    /// before half distance), and an event's can too (1968: Zeltweg 500 km).
    #[test]
    fn a_round_can_count_half_its_points() {
        let mut short = round("r1");
        short.event = Some("500km".into());
        let mut stopped = round("r2");
        stopped.points_factor = Some(0.5);
        let c = champ(vec![entry("a", None), entry("b", None)], vec![short, stopped]);
        let mut results = race("r1", &["a", "b"]);
        results.extend(race("r2", &["b", "a"]));
        let r = builtin_by_id("builtin-sport-prototypes-prototypes_3l_1968_1969").expect("shipped");
        let s = standings(&c, &results, &[], &r, false);
        assert_eq!(points_of(&s, "a"), 4.5 + 3.0, "half of 9, then half of 6");
    }

    /// DISC§4.2: a decimal factor scores to the hundredth — 9 × 1.3 is 11.7,
    /// not the float's 11.700000000000001, on screen and in a tie.
    #[test]
    fn a_decimal_factor_leaves_no_float_noise() {
        let mut long = round("r1");
        long.event = Some("500km".into());
        let mut longer = round("r2");
        longer.event = Some("500km".into());
        let c = champ(vec![entry("a", None), entry("b", None)], vec![long, longer]);
        let mut results = race("r1", &["a", "b"]);
        results.extend(race("r2", &["b", "a"]));
        let r = builtin_by_id("builtin-sport-prototypes-gt_1962_1965").expect("shipped");
        let s = standings(&c, &results, &[], &r, false);
        let a = s.drivers.iter().find(|d| d.entry_id == "a").unwrap();
        assert_eq!(a.rounds[0].points, 11.7, "the win, ×1.3");
        assert_eq!(
            points_of(&s, "a"),
            points_of(&s, "b"),
            "the same results, the same total"
        );
        assert_eq!(points_of(&s, "a"), 19.5, "11.7 and 7.8");
    }

    /// DISC§17.2 against the real thing: at Brands Hatch 1970 a Porsche
    /// 1-2-3-4 left Ferrari fifth and 2 points. Only a make's best car
    /// scores, and its other cars keep their places — the Grand Prix
    /// best-car rule (DISC§4.2), the drivers' table its unofficial twin.
    #[test]
    fn a_makes_other_cars_free_no_place_for_the_next_make() {
        let c = champ(
            vec![
                entry("p1", Some("porsche")),
                entry("p2", Some("porsche")),
                entry("p3", Some("porsche")),
                entry("p4", Some("porsche")),
                entry("f1", Some("ferrari")),
            ],
            vec![round("r1")],
        );
        let results = race("r1", &["p1", "p2", "p3", "p4", "f1"]);
        let r = builtin_by_id("builtin-sport-prototypes-sport_5l_1970_1971").expect("shipped");
        let s = standings(&c, &results, &[], &r, false);
        let make = |id: &str| s.teams.iter().find(|t| t.team_id == id).unwrap().points;
        assert_eq!(make("porsche"), 9.0, "its best car alone");
        assert_eq!(make("ferrari"), 2.0, "fifth, as it finished");
        assert_eq!(points_of(&s, "f1"), 2.0, "the unofficial drivers' table agrees");
    }

    /// DISC§17.2: when the title is the makes', their table retains the
    /// period's best results, once the season is over; otherwise a teams'
    /// table keeps every round (DISC§4.1).
    #[test]
    fn the_makes_title_retains_its_best_results() {
        let c = champ(
            vec![entry("f", Some("ferrari")), entry("p", Some("porsche"))],
            vec![round("r1"), round("r2")],
        );
        let mut results = race("r1", &["f", "p"]);
        results.extend(race("r2", &["p", "f"]));
        let makes = Ruleset {
            points: vec![9.0, 6.0],
            retained: crate::ruleset::Retained::Best { n: 1, of: 2 },
            team: crate::ruleset::TeamScoring {
                best_per_session: Some(1),
                makes_title: true,
                ..Default::default()
            },
            ..Ruleset::default()
        };
        let make = |r: &Ruleset, over: bool| standings(&c, &results, &[], r, over).teams[0].points;
        assert_eq!(make(&makes, false), 15.0, "every round until the season is over");
        assert_eq!(make(&makes, true), 9.0, "then its best one");
        let teams = Ruleset {
            team: crate::ruleset::TeamScoring {
                best_per_session: Some(1),
                ..Default::default()
            },
            ..makes.clone()
        };
        assert_eq!(make(&teams, true), 15.0, "a teams' table keeps every round");
    }
}
