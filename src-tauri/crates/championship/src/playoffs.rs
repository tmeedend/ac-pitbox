//! The final phase of a season (DISC§4.9): after a regular season, the
//! qualified drivers have their points reset, are cut round after round, and
//! the title may go to the best placed of a final race. Applied to the
//! standings every time, as everything else (CHAMP§9.3).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::format::SessionKind;
use crate::model::Championship;
use crate::ruleset::Ruleset;
use crate::scoring::ScoredSession;
use crate::standings::DriverStanding;

/// A final phase, written for the real season's calendar; a calendar of
/// another length takes the same share of rounds (DISC§4.9).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Playoffs {
    /// The rounds of the real season, and of its regular season.
    pub rounds: u32,
    pub regular_rounds: u32,
    /// How many drivers the regular season qualifies.
    pub qualified: u32,
    /// Also qualified: whoever is within these points of the leader (stock
    /// car 2004–2006: 400), on the real calendar.
    pub within_points: Option<f64>,
    /// A driver who won a race qualifies before the others (stock car 2014–).
    pub winners_first: bool,
    /// Places taken by the most wins among a band of the standings.
    pub wildcards: Option<Wildcards>,
    /// What the qualified start the phase with.
    pub reset: Reset,
    /// Each cut ends a part of the phase: its `races`, then the `keep`
    /// first go on with its reset.
    pub cuts: Vec<Cut>,
    /// The last race decides the title among those still in: the best placed
    /// is champion, and they score no bonus in it.
    pub final_race: bool,
    /// A race won during a part of the phase takes its winner through its cut.
    pub win_advances: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wildcards {
    pub count: u32,
    /// The band of the regular season's standings they come from, inclusive.
    pub from: u32,
    pub to: u32,
}

/// Points a qualified driver restarts from: a base, then bonuses for the
/// season so far — its wins, its stage wins and its place in the regular
/// season. A wildcard takes the base only.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reset {
    pub base: f64,
    pub per_win: f64,
    pub per_stage_win: f64,
    /// By place in the regular season's standings, first first.
    pub by_place: Vec<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cut {
    pub races: u32,
    pub keep: u32,
    pub reset: Reset,
}

/// Where a driver stands in the final phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PlayoffMark {
    /// Still in contention.
    Qualified,
    /// Out at the cut ending part `part` (from 1).
    Eliminated { part: u32 },
    /// In the final race.
    Finalist,
}

/// The phase on a calendar of `rounds` rounds: the regular season's length,
/// then each part's, the final last. `None` when the calendar is too short to
/// hold a regular round and every part: the season is then scored plainly.
pub fn parts(p: &Playoffs, rounds: usize) -> Option<(usize, Vec<usize>)> {
    let mut real: Vec<u32> = p.cuts.iter().map(|c| c.races.max(1)).collect();
    let real_phase = p.rounds.saturating_sub(p.regular_rounds).max(1);
    let tail = real_phase.saturating_sub(real.iter().sum());
    real.push(if p.final_race { 1 } else { tail.max(1) });
    let n = rounds as u32;
    if n < real.len() as u32 + 1 {
        return None;
    }
    let phase = ((2 * n * real_phase + p.rounds.max(1)) / (2 * p.rounds.max(1))).clamp(real.len() as u32, n - 1);
    let lengths = if p.final_race {
        let mut l = spread(&real[..real.len() - 1], phase - 1);
        l.push(1);
        l
    } else {
        spread(&real, phase)
    };
    Some(((n - phase) as usize, lengths.into_iter().map(|l| l as usize).collect()))
}

/// `total` rounds shared in proportion to `real`, one at least each.
fn spread(real: &[u32], total: u32) -> Vec<u32> {
    if real.is_empty() {
        return Vec::new();
    }
    let whole: u32 = real.iter().sum::<u32>().max(1);
    let mut out: Vec<u32> = real.iter().map(|&r| (r * total / whole).max(1)).collect();
    let mut i = 0;
    while out.iter().sum::<u32>() < total {
        out[i % real.len()] += 1;
        i += 1;
    }
    while out.iter().sum::<u32>() > total {
        match out.iter_mut().filter(|x| **x > 1).max_by_key(|x| **x) {
            Some(x) => *x -= 1,
            None => break,
        }
    }
    out
}

/// What the phase needs from the season scored so far.
struct Season<'a> {
    champ: &'a Championship,
    sessions: &'a [ScoredSession],
}

