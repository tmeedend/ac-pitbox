//! The one-lap qualifying of a Grand Prix season (DISC§9.5): in which order
//! its cars go out, and on which fuel. Said only: the player runs it alone
//! (DISC§13.2), so the order changes nothing on the track.

use serde::{Deserialize, Serialize};

use crate::format::SessionKind;
use crate::grid::Earlier;
use crate::model::{Championship, Penalty, ResultLine};
use crate::ruleset::Ruleset;

/// The order the cars go out in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    /// The championship's (Friday 2003).
    Standings,
    /// The previous race's (2004, first part).
    PreviousRace,
    /// The previous race's, its winner last (2005).
    ReversedPreviousRace,
    /// The round's earlier one-lap qualifying, its fastest last: every second
    /// one, whatever the season says of the first.
    ReversedFirst,
}

/// What a season says of its one-lap qualifying.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OneLapRules {
    /// The order of the round's first one.
    pub order: Order,
    /// The one that makes the grid is run on the fuel the race starts with.
    #[serde(default)]
    pub race_fuel: bool,
}

/// What the player is told of a one-lap qualifying before it runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Briefing {
    pub order: Order,
    /// The player's place in it and how many go out; `None` while the result
    /// it is read from is not there: the season's first round starts from the
    /// season before, which Pit Box does not have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<(u32, u32)>,
    pub race_fuel: bool,
}

/// The briefing of session `at` (round, rank); `None` for any other session,
/// and for a season that says nothing of it.
pub fn briefing(
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
    at: (usize, usize),
) -> Option<Briefing> {
    let rules = ruleset.one_lap?;
    let (round, rank) = at;
    let sessions = &champ.rounds.get(round)?.sessions;
    let one_lap = |i: &usize| sessions[*i].kind == SessionKind::OneLapQualifying;
    if rank >= sessions.len() || !one_lap(&rank) {
        return None;
    }
    let first = (0..rank).rev().find(one_lap);
    let order = first.map_or(rules.order, |_| Order::ReversedFirst);
    let earlier = Earlier::new(champ, results, penalties, ruleset, at);
    let last_race = || earlier.latest(|k, r| k == SessionKind::Race && r < round);
    let out = match order {
        Order::ReversedFirst => first.and_then(|f| earlier.at((round, f))),
        Order::Standings => last_race().map(|_| earlier.standings_before(round)),
        Order::PreviousRace | Order::ReversedPreviousRace => last_race(),
    };
    let place = out.and_then(|out| {
        // A car that order does not know is behind, so first once reversed,
        // as one without a time.
        let mut out = earlier.with_every_entry(out);
        if matches!(order, Order::ReversedFirst | Order::ReversedPreviousRace) {
            out.reverse();
        }
        let player = champ.player()?;
        let at = out.iter().position(|id| *id == player.id)?;
        Some((at as u32 + 1, out.len() as u32))
    });
    Some(Briefing {
        order,
        place,
        race_fuel: rules.race_fuel && !(rank + 1..sessions.len()).any(|i| one_lap(&i)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::Template;
    use crate::ruleset::builtin_by_id;
    use crate::standings::tests::{champ, entry, race, round};

    /// Four cars, "b" the player's, over two rounds of the 2003 weekend.
    fn season() -> Championship {
        let mut entries: Vec<_> = ["a", "b", "c", "d"].iter().map(|i| entry(i, None)).collect();
        entries.iter_mut().for_each(|e| e.is_player = e.id == "b");
        let rounds = ["r1", "r2"]
            .iter()
            .map(|id| {
                let mut r = round(id);
                r.sessions = Template::GrandPrixOneLap.sessions();
                r
            })
            .collect();
        champ(entries, rounds)
    }

    fn lines(round: &str, session: usize, kind: SessionKind, order: &[&str]) -> Vec<ResultLine> {
        let line = |l| ResultLine { session, kind, ..l };
        race(round, order).into_iter().map(line).collect()
    }

    /// DISC§9.5: the first session in the season's order, known from the
    /// second round on; the second in the reverse of the first's.
    #[test]
    fn the_running_order_is_the_seasons_then_the_first_session_reversed() {
        let c = season();
        let place = |year: u16, results: &[ResultLine], at| {
            let ruleset = builtin_by_id(&format!("builtin-gp-{year}")).unwrap();
            let b = briefing(&c, results, &[], &ruleset, at).expect("a one-lap qualifying");
            (b.order, b.place)
        };
        assert_eq!(place(2003, &[], (0, 1)), (Order::Standings, None), "no season before");
        let mut results = lines("r1", 4, SessionKind::Race, &["b", "a", "c", "d"]);
        assert_eq!(
            place(2003, &results, (1, 1)),
            (Order::Standings, Some((1, 4))),
            "the leader first"
        );
        assert_eq!(
            place(2004, &results, (1, 1)),
            (Order::PreviousRace, Some((1, 4))),
            "the winner first"
        );
        assert_eq!(
            place(2005, &results, (1, 1)),
            (Order::ReversedPreviousRace, Some((4, 4))),
            "the winner last"
        );
        assert_eq!(
            place(2003, &results, (1, 3)),
            (Order::ReversedFirst, None),
            "the first not run yet"
        );
        results.extend(lines("r2", 1, SessionKind::OneLapQualifying, &["c", "b", "a"]));
        assert_eq!(
            place(2003, &results, (1, 3)),
            (Order::ReversedFirst, Some((3, 4))),
            "the car without a time first, the fastest last"
        );
    }

    /// DISC§9.5: the race's fuel is the last one's only; nothing is said of
    /// another session, nor in a season that says nothing (Touring).
    #[test]
    fn race_fuel_is_said_of_the_session_that_makes_the_grid() {
        let c = season();
        let fuel = |id: &str, rank| briefing(&c, &[], &[], &builtin_by_id(id).unwrap(), (0, rank)).map(|b| b.race_fuel);
        assert_eq!(fuel("builtin-gp-2003", 1), Some(false), "Friday");
        assert_eq!(fuel("builtin-gp-2003", 3), Some(true), "Saturday");
        assert_eq!(fuel("builtin-gp-2003", 4), None, "the race");
        assert_eq!(fuel("builtin-touring-1998", 1), None, "Touring says nothing of it");
    }
}
