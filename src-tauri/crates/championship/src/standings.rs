//! Standings (CHAMP§9.3): computed from the results and the penalties every
//! time, never stored. A penalty added afterwards changes the standings
//! without anything being run again.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::classes::{tables, ClassKey};
use crate::format::{Determines, SessionKind};
use crate::model::{Championship, Penalty, PenaltyKind, ResultLine, Round};
use crate::ruleset::{EventScale, RetainedRounds, Ruleset};

/// One car in a session once the penalties are applied (CHAMP§10.2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Classified {
    pub entry_id: String,
    pub position: u32,
    /// As the game classified, before penalties.
    pub game_position: u32,
    pub laps: u32,
    pub best_lap_ms: Option<u32>,
    pub total_ms: u64,
    pub dnf: bool,
    pub disqualified: bool,
    /// Laps led in a race (DISC§10.2).
    pub laps_led: u32,
    /// Its place and points in its class, the finest it is in (CHAMP§9.3);
    /// `None` in a season without classes.
    #[serde(default)]
    pub class_position: Option<u32>,
    #[serde(default)]
    pub class_points: f64,
    /// Points this session gave, pole and fastest lap included; a half
    /// point is possible (DISC§4.5).
    pub points: f64,
}

/// The cars of one session, in their final order: time penalties among cars
/// on the same lap, then places lost, then disqualified cars at the end.
pub fn classify(lines: &[&ResultLine], penalties: &[&Penalty]) -> Vec<Classified> {
    let mut cars: Vec<&ResultLine> = lines.to_vec();
    cars.sort_by_key(|l| l.position);
    let added = |entry: &str| -> u64 {
        penalties
            .iter()
            .filter(|p| p.entry_id == entry)
            .map(|p| match p.kind {
                PenaltyKind::TimeAdded { seconds } => u64::from(seconds) * 1000,
                _ => 0,
            })
            .sum()
    };
    let is_race = cars.first().is_some_and(|l| l.kind.is_race());
    // Time penalties only reorder within a run of finishers on the same lap:
    // a lapped car never gains a lap from someone else's penalty, and without
    // any penalty the game's order is kept exactly.
    if is_race
        && penalties
            .iter()
            .any(|p| matches!(p.kind, PenaltyKind::TimeAdded { .. }))
    {
        let mut start = 0;
        while start < cars.len() {
            let (laps, dnf) = (cars[start].laps, cars[start].dnf);
            let mut end = start + 1;
            while end < cars.len() && cars[end].laps == laps && cars[end].dnf == dnf {
                end += 1;
            }
            if !dnf {
                cars[start..end].sort_by_key(|l| l.total_ms + added(&l.entry_id));
            }
            start = end;
        }
    }
    let mut order: Vec<&ResultLine> = cars;
    // Places lost, taken in the order of the finish.
    let losers: Vec<(String, u32)> = order
        .iter()
        .filter_map(|l| {
            let places: u32 = penalties
                .iter()
                .filter(|p| p.entry_id == l.entry_id)
                .map(|p| match p.kind {
                    PenaltyKind::PlacesAtFinish { places } => places,
                    _ => 0,
                })
                .sum();
            (places > 0).then(|| (l.entry_id.clone(), places))
        })
        .collect();
    for (entry, places) in losers {
        if let Some(i) = order.iter().position(|l| l.entry_id == entry) {
            let car = order.remove(i);
            let to = (i + places as usize).min(order.len());
            order.insert(to, car);
        }
    }
    let disqualified = |entry: &str| {
        penalties
            .iter()
            .any(|p| p.entry_id == entry && p.kind == PenaltyKind::Disqualified)
    };
    let (kept, out): (Vec<&ResultLine>, Vec<&ResultLine>) = order.into_iter().partition(|l| !disqualified(&l.entry_id));
    kept.into_iter()
        .chain(out)
        .enumerate()
        .map(|(i, l)| Classified {
            entry_id: l.entry_id.clone(),
            position: i as u32 + 1,
            game_position: l.position,
            laps: l.laps,
            best_lap_ms: l.best_lap_ms,
            total_ms: l.total_ms + added(&l.entry_id),
            dnf: l.dnf,
            disqualified: disqualified(&l.entry_id),
            laps_led: l.laps_led,
            class_position: None,
            class_points: 0.0,
            points: 0.0,
        })
        .collect()
}

