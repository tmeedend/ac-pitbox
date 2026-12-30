//! The scoring of each session (CHAMP§9.1, DISC§10.2): its points by place,
//! its bonuses, the points on the way and the stages (DISC§4.8). The tables
//! built from them are in `standings`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::classify::{classify_scored, Classified};
use crate::format::{Determines, SessionKind};
use crate::grid::Tables;
use crate::model::{Championship, Penalty, ResultLine, Round};
use crate::ruleset::{EventScale, Ruleset, ScaleReach};
use crate::standings::within_class;

/// One session of the season, classified and scored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoredSession {
    pub round_id: String,
    /// The session's rank in its round.
    pub session: usize,
    pub kind: SessionKind,
    pub cars: Vec<Classified>,
    /// The first of each stage of the race, in their order (DISC§4.8).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stage_winners: Vec<String>,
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
pub(crate) fn score_sessions(
    tables: &Tables,
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
) -> Vec<ScoredSession> {
    let mut sessions = score_all(tables, champ, results, penalties, ruleset);
    if champ.entries.iter().any(|e| e.guest) {
        // The places stay as they were run, the points are the classification's.
        let scored = counted_sessions(tables, champ, results, penalties, ruleset);
        for s in &mut sessions {
            let of = scored
                .iter()
                .find(|o| o.round_id == s.round_id && o.session == s.session);
            for c in &mut s.cars {
                c.points = of
                    .and_then(|o| o.cars.iter().find(|x| x.entry_id == c.entry_id))
                    .map_or(0.0, |x| x.points);
            }
        }
    }
    sessions
}

/// The sessions as the championship counts them (DISC§4.7): as if the guests
/// had not run, so that every point, win and place goes to the next car.
pub(crate) fn counted_sessions(
    tables: &Tables,
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
) -> Vec<ScoredSession> {
    if !champ.entries.iter().any(|e| e.guest) {
        return score_all(tables, champ, results, penalties, ruleset);
    }
    let ranked = Championship {
        entries: champ.entries.iter().filter(|e| !e.guest).cloned().collect(),
        ..champ.clone()
    };
    // Another field: other standings.
    score_all(
        &Tables::default(),
        &ranked,
        &within_class(results, &ranked),
        penalties,
        ruleset,
    )
}

/// `score_sessions`, every car of the results classified alike.
fn score_all(
    tables: &Tables,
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
            let scored = crate::laps::scored(&lines, &pens);
            let as_scored: Vec<&ResultLine> = scored.as_ref().map_or(lines.clone(), |s| s.iter().collect());
            let mut cars = classify_scored(&lines, &as_scored, &pens);
            let lines = as_scored;
            let round = &champ.rounds[round_rank[round_id.as_str()]];
            let event = ruleset.event(round.event.as_deref());
            let races = round.sessions.iter().filter(|s| s.kind.is_race()).count();
            let race = round.sessions.iter().take(session).filter(|s| s.kind.is_race()).count();
            score_session(&mut cars, kind, ruleset, event, race, races);
            if let Some(e) = event.filter(|_| kind.determines() == Determines::Points) {
                award_intermediate(&mut cars, &lines, e);
            }
            let stage_winners = if kind == SessionKind::Race {
                award_stages(&mut cars, &lines, ruleset)
            } else {
                Vec::new()
            };
            ScoredSession {
                round_id,
                session,
                kind,
                cars,
                stage_winners,
            }
        })
        .collect();

    for round in &champ.rounds {
        award_round_bonuses(&mut sessions, round, ruleset);
    }
    for round in 0..champ.rounds.len() {
        award_classifications(tables, &mut sessions, champ, results, penalties, ruleset, round);
    }
    // DISC§4.2: a round counts its races' points this many times — its own
    // factor (DISC§14.2), its event's (the 24 h doubled, a short race
    // halved), the last round's (Grand Prix 2014). A qualifying's points
    // never are: the pole of the doubled 24 h of 2014–2016 scored 1.
    let last = champ.rounds.len().checked_sub(1);
    for (i, round) in champ.rounds.iter().enumerate() {
        let factor = points_factor(round, ruleset, Some(i) == last);
        if factor == 1.0 {
            continue;
        }
        for c in sessions
            .iter_mut()
            .filter(|s| s.round_id == round.id && !s.kind.is_qualifying())
            .flat_map(|s| s.cars.iter_mut())
        {
            c.points = round_points(c.points * factor);
        }
    }
    sessions
}

