//! The starting grid of a race (CHAMP§8).
//!
//! The default — the qualifying of the same launch — is what AC does by
//! itself, for free. Every other rule makes Pit Box build the grid: read the
//! earlier results, order the entries, send them to the game in that order
//! (CHAMP§8.3).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use serde::{Deserialize, Serialize};

use crate::classify::classify;
use crate::format::SessionKind;
use crate::model::{Championship, Penalty, PenaltyKind, ResultLine, Round, SeasonSettings};
use crate::ruleset::Ruleset;
use crate::standings::{standings, standings_with};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GridRule {
    /// The qualifying of the same launch; else the round's latest qualifying.
    #[default]
    Qualifying,
    /// The better time of every qualifying of the round (DISC§9.2): a driver
    /// timed in one only takes that one, a driver timed in none starts behind.
    BestOfQualifying,
    /// The average of each car's best time in every qualifying of the round
    /// (DISC§11.3): one session per driver of a crew. A car timed in fewer
    /// sessions starts behind those timed in all.
    AverageOfQualifying,
    /// The latest qualifying of the round, each car class grouped behind the
    /// one before it in the ruleset's order (DISC§12.2); a car without a time
    /// starts at the back of its class, a car of no class behind them all.
    ByClass,
    Standings,
    ReverseStandings,
    /// The first `n` of the previous race, reversed; the others behind them in
    /// their finishing order — the sprint format.
    ReverseTopOfPreviousRace {
        n: u32,
    },
    /// The same, with `n` drawn between `min` and `max` from the round's
    /// seed (DISC§10.2): the same launch draws the same number again.
    ReverseDrawnTopOfPreviousRace {
        min: u32,
        max: u32,
    },
    PreviousRaceOrder,
    Random,
    /// Typed by hand. Entries missing from it start behind, in entry order.
    Fixed {
        entry_ids: Vec<String>,
    },
    /// The classification of one session of the round, by its rank
    /// (CHAMP§8.2): a sprint from the sprint qualifying when another
    /// qualifying runs between them.
    SessionResult {
        session: usize,
    },
    /// The first `n` of one session of the round, by its rank, reversed; the
    /// others behind in its order (DISC§14.2): a qualifying as well as a race.
    ReverseTopOfSession {
        session: usize,
        n: u32,
    },
    /// The round's latest qualifying, by each car's second best lap
    /// (DISC§14.3); a car without one behind, in the qualifying's order.
    SecondBestQualifyingLap,
    /// A heat (DISC§14.4): only the cars of group `heat` of `of` start, in
    /// the order the groups are split on — and those of group `against`
    /// with them, when the groups meet in turn (DISC§18.1).
    Heat {
        heat: u32,
        of: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        against: Option<u32>,
    },
    /// After the heats run before it (DISC§14.4): the first `qualified` of
    /// their classification (DISC§18.2) start, in its order. With `part`,
    /// only one share of them, taken in turn (a super heat, a prefinal);
    /// then the first `repechage` of the round's repechage, behind.
    HeatsFinal {
        qualified: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        part: Option<HeatPart>,
        #[serde(default, skip_serializing_if = "is_zero")]
        repechage: u32,
    },
    /// The repechage (DISC§18.3): the cars a final on the first `qualified`
    /// of each prefinal — or, without prefinals, of the classification —
    /// leaves out, in the classification's order.
    Repechage {
        qualified: u32,
    },
    /// The final of two prefinals (DISC§18.3): the first `qualified` of each
    /// prefinal, place by place, the first prefinal's on the odd places; then
    /// the first `repechage` of the round's repechage, behind.
    PrefinalsFinal {
        qualified: u32,
        #[serde(default)]
        repechage: u32,
    },
    /// Two stages (DISC§13, Touring 1989–1990): the `top` first of the
    /// round's qualifying in the order of its one-lap qualifying, the others
    /// behind in the order they finished its qualifying race (the sprint).
    TwoStageQualifying {
        top: u32,
    },
    /// The round's latest qualifying from place `top + 1` (DISC§13.3: the
    /// qualifying race of a two-stage weekend). The `top` first sit the race
    /// out; the player always runs, behind.
    QualifyingAfterTop {
        top: u32,
    },
    /// The fewest points of the round's earlier races first (DISC§16.1: the
    /// final on a short oval); at equal points, the standings' tie-break reversed.
    ReverseRoundPoints,
    /// The grid of an earlier race of the round, by its rank, reversed
    /// (DISC§16.1: the second heat on a short oval).
    ReverseGridOf {
        session: usize,
    },
    /// Knockout qualifying (DISC§9.4): the round's last qualifying sessions
    /// before the race are its stages, each run by the fastest of the one
    /// before; the `last` fastest run the final one. The grid is the last
    /// stage's order, then each earlier stage's knocked-out cars in its own.
    Knockout {
        last: u32,
    },
}

/// One share of the cars through, taken in turn (DISC§18.2): share `heat` of
/// `of`, the first through in the first share, the second in the second…
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeatPart {
    pub heat: u32,
    pub of: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl GridRule {
    /// A rule the qualifying of the race's own launch honours: the game then
    /// builds the grid itself.
    pub fn reads_qualifying(&self) -> bool {
        matches!(
            self,
            Self::Qualifying
                | Self::BestOfQualifying
                | Self::AverageOfQualifying
                | Self::ByClass
                | Self::SecondBestQualifyingLap
        )
    }

    /// A rule that places cars from what this round has run so far: the
    /// 107 % limit leaves out of it who did not qualify, as from the
    /// qualifying's own grid (DISC§9.3).
    fn places_after_qualifying(&self) -> bool {
        matches!(
            self,
            Self::PreviousRaceOrder
                | Self::TwoStageQualifying { .. }
                | Self::QualifyingAfterTop { .. }
                | Self::Knockout { .. }
        )
    }

    fn is_reversed(&self) -> bool {
        matches!(
            self,
            Self::ReverseStandings
                | Self::ReverseTopOfPreviousRace { .. }
                | Self::ReverseDrawnTopOfPreviousRace { .. }
                | Self::ReverseTopOfSession { .. }
        )
    }
}

/// How many of the first are reversed on the grid of the race of rank `rank`
/// under `ReverseDrawnTopOfPreviousRace` (DISC§10.2): drawn from the round's
/// seed and the race's rank, so the screen can say it before the start and
/// the launch draws it again the same. Bounds given the wrong way round are
/// taken the right way.
pub fn drawn_reversed(round: &Round, rank: usize, min: u32, max: u32) -> u32 {
    let (lo, hi) = (min.min(max), min.max(max));
    let state = mix(round.weather_seed ^ 0x5245_5645_5253_4500 ^ rank as u64);
    lo + (state % u64::from(hi - lo + 1)) as u32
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
        /// Placed already, they sit the race out (DISC§13.3): not sent.
        #[serde(default)]
        sits_out: Vec<String>,
    },
}

/// A session's place in the season: the round, the session's rank in it.
pub(crate) type Key = (usize, usize);

/// `rule`, unless it reverses the first race of a round when the season says
/// to reverse only the second: the qualifying then.
fn reversed_when_allowed(rule: GridRule, settings: &SeasonSettings, round: &Round, rank: usize) -> GridRule {
    let first_race = || round.sessions.iter().position(|s| s.kind.is_race());
    if settings.reverse_second_race_only && rule.is_reversed() && first_race() == Some(rank) {
        return GridRule::Qualifying;
    }
    rule
}