impl Season<'_> {
    fn round_ids(&self, range: std::ops::Range<usize>) -> Vec<&str> {
        self.champ.rounds[range].iter().map(|r| r.id.as_str()).collect()
    }

    fn run(&self, round: usize) -> bool {
        let id = &self.champ.rounds[round].id;
        self.sessions.iter().any(|s| &s.round_id == id && s.kind.is_race())
    }

    fn wins(&self, entry: &str, range: std::ops::Range<usize>) -> u32 {
        let ids = self.round_ids(range);
        self.sessions
            .iter()
            .filter(|s| s.kind == SessionKind::Race && ids.contains(&s.round_id.as_str()))
            .filter(|s| {
                s.cars
                    .iter()
                    .any(|c| c.entry_id == entry && c.position == 1 && !c.dnf && !c.disqualified)
            })
            .count() as u32
    }

    /// The order of `among` in the race of round `round`, if it has run:
    /// the final, where only the finalists' order between them counts.
    fn order_among(&self, round: usize, among: &[String]) -> Vec<String> {
        let id = &self.champ.rounds[round].id;
        self.sessions
            .iter()
            .find(|s| &s.round_id == id && s.kind == SessionKind::Race)
            .map(|s| {
                s.cars
                    .iter()
                    .filter(|c| among.contains(&c.entry_id))
                    .map(|c| c.entry_id.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    fn stage_wins(&self, entry: &str, range: std::ops::Range<usize>) -> u32 {
        let ids = self.round_ids(range);
        self.sessions
            .iter()
            .filter(|s| ids.contains(&s.round_id.as_str()))
            .flat_map(|s| &s.stage_winners)
            .filter(|w| *w == entry)
            .count() as u32
    }
}

fn reset_value(reset: &Reset, season: &Season, entry: &str, place: Option<usize>, upto: usize) -> f64 {
    reset.base
        + reset.per_win * f64::from(season.wins(entry, 0..upto))
        + reset.per_stage_win * f64::from(season.stage_wins(entry, 0..upto))
        + place.and_then(|p| reset.by_place.get(p)).copied().unwrap_or(0.0)
}

/// The standings once the phase is applied (DISC§4.9). `drivers` come ranked
/// on the season's plain points, their round scores in calendar order;
/// `deducted` gives each driver's penalty points.
pub fn apply(
    p: &Playoffs,
    ruleset: &Ruleset,
    champ: &Championship,
    sessions: &[ScoredSession],
    deducted: impl Fn(&str) -> f64,
    drivers: &mut [DriverStanding],
) {
    let Some((regular, lengths)) = parts(p, champ.rounds.len()) else {
        return;
    };
    let season = Season { champ, sessions };
    let n = champ.rounds.len();
    if !((0..regular).all(|r| season.run(r)) || (regular..n).any(|r| season.run(r))) {
        return;
    }
    let guest = |id: &str| champ.entry(id).is_some_and(|e| e.guest);
    // The regular season's standings: its points, then its wins, then the
    // plain ranking's order.
    let mut regular_order: Vec<(String, f64, u32)> = drivers
        .iter()
        .filter(|d| !guest(&d.entry_id))
        .map(|d| {
            let pts = points_in(d, 0..regular) - deducted(&d.entry_id);
            (d.entry_id.clone(), pts, season.wins(&d.entry_id, 0..regular))
        })
        .collect();
    regular_order.sort_by(|a, b| b.1.total_cmp(&a.1).then(b.2.cmp(&a.2)));
    let Phase {
        base,
        since,
        eliminated,
        alive,
        finalists,
    } = play_parts(p, &season, drivers, &regular_order, regular, &lengths);

    let final_order = finalists.map_or_else(Vec::new, |r| season.order_among(r, &alive));
    let event = finalists.and_then(|r| ruleset.event(champ.rounds[r].event.as_deref()));
    for d in drivers.iter_mut() {
        let id = d.entry_id.clone();
        let Some(&from) = since.get(&id) else { continue };
        let finalist = finalists.is_some() && alive.contains(&id);
        let mut points = base[&id] - deducted(&id);
        // DISC§4.9: in the final, a finalist scores its place alone.
        match final_order.iter().position(|e| *e == id).filter(|_| finalist) {
            Some(i) => {
                let field = final_order.len() as u32;
                points += ruleset.finish_points(SessionKind::Race, event, 0, 1, i as u32 + 1, field);
            }
            None => points += d.rounds[from..n].iter().map(|r| r.points).sum::<f64>(),
        }
        d.points = points;
        d.playoff = Some(match eliminated.get(&id) {
            Some(&part) => PlayoffMark::Eliminated { part },
            None if finalist => PlayoffMark::Finalist,
            None => PlayoffMark::Qualified,
        });
    }
    rank(drivers, guest, &final_order);
}

/// What a driver scored over `range` of the calendar's rounds.
fn points_in(d: &DriverStanding, range: std::ops::Range<usize>) -> f64 {
    d.rounds[range].iter().map(|r| r.points).sum()
}

/// Where the phase stands after its parts run so far.
struct Phase {
    /// Each driver's latest reset, and the round it counts from.
    base: HashMap<String, f64>,
    since: HashMap<String, usize>,
    /// Out at the cut ending this part, from 1.
    eliminated: HashMap<String, u32>,
    /// Still in contention.
    alive: Vec<String>,
    /// The final's round, once the phase has reached it.
    finalists: Option<usize>,
}

/// The phase after its regular season of `regular` rounds, then its parts
/// of `lengths` rounds, as far as they have run: who qualified, who each cut
/// let through, and the points each restarts from.
fn play_parts(
    p: &Playoffs,
    season: &Season,
    drivers: &[DriverStanding],
    regular_order: &[(String, f64, u32)],
    regular: usize,
    lengths: &[usize],
) -> Phase {
    let n = season.champ.rounds.len();
    let place = |id: &str| regular_order.iter().position(|(e, ..)| e == id);
    let total = |id: &str, from: usize| -> f64 {
        drivers
            .iter()
            .find(|d| d.entry_id == id)
            .map_or(0.0, |d| points_in(d, from..n))
    };
    let (chosen, wildcards) = qualify(p, regular_order, regular);
    let mut base: HashMap<String, f64> = chosen
        .iter()
        .map(|id| {
            let value = if wildcards.contains(id) {
                p.reset.base
            } else {
                reset_value(&p.reset, season, id, place(id), regular)
            };
            (id.clone(), value)
        })
        .collect();
    let mut since: HashMap<String, usize> = chosen.iter().map(|id| (id.clone(), regular)).collect();
    let mut eliminated: HashMap<String, u32> = HashMap::new();
    let mut alive = chosen;
    let mut finalists: Option<usize> = None;
    let mut start = regular;
    for (k, len) in lengths.iter().enumerate() {
        let end = start + len;
        if p.final_race && k == lengths.len() - 1 {
            finalists = Some(start);
            break;
        }
        let Some(cut) = p.cuts.get(k) else { break };
        if !(start..end).all(|r| season.run(r)) {
            break;
        }
        // Each driver's phase total: its latest reset, plus what it scored since.
        let score = |id: &str| base[id] + total(id, since[id]) - total(id, end);
        let (kept, out) = cut_part(p, cut, season, &alive, score, start..end);
        for id in out {
            eliminated.insert(id, k as u32 + 1);
        }
        for id in &kept {
            base.insert(id.clone(), reset_value(&cut.reset, season, id, place(id), end));
            since.insert(id.clone(), end);
        }
        alive = kept;
        start = end;
    }
    Phase {
        base,
        since,
        eliminated,
        alive,
        finalists,
    }
}

/// Who the regular season qualifies (DISC§4.9), from its standings (id,
/// points, wins): the first `qualified`, the winners first when the phase
/// says so, whoever is within its points of the leader on a calendar of
/// `regular` regular rounds, then the wildcards — returned apart too.
fn qualify(p: &Playoffs, regular_order: &[(String, f64, u32)], regular: usize) -> (Vec<String>, Vec<String>) {
    let q = (p.qualified as usize).min(regular_order.len());
    let mut chosen: Vec<String> = Vec::new();
    if p.winners_first {
        let mut winners: Vec<&(String, f64, u32)> = regular_order.iter().filter(|o| o.2 > 0).collect();
        winners.sort_by_key(|a| std::cmp::Reverse(a.2));
        chosen.extend(winners.into_iter().take(q).map(|o| o.0.clone()));
    }
    for (id, ..) in regular_order {
        if chosen.len() >= q {
            break;
        }
        if !chosen.contains(id) {
            chosen.push(id.clone());
        }
    }
    if let (Some(w), Some(leader)) = (p.within_points, regular_order.first()) {
        let gap = w * regular as f64 / f64::from(p.regular_rounds.max(1));
        for (id, pts, _) in regular_order {
            if leader.1 - pts <= gap && !chosen.contains(id) {
                chosen.push(id.clone());
            }
        }
    }
    let mut wildcards: Vec<String> = Vec::new();
    if let Some(w) = p.wildcards {
        let from = (w.from as usize).saturating_sub(1).min(regular_order.len());
        let to = (w.to as usize).min(regular_order.len()).max(from);
        let mut band: Vec<&(String, f64, u32)> = regular_order[from..to]
            .iter()
            .filter(|o| !chosen.contains(&o.0))
            .collect();
        band.sort_by_key(|a| std::cmp::Reverse(a.2));
        wildcards.extend(band.into_iter().take(w.count as usize).map(|o| o.0.clone()));
        chosen.extend(wildcards.iter().cloned());
    }
    (chosen, wildcards)
}

/// The cut ending a part run over `rounds`: those still in, on their phase
/// `score` — a race won in the part first when wins advance —, the `keep`
/// first going on. Returns who goes on and who is out.
fn cut_part(
    p: &Playoffs,
    cut: &Cut,
    season: &Season,
    alive: &[String],
    score: impl Fn(&str) -> f64,
    rounds: std::ops::Range<usize>,
) -> (Vec<String>, Vec<String>) {
    let mut ranked = alive.to_vec();
    ranked.sort_by(|a, b| score(b).total_cmp(&score(a)));
    if p.win_advances {
        ranked.sort_by_key(|id| season.wins(id, rounds.clone()) == 0);
    }
    let out = ranked.split_off((cut.keep as usize).min(ranked.len()));
    (ranked, out)
}

/// Those in contention, then the eliminated, latest out first, then the
/// others; the finalists in the final's order once it has run.
fn rank(drivers: &mut [DriverStanding], guest: impl Fn(&str) -> bool, final_order: &[String]) {
    let tier = |d: &DriverStanding| -> (u8, u32, usize) {
        match d.playoff {
            _ if guest(&d.entry_id) => (3, 0, 0),
            Some(PlayoffMark::Finalist) => (
                0,
                0,
                final_order.iter().position(|e| *e == d.entry_id).unwrap_or(usize::MAX),
            ),
            Some(PlayoffMark::Qualified) => (0, 0, 0),
            Some(PlayoffMark::Eliminated { part }) => (1, u32::MAX - part, 0),
            None => (2, 0, 0),
        }
    };
    drivers.sort_by(|a, b| tier(a).cmp(&tier(b)).then(b.points.total_cmp(&a.points)));
    for (i, d) in drivers.iter_mut().enumerate() {
        d.position = i as u32 + 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ResultLine;
    use crate::standings::standings;
    use crate::standings::tests::{champ, entry, race, round};

    fn season(rounds: usize, finishes: &[&[&str]]) -> (Championship, Vec<ResultLine>) {
        let c = champ(
            ["a", "b", "c", "d"].iter().map(|id| entry(id, None)).collect(),
            (1..=rounds).map(|i| round(&format!("r{i}"))).collect(),
        );
        let lines = finishes
            .iter()
            .enumerate()
            .flat_map(|(i, ids)| race(&format!("r{}", i + 1), ids))
            .collect();
        (c, lines)
    }

    fn rules(playoffs: Playoffs) -> Ruleset {
        Ruleset {
            points: vec![10.0, 5.0, 3.0, 1.0],
            playoffs: Some(playoffs),
            ..Ruleset::default()
        }
    }

    fn table(c: &Championship, lines: &[ResultLine], r: &Ruleset) -> Vec<(String, f64)> {
        standings(c, lines, &[], r, false)
            .drivers
            .into_iter()
            .map(|d| (d.entry_id, d.points))
            .collect()
    }

    /// DISC§4.9: a calendar of another length keeps the phase's share, one
    /// round at least to each part; too short for every part, no phase.
    #[test]
    fn the_phase_takes_its_share_of_the_calendar() {
        let cut = |races| Cut {
            races,
            keep: 0,
            reset: Reset::default(),
        };
        let p = Playoffs {
            rounds: 36,
            regular_rounds: 26,
            cuts: vec![cut(3), cut(3), cut(3)],
            final_race: true,
            ..Playoffs::default()
        };
        assert_eq!(parts(&p, 36), Some((26, vec![3, 3, 3, 1])), "the real season");
        assert_eq!(parts(&p, 12), Some((8, vec![1, 1, 1, 1])), "a part each, at least");
        assert_eq!(parts(&p, 4), None, "no room for a regular round");
    }

    /// DISC§4.9: the qualified restart from the base and their bonus per win
    /// once the regular season is over; the others keep their points, behind.
    #[test]
    fn the_qualified_restart_from_the_reset() {
        let p = Playoffs {
            rounds: 3,
            regular_rounds: 2,
            qualified: 2,
            reset: Reset {
                base: 5000.0,
                per_win: 10.0,
                ..Reset::default()
            },
            ..Playoffs::default()
        };
        let (c, lines) = season(3, &[&["a", "b", "c", "d"], &["c", "a", "b", "d"]]);
        assert_eq!(
            table(&c, &lines, &rules(p.clone())),
            [
                ("a".into(), 5010.0),
                ("c".into(), 5010.0),
                ("b".into(), 8.0),
                ("d".into(), 2.0)
            ],
            "a and c qualified with a win each; equal, a ahead on the regular season"
        );
        let (c, lines) = season(
            3,
            &[&["a", "b", "c", "d"], &["c", "a", "b", "d"], &["d", "b", "c", "a"]],
        );
        let t = table(&c, &lines, &rules(p));
        assert_eq!(t[0], ("c".into(), 5013.0), "the phase decides");
        assert_eq!(
            t[2],
            ("b".into(), 13.0),
            "a driver left out stays behind, whatever its points"
        );
    }

    /// DISC§4.9: a winner qualifies before a driver with more points.
    #[test]
    fn a_winner_qualifies_first() {
        let p = Playoffs {
            rounds: 3,
            regular_rounds: 2,
            qualified: 2,
            winners_first: true,
            reset: Reset {
                base: 2000.0,
                ..Reset::default()
            },
            ..Playoffs::default()
        };
        let (c, lines) = season(3, &[&["a", "b", "c", "d"], &["d", "b", "a", "c"]]);
        let s = standings(&c, &lines, &[], &rules(p), false);
        let qualified: Vec<&str> = s
            .drivers
            .iter()
            .filter(|d| d.playoff.is_some())
            .map(|d| d.entry_id.as_str())
            .collect();
        assert_eq!(qualified, ["a", "d"], "d won, b only scored more");
    }

    /// DISC§4.9: a cut keeps the winners of its part, then the most points;
    /// the final ranks the finalists by their order in it, and an eliminated
    /// driver comes behind them.
    #[test]
    fn a_cut_then_a_final_decide_the_title() {
        let p = Playoffs {
            rounds: 4,
            regular_rounds: 1,
            qualified: 3,
            reset: Reset {
                base: 2000.0,
                ..Reset::default()
            },
            cuts: vec![Cut {
                races: 2,
                keep: 2,
                reset: Reset {
                    base: 3000.0,
                    ..Reset::default()
                },
            }],
            final_race: true,
            win_advances: true,
            ..Playoffs::default()
        };
        let (c, lines) = season(
            4,
            &[
                &["a", "b", "c", "d"],
                &["c", "b", "a", "d"],
                &["b", "a", "c", "d"],
                &["c", "d", "b", "a"],
            ],
        );
        let s = standings(&c, &lines, &[], &rules(p), false);
        let t: Vec<(&str, f64, Option<PlayoffMark>)> = s
            .drivers
            .iter()
            .map(|d| (d.entry_id.as_str(), d.points, d.playoff))
            .collect();
        assert_eq!(
            t,
            [
                ("c", 3010.0, Some(PlayoffMark::Finalist)),
                ("b", 3005.0, Some(PlayoffMark::Finalist)),
                ("a", 2009.0, Some(PlayoffMark::Eliminated { part: 1 })),
                ("d", 8.0, None),
            ],
            "c and b won in the part and go through; c ahead of b in the final, b second of the finalists"
        );
    }

    /// DISC§4.9: a wildcard comes from its band by wins, and restarts from
    /// the base alone.
    #[test]
    fn a_wildcard_takes_the_base_alone() {
        let p = Playoffs {
            rounds: 4,
            regular_rounds: 3,
            qualified: 1,
            wildcards: Some(Wildcards {
                count: 1,
                from: 2,
                to: 4,
            }),
            reset: Reset {
                base: 2000.0,
                per_win: 3.0,
                ..Reset::default()
            },
            ..Playoffs::default()
        };
        let (c, lines) = season(
            4,
            &[&["a", "b", "c", "d"], &["a", "b", "c", "d"], &["d", "b", "c", "a"]],
        );
        let t = table(&c, &lines, &rules(p));
        assert_eq!(t[0], ("a".into(), 2006.0), "two wins");
        assert_eq!(t[1], ("d".into(), 2000.0), "d won once, b never: the base alone");
    }
}
