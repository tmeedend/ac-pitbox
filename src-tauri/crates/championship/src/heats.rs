//! The heats of a round and the races they lead to (DISC§14.4, DISC§18): the
//! groups a heat runs, the intermediate classification the heats make, the
//! cars each race after them takes.

use std::collections::HashMap;

use crate::grid::{Earlier, GridRule, HeatPart, Key, Tables};
use crate::model::{Championship, Penalty, ResultLine};
use crate::ruleset::Ruleset;

fn is_heat(rule: &GridRule) -> bool {
    matches!(rule, GridRule::Heat { .. })
}

/// A super heat or a prefinal: one share of the cars through.
fn is_part(rule: &GridRule) -> bool {
    matches!(rule, GridRule::HeatsFinal { part: Some(_), .. })
}

fn is_repechage(rule: &GridRule) -> bool {
    matches!(rule, GridRule::Repechage { .. })
}

/// Share `part` of `through`, taken in turn: the first in the first share,
/// the second in the second…
fn share(through: impl Iterator<Item = String>, part: HeatPart) -> Vec<String> {
    let of = part.of.max(1) as usize;
    let mine = (part.heat as usize).clamp(1, of) - 1;
    through
        .enumerate()
        .filter(|(i, _)| i % of == mine)
        .map(|(_, id)| id)
        .collect()
}

/// `lists` place by place: every list's first, then every list's second…;
/// a car already placed keeps its first place.
fn by_place(lists: &[Vec<String>]) -> Vec<String> {
    let longest = lists.iter().map(Vec::len).max().unwrap_or(0);
    let mut out: Vec<String> = Vec::new();
    for id in (0..longest).flat_map(|place| lists.iter().filter_map(move |l| l.get(place))) {
        if !out.contains(id) {
            out.push(id.clone());
        }
    }
    out
}