/// The rule a race is given: its own, else the season's, reversed only where
/// the season allows it. Its sessions may be gone from the round
/// (`effective_rule`).
pub fn stated_rule(settings: &SeasonSettings, round: &Round, rank: usize) -> GridRule {
    let own = round.sessions.get(rank).and_then(|s| s.grid.clone());
    let rule = own.unwrap_or_else(|| settings.grid.clone());
    reversed_when_allowed(rule, settings, round, rank)
}

/// Whether the round still runs the sessions `rule` reads before race
/// `rank`. A rule that reads the season — the standings, the previous race —
/// or sorts whatever it is given always can.
fn has_its_sessions(rule: &GridRule, round: &Round, rank: usize) -> bool {
    let before = &round.sessions[..rank.min(round.sessions.len())];
    let any = |want: &dyn Fn(SessionKind) -> bool| before.iter().any(|s| want(s.kind));
    match rule {
        GridRule::Qualifying
        | GridRule::BestOfQualifying
        | GridRule::AverageOfQualifying
        | GridRule::SecondBestQualifyingLap
        | GridRule::QualifyingAfterTop { .. } => any(&|k| k.is_qualifying()),
        GridRule::TwoStageQualifying { .. } => any(&|k| k == SessionKind::Qualifying),
        // One stage left is an ordinary qualifying.
        GridRule::Knockout { .. } => crate::knockout::stages(round, rank).len() > 1,
        GridRule::SessionResult { session } | GridRule::ReverseTopOfSession { session, .. } => *session < before.len(),
        GridRule::ReverseGridOf { session } => before.get(*session).is_some_and(|s| s.kind.is_race()),
        GridRule::HeatsFinal { .. }
        | GridRule::Repechage { .. }
        | GridRule::PrefinalsFinal { .. }
        | GridRule::ReverseRoundPoints => any(&|k| k.is_race()),
        // By class, the standings are sorted too (CHAMP§8.1).
        GridRule::ByClass
        | GridRule::Standings
        | GridRule::ReverseStandings
        | GridRule::ReverseTopOfPreviousRace { .. }
        | GridRule::ReverseDrawnTopOfPreviousRace { .. }
        | GridRule::PreviousRaceOrder
        | GridRule::Heat { .. }
        | GridRule::Random
        | GridRule::Fixed { .. } => true,
    }
}

/// The rule a race really follows (CHAMP§8.1). The one it is given, while the
/// round runs the sessions it reads; else the season's, on the same
/// conditions; else the qualifying, if the round still runs one before it;
/// else the standings. Nothing stored changes: the sessions put back, the
/// rule is.
pub fn effective_rule(settings: &SeasonSettings, round: &Round, rank: usize) -> GridRule {
    [
        stated_rule(settings, round, rank),
        reversed_when_allowed(settings.grid.clone(), settings, round, rank),
        GridRule::Qualifying,
    ]
    .into_iter()
    .find(|rule| has_its_sessions(rule, round, rank))
    .unwrap_or(GridRule::Standings)
}

/// A race's grid rule as the round page says it (CHAMP§14.3).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RaceRule {
    /// The one it is given, its own or the season's: what this was judged on.
    pub asked: GridRule,
    /// The one its grid will really follow.
    pub runs: GridRule,
    /// The sessions the one it is given reads are gone from the round.
    pub lost: bool,
}

/// The rule of each race of the round, by session rank; `None` for the others.
pub fn race_rules(settings: &SeasonSettings, round: &Round) -> Vec<Option<RaceRule>> {
    let of = |rank: usize| RaceRule {
        asked: round.sessions[rank]
            .grid
            .clone()
            .unwrap_or_else(|| settings.grid.clone()),
        runs: effective_rule(settings, round, rank),
        lost: !has_its_sessions(&stated_rule(settings, round, rank), round, rank),
    };
    (0..round.sessions.len())
        .map(|rank| round.sessions[rank].kind.is_race().then(|| of(rank)))
        .collect()
}

/// Whether the game itself can start this race from the qualifying run just
/// before it, in the same launch: the qualifying rule, or the best of the
/// round's qualifying sessions when there is only one (CHAMP§8.3) — never
/// under the 107 % rule, which only a grid Pit Box builds can apply (DISC§9.3).
pub fn game_builds(settings: &SeasonSettings, round: &Round, rank: usize) -> bool {
    if settings.rule_107 {
        return false;
    }
    // A qualifying in groups is classified in the game as one: only Pit Box
    // takes its groups in turn (DISC§14.3). A one-lap qualifying is run by the
    // player alone, the AI's times drawn on the way back (DISC§13.2): the
    // game's own classification has none of them.
    let latest = round.sessions[..rank.min(round.sessions.len())]
        .iter()
        .rfind(|s| s.kind.is_qualifying());
    if latest.is_some_and(|s| s.groups.is_some_and(|g| g > 1) || s.kind == SessionKind::OneLapQualifying) {
        return false;
    }
    // A qualifying rule in a round without one leaves the race chained to its
    // practice, and Pit Box orders the cars there: judged as it is given.
    let rule = match stated_rule(settings, round, rank) {
        given if given.reads_qualifying() => given,
        _ => effective_rule(settings, round, rank),
    };
    match rule {
        GridRule::Qualifying => true,
        GridRule::BestOfQualifying | GridRule::AverageOfQualifying => {
            round.sessions[..rank.min(round.sessions.len())]
                .iter()
                .filter(|s| s.kind.is_qualifying())
                .count()
                <= 1
        }
        _ => false,
    }
}

/// Does the race of rank `rank` follow a qualifying of its own launch?
pub fn qualifies_in_launch(champ: &Championship, round: usize, rank: usize) -> bool {
    let r = &champ.rounds[round];
    r.launch_of(&champ.settings, rank).is_some_and(|(_, l)| {
        l.sessions
            .iter()
            .take_while(|s| **s != rank)
            .any(|s| r.sessions[*s].kind.is_qualifying())
    })
}

pub(crate) fn mix(mut z: u64) -> u64 {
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
    let (round, rank) = at;
    // shortcut: a category at the back (DISC§16.1) makes Pit Box build every
    // grid, which `game_builds` cannot know: the round's screen still says the
    // game builds a qualifying grid then; teach it the ruleset if one needs both.
    if game_builds(&champ.settings, &champ.rounds[round], rank)
        && qualifies_in_launch(champ, round, rank)
        && ruleset.back_of_grid.is_none()
    {
        return RaceGrid::FromQualifying;
    }
    built_grid(champ, results, penalties, ruleset, at)
}

