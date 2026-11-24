//! The ruleset (CHAMP§9.1): points scales and what earns points, an entity of
//! its own chosen at creation — not fields of the championship, so a series
//! with other rules is a new ruleset, not a new editor.
//!
//! The built-in rulesets are read from here every time, never copied into the
//! user's base: a correction to them reaches everyone (the rule of shipped
//! tables, `CLAUDE.md`). The user's own live in `championship_ruleset`.

use serde::{Deserialize, Serialize};

use crate::format::SessionKind;

pub const BUILTIN_PREFIX: &str = "builtin-";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TeamScoring {
    /// Only the N best results of the team count in a session; `None` counts
    /// every driver (CHAMP§4.1).
    pub best_per_session: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ruleset {
    pub id: String,
    pub name: String,
    /// By position, first first. Kept exactly as read (CHAMP§9.2): a scale
    /// shorter than the grid gives nothing to the cars after it, a longer one
    /// has no effect.
    #[serde(default)]
    pub points: Vec<u32>,
    /// The scale of a sprint race; empty uses `points`.
    #[serde(default)]
    pub sprint_points: Vec<u32>,
    /// To every car that took part in a race and was not disqualified.
    #[serde(default)]
    pub participation_points: u32,
    #[serde(default)]
    pub pole_points: u32,
    #[serde(default)]
    pub fastest_lap_points: u32,
    /// Worst round scores dropped once the season is over.
    #[serde(default)]
    pub dropped_results: u32,
    #[serde(default)]
    pub team: TeamScoring,
    #[serde(default)]
    pub builtin: bool,
}

impl Ruleset {
    /// The points of a race finish. A position the scale does not reach scores
    /// nothing; participation comes on top.
    pub fn finish_points(&self, kind: SessionKind, position: u32) -> u32 {
        let scale = if kind == SessionKind::SprintRace && !self.sprint_points.is_empty() {
            &self.sprint_points
        } else {
            &self.points
        };
        let placed = position
            .checked_sub(1)
            .and_then(|i| scale.get(i as usize))
            .copied()
            .unwrap_or(0);
        placed + self.participation_points
    }

    /// The positions that score, for display: the scale up to its last
    /// non-zero value (CHAMP§9.2 — the screen stops there).
    pub fn scoring_positions(&self) -> usize {
        self.points.iter().rposition(|p| *p > 0).map_or(0, |i| i + 1)
    }
}

fn builtin(id: &str, name: &str, points: &[u32]) -> Ruleset {
    Ruleset {
        id: format!("{BUILTIN_PREFIX}{id}"),
        name: name.into(),
        points: points.to_vec(),
        sprint_points: Vec::new(),
        participation_points: 0,
        pole_points: 0,
        fastest_lap_points: 0,
        dropped_results: 0,
        team: TeamScoring::default(),
        builtin: true,
    }
}

/// CHAMP§9.1: modern F1, historic, participation points, no points. Names
/// are i18n keys: the screen translates them.
pub fn builtins() -> Vec<Ruleset> {
    vec![
        Ruleset {
            sprint_points: vec![8, 7, 6, 5, 4, 3, 2, 1],
            ..builtin(
                "f1-modern",
                "championship.ruleset.f1Modern",
                &[25, 18, 15, 12, 10, 8, 6, 4, 2, 1],
            )
        },
        builtin("historic", "championship.ruleset.historic", &[9, 6, 4, 3, 2, 1]),
        Ruleset {
            participation_points: 1,
            ..builtin("participation", "championship.ruleset.participation", &[])
        },
        builtin("none", "championship.ruleset.none", &[]),
    ]
}

pub fn builtin_by_id(id: &str) -> Option<Ruleset> {
    builtins().into_iter().find(|r| r.id == id)
}

/// The default of a new championship.
pub fn default_id() -> String {
    format!("{BUILTIN_PREFIX}f1-modern")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CHAMP§9.2: a scale shorter than the grid gives zero after it, and a
    /// scale is never normalised.
    #[test]
    fn a_short_scale_gives_nothing_after_it() {
        let r = builtin("t", "t", &[9, 6, 4, 3, 2, 1]);
        assert_eq!(r.finish_points(SessionKind::Race, 1), 9);
        assert_eq!(r.finish_points(SessionKind::Race, 6), 1);
        assert_eq!(r.finish_points(SessionKind::Race, 7), 0, "beyond the scale");
        assert_eq!(r.finish_points(SessionKind::Race, 0), 0, "no position 0");
        let padded = builtin("t", "t", &[9, 6, 0, 0, 0]);
        assert_eq!(padded.points.len(), 5, "trailing zeros are kept");
        assert_eq!(
            padded.scoring_positions(),
            2,
            "the screen stops at the last that scores"
        );
    }

    /// A sprint uses its own scale when the ruleset has one.
    #[test]
    fn a_sprint_uses_its_own_scale() {
        let f1 = builtin_by_id("builtin-f1-modern").expect("built in");
        assert_eq!(f1.finish_points(SessionKind::SprintRace, 1), 8);
        assert_eq!(f1.finish_points(SessionKind::Race, 1), 25);
        let historic = builtin_by_id("builtin-historic").unwrap();
        assert_eq!(
            historic.finish_points(SessionKind::SprintRace, 1),
            9,
            "no sprint scale: the race's"
        );
        let part = builtin_by_id("builtin-participation").unwrap();
        assert_eq!(part.finish_points(SessionKind::Race, 18), 1, "everyone who raced");
    }
}
