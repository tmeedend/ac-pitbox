//! Knockout qualifying (DISC§9.4): the round's last qualifying sessions
//! before a race are its stages — Q1, Q2, Q3 —, each run by the fastest of the
//! one before. Quick Drive runs one qualifying per launch, so each stage is a
//! launch of its own, sent only the cars still in (`runners`), and Pit Box
//! builds the race's grid from the three (`grid`).

use std::collections::HashMap;

use serde::Serialize;

use crate::grid::{effective_rule, Earlier, GridRule, Key};
use crate::model::{Championship, Penalty, ResultLine, Round};
use crate::ruleset::Ruleset;

/// The qualifying sessions of the knockout of race `race`, in order: the
/// last three of the round run before it, fewer when it has fewer. A race
/// between two of them parts them: the sprint's own qualifying is no stage of
/// the Grand Prix's.
pub(crate) fn stages(round: &Round, race: usize) -> Vec<usize> {
    let before = &round.sessions[..race.min(round.sessions.len())];
    let Some(last) = before.iter().rposition(|s| s.kind.is_qualifying()) else {
        return Vec::new();
    };
    let from = before[..last]
        .iter()
        .rposition(|s| s.kind.is_race())
        .map_or(0, |race| race + 1);
    let q: Vec<usize> = (from..=last).filter(|&i| before[i].kind.is_qualifying()).collect();
    q[q.len().saturating_sub(3)..].to_vec()
}

/// How many cars run each of `stages` stages in a field of `field`: all of
/// them, then the cars beyond the last stage's `last` cut by equal shares.
/// The real seasons all hold to it: 22 cars run 22, 16 and 10; 20 run 20, 15
/// and 10; 24 run 24, 17 and 10. An odd share leaves the extra car out early.
pub fn stage_sizes(field: usize, stages: usize, last: usize) -> Vec<usize> {
    let last = last.min(field);
    let steps = stages.saturating_sub(1);
    (0..stages)
        .map(|i| match steps {
            0 => field,
            _ => last + (field - last) * (steps - i) / steps,
        })
        .collect()
}

/// A stage of a knockout as the round page shows it: the session's rank and
/// how many cars run it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Stage {
    pub session: usize,
    pub cars: usize,
}

/// The knockouts of a round (DISC§9.4), each its stages in order: Q1, Q2, Q3.
/// A qualifying is in one of them at most, and one stage alone is an ordinary
/// qualifying.
pub fn knockouts(champ: &Championship, round: &Round) -> Vec<Vec<Stage>> {
    let mut out: Vec<Vec<Stage>> = Vec::new();
    for race in (0..round.sessions.len()).filter(|&i| round.sessions[i].kind.is_race()) {
        let GridRule::Knockout { last } = effective_rule(&champ.settings, round, race) else {
            continue;
        };
        let ranks = stages(round, race);
        if ranks.len() < 2 || out.iter().flatten().any(|s| ranks.contains(&s.session)) {
            continue;
        }
        let sizes = stage_sizes(champ.entries.len(), ranks.len(), last as usize);
        out.push(
            ranks
                .into_iter()
                .zip(sizes)
                .map(|(session, cars)| Stage { session, cars })
                .collect(),
        );
    }
    out
}

/// The qualifying sessions passed with the one at `rank` (CHAMP§14.4bis): the
/// stages of its knockout from there on — out of one, the player has nothing
/// to run in the next —, else itself alone.
pub(crate) fn passed_with(champ: &Championship, round: &Round, rank: usize) -> Vec<usize> {
    knockouts(champ, round)
        .into_iter()
        .map(|stages| stages.into_iter().map(|s| s.session).collect::<Vec<_>>())
        .find(|stages| stages.contains(&rank))
        .map_or(vec![rank], |stages| stages.into_iter().filter(|s| *s >= rank).collect())
}

/// The order of each stage run so far, its runners only: the first stage's
/// whole field, then each next one's cars in the order it timed them — a car
/// it did not time behind, in the order it came through. `None` before the
/// first stage has run.
fn orders(earlier: &Earlier, round: usize, stages: &[usize], sizes: &[usize]) -> Option<Vec<Vec<String>>> {
    let (first, rest) = stages.split_first()?;
    let mut out = vec![earlier.with_every_entry(earlier.at((round, *first))?)];
    for (k, rank) in rest.iter().enumerate() {
        let previous = out.last().expect("one stage at least");
        let mut runners = previous[..sizes[k + 1].min(previous.len())].to_vec();
        let timed = earlier.at((round, *rank)).unwrap_or_default();
        // Stable: the untimed keep the order they came through in.
        runners.sort_by_key(|id| timed.iter().position(|t| t == id).unwrap_or(usize::MAX));
        out.push(runners);
    }
    Some(out)
}