/// Points to the hundredth: a decimal factor (×1.3) leaves float noise
/// (9 × 1.3 = 11.700000000000001) that would show on screen and split ties.
pub(crate) fn round_points(points: f64) -> f64 {
    (points * 100.0).round() / 100.0
}

/// How many times a round counts the points of its races (DISC§4.2): the
/// round's own factor, else its event's, else the ruleset's for the last
/// round, else once.
fn points_factor(round: &Round, ruleset: &Ruleset, is_last: bool) -> f64 {
    round
        .points_factor
        .or_else(|| ruleset.event(round.event.as_deref())?.points_factor)
        .unwrap_or(if is_last { ruleset.last_round_factor } else { 1.0 })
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
    if kind.is_qualifying() {
        score_qualifying(cars, ruleset, event);
    }
    if kind.determines() != Determines::Points {
        return;
    }
    // DISC§4.2: when every starter scores, a car that retired scores its place.
    let field = cars.len() as u32;
    let all_score = matches!(ruleset.reach, ScaleReach::RepeatLast | ScaleReach::FieldSize);
    for c in cars.iter_mut().filter(|c| !c.disqualified && !c.absent) {
        c.points = if c.dnf && !all_score {
            f64::from(ruleset.participation_points)
        } else {
            ruleset.finish_points(kind, event, race, races, c.position, field)
        };
        if kind == SessionKind::Race && c.position == 1 && !c.dnf {
            c.points += f64::from(ruleset.win_points);
        }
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
    award_fastest_lap(cars, kind, ruleset, race);
}

/// What a session pays, place by place, for a projection while it runs
/// (DISC§6.5): the points of each finishing place, first first — the win's
/// own included —, and the lap led's. Its fastest lap, its stages and its
/// retirements are left out: a projection, not a result.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SessionPay {
    pub places: Vec<f64>,
    #[serde(default)]
    pub lap_led: u32,
}

/// What session `session` (its rank) of `round` pays, in a field of `field`
/// cars, as `score_session` would score it.
pub fn session_pay(ruleset: &Ruleset, round: &Round, kind: SessionKind, session: usize, field: u32) -> SessionPay {
    let event = ruleset.event(round.event.as_deref());
    if kind.is_qualifying() {
        if ruleset.qualifying_by_driver {
            return SessionPay::default();
        }
        let scale = event
            .map(|e| &e.qualifying_scale)
            .filter(|s| !s.is_empty())
            .unwrap_or(&ruleset.qualifying_scale);
        let places = match scale.is_empty() {
            false => scale.clone(),
            true if ruleset.qualifying_points > 0 => vec![f64::from(ruleset.qualifying_points)],
            true => Vec::new(),
        };
        return SessionPay { places, lap_led: 0 };
    }
    if kind.determines() != Determines::Points {
        return SessionPay::default();
    }
    let races = round.sessions.iter().filter(|s| s.kind.is_race()).count();
    let race = round.sessions.iter().take(session).filter(|s| s.kind.is_race()).count();
    let mut places: Vec<f64> = (1..=field)
        .map(|p| ruleset.finish_points(kind, event, race, races, p, field))
        .collect();
    if kind == SessionKind::Race {
        if let Some(first) = places.first_mut() {
            *first += f64::from(ruleset.win_points);
        }
    }
    SessionPay {
        places,
        lap_led: if kind == SessionKind::Race {
            ruleset.lap_led_points
        } else {
            0
        },
    }
}