/// The grid Pit Box builds for the race at `at`, even one the game would build
/// from its qualifying: that of a race sent without it (CHAMP§14.4bis).
pub fn built_grid(
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
    at: Key,
) -> RaceGrid {
    let (round, rank) = at;
    let rule = effective_rule(&champ.settings, &champ.rounds[round], rank);
    let earlier = Earlier::new(champ, results, penalties, ruleset, at);
    let (mut order, fallback) = order_for(&rule, &earlier, at);
    let limited = rule.reads_qualifying() || rule.places_after_qualifying();
    let not_qualified = if champ.settings.rule_107 && limited {
        if let GridRule::Knockout { .. } = rule {
            earlier.beyond(crate::knockout::first_stage_times(&earlier, at))
        } else {
            let latest_only = rule == GridRule::Qualifying || rule.places_after_qualifying();
            earlier.beyond_limit(round, latest_only)
        }
    } else {
        Vec::new()
    };
    // Placed already (DISC§13.3), in another heat or not through to the final
    // (DISC§14.4): they sit the race out. The player always runs, behind — the
    // game needs their car.
    let starters = earlier.cars_of(&rule, at);
    if let Some(cars) = &starters {
        order.retain(|id| cars.contains(id));
    }
    let sits_out: Vec<String> = match (&rule, starters) {
        (GridRule::QualifyingAfterTop { top }, _) => earlier
            .latest_qualifying(round)
            .unwrap_or_default()
            .into_iter()
            .take(*top as usize)
            .filter(|id| !champ.entry(id).is_some_and(|e| e.is_player))
            .collect(),
        (_, Some(cars)) => champ
            .entries
            .iter()
            .filter(|e| !e.is_player && !cars.contains(&e.id))
            .map(|e| e.id.clone())
            .collect(),
        _ => Vec::new(),
    };
    // Only entries of the championship, each once; the missing behind, in
    // entry order — a car added since that result still starts.
    let mut seen: std::collections::HashSet<String> = not_qualified.iter().chain(&sits_out).cloned().collect();
    order.retain(|id| champ.entry(id).is_some() && seen.insert(id.clone()));
    for e in &champ.entries {
        if seen.insert(e.id.clone()) {
            order.push(e.id.clone());
        }
    }
    if champ.settings.carry_grid_penalties {
        earlier.apply_grid_penalties(&mut order);
    }
    if rule == GridRule::ByClass {
        group_by_class(&mut order, champ, ruleset);
    }
    // DISC§16.1: a category starts from the back, in its order (a stable sort).
    if let Some(category) = &ruleset.back_of_grid {
        order.sort_by_key(|id| champ.entry(id).and_then(|e| e.category.as_ref()) == Some(category));
    }
    RaceGrid::Ordered {
        order,
        fallback,
        not_qualified,
        sits_out,
    }
}

/// The cars that start the race at `at` when its rule does not let everyone
/// (DISC§14.4): a heat's group, a final's qualified. `None`: every entry.
pub fn starters(
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
    at: Key,
) -> Option<Vec<String>> {
    let rule = effective_rule(&champ.settings, &champ.rounds[at.0], at.1);
    Earlier::new(champ, results, penalties, ruleset, at).cars_of(&rule, at)
}

/// The order a rule gives, and whether it had to fall back on the standings.
fn order_for(rule: &GridRule, earlier: &Earlier, at: Key) -> (Vec<String>, Option<GridFallback>) {
    let (round, rank) = at;
    let or_standings = |found: Option<Vec<String>>| match found {
        Some(order) => (order, None),
        None => (earlier.standings(), Some(GridFallback::NoEarlierResult)),
    };
    match rule {
        GridRule::Qualifying | GridRule::ByClass => or_standings(earlier.latest_qualifying(round)),
        GridRule::BestOfQualifying => {
            let times = earlier.qualifying_times(round, false);
            let mut timed: Vec<(&String, &u32)> = times.iter().collect();
            timed.sort_by_key(|(id, ms)| (**ms, (*id).clone()));
            let order = (!timed.is_empty()).then(|| timed.into_iter().map(|(id, _)| id.clone()).collect());
            // Nobody timed, all of them passed (CHAMP§14.4bis): the latest's order.
            or_standings(order.or_else(|| earlier.latest_qualifying(round)))
        }
        GridRule::AverageOfQualifying => {
            let times = earlier
                .before
                .iter()
                .filter(|(k, l)| k.0 == round && l.kind.is_qualifying())
                .map(|(_, l)| (l.entry_id.as_str(), l.session, l.best_lap_ms));
            let averages = crate::crew::qualifying_averages(times);
            let order = (!averages.is_empty()).then(|| averages.into_iter().map(|(id, ..)| id).collect());
            or_standings(order.or_else(|| earlier.latest_qualifying(round)))
        }
        GridRule::Standings => (earlier.standings(), None),
        GridRule::ReverseStandings => {
            let mut o = earlier.standings();
            o.reverse();
            (o, None)
        }
        GridRule::PreviousRaceOrder => or_standings(earlier.latest(|k, _| k.is_race())),
        GridRule::ReverseTopOfPreviousRace { n } => {
            or_standings(earlier.latest(|k, _| k.is_race()).map(|o| top_reversed(o, *n)))
        }
        GridRule::ReverseDrawnTopOfPreviousRace { min, max } => {
            let n = drawn_reversed(&earlier.champ.rounds[round], rank, *min, *max);
            or_standings(earlier.latest(|k, _| k.is_race()).map(|o| top_reversed(o, n)))
        }
        GridRule::Random => {
            let champ = earlier.champ;
            let mut o: Vec<String> = champ.entries.iter().map(|e| e.id.clone()).collect();
            // Mixed from the launch and the place in it, as before sessions
            // were edited: a random grid drawn then is drawn again the same.
            let (launch, place) = champ.rounds[round]
                .launch_of(&champ.settings, rank)
                .and_then(|(i, l)| Some((i, l.position_of(rank)?)))
                .unwrap_or((0, rank));
            let mut state = mix(champ.rounds[round].weather_seed ^ (launch as u64) << 8 ^ place as u64);
            for i in (1..o.len()).rev() {
                state = mix(state);
                o.swap(i, (state % (i as u64 + 1)) as usize);
            }
            (o, None)
        }
        GridRule::Fixed { entry_ids } => (entry_ids.clone(), None),
        GridRule::SessionResult { session } => or_standings(earlier.at((round, *session))),
        GridRule::ReverseTopOfSession { session, n } => {
            or_standings(earlier.at((round, *session)).map(|o| top_reversed(o, *n)))
        }
        GridRule::SecondBestQualifyingLap => {
            or_standings(earlier.latest_key(|k, r| k.is_qualifying() && r == round).map(|key| {
                let second = |id: &String| {
                    earlier
                        .before
                        .iter()
                        .find(|(k, l)| *k == key && &l.entry_id == id)
                        .and_then(|(_, l)| l.second_best_lap_ms)
                };
                let mut o = earlier.at(key).unwrap_or_default();
                // Stable: the untimed keep the qualifying's order, behind.
                o.sort_by_key(|id| second(id).map_or((1, 0), |ms| (0, ms)));
                o
            }))
        }
        // The heat's cars come in the order the groups were split on.
        GridRule::Heat { .. } => (earlier.split_order(at), None),
        // DISC§18: the cars through come in their own order, the repechage's behind.
        GridRule::HeatsFinal { .. } | GridRule::Repechage { .. } | GridRule::PrefinalsFinal { .. } => {
            or_standings(earlier.cars_of(rule, at))
        }
        GridRule::TwoStageQualifying { top } => or_standings(two_stages(earlier, round, *top as usize)),
        GridRule::ReverseGridOf { session } => or_standings(earlier.grid_of((round, *session), rank).map(|mut o| {
            o.reverse();
            o
        })),
        GridRule::ReverseRoundPoints => or_standings(earlier.round_points(round).map(|mut o| {
            o.reverse();
            o
        })),
        GridRule::QualifyingAfterTop { top } => or_standings(
            earlier
                .latest_qualifying(round)
                .map(|o| o.into_iter().skip(*top as usize).collect()),
        ),
        GridRule::Knockout { last } => or_standings(crate::knockout::grid(earlier, at, *last)),
    }
}

/// The first `n` of an order the other way round, all of it when it is shorter.
fn top_reversed(mut order: Vec<String>, n: u32) -> Vec<String> {
    let n = (n as usize).min(order.len());
    order[..n].reverse();
    order
}

/// The grid of `GridRule::TwoStageQualifying`; `None` without a qualifying.
/// A car the one-lap or the race did not place keeps its qualifying order.
fn two_stages(earlier: &Earlier, round: usize, top: usize) -> Option<Vec<String>> {
    let of = |kind| earlier.latest(|k, r| k == kind && r == round);
    let mut head = of(SessionKind::Qualifying)?;
    let mut tail = head.split_off(top.min(head.len()));
    for (cars, kind) in [
        (&mut head, SessionKind::OneLapQualifying),
        (&mut tail, SessionKind::SprintRace),
    ] {
        let order = of(kind).unwrap_or_default();
        cars.sort_by_key(|id| order.iter().position(|o| o == id).unwrap_or(usize::MAX));
    }
    head.append(&mut tail);
    Some(head)
}