/// The grid of a race under `GridRule::Knockout`: the last stage's order,
/// then each earlier stage's cars knocked out of the next, in its order.
/// `None` before its first stage has run.
pub(crate) fn grid(earlier: &Earlier, at: Key, last: u32) -> Option<Vec<String>> {
    let (round, race) = at;
    let stages = stages(&earlier.champ.rounds[round], race);
    let sizes = stage_sizes(earlier.champ.entries.len(), stages.len(), last as usize);
    let orders = orders(earlier, round, &stages, &sizes)?;
    let mut grid = orders.last().cloned().unwrap_or_default();
    for k in (0..orders.len() - 1).rev() {
        let cut = sizes[k + 1].min(orders[k].len());
        grid.extend(orders[k][cut..].iter().cloned());
    }
    Some(grid)
}

/// The first stage's best laps: the 107 % rule judges the knockout on it,
/// the one every car runs (DISC§9.3).
pub(crate) fn first_stage_times(earlier: &Earlier, at: Key) -> HashMap<String, u32> {
    let (round, race) = at;
    let Some(first) = stages(&earlier.champ.rounds[round], race).first().copied() else {
        return HashMap::new();
    };
    earlier
        .before
        .iter()
        .filter(|(k, _)| *k == (round, first))
        .filter_map(|(_, l)| Some((l.entry_id.clone(), l.best_lap_ms?)))
        .collect()
}