/// The points of a qualifying: every place on a full scale, or the fastest's
/// point. By driver, the point goes to the round's best average instead.
fn score_qualifying(cars: &mut [Classified], ruleset: &Ruleset, event: Option<&EventScale>) {
    if ruleset.qualifying_by_driver {
        return;
    }
    // DISC§12.2: a full scale scores every place of the qualifying; an
    // event's own replaces the season's (DISC§15.2).
    let quali_scale = event
        .map(|e| &e.qualifying_scale)
        .filter(|s| !s.is_empty())
        .unwrap_or(&ruleset.qualifying_scale);
    if !quali_scale.is_empty() {
        for c in cars.iter_mut().filter(|c| !c.disqualified && !c.absent) {
            let place = c.position.checked_sub(1).and_then(|i| quali_scale.get(i as usize));
            c.points += place.copied().unwrap_or(0.0);
        }
    } else if ruleset.qualifying_points > 0 {
        if let Some(c) = cars.iter_mut().find(|c| c.position == 1 && !c.disqualified) {
            c.points += f64::from(ruleset.qualifying_points);
        }
    }
}

/// The fastest lap's points of race `race` of its round.
fn award_fastest_lap(cars: &mut [Classified], kind: SessionKind, ruleset: &Ruleset, race: usize) {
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
        let order = order_at(cars, lines, moment);
        for (entry, points) in order.iter().zip(&step.points) {
            if let Some(c) = cars.iter_mut().find(|c| c.entry_id == *entry) {
                c.points += points;
            }
        }
    }
}

/// The order of the race at `moment` (race time, ms): by laps completed by
/// then, then by the time the last one was completed. A disqualified car and
/// a car that had completed no lap are left out.
fn order_at(cars: &[Classified], lines: &[&ResultLine], moment: u64) -> Vec<String> {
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
    order.into_iter().map(|(id, ..)| id.to_string()).collect()
}

/// The racing lap a stage ends on (DISC§4.8): `share` of the race, at least
/// one. The app neutralises the race on the same lap.
fn stage_lap(share: f64, laps: u32) -> u32 {
    ((f64::from(laps) * share).round() as u32).max(1)
}

