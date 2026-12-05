//! Weekend formats (CHAMP§6): what a launch holds, and the shapes Content
//! Manager's Quick Drive can actually start.

use serde::{Deserialize, Serialize};

use crate::model::{Launch, Session};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionKind {
    Practice,
    Qualifying,
    /// One car at a time on track (ovals). Quick Drive has no such mode: it
    /// runs as a qualifying, and validation says so (`QualifyingByExitAsQualifying`).
    QualifyingByExit,
    Race,
    SprintRace,
}

impl SessionKind {
    pub fn is_race(self) -> bool {
        matches!(self, Self::Race | Self::SprintRace)
    }

    pub fn is_qualifying(self) -> bool {
        matches!(self, Self::Qualifying | Self::QualifyingByExit)
    }

    /// What the session determines (CHAMP§6): a qualifying the grid of the
    /// race after it, a race points, a practice nothing.
    pub fn determines(self) -> Determines {
        match self {
            Self::Practice => Determines::Nothing,
            Self::Qualifying | Self::QualifyingByExit => Determines::Grid,
            Self::Race | Self::SprintRace => Determines::Points,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Determines {
    Grid,
    Points,
    Nothing,
}

/// The shipped weekend models (CHAMP§6.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Template {
    GrandPrix,
    /// Two qualifying sessions, each in its own launch, then the race on a
    /// grid Pit Box builds from the better of the two (DISC§9.2).
    GrandPrixTwoQualifying,
    /// The Grand Prix with its race in a launch of its own, so that Pit Box
    /// builds the grid and can apply the 107 % rule (DISC§9.3).
    GrandPrixRaceApart,
    Sprint,
    RaceOnly,
    Endurance,
    Oval,
}

/// A launch of a template: its sessions, durations left to the season.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LaunchSpec {
    pub sessions: Vec<Session>,
}

fn session(kind: SessionKind, duration: Option<u32>) -> Session {
    Session {
        kind,
        duration,
        grid: None,
    }
}

impl Template {
    pub const ALL: [Template; 7] = [
        Template::GrandPrix,
        Template::GrandPrixTwoQualifying,
        Template::GrandPrixRaceApart,
        Template::Sprint,
        Template::RaceOnly,
        Template::Endurance,
        Template::Oval,
    ];

    pub fn launches(self) -> Vec<LaunchSpec> {
        use SessionKind::*;
        let one = |sessions| vec![LaunchSpec { sessions }];
        match self {
            Template::GrandPrix => one(vec![
                session(Practice, None),
                session(Qualifying, None),
                session(Race, None),
            ]),
            // Friday, Saturday, Sunday (CHAMP§6.3).
            Template::GrandPrixTwoQualifying => vec![
                LaunchSpec {
                    sessions: vec![session(Practice, None), session(Qualifying, None)],
                },
                LaunchSpec {
                    sessions: vec![session(Qualifying, None)],
                },
                LaunchSpec {
                    sessions: vec![session(Race, None)],
                },
            ],
            Template::GrandPrixRaceApart => vec![
                LaunchSpec {
                    sessions: vec![session(Practice, None), session(Qualifying, None)],
                },
                LaunchSpec {
                    sessions: vec![session(Race, None)],
                },
            ],
            Template::Sprint => vec![
                LaunchSpec {
                    sessions: vec![
                        session(Practice, None),
                        session(Qualifying, None),
                        session(SprintRace, None),
                    ],
                },
                LaunchSpec {
                    sessions: vec![session(Race, None)],
                },
            ],
            Template::RaceOnly => one(vec![session(Race, None)]),
            // Longer practice and qualifying than a Grand Prix; the race takes
            // the round's laps like every other, set long by the author.
            Template::Endurance => one(vec![
                session(Practice, Some(60)),
                session(Qualifying, Some(20)),
                session(Race, None),
            ]),
            Template::Oval => one(vec![
                session(Practice, None),
                session(QualifyingByExit, None),
                session(Race, None),
            ]),
        }
    }
}

impl LaunchSpec {
    pub fn to_launch(&self) -> Launch {
        Launch {
            overrides: Default::default(),
            sessions: self.sessions.clone(),
        }
    }
}

/// What one launch asks Quick Drive for: a Weekend (practice, qualifying, race),
/// a Race, or a Practice. Anything else has no mode in Quick Drive.
///
/// A qualifying without a race is a Weekend too (DISC§9.2): the game always
/// ends it on a race, which the player leaves unrun and which is never kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuickDriveShape {
    /// Index in the launch of each session kept.
    pub practice: Option<usize>,
    pub qualifying: Option<usize>,
    pub race: Option<usize>,
}

/// CHAMP§6.2: AC does not chain two races in one start, nor a race after
/// another session out of the practice → qualifying → race order. `None` when
/// the launch is not one Quick Drive can start.
pub fn quick_drive_shape(launch: &Launch) -> Option<QuickDriveShape> {
    let mut shape = QuickDriveShape {
        practice: None,
        qualifying: None,
        race: None,
    };
    // 0 practice, 1 qualifying, 2 race: each at most once, in that order.
    let mut stage = 0;
    for (i, s) in launch.sessions.iter().enumerate() {
        let (slot, at) = match s.kind {
            SessionKind::Practice => (&mut shape.practice, 0),
            SessionKind::Qualifying | SessionKind::QualifyingByExit => (&mut shape.qualifying, 1),
            SessionKind::Race | SessionKind::SprintRace => (&mut shape.race, 2),
        };
        if slot.is_some() || at < stage {
            return None;
        }
        *slot = Some(i);
        stage = at;
    }
    (shape
        != QuickDriveShape {
            practice: None,
            qualifying: None,
            race: None,
        })
    .then_some(shape)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn launch(kinds: &[SessionKind]) -> Launch {
        Launch {
            overrides: Default::default(),
            sessions: kinds.iter().map(|k| session(*k, None)).collect(),
        }
    }

    /// CHAMP§6.1: every shipped template is made of launches Quick Drive can start.
    #[test]
    fn every_template_runs_in_quick_drive() {
        for t in Template::ALL {
            for l in t.launches() {
                assert!(
                    quick_drive_shape(&l.to_launch()).is_some(),
                    "{t:?} has a launch Quick Drive cannot start"
                );
            }
        }
    }

    /// CHAMP§6.2: two races in one launch, or sessions out of order, are refused.
    #[test]
    fn two_races_or_a_wrong_order_are_not_a_launch() {
        use SessionKind::*;
        assert!(quick_drive_shape(&launch(&[Race, Race])).is_none(), "two races");
        assert!(
            quick_drive_shape(&launch(&[Race, Qualifying])).is_none(),
            "qualifying after the race"
        );
        let q = quick_drive_shape(&launch(&[Qualifying])).expect("a qualifying alone: DISC§9.2");
        assert_eq!(q.race, None, "its race is the game's, never kept");
        assert!(quick_drive_shape(&launch(&[])).is_none(), "nothing");
        let s = quick_drive_shape(&launch(&[Practice, Qualifying, SprintRace])).expect("a weekend");
        assert_eq!((s.practice, s.qualifying, s.race), (Some(0), Some(1), Some(2)));
        assert!(
            quick_drive_shape(&launch(&[Practice])).is_some(),
            "a practice day alone"
        );
    }
}