/// Each car class behind the one before it, in the ruleset's order; the
/// order within a class kept (a stable sort).
fn group_by_class(order: &mut [String], champ: &Championship, ruleset: &Ruleset) {
    let rank = |id: &String| {
        champ
            .entry(id)
            .and_then(|e| e.car_class.as_ref())
            .and_then(|c| ruleset.car_classes.iter().position(|k| &k.id == c))
            .unwrap_or(usize::MAX)
    };
    order.sort_by_key(rank);
}

/// A qualifying's order taken group by group in turn (DISC§14.3): each car's
/// group is its place in `base`, alternately; the group of the fastest first.
fn interleave(order: Vec<String>, base: &[String], n: usize) -> Vec<String> {
    let group = |id: &String| base.iter().position(|b| b == id).map_or(0, |i| i % n);
    let start = order.first().map_or(0, group);
    let total = order.len();
    let mut groups: Vec<std::collections::VecDeque<String>> = vec![Default::default(); n];
    for id in order {
        let g = group(&id);
        groups[g].push_back(id);
    }
    let mut out = Vec::with_capacity(total);
    let mut g = start;
    while out.len() < total {
        if let Some(id) = groups[g].pop_front() {
            out.push(id);
        }
        g = (g + 1) % n;
    }
    out
}

/// The order of the standings before each round, once worked out. A round of
/// heats without a qualifying splits them on the standings before it
/// (DISC§14.4), which score the heats of every round before: worked out
/// again at each step, a karting season of six rounds takes hours. It holds
/// for one season, its results and its ruleset: another field or ruleset
/// starts its own.
pub(crate) type Tables = Rc<RefCell<HashMap<usize, Vec<String>>>>;

/// The results run before a race, and what a grid reads from them.
pub(crate) struct Earlier<'a> {
    pub(crate) champ: &'a Championship,
    pub(crate) penalties: &'a [Penalty],
    pub(crate) ruleset: &'a Ruleset,
    pub(crate) before: Vec<(Key, &'a ResultLine)>,
    pub(crate) tables: Tables,
}

impl<'a> Earlier<'a> {
    pub(crate) fn new(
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
            .filter_map(|l| round_rank.get(l.round_id.as_str()).map(|r| ((*r, l.session), l)))
            .filter(|(k, _)| *k < at)
            .collect();
        Self {
            champ,
            penalties,
            ruleset,
            before,
            tables: Tables::default(),
        }
    }