impl Earlier<'_> {
    /// What the heats of a round are split on, alternately (DISC§14.4): its
    /// latest qualifying before them, else the standings before the round.
    pub(crate) fn split_order(&self, key: Key) -> Vec<String> {
        let quali = self
            .before
            .iter()
            .filter(|(k, l)| k.0 == key.0 && *k < key && l.kind.is_qualifying())
            .map(|(k, _)| *k)
            .max();
        let order = match quali {
            Some(q) => self.at(q).unwrap_or_default(),
            None => self.standings_before(key.0),
        };
        self.with_every_entry(order)
    }

    /// The ranks of the round's sessions before `at` whose rule `want` picks.
    fn ranks_before(&self, at: Key, want: fn(&GridRule) -> bool) -> Vec<usize> {
        let round = &self.champ.rounds[at.0];
        (0..at.1.min(round.sessions.len()))
            .filter(|&r| round.sessions[r].grid.as_ref().is_some_and(want))
            .collect()
    }

    /// The cars a rule lets start, when it does not let everyone (DISC§14.4,
    /// DISC§18): a heat its groups, a race after the heats the cars through,
    /// in their order.
    pub(crate) fn cars_of(&self, rule: &GridRule, at: Key) -> Option<Vec<String>> {
        match rule {
            GridRule::Heat { heat, of, against } => {
                let of = (*of).max(1) as usize;
                let group = |g: u32| (g as usize).clamp(1, of) - 1;
                let groups = [Some(group(*heat)), against.map(group)];
                Some(
                    self.split_order(at)
                        .into_iter()
                        .enumerate()
                        .filter(|(i, _)| groups.contains(&Some(i % of)))
                        .map(|(_, id)| id)
                        .collect(),
                )
            }
            GridRule::HeatsFinal {
                qualified,
                part,
                repechage,
            } => {
                let through = self.classification(at)?.into_iter().take(*qualified as usize);
                Some(match part {
                    Some(p) => share(through, *p),
                    None => self.with_repechage(through.collect(), at, *repechage),
                })
            }
            GridRule::Repechage { qualified } => {
                let all = self.classification(at)?;
                let through = self
                    .through_prefinals(at, *qualified)
                    .unwrap_or_else(|| all.iter().take(*qualified as usize).cloned().collect());
                Some(all.into_iter().filter(|id| !through.contains(id)).collect())
            }
            GridRule::PrefinalsFinal { qualified, repechage } => {
                let through = self.through_prefinals(at, *qualified)?;
                Some(self.with_repechage(through, at, *repechage))
            }
            _ => None,
        }
    }

    /// The first `qualified` of each prefinal run before `at`, place by place,
    /// the first prefinal's first (DISC§18.3); `None` before any prefinal.
    fn through_prefinals(&self, at: Key, qualified: u32) -> Option<Vec<String>> {
        let round = &self.champ.rounds[at.0];
        let mut ranks = self.ranks_before(at, is_part);
        ranks.sort_by_key(|&r| match round.sessions[r].grid {
            Some(GridRule::HeatsFinal { part: Some(p), .. }) => p.heat,
            _ => 0,
        });
        let prefinals: Vec<Vec<String>> = ranks
            .into_iter()
            .filter_map(|r| self.at((at.0, r)))
            .map(|o| o.into_iter().take(qualified as usize).collect())
            .collect();
        (!prefinals.is_empty()).then(|| by_place(&prefinals))
    }

    /// `through`, then the first `n` of the round's latest repechage before
    /// `at` behind them (DISC§18.3).
    fn with_repechage(&self, mut through: Vec<String>, at: Key, n: u32) -> Vec<String> {
        let latest = self.ranks_before(at, is_repechage).into_iter().max();
        let first = latest.and_then(|r| self.at((at.0, r))).unwrap_or_default();
        let behind: Vec<String> = first
            .into_iter()
            .filter(|id| !through.contains(id))
            .take(n as usize)
            .collect();
        through.extend(behind);
        through
    }

    /// The intermediate classification of the round's heats run before `at`
    /// (DISC§18.2): each car's points over its heats — and its super heat's,
    /// when the ruleset counts them — the most first, or the fewest; at equal
    /// points, the better qualified first. A car of a heat with no line there
    /// takes the place after the last. Without a heat scale, by place
    /// (DISC§14.4). `None` before the first heat.
    pub(crate) fn classification(&self, at: Key) -> Option<Vec<String>> {
        let Some(scales) = self.ruleset.heats.as_ref().filter(|h| !h.heat.is_empty()) else {
            return self.heats_merged(at);
        };
        let supers = if scales.super_heat.is_empty() {
            Vec::new()
        } else {
            self.ranks_before(at, is_part)
        };
        let round = &self.champ.rounds[at.0];
        let mut totals: HashMap<String, f64> = HashMap::new();
        for (ranks, scale) in [
            (self.ranks_before(at, is_heat), &scales.heat),
            (supers, &scales.super_heat),
        ] {
            for r in ranks {
                let Some(order) = self.at((at.0, r)) else {
                    continue;
                };
                for (i, id) in order.iter().enumerate() {
                    *totals.entry(id.clone()).or_default() += scales.value(scale, i + 1);
                }
                let rule = round.sessions[r].grid.as_ref();
                let missing = rule.and_then(|g| self.cars_of(g, (at.0, r))).unwrap_or_default();
                for id in missing.into_iter().filter(|id| !order.contains(id)) {
                    *totals.entry(id).or_default() += scales.value(scale, order.len() + 1);
                }
            }
        }
        if totals.is_empty() {
            return None;
        }
        let base = self.split_order(at);
        let rank = |id: &String| base.iter().position(|b| b == id).unwrap_or(usize::MAX);
        let mut out: Vec<String> = totals.keys().cloned().collect();
        out.sort_by(|a, b| {
            let (x, y) = (totals[a], totals[b]);
            let points = if scales.fewest_first {
                x.total_cmp(&y)
            } else {
                y.total_cmp(&x)
            };
            points.then(rank(a).cmp(&rank(b)))
        });
        Some(out)
    }

    /// The heats of the round run before `at`, by place: every heat's first,
    /// then every heat's second, heat by heat.
    pub(crate) fn heats_merged(&self, at: Key) -> Option<Vec<String>> {
        let heats: Vec<Vec<String>> = self
            .ranks_before(at, is_heat)
            .into_iter()
            .filter_map(|r| self.at((at.0, r)))
            .collect();
        (!heats.is_empty()).then(|| by_place(&heats))
    }
}

/// Each intermediate classification of round `round` whose races have all
/// run (DISC§18.2): the heats', then the super heats' when the ruleset
/// counts them, with the ranks of the races that made it.
pub(crate) fn complete_classifications(
    tables: &Tables,
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
    round: usize,
) -> Vec<(Vec<usize>, Vec<String>)> {
    let Some(scales) = ruleset.heats.as_ref() else {
        return Vec::new();
    };
    let r = &champ.rounds[round];
    let ranks = |want: fn(&GridRule) -> bool| -> Vec<usize> {
        (0..r.sessions.len())
            .filter(|&k| r.sessions[k].grid.as_ref().is_some_and(want))
            .collect()
    };
    let mut stages = vec![ranks(is_heat)];
    if !scales.super_heat.is_empty() {
        stages.push(ranks(is_part));
    }
    let ran = |rank: usize| results.iter().any(|l| l.round_id == r.id && l.session == rank);
    stages
        .into_iter()
        .filter(|s| !s.is_empty() && s.iter().all(|&k| ran(k)))
        .filter_map(|s| {
            let after = (round, s[s.len() - 1] + 1);
            let earlier = Earlier {
                tables: tables.clone(),
                ..Earlier::new(champ, results, penalties, ruleset, after)
            };
            let order = earlier.classification(after)?;
            Some((s, order))
        })
        .collect()
}

