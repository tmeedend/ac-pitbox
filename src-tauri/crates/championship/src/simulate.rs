//! A race the player left, completed by a draw (CHAMP§14.4ter): only ever on
//! the player's explicit choice — or a race the player does not start, a heat
//! of other groups, drawn on its own (DISC§18.4).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::format::SessionKind;
use crate::grid::{mix, race_grid, starters, RaceGrid};
use crate::model::{Championship, Penalty, ResultLine};
use crate::ruleset::Ruleset;

/// What a race's lines say about whether it was run to the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RaceRun {
    /// No line: never launched, or left before any car completed a lap.
    Missing,
    /// The leader did not cover the distance: the game was left before the flag.
    Interrupted,
    Complete,
}

/// Share of a distance a car must cover to be classified, as real rulebooks do.
const CLASSIFIED_TENTHS: u32 = 9;
/// Lap time when no qualifying time exists anywhere, only to give totals a scale.
const DEFAULT_LAP_MS: f64 = 90_000.0;
/// A car's race pace is drawn around its qualifying pace with this spread.
const PACE_SPREAD: f64 = 0.004;
/// What a grid slot costs at the start, in laps of the car's own pace.
const GRID_SLOT_LAPS: f64 = 0.004;
/// A car whose last lap is more than this many of its laps before the race
/// stopped had retired already.
const STOPPED_LAPS: f64 = 2.0;
/// Race laps are slower than a qualifying lap (fuel, tyres, traffic).
const RACE_PACE: f64 = 1.02;
/// An AI's one flying lap is drawn around its pace with this spread.
const ONE_LAP_SPREAD: f64 = 0.003;
/// Chance an AI's one flying lap counts for nothing (a cut, a spin): there is
/// no second chance.
const ONE_LAP_LOST: f64 = 0.05;

/// The race at (`round`, `rank`) and its laps, as its lines say.
pub fn race_run(champ: &Championship, results: &[ResultLine], round: usize, rank: usize) -> RaceRun {
    let r = &champ.rounds[round];
    let lines: Vec<&ResultLine> = results
        .iter()
        .filter(|l| l.round_id == r.id && l.session == rank)
        .collect();
    let leader = lines.iter().map(|l| l.laps).max().unwrap_or(0);
    if leader == 0 {
        RaceRun::Missing
    } else if leader < race_laps(champ, round, rank) {
        RaceRun::Interrupted
    } else {
        RaceRun::Complete
    }
}

/// The races of a round not run to the end, by rank: the ones the player is
/// offered to run again or to simulate.
pub fn left_races(champ: &Championship, results: &[ResultLine], round: usize) -> Vec<usize> {
    let sessions = champ.rounds[round].weekend(&champ.settings);
    (0..sessions.len())
        .filter(|&k| sessions[k].kind.is_race() && race_run(champ, results, round, k) != RaceRun::Complete)
        .collect()
}

/// The races of a round under way nobody can start, by rank: a repechage once
/// the prefinals sent every car through (DISC§18.3). Judged once every race
/// before has lines, or is one of them: until then its cars are not known.
pub fn empty_races(
    champ: &Championship,
    ruleset: &Ruleset,
    results: &[ResultLine],
    penalties: &[Penalty],
    round: usize,
) -> Vec<usize> {
    let r = &champ.rounds[round];
    let ran = |rank: Option<usize>| {
        results
            .iter()
            .any(|l| l.round_id == r.id && rank.is_none_or(|k| l.session == k))
    };
    if !ran(None) {
        return Vec::new();
    }
    let sessions = r.weekend(&champ.settings);
    (0..sessions.len())
        .filter(|&k| sessions[k].kind.is_race() && !ran(Some(k)))
        .take_while(|&k| grid_order(champ, results, penalties, ruleset, round, k).is_empty())
        .collect()
}

