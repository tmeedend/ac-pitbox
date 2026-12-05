//! The starting grid of a race (CHAMP§8).
//!
//! The default — the qualifying of the same launch — is what AC does by
//! itself, for free. Every other rule makes Pit Box build the grid: read the
//! earlier results, order the entries, send them to the game in that order
//! (CHAMP§8.3).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::format::SessionKind;
use crate::model::{Championship, Penalty, PenaltyKind, ResultLine};
use crate::ruleset::Ruleset;
use crate::standings::{classify, standings};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GridRule {
    /// The qualifying of the same launch; else the round's latest qualifying.
    #[default]
    Qualifying,
    /// The better time of every qualifying of the round (DISC§9.2): a driver
    /// timed in one only takes that one, a driver timed in none starts behind.
    BestOfQualifying,
    Standings,
    ReverseStandings,
    /// The first `n` of the previous race, reversed; the others behind them in
    /// their finishing order — the sprint format.
    ReverseTopOfPreviousRace {
        n: u32,
    },
    PreviousRaceOrder,
    Random,
    /// Typed by hand. Entries missing from it start behind, in entry order.
    Fixed {
        entry_ids: Vec<String>,
    },
}

impl GridRule {
    /// A rule the qualifying of the race's own launch honours: the game then
    /// builds the grid itself.
    pub fn reads_qualifying(&self) -> bool {
        matches!(self, Self::Qualifying | Self::BestOfQualifying)
    }

    fn is_reversed(&self) -> bool {
        matches!(self, Self::ReverseStandings | Self::ReverseTopOfPreviousRace { .. })
    }
}

/// Why a grid is not what its rule asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GridFallback {
    /// The rule names a result that does not exist yet: the standings instead.
    NoEarlierResult,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RaceGrid {
    /// The game builds it from the qualifying it runs just before.
    FromQualifying,
    /// Entry ids, pole first.
    Ordered {
        order: Vec<String>,
        fallback: Option<GridFallback>,
        /// Beyond 107 % of the best qualifying time (DISC§9.3): not sent.
        #[serde(default)]
        not_qualified: Vec<String>,
    },
}

/// A session's place in the season: round, launch, session.
type Key = (usize, usize, usize);

/// The rule a race really follows: its own, else the season's; a reversed rule
/// in the first race of a round becomes the qualifying when the season says
/// to reverse only the second.
pub fn effective_rule(champ: &Championship, round: usize, launch: usize, session: usize) -> GridRule {
    let r = &champ.rounds[round];
    let own = r.launches[launch].sessions[session].grid.clone();
    let rule = own.unwrap_or_else(|| champ.settings.grid.clone());
    if champ.settings.reverse_second_race_only && rule.is_reversed() {
        let first_race = r
            .launches
            .iter()
            .enumerate()
            .flat_map(|(l, la)| la.sessions.iter().enumerate().map(move |(s, se)| (l, s, se.kind)))
            .find(|(_, _, k)| k.is_race())
            .map(|(l, s, _)| (l, s));
        if first_race == Some((launch, session)) {
            return GridRule::Qualifying;
        }
    }
    rule
}

/// Does the race at `session` of `launch` follow a qualifying of its own launch?
pub fn qualifies_in_launch(champ: &Championship, round: usize, launch: usize, session: usize) -> bool {
    champ.rounds[round].launches[launch].sessions[..session]
        .iter()
        .any(|s| s.kind.is_qualifying())
}

fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The grid of the race at (`round`, `launch`, `session`).
pub fn race_grid(
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
    at: Key,
) -> RaceGrid {
    let (round, launch, session) = at;
    let rule = effective_rule(champ, round, launch, session);
    if rule.reads_qualifying() && qualifies_in_launch(champ, round, launch, session) {
        return RaceGrid::FromQualifying;
    }
    let earlier = Earlier::new(champ, results, penalties, ruleset, at);
    let (mut order, fallback) = order_for(&rule, &earlier, at);
    let not_qualified = if champ.settings.rule_107 && rule.reads_qualifying() {
        earlier.beyond_107(round, rule == GridRule::Qualifying)
    } else {
        Vec::new()
    };
    // Only entries of the championship, each once; the missing behind, in
    // entry order — a car added since that result still starts.
    let mut seen: std::collections::HashSet<String> = not_qualified.iter().cloned().collect();
    order.retain(|id| champ.entry(id).is_some() && seen.insert(id.clone()));
    for e in &champ.entries {
        if seen.insert(e.id.clone()) {
            order.push(e.id.clone());
        }
    }
    if champ.settings.carry_grid_penalties {
        earlier.apply_grid_penalties(&mut order);
    }
    RaceGrid::Ordered {
        order,
        fallback,
        not_qualified,
    }
}

/// The order a rule gives, and whether it had to fall back on the standings.
fn order_for(rule: &GridRule, earlier: &Earlier, at: Key) -> (Vec<String>, Option<GridFallback>) {
    let (round, launch, session) = at;
    let or_standings = |found: Option<Vec<String>>| match found {
        Some(order) => (order, None),
        None => (earlier.standings(), Some(GridFallback::NoEarlierResult)),
    };
    match rule {
        GridRule::Qualifying => or_standings(earlier.latest(|k, r| k.is_qualifying() && r == round)),
        GridRule::BestOfQualifying => {
            let times = earlier.qualifying_times(round, false);
            let mut timed: Vec<(&String, &u32)> = times.iter().collect();
            timed.sort_by_key(|(id, ms)| (**ms, (*id).clone()));
            or_standings((!timed.is_empty()).then(|| timed.into_iter().map(|(id, _)| id.clone()).collect()))
        }
        GridRule::Standings => (earlier.standings(), None),
        GridRule::ReverseStandings => {
            let mut o = earlier.standings();
            o.reverse();
            (o, None)
        }
        GridRule::PreviousRaceOrder => or_standings(earlier.latest(|k, _| k.is_race())),
        GridRule::ReverseTopOfPreviousRace { n } => or_standings(earlier.latest(|k, _| k.is_race()).map(|mut o| {
            let n = (*n as usize).min(o.len());
            o[..n].reverse();
            o
        })),
        GridRule::Random => {
            let champ = earlier.champ;
            let mut o: Vec<String> = champ.entries.iter().map(|e| e.id.clone()).collect();
            let mut state = mix(champ.rounds[round].weather_seed ^ (launch as u64) << 8 ^ session as u64);
            for i in (1..o.len()).rev() {
                state = mix(state);
                o.swap(i, (state % (i as u64 + 1)) as usize);
            }
            (o, None)
        }
        GridRule::Fixed { entry_ids } => (entry_ids.clone(), None),
    }
}

/// The results run before a race, and what a grid reads from them.
struct Earlier<'a> {
    champ: &'a Championship,
    penalties: &'a [Penalty],
    ruleset: &'a Ruleset,
    before: Vec<(Key, &'a ResultLine)>,
}

impl<'a> Earlier<'a> {
    fn new(
        champ: &'a Championship,
        results: &'a [ResultLine],
        penalties: &'a [Penalty],
        ruleset: &'a Ruleset,
        at: Key,
    ) -> Self {
        let round_rank: HashMap<&str, usize> = champ
            .rounds
            .iter()
            .enumerate()
            .map(|(i, r)| (r.id.as_str(), i))
            .collect();
        let before = results
            .iter()
            .filter_map(|l| {
                round_rank
                    .get(l.round_id.as_str())
                    .map(|r| ((*r, l.launch, l.session), l))
            })
            .filter(|(k, _)| *k < at)
            .collect();
        Self {
            champ,
            penalties,
            ruleset,
            before,
        }
    }