/// Whether the race of rank `rank` of `round` makes the classification
/// rather than score (DISC§18.2): a heat, or a repechage, when the ruleset
/// scores the heats on a scale of their own.
pub(crate) fn scores_nothing(champ: &Championship, ruleset: &Ruleset, round: usize, rank: usize) -> bool {
    ruleset.heats.as_ref().is_some_and(|h| !h.heat.is_empty())
        && champ.rounds[round]
            .sessions
            .get(rank)
            .and_then(|s| s.grid.as_ref())
            .is_some_and(|g| is_heat(g) || is_repechage(g))
}

#[cfg(test)]
mod tests {
    use crate::format::{SessionKind, Template};
    use crate::grid::{race_grid, starters, GridRule, HeatPart, RaceGrid, Tables};
    use crate::model::{ResultLine, Session};
    use crate::ruleset::{builtin_by_id, HeatScoring, Ruleset};
    use crate::scoring::score_sessions;
    use crate::standings::standings;
    use crate::standings::tests::{champ, entry, race, round};

    /// The lines of session `rank` of round `r1`, finished in `ids`' order.
    fn ran(rank: usize, kind: SessionKind, ids: &[&str]) -> Vec<ResultLine> {
        race("r1", ids)
            .into_iter()
            .map(|l| ResultLine {
                session: rank,
                kind,
                ..l
            })
            .collect()
    }

    fn heat(heat: u32, of: u32) -> Session {
        Session {
            grid: Some(GridRule::Heat {
                heat,
                of,
                against: None,
            }),
            ..Session::new(SessionKind::SprintRace, None)
        }
    }

    fn after(qualified: u32, part: Option<HeatPart>, kind: SessionKind) -> Session {
        Session {
            grid: Some(GridRule::HeatsFinal {
                qualified,
                part,
                repechage: 0,
            }),
            ..Session::new(kind, None)
        }
    }

    fn scored(heat: &[f64], super_heat: &[f64], fewest_first: bool) -> Ruleset {
        Ruleset {
            points: vec![25.0, 18.0, 15.0],
            sprint_points: vec![0.0],
            heats: Some(HeatScoring {
                heat: heat.to_vec(),
                fewest_first,
                super_heat: super_heat.to_vec(),
                classification: vec![5.0, 3.0, 1.0],
            }),
            ..Ruleset::default()
        }
    }

    fn ids(v: Option<Vec<String>>) -> Vec<String> {
        v.expect("the rule picks its cars")
    }

    /// A qualifying, two heats on its odd and even places, `then` after them;
    /// a qualified first, d last. The heats finish c, a and b, d.
    fn two_heats(then: Vec<Session>) -> (crate::model::Championship, Vec<ResultLine>) {
        let mut r = round("r1");
        r.sessions = vec![Session::new(SessionKind::Qualifying, None), heat(1, 2), heat(2, 2)];
        r.sessions.extend(then);
        let c = champ(["a", "b", "c", "d"].iter().map(|id| entry(id, None)).collect(), vec![r]);
        let mut results = ran(0, SessionKind::Qualifying, &["a", "b", "c", "d"]);
        results.extend(ran(1, SessionKind::SprintRace, &["c", "a"]));
        results.extend(ran(2, SessionKind::SprintRace, &["b", "d"]));
        (c, results)
    }