/// The distance of the race at (`round`, `rank`), in laps.
pub fn race_laps(champ: &Championship, round: usize, rank: usize) -> u32 {
    let r = &champ.rounds[round];
    let sessions = r.weekend(&champ.settings);
    let Some((_, launch)) = r.launch_of(&champ.settings, rank) else {
        return 1;
    };
    r.conditions_of(&champ.settings, &launch)
        .duration_of(sessions[rank].kind, sessions[rank].duration)
        .max(1)
}

/// Chance a car retires over a whole race, by the ruleset's season: older
/// seasons had many more retirements.
pub fn retirement_rate(ruleset: &Ruleset) -> f64 {
    match ruleset.season {
        None => 0.10,
        Some(y) if y < 1980 => 0.40,
        Some(y) if y < 1990 => 0.45,
        Some(y) if y < 2000 => 0.30,
        Some(y) if y < 2010 => 0.18,
        Some(y) if y < 2020 => 0.10,
        Some(_) => 0.07,
    }
}

/// The deterministic draw of one race: a seed and a counter.
struct Draw(u64, u64);

impl Draw {
    fn unit(&mut self) -> f64 {
        self.1 += 1;
        (mix(self.0 ^ self.1.wrapping_mul(0x9E37_79B9_7F4A_7C15)) >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A standard normal draw (Box–Muller).
    fn normal(&mut self) -> f64 {
        let u = self.unit().max(f64::MIN_POSITIVE);
        let v = self.unit();
        (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
    }
}

/// The one-lap qualifying at (`round`, `rank`) the player ran alone,
/// completed by a draw (DISC§13.2). `lines`: the session's lines from the
/// game; the player's time is `player_ms`, their one lap (`None`: invalid or
/// not run), whatever the game says. Each AI's is drawn around its pace —
/// its earlier qualifying time in the round, else its level against the
/// player's lap — and now and then lost. Placed again by time, no time last.
pub fn simulate_one_lap(
    champ: &Championship,
    results: &[ResultLine],
    lines: &[ResultLine],
    round: usize,
    rank: usize,
    player_ms: Option<u32>,
) -> Vec<ResultLine> {
    draw_times(champ, results, lines, (round, rank), player_ms, ONE_LAP_LOST)
}

/// The qualifying at (`round`, `rank`) the player passes (CHAMP§14.4bis), and
/// the later stages of its knockout with it: every AI placed by a draw, the
/// player last, without a time. The AI get times only when an earlier
/// qualifying of the round has some: a scale made up would be measured against
/// the real times of the next one.
pub fn pass_qualifying(
    champ: &Championship,
    ruleset: &Ruleset,
    results: &[ResultLine],
    penalties: &[Penalty],
    round: usize,
    rank: usize,
) -> Vec<ResultLine> {
    let r = &champ.rounds[round];
    let mut known = results.to_vec();
    let mut out = Vec::new();
    for rank in crate::knockout::passed_with(champ, r, rank) {
        let kind = r.sessions[rank].kind;
        let runners = crate::knockout::runners(champ, &known, penalties, ruleset, (round, rank));
        let lines: Vec<ResultLine> = champ
            .entries
            .iter()
            .filter(|e| e.is_player || runners.as_ref().is_none_or(|cars| cars.contains(&e.id)))
            .map(|e| ResultLine {
                absent: e.is_player,
                ..unrun(&r.id, rank, kind, e.id.clone())
            })
            .collect();
        let scale = !qualifying_times(champ, &known, round, rank).is_empty();
        let mut drawn = draw_times(champ, &known, &lines, (round, rank), None, 0.0);
        if !scale {
            drawn.iter_mut().for_each(|l| l.best_lap_ms = None);
        }
        known.extend(drawn.iter().cloned());
        out.extend(drawn);
    }
    out
}

/// `lines` placed by a time drawn for each AI around its pace, lost with the
/// chance `lost_rate`; the player's is `player_ms`. No time last.
fn draw_times(
    champ: &Championship,
    results: &[ResultLine],
    lines: &[ResultLine],
    (round, rank): (usize, usize),
    player_ms: Option<u32>,
    lost_rate: f64,
) -> Vec<ResultLine> {
    let qualifying = qualifying_times(champ, results, round, rank);
    let best = qualifying
        .values()
        .min()
        .copied()
        .or(player_ms)
        .map_or(DEFAULT_LAP_MS, f64::from);
    let mut draw = Draw(
        mix(champ.rounds[round].weather_seed ^ 0x4F4E_455F_4C41_5053 ^ rank as u64),
        0,
    );
    let mut out: Vec<ResultLine> = lines
        .iter()
        .map(|l| {
            let mut line = l.clone();
            let (spread, lost) = (draw.normal(), draw.unit());
            line.best_lap_ms = if champ.entry(&l.entry_id).is_some_and(|e| e.is_player) {
                player_ms
            } else if lost < lost_rate {
                None
            } else {
                Some((best * (1.0 + gap_of(champ, &qualifying, best, &l.entry_id) + ONE_LAP_SPREAD * spread)) as u32)
            };
            line.second_best_lap_ms = None;
            line
        })
        .collect();
    out.sort_by_key(|l| (l.best_lap_ms.is_none(), l.best_lap_ms));
    for (i, l) in out.iter_mut().enumerate() {
        l.position = i as u32 + 1;
    }
    out
}

/// The lines of the race at (`round`, `rank`) completed by a draw. A race
/// with lines (interrupted) goes on from where it stopped; one without
/// starts from its grid. The player stays at the laps they covered. The same
/// season and results always give the same lines.
pub fn simulate_race(
    champ: &Championship,
    ruleset: &Ruleset,
    results: &[ResultLine],
    penalties: &[Penalty],
    round: usize,
    rank: usize,
) -> Vec<ResultLine> {
    let r = &champ.rounds[round];
    let laps = race_laps(champ, round, rank);
    let qualifying = qualifying_times(champ, results, round, rank);
    let best = qualifying.values().min().map_or(DEFAULT_LAP_MS, |ms| f64::from(*ms));

    let mut draw = Draw(mix(r.weather_seed ^ 0x5349_4D55_4C41_5445 ^ rank as u64), 0);
    let rate = retirement_rate(ruleset);
    let start = starting_lines(champ, ruleset, results, penalties, round, rank);
    // When the race stopped: the latest lap completed. A car running then
    // crossed the line within a lap of it; one whose last lap is further back
    // had already retired, though the game marks every car out once left.
    let clock = start.iter().filter(|l| l.laps > 0).map(|l| l.total_ms).max();
    // Lines, even of zero laps: the race was run, and the player in it.
    let run = results.iter().any(|l| l.round_id == r.id && l.session == rank);
    let mut out: Vec<ResultLine> = start
        .into_iter()
        .enumerate()
        .map(|(slot, mut line)| {
            let pace = best
                * RACE_PACE
                * (1.0 + gap_of(champ, &qualifying, best, &line.entry_id) + PACE_SPREAD * draw.normal());
            let (retire, at) = (draw.unit(), draw.unit());
            let out_already = clock.is_some_and(|c| c.saturating_sub(line.total_ms) as f64 > STOPPED_LAPS * pace);
            let player = champ.entry(&line.entry_id).is_some_and(|e| e.is_player);
            line.absent = player && !run;
            if !out_already && !player {
                drive_on(&mut line, laps, slot, pace, rate, retire, at);
            }
            line.dnf = line.laps * 10 < laps * CLASSIFIED_TENTHS;
            line
        })
        .collect();
    // Further is better, then sooner; the full distance is the flag.
    out.sort_by_key(|l| (std::cmp::Reverse(l.laps), l.total_ms));
    for (i, l) in out.iter_mut().enumerate() {
        l.position = i as u32 + 1;
    }
    out
}

/// Where each car starts the drawn part, in order: the race's own lines when
/// it stopped with laps run, else its grid with nothing run.
fn starting_lines(
    champ: &Championship,
    ruleset: &Ruleset,
    results: &[ResultLine],
    penalties: &[Penalty],
    round: usize,
    rank: usize,
) -> Vec<ResultLine> {
    let r = &champ.rounds[round];
    let this = |l: &ResultLine| l.round_id == r.id && l.session == rank;
    let mut ran: Vec<ResultLine> = results.iter().filter(|l| this(l)).cloned().collect();
    // Lines of zero laps tell nothing: such a race starts from its grid.
    if ran.iter().any(|l| l.laps > 0) {
        ran.sort_by_key(|l| l.position);
        return ran;
    }
    let others: Vec<ResultLine> = results.iter().filter(|l| !this(l)).cloned().collect();
    let kind = r.weekend(&champ.settings)[rank].kind;
    grid_order(champ, &others, penalties, ruleset, round, rank)
        .into_iter()
        .map(|entry_id| unrun(&r.id, rank, kind, entry_id))
        .collect()
}

/// The line of a car before its session.
fn unrun(round_id: &str, session: usize, kind: SessionKind, entry_id: String) -> ResultLine {
    ResultLine {
        round_id: round_id.to_string(),
        session,
        kind,
        entry_id,
        position: 0,
        laps: 0,
        best_lap_ms: None,
        total_ms: 0,
        dnf: false,
        laps_led: 0,
        lap_ends_ms: Vec::new(),
        second_best_lap_ms: None,
        stage_laps: Vec::new(),
        absent: false,
    }
}

/// One AI car driven from where it stands to the flag, or to a retirement
/// (`retire` under the rate for the share left) at a lap drawn by `at`. A
/// car starting from the grid pays its slot.
fn drive_on(line: &mut ResultLine, laps: u32, slot: usize, pace: f64, rate: f64, retire: f64, at: f64) {
    let done = line.laps;
    let left = laps.saturating_sub(done);
    let to = if retire < rate * f64::from(left) / f64::from(laps) {
        done + (at * f64::from(left)) as u32
    } else {
        laps
    };
    let start_cost = if done == 0 {
        slot as f64 * GRID_SLOT_LAPS * pace
    } else {
        0.0
    };
    line.total_ms += (f64::from(to - done) * pace + start_cost) as u64;
    if to > done {
        line.best_lap_ms = min_some(line.best_lap_ms, Some((pace / RACE_PACE * 1.005) as u32));
    }
    line.laps = to;
    line.lap_ends_ms.clear();
}

fn min_some(a: Option<u32>, b: Option<u32>) -> Option<u32> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, y) => x.or(y),
    }
}

