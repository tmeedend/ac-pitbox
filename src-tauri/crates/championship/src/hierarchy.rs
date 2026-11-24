//! The team hierarchy (CHAMP§4.2): the community models a performance order
//! with ballast and restrictor, not with the AI level. The teams are ordered
//! strongest first, a gap is set between the first and the last, and the
//! values are spread linearly over their drivers. The button fills the
//! cells, it does not lock them.

use serde::{Deserialize, Serialize};

use crate::model::{Championship, Entry, HandField};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gap {
    /// Kilograms on the weakest team.
    pub ballast: u32,
    /// Percent on the weakest team.
    pub restrictor: u32,
}

/// What one team gets: the strongest nothing, the weakest the whole gap.
pub fn team_values(rank: usize, teams: usize, gap: Gap) -> (u32, u32) {
    if teams < 2 {
        return (0, 0);
    }
    let share = |max: u32| -> u32 { ((f64::from(max) * rank as f64) / (teams - 1) as f64).round() as u32 };
    (share(gap.ballast), share(gap.restrictor))
}

/// The entries the spread would overwrite although the user typed their value
/// by hand: the screen asks before going on (CHAMP§4.2).
pub fn hand_edited_in_the_way(champ: &Championship) -> Vec<String> {
    champ
        .entries
        .iter()
        .filter(|e| e.team_id.as_ref().is_some_and(|t| champ.team_ids.contains(t)))
        .filter(|e| {
            e.hand_edited
                .iter()
                .any(|f| matches!(f, HandField::Ballast | HandField::Restrictor))
        })
        .map(|e| e.id.clone())
        .collect()
}

/// Spreads ballast and restrictor along `champ.team_ids`. Entries without a
/// team, or with a team not in the order, are left as they are; the player
/// takes its team's values like anyone. The hand marks of the spread fields
/// are cleared: the values are the spread's now.
pub fn spread(entries: &mut [Entry], team_order: &[String], gap: Gap) {
    for e in entries.iter_mut() {
        let Some(rank) = e.team_id.as_ref().and_then(|t| team_order.iter().position(|o| o == t)) else {
            continue;
        };
        let (ballast, restrictor) = team_values(rank, team_order.len(), gap);
        e.ballast = ballast;
        e.restrictor = restrictor;
        e.hand_edited
            .retain(|f| !matches!(f, HandField::Ballast | HandField::Restrictor));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standings::tests::{champ, entry, round};

    /// CHAMP§4.2: the strongest gets nothing, the weakest the whole gap, the
    /// others in between.
    #[test]
    fn the_gap_is_spread_from_the_strongest_to_the_weakest() {
        let gap = Gap {
            ballast: 78,
            restrictor: 5,
        };
        assert_eq!(team_values(0, 4, gap), (0, 0));
        assert_eq!(team_values(3, 4, gap), (78, 5));
        assert_eq!(team_values(1, 4, gap), (26, 2), "a third of the way");
        assert_eq!(team_values(0, 1, gap), (0, 0), "a single team has no gap");
    }

    /// A value typed by hand is reported before the spread, and the spread
    /// leaves entries without a team alone.
    #[test]
    fn the_spread_reports_hand_values_and_skips_teamless_entries() {
        let mut c = champ(
            vec![entry("a", Some("t1")), entry("b", Some("t2")), entry("x", None)],
            vec![round("r1")],
        );
        c.entries[1].ballast = 3;
        c.entries[1].hand_edited = vec![HandField::Ballast];
        c.entries[2].ballast = 7;
        assert_eq!(hand_edited_in_the_way(&c), ["b"]);
        let order = c.team_ids.clone();
        spread(
            &mut c.entries,
            &order,
            Gap {
                ballast: 40,
                restrictor: 4,
            },
        );
        assert_eq!(c.entries[1].ballast, 40, "the weaker team");
        assert!(c.entries[1].hand_edited.is_empty(), "the spread's value now");
        assert_eq!(c.entries[2].ballast, 7, "no team: untouched");
    }
}