/// The points of each stage of a race (DISC§4.8): the order as the leader
/// completes the stage's lap, scored on the stage's scale. Returns the first
/// of each stage run; a stage the race did not reach gives nothing.
fn award_stages(cars: &mut [Classified], lines: &[&ResultLine], ruleset: &Ruleset) -> Vec<String> {
    let Some(leader) = lines.iter().min_by_key(|l| l.position) else {
        return Vec::new();
    };
    let laps = leader.lap_ends_ms.len() as u32;
    let mut winners = Vec::new();
    for (k, stage) in ruleset.stages.iter().enumerate() {
        let lap = leader
            .stage_laps
            .get(k)
            .copied()
            .unwrap_or_else(|| stage_lap(stage.at_share, laps))
            // Ended by a caution on the first racing lap: none completed yet,
            // the stage goes by the order at the end of that one.
            .max(1);
        if lap >= laps {
            continue;
        }
        let order = order_at(cars, lines, leader.lap_ends_ms[lap as usize - 1]);
        for (entry, points) in order.iter().zip(&stage.points) {
            if let Some(c) = cars.iter_mut().find(|c| c.entry_id == *entry) {
                c.points += points;
            }
        }
        winners.extend(order.into_iter().next());
    }
    winners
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
    } else if ruleset.pole_points > 0
        // DISC§15.2: an event that scores its whole qualifying has no pole point.
        && ruleset
            .event(round.event.as_deref())
            .is_none_or(|e| e.qualifying_scale.is_empty())
    {
        let last_quali = sessions
            .iter()
            .rposition(|s| s.round_id == round_id && s.kind.is_qualifying());
        let race = sessions
            .iter()
            .position(|s| s.round_id == round_id && s.kind.determines() == Determines::Points);
        if let (Some(q), Some(r)) = (last_quali, race) {
            // DISC§11.4: by driver, the pole is the best lap of the sessions,
            // as the grid takes it.
            let pole = if ruleset.qualifying_by_driver {
                sessions
                    .iter()
                    .filter(|s| s.round_id == round_id && s.kind.is_qualifying())
                    .flat_map(|s| s.cars.iter().filter(|c| !c.disqualified))
                    .filter_map(|c| Some((c.best_lap_ms?, c.entry_id.clone())))
                    .min()
                    .map(|(_, id)| id)
            } else {
                let first = sessions[q].cars.iter().find(|c| c.position == 1 && !c.disqualified);
                first.map(|c| c.entry_id.clone())
            };
            if let Some(pole) = pole {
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

/// DISC§18.2: a round whose heats have a scale of their own scores them
/// through the intermediate classifications they make, not race by race.
/// Each classification, once its races have all run, scores its places,
/// carried by each car's line in the last of those races it ran.
fn award_classifications(
    tables: &Tables,
    sessions: &mut [ScoredSession],
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
    round: usize,
) {
    let Some(scales) = &ruleset.heats else {
        return;
    };
    let round_id = &champ.rounds[round].id;
    for s in sessions.iter_mut().filter(|s| &s.round_id == round_id) {
        if crate::heats::scores_nothing(champ, ruleset, round, s.session) {
            s.cars.iter_mut().for_each(|c| c.points = 0.0);
        }
    }
    for (ranks, order) in crate::heats::complete_classifications(tables, champ, results, penalties, ruleset, round) {
        for (id, points) in order.iter().zip(&scales.classification) {
            let carrier = sessions
                .iter_mut()
                .filter(|s| &s.round_id == round_id && ranks.contains(&s.session))
                .filter_map(|s| {
                    s.cars
                        .iter_mut()
                        .find(|c| &c.entry_id == id && !c.disqualified && !c.absent)
                })
                .last();
            if let Some(c) = carrier {
                c.points += points;
            }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::Template;
    use crate::standings::tests::round;

    /// DISC§6.5, DISC§4.2: what a Super Touring 1998 weekend pays, session by
    /// session — the pole point, the sprint on its scale without a lap led,
    /// the feature with its lap led point.
    #[test]
    fn a_touring_weekend_pays_each_session_as_it_scores() {
        let r = crate::ruleset::builtin_by_id("builtin-touring-1998").expect("the 1998 season is shipped");
        let mut weekend = round("r1");
        weekend.sessions = Template::TouringSprintFeature.sessions();
        let kinds: Vec<SessionKind> = weekend.sessions.iter().map(|s| s.kind).collect();
        let rank = |k: SessionKind| kinds.iter().position(|x| *x == k).unwrap();

        let pole = session_pay(
            &r,
            &weekend,
            SessionKind::OneLapQualifying,
            rank(SessionKind::OneLapQualifying),
            20,
        );
        assert_eq!(pole.places, [1.0], "a pole point, to the fastest only");
        let sprint = session_pay(&r, &weekend, SessionKind::SprintRace, rank(SessionKind::SprintRace), 20);
        assert_eq!(
            sprint.places[..3],
            [15.0, 12.0, 10.0],
            "the sprint on the season's scale"
        );
        assert_eq!(sprint.places[10], 0.0, "nothing after the tenth");
        assert_eq!(sprint.lap_led, 0, "a sprint gives no lap led point");
        let feature = session_pay(&r, &weekend, SessionKind::Race, rank(SessionKind::Race), 20);
        assert_eq!(feature.lap_led, 1, "the feature gives its lap led point");
        assert_eq!(feature.places.len(), 20, "a place for every car");
        let practice = session_pay(&r, &weekend, SessionKind::Practice, 0, 20);
        assert_eq!(practice, SessionPay::default(), "a practice pays nothing");
    }
}