    fn penalties_of(&self, key: Key) -> Vec<&'a Penalty> {
        let round_id = &self.champ.rounds[key.0].id;
        self.penalties
            .iter()
            .filter(|p| &p.round_id == round_id && p.session == key.1)
            .collect()
    }

    /// One earlier session, classified with its penalties; `None` when it
    /// has not run, or runs later. A qualifying in groups takes them in turn
    /// (DISC§14.3).
    pub(crate) fn at(&self, key: Key) -> Option<Vec<String>> {
        let lines: Vec<&ResultLine> = self.before.iter().filter(|(k, _)| *k == key).map(|(_, l)| *l).collect();
        if lines.is_empty() {
            return None;
        }
        let order: Vec<String> = classify(&lines, &self.penalties_of(key))
            .into_iter()
            .map(|c| c.entry_id)
            .collect();
        let groups = self.champ.rounds[key.0].sessions.get(key.1).and_then(|s| s.groups);
        Some(match groups.filter(|g| *g > 1) {
            Some(n) => interleave(order, &self.with_every_entry(self.standings_before(key.0)), n as usize),
            None => order,
        })
    }

    /// The round's latest qualifying, in its final order.
    fn latest_qualifying(&self, round: usize) -> Option<Vec<String>> {
        self.latest(|k, r| k.is_qualifying() && r == round)
    }

    /// The latest earlier session matching `want` (its kind, its round).
    fn latest_key(&self, want: impl Fn(SessionKind, usize) -> bool) -> Option<Key> {
        self.before
            .iter()
            .filter(|(k, l)| want(l.kind, k.0))
            .map(|(k, _)| *k)
            .max()
    }

    /// The latest earlier session matching `want`, classified with its
    /// penalties.
    pub(crate) fn latest(&self, want: impl Fn(SessionKind, usize) -> bool) -> Option<Vec<String>> {
        self.at(self.latest_key(want)?)
    }

    /// `order`, then every entry it lacks, in entry order. A grouped
    /// qualifying splits on the standings before the round this way
    /// (DISC§14.3): the same groups for every session of the weekend.
    pub(crate) fn with_every_entry(&self, mut order: Vec<String>) -> Vec<String> {
        for e in &self.champ.entries {
            if !order.contains(&e.id) {
                order.push(e.id.clone());
            }
        }
        order
    }

    /// Each driver's best lap in the round's qualifying sessions run before
    /// the race: the latest one only, or all of them.
    fn qualifying_times(&self, round: usize, latest_only: bool) -> HashMap<String, u32> {
        // A single flying lap is no measure of who may start (DISC§9.3).
        let quali =
            |k: &Key, l: &ResultLine| k.0 == round && l.kind.is_qualifying() && l.kind != SessionKind::OneLapQualifying;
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

    /// The drivers whose best qualifying time is beyond 107 % of the best
    /// one, or the ruleset's own share (DISC§9.3). The player always starts: a season they cannot race in is
    /// no season. A driver without a time starts, behind.
    fn beyond_limit(&self, round: usize, latest_only: bool) -> Vec<String> {
        self.beyond(self.qualifying_times(round, latest_only))
    }

    /// The drivers of `times` beyond the limit of its best.
    pub(crate) fn beyond(&self, times: HashMap<String, u32>) -> Vec<String> {
        let advice = self.ruleset.recommended.as_ref();
        let percent = u64::from(advice.and_then(|r| r.qualifying_percent).unwrap_or(107));
        let Some(best) = times.values().min().map(|ms| u64::from(*ms)) else {
            return Vec::new();
        };
        let mut out: Vec<String> = times
            .into_iter()
            .filter(|(id, ms)| {
                u64::from(*ms) * 100 > best * percent && !self.champ.entry(id).is_some_and(|e| e.is_player)
            })
            .map(|(id, _)| id)
            .collect();
        out.sort();
        out
    }

    fn standings(&self) -> Vec<String> {
        self.ranked_before((usize::MAX, 0))
    }

    /// The grid an earlier race of the round started on, as Pit Box built
    /// it, or its qualifying when the game built it; `None` for a session
    /// that is not an earlier race.
    fn grid_of(&self, key: Key, rank: usize) -> Option<Vec<String>> {
        let race = self.champ.rounds[key.0]
            .sessions
            .get(key.1)
            .is_some_and(|s| s.kind.is_race());
        if key.1 >= rank || !race {
            return None;
        }
        let lines: Vec<ResultLine> = self.before.iter().map(|(_, l)| (*l).clone()).collect();
        match race_grid(self.champ, &lines, self.penalties, self.ruleset, key) {
            RaceGrid::Ordered { order, .. } => Some(order),
            RaceGrid::FromQualifying => self.latest_qualifying(key.0),
        }
    }

    /// The order of the points the round's earlier races gave, the most
    /// first, as the standings break a tie; `None` before its first race.
    /// Only this round counts: its own penalties, no final phase.
    fn round_points(&self, round: usize) -> Option<Vec<String>> {
        let id = &self.champ.rounds[round].id;
        let penalties: Vec<Penalty> = self.penalties.iter().filter(|p| &p.round_id == id).cloned().collect();
        let plain = Ruleset {
            playoffs: None,
            ..self.ruleset.clone()
        };
        let lines: Vec<ResultLine> = self
            .before
            .iter()
            .filter(|(k, l)| k.0 == round && l.kind.is_race())
            .map(|(_, l)| (*l).clone())
            .collect();
        if lines.is_empty() {
            return None;
        }
        let order = standings(self.champ, &lines, &penalties, &plain, false).drivers;
        Some(order.into_iter().map(|d| d.entry_id).collect())
    }

    /// The standings before round `round`, one this race's results reach.
    pub(crate) fn standings_before(&self, round: usize) -> Vec<String> {
        if let Some(known) = self.tables.borrow().get(&round) {
            return known.clone();
        }
        let order = self.ranked_before((round, 0));
        self.tables.borrow_mut().insert(round, order.clone());
        order
    }

    /// The standings from the sessions run before `key`.
    fn ranked_before(&self, key: Key) -> Vec<String> {
        let lines: Vec<ResultLine> = self
            .before
            .iter()
            .filter(|(k, _)| *k < key)
            .map(|(_, l)| (*l).clone())
            .collect();
        standings_with(&self.tables, self.champ, &lines, self.penalties, self.ruleset, false)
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
    use crate::model::Session;
    use crate::ruleset::builtin_by_id;
    use crate::standings::tests::{champ, entry, penalty, race, round};

    fn session(rank: usize, kind: SessionKind, times: &[(&str, u32)]) -> Vec<ResultLine> {
        let ids: Vec<&str> = times.iter().map(|t| t.0).collect();
        race("r1", &ids)
            .into_iter()
            .zip(times)
            .map(|(mut l, (_, ms))| {
                l.session = rank;
                l.kind = kind;
                l.best_lap_ms = Some(*ms);
                l
            })
            .collect()
    }

    /// CHAMP§8.1: a rule whose sessions are gone gives way to the season's, then
    /// to the qualifying left, then to the standings; put back, it is back.
    #[test]
    fn a_rule_without_its_sessions_gives_way() {
        use SessionKind::*;
        let mut r = round("r1");
        let s = |kind| Session::new(kind, None);
        let own = |rule| Session {
            grid: Some(rule),
            ..s(Race)
        };
        let knockout = GridRule::Knockout { last: 10 };
        let mut settings = SeasonSettings::default();
        let runs = |settings: &SeasonSettings, r: &Round| {
            let rule = race_rules(settings, r).pop().flatten().unwrap();
            (rule.runs, rule.lost)
        };

        r.sessions = vec![s(Practice), s(Qualifying), s(Qualifying), own(knockout.clone())];
        assert_eq!(runs(&settings, &r), (knockout.clone(), false), "its stages are there");
        r.sessions = vec![s(Practice), s(Qualifying), own(knockout.clone())];
        assert_eq!(
            runs(&settings, &r),
            (GridRule::Qualifying, true),
            "the season's, still possible"
        );
        settings.grid = knockout.clone();
        assert_eq!(
            runs(&settings, &r),
            (GridRule::Qualifying, true),
            "the season's reads them too: the qualifying left"
        );
        r.sessions = vec![s(Practice), own(knockout.clone())];
        assert_eq!(runs(&settings, &r), (GridRule::Standings, true), "no qualifying left");
        settings.grid = GridRule::Random;
        assert_eq!(runs(&settings, &r), (GridRule::Random, true), "the season's reads none");
        assert_eq!(r.sessions[1].grid, Some(knockout), "nothing stored changes");
        assert_eq!(race_rules(&settings, &r)[0], None, "a practice has no grid");
    }

    /// CHAMP§6: a weekend that never had a qualifying keeps its race chained
    /// to its practice under the season's usual rule.
    #[test]
    fn a_race_without_qualifying_stays_chained_to_its_practice() {
        let mut r = round("r1");
        r.sessions = vec![
            Session::new(SessionKind::Practice, None),
            Session::new(SessionKind::Race, None),
        ];
        assert_eq!(r.launches(&SeasonSettings::default()).len(), 1);
    }

    /// DISC§13: the first of the qualifying take their places from the one
    /// lap, the others from the qualifying race.
    #[test]
    fn a_grid_of_two_stages() {
        use SessionKind::*;
        let mut r = round("r1");
        r.sessions = Template::TouringTwoStage.sessions();
        r.sessions[4].grid = Some(GridRule::TwoStageQualifying { top: 2 });
        let c = champ(["a", "b", "c", "d"].iter().map(|i| entry(i, None)).collect(), vec![r]);
        let mut results = session(1, Qualifying, &[("a", 1), ("b", 2), ("c", 3), ("d", 4)]);
        results.extend(session(2, SprintRace, &[("a", 1), ("d", 2), ("b", 3), ("c", 4)]));
        results.extend(session(3, OneLapQualifying, &[("c", 1), ("b", 2), ("a", 3), ("d", 4)]));
        let RaceGrid::Ordered { order, .. } = race_grid(&c, &results, &[], &f1(), (0, 4)) else {
            panic!("Pit Box builds it");
        };
        assert_eq!(
            order,
            ["b", "a", "d", "c"],
            "one lap among the top two, the race behind"
        );

        let mut c = c;
        c.settings.rule_107 = true;
        results.extend(session(4, Race, &[("a", 1), ("b", 2), ("c", 3), ("d", 4)]));
        for rank in [4, 5] {
            let RaceGrid::Ordered { not_qualified, .. } = race_grid(&c, &results, &[], &f1(), (0, rank)) else {
                panic!("Pit Box builds it");
            };
            assert_eq!(
                not_qualified,
                ["b", "c", "d"],
                "race {rank}: judged on the qualifying, not the one lap"
            );
        }
    }

    /// DISC§13.3: the first of the qualifying sit out the qualifying race,
    /// which runs in a launch of its own; the player always runs, behind.
    #[test]
    fn the_top_sit_out_the_qualifying_race() {
        use SessionKind::*;
        let mut r = round("r1");
        r.sessions = Template::TouringTwoStage.sessions();
        r.sessions[2].grid = Some(GridRule::QualifyingAfterTop { top: 2 });
        let c = champ(["a", "b", "me", "d"].iter().map(|i| entry(i, None)).collect(), vec![r]);
        let results = session(1, Qualifying, &[("a", 1), ("me", 2), ("b", 3), ("d", 4)]);
        let RaceGrid::Ordered { order, sits_out, .. } = race_grid(&c, &results, &[], &f1(), (0, 2)) else {
            panic!("Pit Box builds it");
        };
        assert_eq!(
            order,
            ["b", "d", "me"],
            "the rest in qualifying order, the player behind"
        );
        assert_eq!(sits_out, ["a"], "the first sit it out");
        assert_eq!(
            c.rounds[0].launches(&c.settings)[1].sessions,
            [2],
            "the game cannot leave cars out of a race it chains to its qualifying"
        );
    }

    /// DISC§9.3: the ruleset's own share (105 % in Touring 1996), and a
    /// second race on the first's finish leaves out the same cars.
    #[test]
    fn a_limit_of_105_percent_holds_for_both_races() {
        use SessionKind::*;
        let mut r = round("r1");
        r.sessions = Template::TouringTwoRaces.sessions();
        let mut c = champ(["a", "b", "c"].iter().map(|i| entry(i, None)).collect(), vec![r]);
        c.settings.rule_107 = true;
        let rules = builtin_by_id("builtin-german-touring-1996").unwrap();
        let mut results = session(1, Qualifying, &[("a", 100_000), ("b", 105_000), ("c", 106_000)]);
        results.extend(session(2, Race, &[("b", 1), ("a", 2)]));
        for rank in [2, 3] {
            let RaceGrid::Ordered { not_qualified, .. } = race_grid(&c, &results, &[], &rules, (0, rank)) else {
                panic!("Pit Box builds it");
            };
            assert_eq!(not_qualified, ["c"], "race {rank}: 106 % does not start");
        }
    }

    fn f1() -> Ruleset {
        builtin_by_id("builtin-gp-2025").unwrap()
    }

    fn sprint_round(id: &str) -> crate::model::Round {
        let mut r = round(id);
        r.sessions = Template::Sprint.sessions();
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
        assert_eq!(race_grid(&c, &[], &[], &f1(), (0, 2)), RaceGrid::FromQualifying);
    }

    /// CHAMP§8.1: the sprint format — the first N of the previous race, reversed.
    #[test]
    fn the_sunday_race_reverses_the_top_of_the_sprint() {
        let mut c = champ(
            vec![entry("a", None), entry("b", None), entry("c", None), entry("d", None)],
            vec![sprint_round("r1")],
        );
        c.rounds[0].sessions[3].grid = Some(GridRule::ReverseTopOfPreviousRace { n: 3 });
        let results = sprint("r1", &["a", "b", "c", "d"]);
        match race_grid(&c, &results, &[], &f1(), (0, 3)) {
            RaceGrid::Ordered { order, fallback, .. } => {
                assert_eq!(order, ["c", "b", "a", "d"]);
                assert_eq!(fallback, None);
            }
            other => panic!("Pit Box builds this grid: {other:?}"),
        }
    }

    /// DISC§10.2: the number reversed is drawn between the bounds from the
    /// round's seed — the same each time, another on another round — and the
    /// first of the previous race are reversed by it.
    #[test]
    fn a_drawn_reverse_grid_reverses_a_number_drawn_from_the_seed() {
        let ids = ["a", "b", "c", "d", "e", "f", "g", "h"];
        let mut r = round("r1");
        r.sessions = Template::OneMakeReverseGrid.sessions();
        let drawn: Vec<u32> = (0..40)
            .map(|seed| {
                let mut x = r.clone();
                x.weather_seed = seed;
                drawn_reversed(&x, 3, 4, 6)
            })
            .collect();
        assert!(
            drawn.iter().all(|n| (4..=6).contains(n)),
            "within the bounds: {drawn:?}"
        );
        assert!((4..=6).all(|n| drawn.contains(&n)), "every number can come: {drawn:?}");
        assert_eq!(
            drawn_reversed(&r, 3, 6, 4),
            drawn_reversed(&r, 3, 4, 6),
            "bounds either way"
        );
        let c = champ(ids.iter().map(|id| entry(id, None)).collect(), vec![r]);
        let n = drawn_reversed(&c.rounds[0], 3, 4, 6) as usize;
        match race_grid(&c, &race("r1", &ids), &[], &f1(), (0, 3)) {
            RaceGrid::Ordered { order, .. } => {
                let mut want: Vec<&str> = ids.to_vec();
                want[..n].reverse();
                assert_eq!(order, want, "the first {n} reversed");
            }
            other => panic!("Pit Box builds this grid: {other:?}"),
        }
    }

    /// A rule naming a result that does not exist falls back on the standings,
    /// and says so.
    #[test]
    fn a_missing_result_falls_back_on_the_standings() {
        let mut c = champ(vec![entry("a", None), entry("b", None)], vec![round("r1")]);
        c.rounds[0].sessions = vec![crate::model::Session {
            grid: Some(GridRule::PreviousRaceOrder),
            ..crate::model::Session::new(SessionKind::Race, None)
        }];
        match race_grid(&c, &[], &[], &f1(), (0, 0)) {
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
        assert_eq!(race_grid(&c, &results, &[], &f1(), (1, 2)), RaceGrid::FromQualifying);
        match race_grid(&c, &results, &[], &f1(), (1, 3)) {
            RaceGrid::Ordered { order, .. } => assert_eq!(order, ["c", "b", "a"], "standings reversed"),
            other => panic!("{other:?}"),
        }
    }

    /// CHAMP§8.1: « reverse only for the second race » holds for the season's rule
    /// a race falls back on: without a qualifying, the first one starts in the
    /// standings' order.
    #[test]
    fn without_qualifying_the_first_race_still_does_not_reverse() {
        let mut c = champ(
            vec![entry("a", None), entry("b", None), entry("c", None)],
            vec![round("r1"), round("r2")],
        );
        c.rounds[1].sessions = vec![
            Session::new(SessionKind::Race, None),
            Session::new(SessionKind::Race, None),
        ];
        c.settings.grid = GridRule::ReverseStandings;
        c.settings.reverse_second_race_only = true;
        let results = race("r1", &["b", "a", "c"]);
        let order = |rank| ordered(race_grid(&c, &results, &[], &f1(), (1, rank))).0;
        assert_eq!(order(0), ["b", "a", "c"], "the first follows the standings");
        assert_eq!(order(1), ["c", "a", "b"], "the second reverses them");
    }

    /// Grid penalties from the previous session push the car back.
    #[test]
    fn grid_penalties_are_carried_when_asked() {
        let mut c = champ(
            vec![entry("a", None), entry("b", None), entry("c", None)],
            vec![sprint_round("r1")],
        );
        c.settings.carry_grid_penalties = true;
        c.rounds[0].sessions[3].grid = Some(GridRule::PreviousRaceOrder);
        let results = sprint("r1", &["a", "b", "c"]);
        let p = Penalty {
            id: "p".into(),
            entry_id: "a".into(),
            round_id: "r1".into(),
            session: 2,
            kind: PenaltyKind::GridPlaces { places: 2 },
            reason: String::new(),
            source: Default::default(),
        };
        match race_grid(&c, &results, &[p], &f1(), (0, 3)) {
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
        c.rounds[0].sessions[2].grid = Some(GridRule::Random);
        let a = race_grid(&c, &[], &[], &f1(), (0, 2));
        let b = race_grid(&c, &[], &[], &f1(), (0, 2));
        assert_eq!(a, b, "same seed, same grid");
        let RaceGrid::Ordered { order, .. } = a else { panic!() };
        assert_eq!(order.len(), 8, "every entry starts");
    }

    fn two_qualifying_round(id: &str) -> crate::model::Round {
        let mut r = round(id);
        r.sessions = Template::GrandPrixTwoQualifying.sessions();
        r
    }

    /// A qualifying session's lines: (entry, best lap) at session `session`.
    fn quali(session: usize, times: &[(&str, Option<u32>)]) -> Vec<ResultLine> {
        times
            .iter()
            .enumerate()
            .map(|(i, (id, ms))| ResultLine {
                round_id: "r1".into(),
                session,
                kind: SessionKind::Qualifying,
                entry_id: (*id).into(),
                position: i as u32 + 1,
                laps: 5,
                best_lap_ms: *ms,
                total_ms: 0,
                dnf: false,
                laps_led: 0,
                lap_ends_ms: Vec::new(),
                second_best_lap_ms: None,
                stage_laps: Vec::new(),
                absent: false,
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
        let mut results = quali(1, &[("a", Some(80_000)), ("b", Some(79_000)), ("d", None)]);
        results.extend(quali(2, &[("a", Some(78_500)), ("c", Some(79_500))]));
        match race_grid(&c, &results, &[], &f1(), (0, 3)) {
            RaceGrid::Ordered { order, fallback, .. } => {
                assert_eq!(order, ["a", "b", "c", "d"], "a on its Saturday time, d untimed behind");
                assert_eq!(fallback, None);
            }
            other => panic!("Pit Box builds this grid: {other:?}"),
        }
    }

    /// DISC§11.3: qualifying by driver, the average of each car's sessions
    /// makes the grid; a car timed in one only starts behind those timed in
    /// both.
    #[test]
    fn the_average_of_the_qualifying_sessions_makes_the_grid() {
        let mut c = champ(
            vec![entry("a", None), entry("b", None), entry("c", None)],
            vec![two_qualifying_round("r1")],
        );
        c.settings.grid = GridRule::AverageOfQualifying;
        let mut results = quali(1, &[("a", Some(78_000)), ("b", Some(80_000)), ("c", Some(70_000))]);
        results.extend(quali(2, &[("a", Some(83_000)), ("b", Some(80_000))]));
        match race_grid(&c, &results, &[], &f1(), (0, 3)) {
            RaceGrid::Ordered { order, .. } => assert_eq!(order, ["b", "a", "c"], "80 s before 80.5 s, c behind"),
            other => panic!("Pit Box builds this grid: {other:?}"),
        }
    }

    /// DISC§9.5: the grid of a one-lap weekend is the last lap's alone (2003)
    /// or the sum of both (2005, first six rounds), a car timed in one only
    /// behind; Pit Box builds it, the race in a launch of its own.
    #[test]
    fn a_one_lap_weekend_grids_on_its_last_lap_or_on_the_sum_of_both() {
        let mut r = round("r1");
        r.sessions = Template::GrandPrixOneLap.sessions();
        let mut c = champ(vec![entry("a", None), entry("b", None), entry("c", None)], vec![r]);
        let mut results = quali(1, &[("a", Some(80_000)), ("b", Some(82_000)), ("c", Some(70_000))]);
        results.extend(quali(3, &[("b", Some(79_500)), ("a", Some(80_000)), ("c", None)]));
        results.iter_mut().for_each(|l| l.kind = SessionKind::OneLapQualifying);
        let order = |c: &Championship| match race_grid(c, &results, &[], &f1(), (0, 4)) {
            RaceGrid::Ordered { order, .. } => order,
            other => panic!("Pit Box builds this grid: {other:?}"),
        };
        assert_eq!(order(&c), ["b", "a", "c"], "Saturday's lap alone");
        c.rounds[0].sessions[4].grid = Some(GridRule::AverageOfQualifying);
        assert_eq!(order(&c), ["a", "b", "c"], "160 s before 161.5 s, one time behind two");
        let (_, launch) = c.rounds[0].launch_of(&c.settings, 4).unwrap();
        assert_eq!(launch.sessions, [4], "the race alone");
    }

    /// DISC§12.2: the grid by class — each class behind the one before it in
    /// the ruleset's order, in qualifying order within it; an untimed car at
    /// the back of its class, a car of no class behind everyone.
    #[test]
    fn the_grid_by_class_groups_each_class_behind_the_one_before() {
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
        let ruleset = Ruleset {
            car_classes: vec![class("proto"), class("gt3")],
            ..f1()
        };
        let mut entries = vec![
            entry("gt_fast", None),
            entry("proto_slow", None),
            entry("proto_fast", None),
            entry("proto_untimed", None),
            entry("nobody", None),
        ];
        for (e, c) in entries.iter_mut().zip(["gt3", "proto", "proto", "proto"]) {
            e.car_class = Some(c.into());
        }
        let mut c = champ(entries, vec![two_qualifying_round("r1")]);
        c.settings.grid = GridRule::ByClass;
        let results = quali(
            1,
            &[
                ("gt_fast", Some(70_000)),
                ("proto_fast", Some(75_000)),
                ("proto_slow", Some(76_000)),
                ("nobody", Some(60_000)),
            ],
        );
        match race_grid(&c, &results, &[], &ruleset, (0, 3)) {
            RaceGrid::Ordered { order, .. } => assert_eq!(
                order,
                ["proto_fast", "proto_slow", "proto_untimed", "gt_fast", "nobody"],
                "prototypes first, then GT3, then the classless car"
            ),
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
            1,
            &[("b", Some(100_000)), ("me", Some(120_000)), ("slow", Some(107_001))],
        );
        let grid = |c: &Championship| match race_grid(c, &results, &[], &f1(), (0, 3)) {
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

    /// CHAMP§6.1: the modern sprint weekend — the sprint starts from the
    /// sprint qualifying, the race from the qualifying run after the sprint.
    #[test]
    fn the_modern_sprint_starts_each_race_from_its_own_qualifying() {
        let mut r = round("r1");
        r.sessions = Template::ModernSprint.sessions();
        let mut c = champ(vec![entry("a", None), entry("b", None)], vec![r]);
        c.settings.spread = true;
        let mut results = quali(1, &[("b", Some(79_000)), ("a", Some(80_000))]);
        let order = |results: &[ResultLine], rank| match race_grid(&c, results, &[], &f1(), (0, rank)) {
            RaceGrid::Ordered { order, .. } => order,
            other => panic!("{other:?}"),
        };
        assert_eq!(order(&results, 2), ["b", "a"], "the sprint from the sprint qualifying");
        results.extend(quali(3, &[("a", Some(78_000)), ("b", Some(78_500))]));
        assert_eq!(order(&results, 4), ["a", "b"], "the race from the qualifying");
    }

    /// CHAMP§8.2: a grid may name one session of the round by its rank.
    #[test]
    fn a_grid_may_name_one_session() {
        let mut r = round("r1");
        r.sessions = Template::ModernSprint.sessions();
        r.sessions[4].grid = Some(GridRule::SessionResult { session: 1 });
        let c = champ(vec![entry("a", None), entry("b", None)], vec![r]);
        let mut results = quali(1, &[("b", Some(79_000)), ("a", Some(80_000))]);
        results.extend(quali(3, &[("a", Some(78_000)), ("b", Some(78_500))]));
        match race_grid(&c, &results, &[], &f1(), (0, 4)) {
            RaceGrid::Ordered { order, fallback, .. } => {
                assert_eq!(order, ["b", "a"], "Friday's classification, not Saturday's");
                assert_eq!(fallback, None);
            }
            other => panic!("{other:?}"),
        }
    }

    fn ordered(grid: RaceGrid) -> (Vec<String>, Vec<String>) {
        match grid {
            RaceGrid::Ordered { order, sits_out, .. } => (order, sits_out),
            other => panic!("Pit Box builds this grid: {other:?}"),
        }
    }

    /// DISC§14.2: the sprint reverses the first N of the qualifying, not of
    /// a race, and the feature race starts on the qualifying itself.
    #[test]
    fn the_sprint_reverses_the_top_of_the_qualifying() {
        let mut r = round("r1");
        r.sessions = Template::SprintFeatureTop10.sessions();
        r.sessions[2].grid = Some(GridRule::ReverseTopOfSession { session: 1, n: 3 });
        let c = champ(["a", "b", "c", "d"].iter().map(|id| entry(id, None)).collect(), vec![r]);
        let q = quali(
            1,
            &[
                ("a", Some(80_000)),
                ("b", Some(80_100)),
                ("c", Some(80_200)),
                ("d", Some(80_300)),
            ],
        );
        assert_eq!(ordered(race_grid(&c, &q, &[], &f1(), (0, 2))).0, ["c", "b", "a", "d"]);
        assert_eq!(ordered(race_grid(&c, &q, &[], &f1(), (0, 3))).0, ["a", "b", "c", "d"]);
    }

    /// DISC§13.2: the race after a one-lap qualifying starts from a grid Pit
    /// Box builds, in a launch of its own: the AI's times are drawn after the
    /// game, which would have started them all behind the player.
    #[test]
    fn the_race_after_a_one_lap_qualifying_is_never_gridded_by_the_game() {
        let mut r = round("r1");
        r.sessions = Template::TouringSprintFeature.sessions();
        let one = r
            .sessions
            .iter()
            .position(|s| s.kind == SessionKind::OneLapQualifying)
            .unwrap();
        let c = champ(["a", "b"].iter().map(|id| entry(id, None)).collect(), vec![r]);
        assert!(
            !game_builds(&c.settings, &c.rounds[0], one + 1),
            "Pit Box builds the sprint's grid"
        );
        let launch = c.rounds[0].launch_of(&c.settings, one).unwrap().1;
        assert_eq!(launch.sessions, [one], "the one lap is a launch of its own");
    }

    /// DISC§14.3: a qualifying in two groups — split alternately on the
    /// standings before the round — makes a grid that takes each group in
    /// turn, the group of the fastest first; the game cannot build it.
    #[test]
    fn a_qualifying_in_two_groups_takes_each_group_in_turn() {
        let mut r = round("r1");
        r.sessions = Template::RegionalTwoRaces.sessions();
        // a, c in group 1, b, d in group 2 (entry order: no standings yet).
        let c = champ(["a", "b", "c", "d"].iter().map(|id| entry(id, None)).collect(), vec![r]);
        assert!(
            !game_builds(&c.settings, &c.rounds[0], 3),
            "Pit Box takes the groups in turn"
        );
        let q = quali(
            1,
            &[
                ("b", Some(79_000)),
                ("d", Some(79_100)),
                ("a", Some(80_000)),
                ("c", Some(80_100)),
            ],
        );
        assert_eq!(
            ordered(race_grid(&c, &q, &[], &f1(), (0, 3))).0,
            ["b", "a", "d", "c"],
            "group 2 had the fastest: it fills the odd places"
        );
        let mut both = q.clone();
        both.extend(quali(
            2,
            &[
                ("a", Some(78_000)),
                ("b", Some(78_100)),
                ("c", Some(78_200)),
                ("d", Some(78_300)),
            ],
        ));
        assert_eq!(
            ordered(race_grid(&c, &both, &[], &f1(), (0, 4))).0,
            ["a", "b", "c", "d"],
            "the second qualifying keeps the same groups, not the first one's order"
        );
    }

    /// DISC§14.3: a grid on each car's second best qualifying lap; a car
    /// without one starts behind.
    #[test]
    fn a_grid_on_the_second_best_qualifying_lap() {
        let mut r = round("r1");
        r.sessions = Template::FormulaFourThreeRaces.sessions();
        let c = champ(["a", "b", "c"].iter().map(|id| entry(id, None)).collect(), vec![r]);
        let mut q = quali(1, &[("a", Some(80_000)), ("b", Some(80_100)), ("c", Some(80_200))]);
        q[0].second_best_lap_ms = Some(80_900);
        q[1].second_best_lap_ms = Some(80_300);
        assert_eq!(ordered(race_grid(&c, &q, &[], &f1(), (0, 4))).0, ["b", "a", "c"]);
    }

    /// DISC§14.4: each heat starts its group only, the others not sent; the
    /// final takes every heat's first, then every heat's second, up to its
    /// qualified — the player always starts, as the game needs a car.
    #[test]
    fn the_heats_run_their_group_and_the_final_their_best() {
        let mut r = round("r1");
        r.sessions = Template::HeatsAndFinal.sessions();
        r.sessions[4].grid = Some(GridRule::HeatsFinal {
            qualified: 3,
            part: None,
            repechage: 0,
        });
        let ids = ["a", "b", "c", "d", "me", "f"];
        let c = champ(ids.iter().map(|id| entry(id, None)).collect(), vec![r]);
        let mut results = quali(
            1,
            &[
                ("a", Some(1)),
                ("b", Some(2)),
                ("c", Some(3)),
                ("d", Some(4)),
                ("me", Some(5)),
                ("f", Some(6)),
            ],
        );
        let (heat1, out) = ordered(race_grid(&c, &results, &[], &f1(), (0, 2)));
        assert_eq!(heat1, ["a", "c", "me"], "odd places of the qualifying");
        assert_eq!(out, ["b", "d", "f"]);
        let (heat2, out) = ordered(race_grid(&c, &results, &[], &f1(), (0, 3)));
        assert_eq!(heat2, ["b", "d", "f", "me"], "the player behind, in a heat not theirs");
        assert_eq!(out, ["a", "c"]);
        assert_eq!(
            starters(&c, &results, &[], &f1(), (0, 3)),
            Some(vec!["b".to_string(), "d".to_string(), "f".to_string()])
        );
        let heat = |session, ids: &[&str]| -> Vec<ResultLine> {
            race("r1", ids)
                .into_iter()
                .map(|mut l| {
                    l.session = session;
                    l
                })
                .collect()
        };
        results.extend(heat(2, &["c", "a", "me"]));
        results.extend(heat(3, &["f", "b", "d"]));
        let (fin, out) = ordered(race_grid(&c, &results, &[], &f1(), (0, 4)));
        assert_eq!(
            fin,
            ["c", "f", "a", "me"],
            "two winners, the best second; the player at the back"
        );
        assert_eq!(out, ["b", "d"]);
    }

    /// DISC§16.1: a short oval — a drawn heat, then its grid reversed, then a final on the fewest points of the two first; at equal points,
    /// the better finish starts behind. The rookies start at the back.
    #[test]
    fn the_final_on_a_short_oval_starts_on_the_fewest_points() {
        let mut r = round("r1");
        r.sessions = Template::OvalHeatsAndFinal.sessions();
        let mut rookie = entry("d", None);
        rookie.category = Some("rookie".into());
        let c = champ(
            vec![entry("a", None), entry("b", None), entry("c", None), rookie],
            vec![r],
        );
        let rules = Ruleset {
            points: vec![10.0, 8.0, 6.0, 4.0],
            back_of_grid: Some("rookie".into()),
            ..Ruleset::default()
        };
        let heat = |session, ids: &[&str]| -> Vec<ResultLine> {
            race("r1", ids)
                .into_iter()
                .map(|mut l| {
                    l.session = session;
                    l.kind = SessionKind::SprintRace;
                    l
                })
                .collect()
        };
        let (first, _) = ordered(race_grid(&c, &[], &[], &rules, (0, 1)));
        assert_eq!(
            first.last().map(String::as_str),
            Some("d"),
            "a drawn grid, the rookie at the back"
        );
        let mut results = heat(1, &["a", "b", "c", "d"]);
        let (second, _) = ordered(race_grid(&c, &results, &[], &rules, (0, 2)));
        let mut reversed = first.clone();
        reversed.reverse();
        reversed.rotate_left(1);
        assert_eq!(
            second, reversed,
            "the first heat's grid reversed, the rookie still behind"
        );
        results.extend(heat(2, &["c", "b", "d", "a"]));
        // a 14, b 16, c 16, d 10: b and c level, c won a heat and starts behind.
        let (fin, _) = ordered(race_grid(&c, &results, &[], &rules, (0, 3)));
        assert_eq!(fin, ["a", "b", "c", "d"], "fewest points first, the rookie behind");
        let elsewhere = [penalty("c", "r0", PenaltyKind::PointsDeducted { points: 10 })];
        let (fin, _) = ordered(race_grid(&c, &results, &elsewhere, &rules, (0, 3)));
        assert_eq!(fin, ["a", "b", "c", "d"], "a penalty of another round moves nobody");
    }
}