/// How much slower than `best` car `id` goes, as a share: its `qualifying`
/// time when it has one; else its AI level stands for its pace, 1 % per 4
/// levels.
fn gap_of(champ: &Championship, qualifying: &HashMap<String, u32>, best: f64, id: &str) -> f64 {
    qualifying.get(id).map_or_else(
        || {
            let level = champ
                .entry(id)
                .and_then(|e| e.ai_level)
                .unwrap_or(champ.settings.ai_level);
            f64::from(100u32.saturating_sub(level)) * 0.0025
        },
        |ms| f64::from(*ms) / best - 1.0,
    )
}

/// Each car's best lap in the round's qualifying sessions before the race.
fn qualifying_times(champ: &Championship, results: &[ResultLine], round: usize, rank: usize) -> HashMap<String, u32> {
    let id = &champ.rounds[round].id;
    let mut out: HashMap<String, u32> = HashMap::new();
    for l in results
        .iter()
        .filter(|l| &l.round_id == id && l.session < rank && l.kind.is_qualifying())
    {
        if let Some(ms) = l.best_lap_ms {
            out.entry(l.entry_id.clone())
                .and_modify(|t| *t = (*t).min(ms))
                .or_insert(ms);
        }
    }
    out
}

/// The grid the race started from (CHAMP§8): the one Pit Box builds, else,
/// when the game built it, the round's latest qualifying before it; the
/// entries with no place behind, in their order.
fn grid_order(
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
    round: usize,
    rank: usize,
) -> Vec<String> {
    let mut order = match race_grid(champ, results, penalties, ruleset, (round, rank)) {
        RaceGrid::Ordered {
            order, not_qualified, ..
        } => order.into_iter().filter(|id| !not_qualified.contains(id)).collect(),
        RaceGrid::FromQualifying => {
            let id = &champ.rounds[round].id;
            let latest = results
                .iter()
                .filter(|l| &l.round_id == id && l.session < rank && l.kind.is_qualifying())
                .map(|l| l.session)
                .max();
            let mut q: Vec<&ResultLine> = results
                .iter()
                .filter(|l| &l.round_id == id && Some(l.session) == latest)
                .collect();
            q.sort_by_key(|l| l.position);
            let mut order: Vec<String> = q.into_iter().map(|l| l.entry_id.clone()).collect();
            for e in &champ.entries {
                if !order.contains(&e.id) {
                    order.push(e.id.clone());
                }
            }
            order
        }
    };
    // DISC§14.4: a heat or a final runs its starters only; the player the
    // game sends at the back of a race not theirs does not run it here.
    if let Some(cars) = starters(champ, results, penalties, ruleset, (round, rank)) {
        order.retain(|id| cars.contains(id));
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::SessionKind;
    use crate::ruleset::builtin_by_id;
    use crate::standings::tests::{champ, entry, round};

    fn quali(id: &str, position: u32, ms: u32) -> ResultLine {
        ResultLine {
            round_id: "r1".into(),
            session: 1,
            kind: SessionKind::Qualifying,
            entry_id: id.into(),
            position,
            laps: 5,
            best_lap_ms: Some(ms),
            total_ms: 0,
            dnf: false,
            laps_led: 0,
            lap_ends_ms: Vec::new(),
            second_best_lap_ms: None,
            stage_laps: Vec::new(),
            absent: false,
        }
    }

    fn race_line(id: &str, position: u32, laps: u32, total_ms: u64) -> ResultLine {
        ResultLine {
            session: 2,
            kind: SessionKind::Race,
            laps,
            total_ms,
            position,
            best_lap_ms: Some(91_000),
            ..quali(id, position, 0)
        }
    }

    /// A field of twenty, the player among them, qualified in order.
    fn field() -> (Championship, Vec<ResultLine>) {
        let mut ids: Vec<String> = (0..19).map(|i| format!("ai{i:02}")).collect();
        ids.insert(5, "me".into());
        let c = champ(ids.iter().map(|id| entry(id, None)).collect(), vec![round("r1")]);
        let q = ids
            .iter()
            .enumerate()
            .map(|(i, id)| quali(id, i as u32 + 1, 80_000 + i as u32 * 150))
            .collect();
        (c, q)
    }

    fn modern() -> Ruleset {
        builtin_by_id("builtin-gp-2025").unwrap()
    }

    /// The game's lines of a one-lap qualifying at rank `rank` the player
    /// ran alone: nobody else drove.
    fn alone(c: &Championship, rank: usize) -> Vec<ResultLine> {
        c.entries
            .iter()
            .enumerate()
            .map(|(i, e)| ResultLine {
                session: rank,
                best_lap_ms: None,
                ..quali(&e.id, i as u32 + 1, 0)
            })
            .collect()
    }

    /// DISC§13.2: the player's one lap stands, every AI gets a time drawn
    /// around it unless lost, and the session is placed by time.
    #[test]
    fn a_one_lap_qualifying_draws_the_ai_around_the_players_lap() {
        let (c, _) = field();
        let lines = simulate_one_lap(&c, &[], &alone(&c, 1), 0, 1, Some(80_000));
        let me = lines.iter().find(|l| l.entry_id == "me").unwrap();
        assert_eq!(me.best_lap_ms, Some(80_000), "the player's own lap");
        let timed: Vec<u32> = lines.iter().filter_map(|l| l.best_lap_ms).collect();
        assert!(timed.len() >= 17, "nearly every AI has a time: {}", timed.len());
        assert!(
            timed.iter().all(|ms| (79_000..84_000).contains(ms)),
            "around the player's lap, slower by the level: {timed:?}"
        );
        assert!(timed.windows(2).all(|w| w[0] <= w[1]), "placed by time");
        let positions: Vec<u32> = lines.iter().map(|l| l.position).collect();
        assert_eq!(positions, (1..=20).collect::<Vec<_>>(), "placed again from 1");
        assert!(
            lines
                .iter()
                .skip_while(|l| l.best_lap_ms.is_some())
                .all(|l| l.best_lap_ms.is_none()),
            "no time last"
        );
        assert_eq!(
            simulate_one_lap(&c, &[], &alone(&c, 1), 0, 1, Some(80_000)),
            lines,
            "the same season draws the same times"
        );
    }

    /// DISC§13.2: an invalid lap is no time, whatever the game kept.
    #[test]
    fn an_invalid_one_lap_leaves_the_player_without_a_time() {
        let (c, _) = field();
        let mut game = alone(&c, 1);
        game.iter_mut().find(|l| l.entry_id == "me").unwrap().best_lap_ms = Some(79_000);
        let lines = simulate_one_lap(&c, &[], &game, 0, 1, None);
        let me = lines.iter().find(|l| l.entry_id == "me").unwrap();
        assert_eq!(me.best_lap_ms, None, "the game's time is not the one lap");
        assert!(me.position > 17, "behind every timed car: P{}", me.position);
    }

    /// DISC§13.2: an earlier qualifying of the round sets each AI's pace.
    #[test]
    fn an_earlier_qualifying_sets_the_ai_pace_of_the_one_lap() {
        let (c, q) = field();
        let lines = simulate_one_lap(&c, &q, &alone(&c, 2), 0, 2, Some(80_500));
        let at = |id: &str| lines.iter().find(|l| l.entry_id == id).unwrap();
        assert!(
            at("ai18")
                .best_lap_ms
                .is_none_or(|slow| at("ai00").best_lap_ms.is_some_and(|fast| fast < slow)),
            "the fastest of the earlier qualifying ahead of the slowest"
        );
        assert!(
            at("ai00").best_lap_ms.is_none_or(|ms| (79_000..81_500).contains(&ms)),
            "near its earlier time: {:?}",
            at("ai00").best_lap_ms
        );
    }

    /// CHAMP§14.4ter: a race without lines is missing, one whose leader fell
    /// short of the distance interrupted, one run to the end complete.
    #[test]
    fn a_race_is_missing_interrupted_or_complete_by_its_lines() {
        let (c, q) = field();
        let laps = race_laps(&c, 0, 2);
        assert_eq!(race_run(&c, &q, 0, 2), RaceRun::Missing, "no race line");
        let zero = vec![race_line("ai00", 1, 0, 0)];
        assert_eq!(race_run(&c, &zero, 0, 2), RaceRun::Missing, "nobody completed a lap");
        let short = vec![race_line("ai00", 1, laps - 1, 1)];
        assert_eq!(race_run(&c, &short, 0, 2), RaceRun::Interrupted);
        let full = vec![race_line("ai00", 1, laps, 1)];
        assert_eq!(race_run(&c, &full, 0, 2), RaceRun::Complete);
    }

    /// CHAMP§14.4ter: the same season draws the same race, every time.
    #[test]
    fn the_draw_replays_identically() {
        let (c, q) = field();
        let a = simulate_race(&c, &modern(), &q, &[], 0, 2);
        let b = simulate_race(&c, &modern(), &q, &[], 0, 2);
        assert_eq!(a, b, "same seed, same classification");
        let mut other = c.clone();
        other.rounds[0].weather_seed = 99;
        assert_ne!(
            simulate_race(&other, &modern(), &q, &[], 0, 2),
            a,
            "another round's seed draws another race"
        );
    }

    /// CHAMP§14.4ter: a race never run leaves the player retired with no lap,
    /// every car classified once, positions 1 to n.
    #[test]
    fn a_missing_race_has_the_player_retired_and_every_car_once() {
        let (c, q) = field();
        let lines = simulate_race(&c, &modern(), &q, &[], 0, 2);
        assert_eq!(lines.len(), 20, "every entry once");
        let me = lines.iter().find(|l| l.entry_id == "me").unwrap();
        assert!(me.dnf && me.laps == 0, "the player who forfeits retires");
        let positions: Vec<u32> = lines.iter().map(|l| l.position).collect();
        assert_eq!(positions, (1..=20).collect::<Vec<_>>());
        assert!(lines.iter().all(|l| l.kind == SessionKind::Race && l.session == 2));
    }

    /// CHAMP§14.4ter: the pace comes from qualifying — over many seasons, the
    /// pole sitter wins far more often than the last qualifier.
    #[test]
    fn the_faster_qualifier_wins_more_often() {
        let (mut c, q) = field();
        let (mut first, mut last) = (0, 0);
        for seed in 0..200 {
            c.rounds[0].weather_seed = seed;
            let lines = simulate_race(&c, &modern(), &q, &[], 0, 2);
            let pos = |id: &str| lines.iter().find(|l| l.entry_id == id).unwrap().position;
            if pos("ai00") < pos("ai18") {
                first += 1;
            } else {
                last += 1;
            }
        }
        assert!(first > last * 5, "pole beat last {first} times, lost {last}");
    }

    /// CHAMP§14.4ter: retirements follow the ruleset's season — many more in
    /// 1991 than in 2025.
    #[test]
    fn older_seasons_retire_more_cars() {
        let (mut c, q) = field();
        let old = builtin_by_id("builtin-gp-1991").unwrap();
        let (mut then, mut now) = (0, 0);
        for seed in 0..100 {
            c.rounds[0].weather_seed = seed;
            let count = |r: &Ruleset| {
                simulate_race(&c, r, &q, &[], 0, 2)
                    .iter()
                    .filter(|l| l.dnf && l.entry_id != "me")
                    .count()
            };
            then += count(&old);
            now += count(&modern());
        }
        assert!(then > now * 2, "1991: {then} retirements, 2025: {now}");
    }

    /// CHAMP§14.4ter: an interrupted race goes on from where it stopped —
    /// the player keeps their laps, classified at their place past 90 % of
    /// the distance and retired before.
    #[test]
    fn an_interrupted_race_goes_on_and_classifies_the_player_past_90_percent() {
        let (c, q) = field();
        let laps = race_laps(&c, 0, 2);
        let stopped = |me_laps: u32| -> Vec<ResultLine> {
            let mut v = q.clone();
            v.push(race_line("ai00", 1, laps - 1, 1_000_000));
            v.push(race_line("me", 2, me_laps, 990_000));
            // Out on lap 3, long before the stop.
            v.push(race_line("ai01", 3, 3, 270_000));
            v
        };
        let near = (laps * 9).div_ceil(10);
        let lines = simulate_race(&c, &modern(), &stopped(near), &[], 0, 2);
        let me = lines.iter().find(|l| l.entry_id == "me").unwrap();
        assert_eq!(me.laps, near, "the player keeps the laps they drove");
        assert!(!me.dnf, "90 % of the distance: classified");
        assert!(
            lines
                .iter()
                .filter(|l| l.laps > me.laps)
                .all(|l| l.position < me.position),
            "behind every car that covered more"
        );
        let out = lines.iter().find(|l| l.entry_id == "ai01").unwrap();
        assert!(out.dnf && out.laps == 3, "a car out before the stop stays out");
        let early = simulate_race(&c, &modern(), &stopped(1), &[], 0, 2);
        assert!(
            early.iter().find(|l| l.entry_id == "me").unwrap().dnf,
            "one lap: retired"
        );
    }

    /// DISC§14.4: a heat simulated keeps to its group — the player, sent
    /// only because the game needs a car, gets no line in a heat not theirs.
    #[test]
    fn a_simulated_heat_runs_its_group_only() {
        let (mut c, q) = field();
        c.rounds[0].sessions = crate::format::Template::HeatsAndFinal.sessions();
        // "me" qualified sixth: the second heat, every other place.
        let q: Vec<ResultLine> = q.into_iter().map(|l| ResultLine { session: 1, ..l }).collect();
        let heat1 = simulate_race(&c, &modern(), &q, &[], 0, 2);
        assert_eq!(heat1.len(), 10, "the odd places of the qualifying");
        assert!(heat1.iter().all(|l| l.entry_id != "me"), "not the player's heat");
        let heat2 = simulate_race(&c, &modern(), &q, &[], 0, 3);
        assert!(heat2.iter().any(|l| l.entry_id == "me"), "the player's heat");
        assert_eq!(heat2.len(), 10);
    }

    /// DISC§18.3: a repechage has nobody once the prefinals sent every kart
    /// through — said only then, not while its cars are not known yet, and
    /// not when some are left to it.
    #[test]
    fn a_repechage_is_empty_once_the_prefinals_sent_everyone_through() {
        let rules = builtin_by_id("builtin-karting-monotype").unwrap();
        for (cars, expected) in [(10, vec![7]), (30, vec![])] {
            let ids: Vec<String> = (0..cars).map(|i| format!("k{i:02}")).collect();
            let mut c = champ(ids.iter().map(|id| entry(id, None)).collect(), vec![round("r1")]);
            c.rounds[0].sessions = crate::format::Template::KartingMonotype.sessions();
            let mut lines: Vec<ResultLine> = ids
                .iter()
                .enumerate()
                .map(|(i, id)| quali(id, i as u32 + 1, 50_000))
                .collect();
            assert!(empty_races(&c, &rules, &[], &[], 0).is_empty(), "nothing run yet");
            for rank in 2..7 {
                assert!(
                    empty_races(&c, &rules, &lines, &[], 0).is_empty(),
                    "{cars} karts, before race {rank}: the repechage's cars are not known"
                );
                let drawn = simulate_race(&c, &rules, &lines, &[], 0, rank);
                lines.extend(drawn);
            }
            assert_eq!(
                empty_races(&c, &rules, &lines, &[], 0),
                expected,
                "{cars} karts, after the prefinals"
            );
        }
    }

    /// DISC§18.4: a heat the player does not run is drawn from its own
    /// groups only, the same at the same seed and another at another; the
    /// better qualified win it more often.
    #[test]
    fn a_heat_without_the_player_is_drawn_the_same_at_equal_seed() {
        let (mut c, q) = field();
        c.rounds[0].sessions = crate::format::Template::KartingInternational.sessions();
        let rules = builtin_by_id("builtin-karting-international_ok").unwrap();
        // "me" qualified sixth: group B, out of the second heat (C against D).
        let q: Vec<ResultLine> = q.into_iter().map(|l| ResultLine { session: 1, ..l }).collect();
        let drawn = simulate_race(&c, &rules, &q, &[], 0, 3);
        assert_eq!(drawn.len(), 10, "groups C and D: two places in four");
        assert!(drawn.iter().all(|l| l.entry_id != "me"), "not the player's heat");
        let place = |id: &str| q.iter().position(|l| l.entry_id == id).unwrap() % 4;
        assert!(drawn.iter().all(|l| place(&l.entry_id) >= 2), "only groups C and D");
        assert_eq!(simulate_race(&c, &rules, &q, &[], 0, 3), drawn, "same seed, same heat");
        let (mut better, mut worse) = (0, 0);
        let mut other = c.clone();
        for seed in 0..100 {
            other.rounds[0].weather_seed = seed;
            let lines = simulate_race(&other, &rules, &q, &[], 0, 3);
            let pos = |id: &str| lines.iter().find(|l| l.entry_id == id).unwrap().position;
            if pos("ai02") < pos("ai17") {
                better += 1;
            } else {
                worse += 1;
            }
        }
        assert!(
            better > worse * 3,
            "third qualifier beat the last {better} times, lost {worse}"
        );
        other.rounds[0].weather_seed = 99;
        assert_ne!(
            simulate_race(&other, &rules, &q, &[], 0, 3),
            drawn,
            "another seed, another heat"
        );
    }
}