    fn penalties_of(&self, key: Key) -> Vec<&'a Penalty> {
        let round_id = &self.champ.rounds[key.0].id;
        self.penalties
            .iter()
            .filter(|p| &p.round_id == round_id && p.launch == key.1 && p.session == key.2)
            .collect()
    }

    /// The latest earlier session matching `want` (its kind, its round),
    /// classified with its penalties.
    fn latest(&self, want: impl Fn(SessionKind, usize) -> bool) -> Option<Vec<String>> {
        let key = self
            .before
            .iter()
            .filter(|(k, l)| want(l.kind, k.0))
            .map(|(k, _)| *k)
            .max()?;
        let lines: Vec<&ResultLine> = self.before.iter().filter(|(k, _)| *k == key).map(|(_, l)| *l).collect();
        Some(
            classify(&lines, &self.penalties_of(key))
                .into_iter()
                .map(|c| c.entry_id)
                .collect(),
        )
    }

    /// Each driver's best lap in the round's qualifying sessions run before
    /// the race: the latest one only, or all of them.
    fn qualifying_times(&self, round: usize, latest_only: bool) -> HashMap<String, u32> {
        let quali = |k: &Key, l: &ResultLine| k.0 == round && l.kind.is_qualifying();
        let latest = self.before.iter().filter(|(k, l)| quali(k, l)).map(|(k, _)| *k).max();
        let mut out: HashMap<String, u32> = HashMap::new();
        for (k, l) in &self.before {
            if !quali(k, l) || (latest_only && Some(*k) != latest) {
                continue;
            }
            if let Some(ms) = l.best_lap_ms {
                out.entry(l.entry_id.clone())
                    .and_modify(|t| *t = (*t).min(ms))
                    .or_insert(ms);
            }
        }
        out
    }

    /// The drivers whose best qualifying time is beyond 107 % of the best one
    /// (DISC§9.3). The player always starts: a season they cannot race in is
    /// no season. A driver without a time starts, behind.
    fn beyond_107(&self, round: usize, latest_only: bool) -> Vec<String> {
        let times = self.qualifying_times(round, latest_only);
        let Some(best) = times.values().min().map(|ms| u64::from(*ms)) else {
            return Vec::new();
        };
        let mut out: Vec<String> = times
            .into_iter()
            .filter(|(id, ms)| u64::from(*ms) * 100 > best * 107 && !self.champ.entry(id).is_some_and(|e| e.is_player))
            .map(|(id, _)| id)
            .collect();
        out.sort();
        out
    }

    fn standings(&self) -> Vec<String> {
        let lines: Vec<ResultLine> = self.before.iter().map(|(_, l)| (*l).clone()).collect();
        standings(self.champ, &lines, self.penalties, self.ruleset, false)
            .drivers
            .into_iter()
            .map(|d| d.entry_id)
            .collect()
    }

    /// Grid places from the latest session run before this race (CHAMP§10.2).
    fn apply_grid_penalties(&self, order: &mut Vec<String>) {
        let Some(last) = self.before.iter().map(|(k, _)| *k).max() else {
            return;
        };
        for p in self.penalties_of(last) {
            if let PenaltyKind::GridPlaces { places } = p.kind {
                if let Some(i) = order.iter().position(|id| *id == p.entry_id) {
                    let car = order.remove(i);
                    let to = (i + places as usize).min(order.len());
                    order.insert(to, car);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{SessionKind, Template};
    use crate::model::Launch;
    use crate::ruleset::builtin_by_id;
    use crate::standings::tests::{champ, entry, race, round};

    fn f1() -> Ruleset {
        builtin_by_id("builtin-gp-2025").unwrap()
    }

    fn sprint_round(id: &str) -> crate::model::Round {
        let mut r = round(id);
        r.launches = Template::Sprint.launches().iter().map(|l| l.to_launch()).collect();
        r
    }

    fn sprint(round: &str, ids: &[&str]) -> Vec<ResultLine> {
        race(round, ids)
            .into_iter()
            .map(|mut l| {
                l.session = 2;
                l.kind = SessionKind::SprintRace;
                l
            })
            .collect()
    }

    /// CHAMP§8.2: the default is the game's own grid, from the qualifying it runs.
    #[test]
    fn a_race_after_its_qualifying_lets_the_game_build_the_grid() {
        let c = champ(vec![entry("a", None), entry("b", None)], vec![round("r1")]);
        assert_eq!(race_grid(&c, &[], &[], &f1(), (0, 0, 2)), RaceGrid::FromQualifying);
    }

    /// CHAMP§8.1: the sprint format — the first N of the previous race, reversed.
    #[test]
    fn the_sunday_race_reverses_the_top_of_the_sprint() {
        let mut c = champ(
            vec![entry("a", None), entry("b", None), entry("c", None), entry("d", None)],
            vec![sprint_round("r1")],
        );
        c.rounds[0].launches[1].sessions[0].grid = Some(GridRule::ReverseTopOfPreviousRace { n: 3 });
        let results = sprint("r1", &["a", "b", "c", "d"]);
        match race_grid(&c, &results, &[], &f1(), (0, 1, 0)) {
            RaceGrid::Ordered { order, fallback, .. } => {
                assert_eq!(order, ["c", "b", "a", "d"]);
                assert_eq!(fallback, None);
            }
            other => panic!("Pit Box builds this grid: {other:?}"),
        }
    }

    /// A rule naming a result that does not exist falls back on the standings,
    /// and says so.
    #[test]
    fn a_missing_result_falls_back_on_the_standings() {
        let mut c = champ(vec![entry("a", None), entry("b", None)], vec![round("r1")]);
        c.rounds[0].launches = vec![Launch {
            overrides: Default::default(),
            sessions: vec![crate::model::Session {
                kind: SessionKind::Race,
                duration: None,
                grid: Some(GridRule::PreviousRaceOrder),
            }],
        }];
        match race_grid(&c, &[], &[], &f1(), (0, 0, 0)) {
            RaceGrid::Ordered { order, fallback, .. } => {
                assert_eq!(order, ["a", "b"], "entry order before any result");
                assert_eq!(fallback, Some(GridFallback::NoEarlierResult));
            }
            other => panic!("{other:?}"),
        }
    }

    /// The reversed standings, and a reversed rule kept for the second race only.
    #[test]
    fn reverse_only_for_the_second_race() {
        let mut c = champ(
            vec![entry("a", None), entry("b", None), entry("c", None)],
            vec![round("r1"), sprint_round("r2")],
        );
        c.settings.grid = GridRule::ReverseStandings;
        c.settings.reverse_second_race_only = true;
        let results = race("r1", &["a", "b", "c"]);
        // R2's sprint is its first race: the qualifying of its launch.
        assert_eq!(race_grid(&c, &results, &[], &f1(), (1, 0, 2)), RaceGrid::FromQualifying);
        match race_grid(&c, &results, &[], &f1(), (1, 1, 0)) {
            RaceGrid::Ordered { order, .. } => assert_eq!(order, ["c", "b", "a"], "standings reversed"),
            other => panic!("{other:?}"),
        }
    }

    /// Grid penalties from the previous session push the car back.
    #[test]
    fn grid_penalties_are_carried_when_asked() {
        let mut c = champ(
            vec![entry("a", None), entry("b", None), entry("c", None)],
            vec![sprint_round("r1")],
        );
        c.settings.carry_grid_penalties = true;
        c.rounds[0].launches[1].sessions[0].grid = Some(GridRule::PreviousRaceOrder);
        let results = sprint("r1", &["a", "b", "c"]);
        let p = Penalty {
            id: "p".into(),
            entry_id: "a".into(),
            round_id: "r1".into(),
            launch: 0,
            session: 2,
            kind: PenaltyKind::GridPlaces { places: 2 },
            reason: String::new(),
            source: Default::default(),
        };
        match race_grid(&c, &results, &[p], &f1(), (0, 1, 0)) {
            RaceGrid::Ordered { order, .. } => assert_eq!(order, ["b", "c", "a"]),
            other => panic!("{other:?}"),
        }
    }

    /// A random grid is the same for the same round: a round replays identically.
    #[test]
    fn a_random_grid_is_drawn_from_the_round_seed() {
        let mut c = champ(
            (0..8).map(|i| entry(&format!("e{i}"), None)).collect(),
            vec![round("r1")],
        );
        c.rounds[0].launches[0].sessions[2].grid = Some(GridRule::Random);
        let a = race_grid(&c, &[], &[], &f1(), (0, 0, 2));
        let b = race_grid(&c, &[], &[], &f1(), (0, 0, 2));
        assert_eq!(a, b, "same seed, same grid");
        let RaceGrid::Ordered { order, .. } = a else { panic!() };
        assert_eq!(order.len(), 8, "every entry starts");
    }

    fn two_qualifying_round(id: &str) -> crate::model::Round {
        let mut r = round(id);
        r.launches = Template::GrandPrixTwoQualifying
            .launches()
            .iter()
            .map(|l| l.to_launch())
            .collect();
        r
    }

    /// A qualifying session's lines: (entry, best lap) at (launch, session).
    fn quali(launch: usize, session: usize, times: &[(&str, Option<u32>)]) -> Vec<ResultLine> {
        times
            .iter()
            .enumerate()
            .map(|(i, (id, ms))| ResultLine {
                round_id: "r1".into(),
                launch,
                session,
                kind: SessionKind::Qualifying,
                entry_id: (*id).into(),
                position: i as u32 + 1,
                laps: 5,
                best_lap_ms: *ms,
                total_ms: 0,
                dnf: false,
            })
            .collect()
    }

    /// DISC§9.2: the better of the two qualifying times makes the grid; a
    /// driver timed in one only takes it, a driver timed in none starts behind.
    #[test]
    fn the_better_of_two_qualifying_sessions_makes_the_grid() {
        let mut c = champ(
            vec![entry("a", None), entry("b", None), entry("c", None), entry("d", None)],
            vec![two_qualifying_round("r1")],
        );
        c.settings.grid = GridRule::BestOfQualifying;
        let mut results = quali(0, 1, &[("a", Some(80_000)), ("b", Some(79_000)), ("d", None)]);
        results.extend(quali(1, 0, &[("a", Some(78_500)), ("c", Some(79_500))]));
        match race_grid(&c, &results, &[], &f1(), (0, 2, 0)) {
            RaceGrid::Ordered { order, fallback, .. } => {
                assert_eq!(order, ["a", "b", "c", "d"], "a on its Saturday time, d untimed behind");
                assert_eq!(fallback, None);
            }
            other => panic!("Pit Box builds this grid: {other:?}"),
        }
    }

    /// DISC§9.3: beyond 107 % of the best time, a car does not start — never
    /// the player, and only when the season asks for the rule.
    #[test]
    fn beyond_107_percent_a_car_does_not_start() {
        let mut c = champ(
            vec![entry("me", None), entry("b", None), entry("slow", None)],
            vec![two_qualifying_round("r1")],
        );
        c.entries[0].is_player = true;
        c.settings.grid = GridRule::BestOfQualifying;
        let results = quali(
            0,
            1,
            &[("b", Some(100_000)), ("me", Some(120_000)), ("slow", Some(107_001))],
        );
        let grid = |c: &Championship| match race_grid(c, &results, &[], &f1(), (0, 2, 0)) {
            RaceGrid::Ordered {
                order, not_qualified, ..
            } => (order, not_qualified),
            other => panic!("{other:?}"),
        };
        let (order, out) = grid(&c);
        assert!(out.is_empty(), "the rule is off by default");
        assert_eq!(order, ["b", "slow", "me"]);
        c.settings.rule_107 = true;
        let (order, out) = grid(&c);
        assert_eq!(out, ["slow"], "107.001 % is out");
        assert_eq!(order, ["b", "me"], "the player starts, last, even beyond 107 %");
    }
}