    /// DISC§18.1: four groups split on the qualifying, one place in four
    /// each, and every group meets every other once: three heats a driver,
    /// each against a driver of another group exactly once.
    #[test]
    fn four_groups_meet_each_other_once() {
        let mut r = round("r1");
        r.sessions = Template::KartingInternational.sessions();
        let field: Vec<String> = (1..=8).map(|i| format!("q{i}")).collect();
        let c = champ(field.iter().map(|id| entry(id, None)).collect(), vec![r]);
        let order: Vec<&str> = field.iter().map(String::as_str).collect();
        let q = ran(1, SessionKind::Qualifying, &order);
        let rules = builtin_by_id("builtin-karting-international_ok").unwrap();
        let heats: Vec<Vec<String>> = (2..8).map(|k| ids(starters(&c, &q, &[], &rules, (0, k)))).collect();
        assert_eq!(heats[0], ["q1", "q2", "q5", "q6"], "A against B, in qualifying order");
        for a in &field {
            let mine: Vec<&Vec<String>> = heats.iter().filter(|h| h.contains(a)).collect();
            assert_eq!(mine.len(), 3, "{a} runs three heats");
            for b in field.iter().filter(|b| *b != a) {
                let met = mine.iter().filter(|h| h.contains(b)).count();
                let same_group = (field.iter().position(|x| x == a).unwrap() % 4)
                    == (field.iter().position(|x| x == b).unwrap() % 4);
                assert_eq!(met, if same_group { 3 } else { 1 }, "{a} meets {b}");
            }
        }
    }

    /// DISC§18.2: the heats' points add up, the most first; at equal points
    /// the better qualified leads; the final takes the first of it, in order.
    #[test]
    fn the_classification_adds_the_heats_and_breaks_ties_on_qualifying() {
        let (c, results) = two_heats(vec![after(3, None, SessionKind::Race)]);
        let rules = scored(&[10.0, 6.0], &[], false);
        assert_eq!(
            ids(starters(&c, &results, &[], &rules, (0, 3))),
            ["b", "c", "a"],
            "b and c 10, b qualified better; a 6 ahead of d"
        );
        let RaceGrid::Ordered { order, sits_out, .. } = race_grid(&c, &results, &[], &rules, (0, 3)) else {
            panic!("Pit Box builds it");
        };
        assert_eq!(
            (order, sits_out),
            (vec!["b".into(), "c".into(), "a".into()], vec!["d".into()])
        );
        let without_b: Vec<ResultLine> = results.iter().filter(|l| l.entry_id != "b").cloned().collect();
        assert_eq!(
            ids(starters(&c, &without_b, &[], &rules, (0, 3))),
            ["c", "d", "a"],
            "b missing from its heat takes the place after its last: 6, behind d who won it"
        );
    }

    /// DISC§18.2: penalty points — 0 to the winner — classify the fewest
    /// first.
    #[test]
    fn penalty_points_classify_the_fewest_first() {
        let (c, results) = two_heats(vec![after(4, None, SessionKind::Race)]);
        let rules = scored(&[0.0, 2.0], &[], true);
        assert_eq!(ids(starters(&c, &results, &[], &rules, (0, 3))), ["b", "c", "a", "d"]);
    }

    /// DISC§18.2: two super heats share the classification in turn, their
    /// points add to the heats', and the final starts on the sum.
    #[test]
    fn super_heats_share_the_classification_and_the_final_starts_on_the_sum() {
        let half = |heat| Some(HeatPart { heat, of: 2 });
        let (c, mut results) = two_heats(vec![
            after(4, half(1), SessionKind::SprintRace),
            after(4, half(2), SessionKind::SprintRace),
            after(3, None, SessionKind::Race),
        ]);
        let rules = scored(&[10.0, 6.0], &[20.0, 10.0], false);
        assert_eq!(
            ids(starters(&c, &results, &[], &rules, (0, 3))),
            ["b", "a"],
            "1st and 3rd"
        );
        assert_eq!(
            ids(starters(&c, &results, &[], &rules, (0, 4))),
            ["c", "d"],
            "2nd and 4th"
        );
        results.extend(ran(3, SessionKind::SprintRace, &["a", "b"]));
        results.extend(ran(4, SessionKind::SprintRace, &["d", "c"]));
        assert_eq!(
            ids(starters(&c, &results, &[], &rules, (0, 5))),
            ["a", "d", "b"],
            "a and d 26, b and c 20, each pair on qualifying"
        );
    }