/// The cars sent to the qualifying at `at` when it is a stage of a knockout
/// after its first (DISC§9.4): those the stage before let through. `None`:
/// every entry. The player is always sent — the game needs their car — and
/// knocked out, their times count for nothing.
pub fn runners(
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
    at: Key,
) -> Option<Vec<String>> {
    let (round, rank) = at;
    let r = champ.rounds.get(round)?;
    let race = (rank + 1..r.sessions.len()).find(|&k| r.sessions[k].kind.is_race())?;
    let GridRule::Knockout { last } = effective_rule(&champ.settings, r, race) else {
        return None;
    };
    let stages = stages(r, race);
    let i = stages.iter().position(|&s| s == rank).filter(|&i| i > 0)?;
    let sizes = stage_sizes(champ.entries.len(), stages.len(), last as usize);
    let earlier = Earlier::new(champ, results, penalties, ruleset, at);
    let orders = orders(&earlier, round, &stages[..i], &sizes)?;
    let previous = orders.last()?;
    Some(previous[..sizes[i].min(previous.len())].to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{SessionKind, Template};
    use crate::grid::{race_grid, RaceGrid};
    use crate::ruleset::builtin_by_id;
    use crate::standings::tests::{champ, entry, race, round};

    fn quali(rank: usize, ids: &[&str]) -> Vec<ResultLine> {
        race("r1", ids)
            .into_iter()
            .enumerate()
            .map(|(i, mut l)| {
                l.session = rank;
                l.kind = SessionKind::Qualifying;
                l.best_lap_ms = Some(90_000 + i as u32 * 100);
                l
            })
            .collect()
    }

    fn knockout_champ(ids: &[&str], last: u32) -> Championship {
        let mut r = round("r1");
        r.sessions = Template::GrandPrixKnockout.sessions();
        let race = r.sessions.len() - 1;
        r.sessions[race].grid = Some(GridRule::Knockout { last });
        champ(ids.iter().map(|i| entry(i, None)).collect(), vec![r])
    }

    const Q1: usize = 3;
    const Q2: usize = 4;
    const Q3: usize = 5;
    const RACE: usize = 6;

    /// DISC§9.4: the real seasons' cuts, kept for any field.
    #[test]
    fn each_stage_cuts_the_field_beyond_the_last_by_equal_shares() {
        assert_eq!(stage_sizes(20, 3, 10), [20, 15, 10], "2017–2025");
        assert_eq!(stage_sizes(22, 3, 10), [22, 16, 10], "2006–2007, 2013–2016, 2026");
        assert_eq!(stage_sizes(24, 3, 10), [24, 17, 10], "2010–2012");
        assert_eq!(
            stage_sizes(13, 3, 10),
            [13, 11, 10],
            "a small field: the odd car out early"
        );
        assert_eq!(
            stage_sizes(8, 3, 10),
            [8, 8, 8],
            "fewer cars than the last stage: nobody out"
        );
    }

    /// CHAMP§14.3: the round page groups the stages, each with its cars; a
    /// weekend whose race takes the season's qualifying has none.
    #[test]
    fn a_round_gives_its_knockout_stages_with_the_cars_of_each() {
        let mut c = knockout_champ(&["a", "b", "c", "d", "me", "f"], 2);
        let stage = |session, cars| Stage { session, cars };
        assert_eq!(
            knockouts(&c, &c.rounds[0]),
            [vec![stage(Q1, 6), stage(Q2, 4), stage(Q3, 2)]]
        );
        c.rounds[0].sessions[RACE].grid = Some(GridRule::Qualifying);
        assert!(knockouts(&c, &c.rounds[0]).is_empty(), "an ordinary grid");
    }

    /// DISC§9.4: a stage taken out of a sprint weekend is not replaced by the
    /// sprint's own qualifying.
    #[test]
    fn the_sprints_qualifying_is_no_stage_of_the_knockout() {
        use crate::model::Session;
        let mut c = knockout_champ(&["a", "b", "c", "d"], 2);
        let s = |kind| Session::new(kind, None);
        c.rounds[0].sessions = vec![
            s(SessionKind::Qualifying),
            s(SessionKind::SprintRace),
            s(SessionKind::Qualifying),
            s(SessionKind::Qualifying),
            Session {
                grid: Some(GridRule::Knockout { last: 2 }),
                ..s(SessionKind::Race)
            },
        ];
        assert_eq!(stages(&c.rounds[0], 4), [2, 3], "the two after the sprint");
        c.rounds[0].sessions[1].grid = Some(GridRule::Knockout { last: 2 });
        assert_eq!(stages(&c.rounds[0], 1), [0], "the sprint's own");
    }

    /// DISC§9.4: the template runs Q1, Q2 and Q3 in three launches, the
    /// race in its own, so that Pit Box builds its grid.
    #[test]
    fn the_knockout_weekend_runs_each_stage_in_its_own_launch() {
        let c = knockout_champ(&["a"], 10);
        let launches = c.rounds[0].launches(&c.settings);
        let with = |rank: usize| {
            launches
                .iter()
                .find(|l| l.sessions.contains(&rank))
                .unwrap()
                .sessions
                .clone()
        };
        assert_ne!(with(Q1), with(Q2), "Q1 and Q2 apart");
        assert_ne!(with(Q2), with(Q3), "Q2 and Q3 apart");
        assert_eq!(with(RACE), [RACE], "the race alone");
    }

    /// DISC§9.4: each stage is sent the cars the one before let through,
    /// the player always.
    #[test]
    fn each_stage_is_run_by_the_fastest_of_the_one_before() {
        let c = knockout_champ(&["a", "b", "c", "d", "me", "f"], 2);
        let ruleset = builtin_by_id("builtin-gp-2017").unwrap();
        let mut results = quali(Q1, &["f", "a", "b", "c", "d", "me"]);
        assert_eq!(runners(&c, &results, &[], &ruleset, (0, Q1)), None, "Q1: everyone");
        assert_eq!(
            runners(&c, &results, &[], &ruleset, (0, Q2)),
            Some(vec!["f".into(), "a".into(), "b".into(), "c".into()]),
            "Q2: the first four of six"
        );
        results.extend(quali(Q2, &["c", "b", "f", "a"]));
        assert_eq!(
            runners(&c, &results, &[], &ruleset, (0, Q3)),
            Some(vec!["c".into(), "b".into()]),
            "Q3: the first two of Q2's four"
        );
    }

    /// DISC§9.4: the grid is Q3's order, then the cars knocked out of Q3 in
    /// Q2's order, then those knocked out of Q2 in Q1's; a time set by a car
    /// already out counts for nothing.
    #[test]
    fn the_grid_takes_each_stage_for_the_cars_it_kept() {
        let c = knockout_champ(&["a", "b", "c", "d", "me", "f"], 2);
        let ruleset = builtin_by_id("builtin-gp-2017").unwrap();
        let mut results = quali(Q1, &["f", "a", "b", "c", "d", "me"]);
        // The player, out in Q1, drove Q2 anyway: the game needs their car.
        results.extend(quali(Q2, &["me", "c", "b", "f", "a"]));
        results.extend(quali(Q3, &["b", "c"]));
        let RaceGrid::Ordered { order, .. } = race_grid(&c, &results, &[], &ruleset, (0, RACE)) else {
            panic!("Pit Box builds it");
        };
        assert_eq!(order, ["b", "c", "f", "a", "d", "me"]);

        let partial = quali(Q1, &["f", "a", "b", "c", "d", "me"]);
        let RaceGrid::Ordered { order, .. } = race_grid(&c, &partial, &[], &ruleset, (0, RACE)) else {
            panic!("Pit Box builds it");
        };
        assert_eq!(
            order,
            ["f", "a", "b", "c", "d", "me"],
            "Q2 and Q3 left unrun: Q1's order"
        );
    }
}