/// One session of the season, classified and scored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoredSession {
    pub round_id: String,
    /// The session's rank in its round.
    pub session: usize,
    pub kind: SessionKind,
    pub cars: Vec<Classified>,
}

fn session_key(l: &ResultLine) -> (String, usize) {
    (l.round_id.clone(), l.session)
}

/// Every session run, in the season's order, with its points (CHAMP§9.1):
/// the scale by position in a race — the race's own in a round of several
/// (DISC§10.2) —, the pole to the winner of a round's last qualifying, the
/// fastest lap to the quickest car of a full race. On top (DISC§10.2): the
/// fastest of each qualifying, the most laps led of a race, the fastest lap
/// of the round's races. A car that did not finish scores participation
/// only; a disqualified car nothing.
pub fn score_sessions(
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
) -> Vec<ScoredSession> {
    let round_rank: HashMap<&str, usize> = champ
        .rounds
        .iter()
        .enumerate()
        .map(|(i, r)| (r.id.as_str(), i))
        .collect();
    let mut keys: Vec<(String, usize)> = results.iter().map(session_key).collect();
    keys.sort_by_key(|(r, s)| (round_rank.get(r.as_str()).copied().unwrap_or(usize::MAX), *s));
    keys.dedup();

    let mut sessions: Vec<ScoredSession> = keys
        .into_iter()
        .filter(|(r, _)| round_rank.contains_key(r.as_str()))
        .map(|(round_id, session)| {
            let lines: Vec<&ResultLine> = results
                .iter()
                .filter(|l| l.round_id == round_id && l.session == session)
                .collect();
            let pens: Vec<&Penalty> = penalties
                .iter()
                .filter(|p| p.round_id == round_id && p.session == session)
                .collect();
            let kind = lines[0].kind;
            let mut cars = classify(&lines, &pens);
            let round = &champ.rounds[round_rank[round_id.as_str()]];
            let event = ruleset.event(round.event.as_deref());
            let races = round.sessions.iter().filter(|s| s.kind.is_race()).count();
            let race = round.sessions.iter().take(session).filter(|s| s.kind.is_race()).count();
            score_session(&mut cars, kind, ruleset, event, race, races);
            if let Some(e) = event.filter(|_| kind.determines() == Determines::Points) {
                award_intermediate(&mut cars, &lines, e);
            }
            ScoredSession {
                round_id,
                session,
                kind,
                cars,
            }
        })
        .collect();

    for round in &champ.rounds {
        award_round_bonuses(&mut sessions, round, ruleset);
    }
    // DISC§4.2: the calendar's last round can count more (Grand Prix 2014),
    // and any round that names its own factor (DISC§14.2).
    let last = champ.rounds.len().checked_sub(1);
    for (i, round) in champ.rounds.iter().enumerate() {
        let factor = round
            .points_factor
            .unwrap_or(if Some(i) == last { ruleset.last_round_factor } else { 1 });
        if factor == 1 {
            continue;
        }
        for c in sessions
            .iter_mut()
            .filter(|s| s.round_id == round.id)
            .flat_map(|s| s.cars.iter_mut())
        {
            c.points *= f64::from(factor);
        }
    }
    sessions
}