    /// DISC§18.3: the prefinals share the classification; the first of each
    /// go to the final place by place, the first prefinal's on the odd
    /// places; the others race the repechage, whose first complete the grid.
    #[test]
    fn the_final_alternates_the_prefinals_and_takes_the_repechage_behind() {
        let field = ["a", "b", "c", "d", "e", "f", "g", "h"];
        let mut r = round("r1");
        let half = |heat| Some(HeatPart { heat, of: 2 });
        r.sessions = vec![
            Session::new(SessionKind::Qualifying, None),
            heat(1, 2),
            heat(2, 2),
            after(8, half(1), SessionKind::SprintRace),
            after(8, half(2), SessionKind::SprintRace),
            Session {
                grid: Some(GridRule::Repechage { qualified: 2 }),
                ..Session::new(SessionKind::SprintRace, None)
            },
            Session {
                grid: Some(GridRule::PrefinalsFinal {
                    qualified: 2,
                    repechage: 1,
                }),
                ..Session::new(SessionKind::Race, None)
            },
        ];
        let c = champ(field.iter().map(|id| entry(id, None)).collect(), vec![r]);
        let rules = scored(&[10.0, 6.0, 3.0, 1.0], &[], false);
        let mut results = ran(0, SessionKind::Qualifying, &field);
        results.extend(ran(1, SessionKind::SprintRace, &["a", "c", "e", "g"]));
        results.extend(ran(2, SessionKind::SprintRace, &["b", "d", "f", "h"]));
        let at = |results: &[ResultLine], k| ids(starters(&c, results, &[], &rules, (0, k)));
        assert_eq!(at(&results, 3), ["a", "c", "e", "g"], "prefinal A: the odd places");
        assert_eq!(at(&results, 4), ["b", "d", "f", "h"], "prefinal B: the even places");
        results.extend(ran(3, SessionKind::SprintRace, &["e", "a", "g", "c"]));
        results.extend(ran(4, SessionKind::SprintRace, &["d", "b", "h", "f"]));
        assert_eq!(
            at(&results, 5),
            ["c", "f", "g", "h"],
            "the others, in the classification's order"
        );
        results.extend(ran(5, SessionKind::SprintRace, &["h", "c", "f", "g"]));
        let RaceGrid::Ordered { order, sits_out, .. } = race_grid(&c, &results, &[], &rules, (0, 6)) else {
            panic!("Pit Box builds it");
        };
        assert_eq!(
            order,
            ["e", "d", "a", "b", "h"],
            "A on the odd places, the repechage's first behind"
        );
        assert_eq!(sits_out, ["c", "f", "g"]);
    }

    /// DISC§14.4: a skipped round has no qualifying, so its heats split on the
    /// standings before it. A whole season of them is scored at once: worked
    /// out anew at each round, this test would not end.
    #[test]
    fn a_season_of_heats_without_qualifying_is_scored_at_once() {
        let (mut c, one) = two_heats(vec![after(3, None, SessionKind::Race)]);
        let mut results = Vec::new();
        for i in 0..12 {
            let id = format!("s{i}");
            results.extend(one.iter().filter(|l| l.kind.is_race()).cloned().map(|l| ResultLine {
                round_id: id.clone(),
                ..l
            }));
            let r = crate::model::Round {
                id,
                ..c.rounds[0].clone()
            };
            c.rounds.push(r);
        }
        c.rounds.remove(0);
        let rules = scored(&[10.0, 6.0], &[], false);
        let table = standings(&c, &results, &[], &rules, false);
        assert_eq!(table.rounds_run, 12, "every round scored");
        let points: Vec<f64> = table.drivers[0].rounds.iter().map(|r| r.points).collect();
        assert!(points[0] > 0.0, "its heats scored");
        assert!(
            points.iter().all(|p| *p == points[0]),
            "the same round, the same points: {points:?}"
        );
    }

    /// DISC§18.2: the heats score no championship points race by race; once
    /// they have all run, their classification scores, carried by each car's
    /// last heat. A classification not complete yet scores nothing.
    #[test]
    fn heats_score_through_their_classification_once_all_run() {
        let (c, results) = two_heats(vec![after(3, None, SessionKind::Race)]);
        let rules = scored(&[10.0, 6.0], &[], false);
        let points = |lines: &[ResultLine]| -> Vec<(String, usize, f64)> {
            score_sessions(&Tables::default(), &c, lines, &[], &rules)
                .into_iter()
                .filter(|s| s.kind.is_race())
                .flat_map(|s| s.cars.into_iter().map(move |x| (x.entry_id, s.session, x.points)))
                .collect()
        };
        let first_heat_only: Vec<ResultLine> = results.iter().filter(|l| l.session < 2).cloned().collect();
        assert!(
            points(&first_heat_only).iter().all(|p| p.2 == 0.0),
            "one heat of two run: nothing yet"
        );
        let mut got = points(&results);
        got.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            got,
            [
                ("a".to_string(), 1, 1.0),
                ("b".to_string(), 2, 5.0),
                ("c".to_string(), 1, 3.0),
                ("d".to_string(), 2, 0.0)
            ],
            "b, c, a classified: 5, 3, 1 on their heat"
        );
    }
}