/// The points of one session, from its cars in their final order: the
/// fastest of a qualifying (DISC§10.2); in a race the scale of race `race` of
/// `races`, the most laps led and the fastest lap.
fn score_session(
    cars: &mut [Classified],
    kind: SessionKind,
    ruleset: &Ruleset,
    event: Option<&EventScale>,
    race: usize,
    races: usize,
) {
    // DISC§12.2: a full scale scores every place of the qualifying.
    if kind.is_qualifying() && !ruleset.qualifying_scale.is_empty() && !ruleset.qualifying_by_driver {
        for c in cars.iter_mut().filter(|c| !c.disqualified) {
            let place = c
                .position
                .checked_sub(1)
                .and_then(|i| ruleset.qualifying_scale.get(i as usize));
            c.points += place.copied().unwrap_or(0.0);
        }
    }
    // By driver, the point goes to the round's best average instead.
    else if kind.is_qualifying() && ruleset.qualifying_points > 0 && !ruleset.qualifying_by_driver {
        if let Some(c) = cars.iter_mut().find(|c| c.position == 1 && !c.disqualified) {
            c.points += f64::from(ruleset.qualifying_points);
        }
    }
    if kind.determines() != Determines::Points {
        return;
    }
    for c in cars.iter_mut().filter(|c| !c.disqualified) {
        c.points = if c.dnf {
            f64::from(ruleset.participation_points)
        } else {
            ruleset.finish_points(kind, event, race, races, c.position)
        };
    }
    // The first of the most laps led: at equal laps, the better placed
    // (`cars` is in finishing order).
    if ruleset.most_laps_led_points > 0 {
        let most = cars.iter().filter(|c| !c.disqualified).map(|c| c.laps_led).max();
        if let Some(c) = most
            .filter(|n| *n > 0)
            .and_then(|n| cars.iter_mut().find(|c| !c.disqualified && c.laps_led == n))
        {
            c.points += f64::from(ruleset.most_laps_led_points);
        }
    }
    // DISC§4.2: a lap led scores once per race; the sprint gives none.
    if kind == SessionKind::Race && ruleset.lap_led_points > 0 {
        for c in cars.iter_mut().filter(|c| !c.disqualified && c.laps_led > 0) {
            c.points += f64::from(ruleset.lap_led_points);
        }
    }
    // DISC§14.2: race by race when the ruleset says, a sprint's included.
    let fastest_lap_points = if ruleset.race_bonuses.is_empty() {
        (kind == SessionKind::Race).then_some(ruleset.fastest_lap_points)
    } else {
        ruleset.race_bonuses.get(race).map(|b| b.fastest_lap)
    };
    if let Some(points) = fastest_lap_points.filter(|p| *p > 0) {
        let leader_laps = cars.iter().map(|c| c.laps).max().unwrap_or(0);
        let fastest = cars
            .iter_mut()
            .filter(|c| !c.disqualified && c.best_lap_ms.is_some())
            .min_by_key(|c| c.best_lap_ms);
        // DISC§4.2: under a condition, the lap scores only if its driver is
        // classified within it, or covered the share of the laps it asks —
        // and nobody else gets it.
        let within = |c: &Classified| ruleset.fastest_lap_within.is_none_or(|n| !c.dnf && c.position <= n);
        let covered = |c: &Classified| {
            ruleset
                .fastest_lap_min_laps_percent
                .is_none_or(|p| c.laps * 100 >= leader_laps * p)
        };
        if let Some(c) = fastest.filter(|c| within(c) && covered(c)) {
            c.points += f64::from(points);
        }
    }
}

/// The points given on the way (DISC§4.5): at each share of the race, the
/// moment the leader first crosses the line past that share of its race time,
/// the cars in order of laps completed by then, then of the time they
/// completed the last one. A disqualified car scores nothing and gives way.
fn award_intermediate(cars: &mut [Classified], lines: &[&ResultLine], event: &EventScale) {
    let Some(leader) = lines.iter().min_by_key(|l| l.position) else {
        return;
    };
    let Some(&finish) = leader.lap_ends_ms.last() else {
        return;
    };
    for step in &event.intermediate {
        let target = (finish as f64 * step.at_share).round() as u64;
        let Some(&moment) = leader.lap_ends_ms.iter().find(|&&t| t >= target) else {
            continue;
        };
        let mut order: Vec<(&str, usize, u64)> = lines
            .iter()
            .filter(|l| cars.iter().any(|c| c.entry_id == l.entry_id && !c.disqualified))
            .map(|l| {
                let done = l.lap_ends_ms.iter().take_while(|&&t| t <= moment).count();
                let at = done.checked_sub(1).map_or(0, |i| l.lap_ends_ms[i]);
                (l.entry_id.as_str(), done, at)
            })
            .filter(|(_, done, _)| *done > 0)
            .collect();
        order.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
        for ((entry, _, _), points) in order.iter().zip(&step.points) {
            if let Some(c) = cars.iter_mut().find(|c| c.entry_id == *entry) {
                c.points += points;
            }
        }
    }
}

/// What a round awards across its sessions: the pole, carried by its first
/// points session — worth nothing in a round that awards none —, and the
/// fastest lap of all its races (DISC§10.2).
fn award_round_bonuses(sessions: &mut [ScoredSession], round: &Round, ruleset: &Ruleset) {
    let round_id = round.id.as_str();
    // DISC§11.3: qualifying by driver, the best average of the round's
    // qualifying sessions, shown in the last of them.
    if ruleset.qualifying_by_driver && ruleset.qualifying_points > 0 {
        let qualis = || {
            sessions
                .iter()
                .filter(|s| s.round_id == round_id && s.kind.is_qualifying())
        };
        let times = qualis().flat_map(|s| {
            s.cars
                .iter()
                .filter(|c| !c.disqualified)
                .map(move |c| (c.entry_id.as_str(), s.session, c.best_lap_ms))
        });
        let best = crate::crew::qualifying_averages(times)
            .into_iter()
            .next()
            .map(|(id, ..)| id);
        let last = sessions
            .iter()
            .rposition(|s| s.round_id == round_id && s.kind.is_qualifying());
        if let (Some(id), Some(q)) = (best, last) {
            if let Some(c) = sessions[q].cars.iter_mut().find(|c| c.entry_id == id) {
                c.points += f64::from(ruleset.qualifying_points);
            }
        }
    }
    // DISC§14.2: each race's own pole, to the first of the latest
    // qualifying before it.
    if !ruleset.race_bonuses.is_empty() {
        award_race_poles(sessions, round, ruleset);
    } else if ruleset.pole_points > 0 {
        let last_quali = sessions
            .iter()
            .rposition(|s| s.round_id == round_id && s.kind.is_qualifying());
        let race = sessions
            .iter()
            .position(|s| s.round_id == round_id && s.kind.determines() == Determines::Points);
        if let (Some(q), Some(r)) = (last_quali, race) {
            if let Some(pole) = sessions[q].cars.iter().find(|c| c.position == 1 && !c.disqualified) {
                let pole = pole.entry_id.clone();
                if let Some(c) = sessions[r].cars.iter_mut().find(|c| c.entry_id == pole) {
                    c.points += f64::from(ruleset.pole_points);
                }
            }
        }
    }
    if ruleset.round_fastest_lap_points > 0 {
        let fastest = sessions
            .iter()
            .enumerate()
            .filter(|(_, s)| s.round_id == round_id && s.kind.is_race())
            .flat_map(|(i, s)| s.cars.iter().enumerate().map(move |(j, c)| (i, j, c)))
            .filter(|(_, _, c)| !c.disqualified)
            .filter_map(|(i, j, c)| c.best_lap_ms.map(|ms| (ms, i, j)))
            .min();
        if let Some((_, i, j)) = fastest {
            sessions[i].cars[j].points += f64::from(ruleset.round_fastest_lap_points);
        }
    }
}

/// The pole of each race of a round that gives one (DISC§14.2): the first
/// of the round's latest qualifying run before the race, carried by it. A
/// race is the k-th by its place in the round, as for its scale — a race
/// left unrun before it moves nothing.
fn award_race_poles(sessions: &mut [ScoredSession], round: &Round, ruleset: &Ruleset) {
    let ranks: Vec<usize> = (0..sessions.len())
        .filter(|&i| sessions[i].round_id == round.id)
        .collect();
    for &i in &ranks {
        if !sessions[i].kind.is_race() {
            continue;
        }
        let race = round
            .sessions
            .iter()
            .take(sessions[i].session)
            .filter(|s| s.kind.is_race())
            .count();
        let pole = ruleset.race_bonuses.get(race).map_or(0, |b| b.pole);
        let quali = ranks
            .iter()
            .copied()
            .filter(|&q| sessions[q].kind.is_qualifying() && sessions[q].session < sessions[i].session)
            .max_by_key(|&q| sessions[q].session);
        let first = quali.and_then(|q| sessions[q].cars.iter().find(|c| c.position == 1 && !c.disqualified));
        if let Some(id) = first.map(|c| c.entry_id.clone()).filter(|_| pole > 0) {
            if let Some(c) = sessions[i].cars.iter_mut().find(|c| c.entry_id == id) {
                c.points += f64::from(pole);
            }
        }
    }
}

/// A driver's score in one round.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoundScore {
    pub round_id: String,
    pub points: f64,
    /// Best finish of the round's races, if the driver finished one.
    pub best_position: Option<u32>,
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
    let sessions = score_sessions(champ, results, penalties, ruleset);
    let mut drivers: Vec<DriverStanding> = champ
        .entries
        .iter()
        .map(|e| {
            let mut rounds: Vec<RoundScore> = champ
                .rounds
                .iter()
                .map(|r| round_score(&sessions, &r.id, &e.id))
                .collect();
            if season_over {
                retain(&mut rounds, ruleset.retained_rounds(champ.rounds.len() as u32));
            }
            let kept: f64 = rounds.iter().filter(|r| !r.dropped).map(|r| r.points).sum();
            DriverStanding {
                entry_id: e.id.clone(),
                position: 0,
                points: kept - f64::from(deducted(penalties, &e.id)),
                wins: finishes(&sessions, &e.id, 1),
                rounds,
                penalties: penalties.iter().filter(|p| p.entry_id == e.id).cloned().collect(),
            }
        })
        .collect();
    rank_drivers(champ, &sessions, &mut drivers);
    let teams = team_standings(champ, &sessions, penalties, ruleset);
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
        let sub = Championship {
            entries: champ.entries.iter().filter(|e| key.holds(e)).cloned().collect(),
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
fn within_class(results: &[ResultLine], class: &Championship) -> Vec<ResultLine> {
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
    for s in sessions.iter().filter(|s| s.round_id == round_id) {
        for c in s.cars.iter().filter(|c| c.entry_id == entry_id) {
            points += c.points;
            if s.kind.is_race() && !c.dnf && !c.disqualified {
                best = Some(best.map_or(c.position, |b| b.min(c.position)));
            }
        }
    }
    RoundScore {
        round_id: round_id.to_string(),
        points,
        best_position: best,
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
    drivers.sort_by(|a, b| {
        b.points
            .total_cmp(&a.points)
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
fn team_standings(
    champ: &Championship,
    sessions: &[ScoredSession],
    penalties: &[Penalty],
    ruleset: &Ruleset,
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
            let (points, wins) = team_totals(champ, team, sessions, ruleset);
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

/// A team's points over the season, and its race wins.
fn team_totals(champ: &Championship, team: &str, sessions: &[ScoredSession], ruleset: &Ruleset) -> (f64, u32) {
    let in_team = |entry: &str| champ.entry(entry).and_then(|e| e.team_id.as_deref()) == Some(team);
    let mut points = 0.0;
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
        points += scores.iter().sum::<f64>();
        let won = s
            .cars
            .iter()
            .any(|c| c.position == 1 && !c.disqualified && !c.dnf && in_team(&c.entry_id));
        if s.kind == SessionKind::Race && won {
            wins += 1;
        }
    }
    (points, wins)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::model::{Entry, PenaltySource, Round, SeasonSettings};
    use crate::ruleset::builtin_by_id;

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
            })
            .collect()
    }

    fn penalty(entry: &str, round: &str, kind: PenaltyKind) -> Penalty {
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

    /// Places lost at the finish move the car down, never past the last.
    #[test]
    fn places_lost_are_bounded_by_the_grid() {
        let lines = race("r1", &["a", "b", "c"]);
        let refs: Vec<&ResultLine> = lines.iter().collect();
        let p = penalty("a", "r1", PenaltyKind::PlacesAtFinish { places: 10 });
        let out = classify(&refs, &[&p]);
        assert_eq!(out.last().unwrap().entry_id, "a");
        assert_eq!(out[0].game_position, 2, "b was second on the road");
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
                params: Default::default(),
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
        double.points_factor = Some(2);
        let mut single = round("r2");
        single.points_factor = Some(1);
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
}
