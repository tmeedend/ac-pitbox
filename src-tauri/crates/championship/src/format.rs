//! Weekend formats (CHAMP§6): what a launch holds, and the shapes Content
//! Manager's Quick Drive can actually start.

use serde::{Deserialize, Serialize};

use crate::grid::GridRule;
use crate::model::{Placed, Session};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionKind {
    Practice,
    Qualifying,
    /// One car at a time on track (ovals). Quick Drive has no such mode: it
    /// runs as a qualifying, and validation says so (`QualifyingByExitAsQualifying`).
    QualifyingByExit,
    /// One flying lap each, alone on track (DISC§13.2): the Pit Box app
    /// conducts it; without the app, it runs as a qualifying.
    OneLapQualifying,
    Race,
    SprintRace,
}

impl SessionKind {
    pub fn is_race(self) -> bool {
        matches!(self, Self::Race | Self::SprintRace)
    }

    pub fn is_qualifying(self) -> bool {
        matches!(self, Self::Qualifying | Self::QualifyingByExit | Self::OneLapQualifying)
    }

    /// What the session determines (CHAMP§6): a qualifying the grid of the
    /// race after it, a race points, a practice nothing.
    pub fn determines(self) -> Determines {
        match self {
            Self::Practice => Determines::Nothing,
            Self::Qualifying | Self::QualifyingByExit | Self::OneLapQualifying => Determines::Grid,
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
    /// FP1 and FP2 on Friday, FP3 and the qualifying on Saturday, the race on
    /// Sunday.
    GrandPrixThreePractices,
    /// Two qualifying sessions, each in its own launch, then the race on a
    /// grid Pit Box builds from the better of the two (DISC§9.2).
    GrandPrixTwoQualifying,
    /// The Grand Prix with its race in a launch of its own, so that Pit Box
    /// builds the grid and can apply the 107 % rule (DISC§9.3).
    GrandPrixRaceApart,
    /// Three practices, then a knockout qualifying (DISC§9.4): Q1, Q2 and Q3,
    /// each in its own launch, the race on the grid Pit Box builds from them.
    GrandPrixKnockout,
    /// Two one-lap qualifyings, the second making the grid (DISC§9.5).
    GrandPrixOneLap,
    /// One one-lap qualifying, on Saturday (DISC§9.5).
    GrandPrixOneLapSingle,
    Sprint,
    /// FP1 and the sprint qualifying on Friday, the sprint and the qualifying
    /// on Saturday, the race on Sunday.
    ModernSprint,
    RaceOnly,
    Endurance,
    /// Practice, then a qualifying per driver of a crew of three, the grid on
    /// their average, the race the next day (DISC§11.3).
    EnduranceByDriver,
    Oval,
    /// Two races, each after its own qualifying, on two days (DISC§10).
    OneMakeDouble,
    /// The same with two practices first (DISC§10).
    OneMakeDoubleTwoPractices,
    /// One qualifying, then two races, the second on the first's finish with
    /// its first 4 to 6 reversed, drawn (DISC§10.2).
    OneMakeReverseGrid,
    /// One qualifying, then two races, the second on the first's finish
    /// (DISC§13: Touring 1994).
    TouringTwoRaces,
    /// A qualifying for the feature race, a one-lap qualifying for the
    /// sprint, the sprint, then the feature race on the first qualifying
    /// (DISC§13: Touring 1998–1999).
    TouringSprintFeature,
    /// The sprint on the qualifying's first ten reversed, then the feature
    /// race on the qualifying (DISC§14: Formula 2).
    SprintFeatureTop10,
    /// The same with the first twelve reversed (DISC§14: Formula 3).
    SprintFeatureTop12,
    /// The feature race on the qualifying, then the sprint on its first
    /// eight reversed (DISC§14: the second tier 2005–2020, the third 2016–2018).
    FeatureSprintTop8,
    /// Three races: the qualifying's first twelve reversed, the first race's
    /// first twelve reversed, then the qualifying (DISC§14: Formula 3 2021).
    ThreeRacesReversed,
    /// Two qualifying sessions in two groups, one per race (DISC§14.3).
    RegionalTwoRaces,
    /// The same with a race between, on the first qualifying's first twelve
    /// reversed (DISC§14.3).
    RegionalThreeRaces,
    /// Three races: on the best qualifying laps, on the first race's first ten
    /// reversed, on the second best qualifying laps (DISC§14.3).
    FormulaFourThreeRaces,
    /// A qualifying, two heats, then the final of their best (DISC§14.4).
    HeatsAndFinal,
    /// A qualifying, a short qualifying race, a one-lap qualifying, then two
    /// races, the first on a grid of two stages (DISC§13: Touring 1989–1990).
    TouringTwoStage,
    /// No qualifying: a heat on a drawn grid, a heat on the same grid
    /// reversed, then the final on the fewest points of the two first
    /// (DISC§16.1: the short oval).
    OvalHeatsAndFinal,
    /// Qualifying, six heats where four groups meet each other once, two
    /// super heats for the best of their classification, then the final on
    /// the classification after them (DISC§18.1: international karting).
    KartingInternational,
    /// Qualifying, three heats where three groups meet each other once, two
    /// prefinals sharing the classification, a repechage, then the final on
    /// the two prefinals alternately (DISC§18.1: one-make karting).
    KartingMonotype,
}

fn session(kind: SessionKind, duration: Option<u32>) -> Session {
    Session::new(kind, duration)
}

/// A session of a template on its day, at its start: what a spread weekend
/// gives it (CHAMP§6.1). The times are those of a plausible modern weekend,
/// never a season's own: no historical timetable without a source.
fn on(kind: SessionKind, day: i32, start_hours: Option<f32>) -> Session {
    Session {
        day: Some(day),
        start_hours,
        placed: Some(Placed::Typical),
        ..Session::new(kind, None)
    }
}

fn with_grid(s: Session, grid: GridRule) -> Session {
    Session { grid: Some(grid), ..s }
}

/// A qualifying classified in two groups (DISC§14.3).
fn in_groups(s: Session) -> Session {
    Session { groups: Some(2), ..s }
}

/// A heat where groups `a` and `b` of `of` meet (DISC§18.1).
fn heat_of(a: u32, b: u32, of: u32, s: Session) -> Session {
    with_grid(
        s,
        GridRule::Heat {
            heat: a,
            of,
            against: Some(b),
        },
    )
}

/// A super heat or a prefinal (DISC§18.2): share `heat` of two of the
/// first `qualified` of the classification.
fn half_of(heat: u32, qualified: u32, s: Session) -> Session {
    with_grid(
        s,
        GridRule::HeatsFinal {
            qualified,
            part: Some(crate::grid::HeatPart { heat, of: 2 }),
            repechage: 0,
        },
    )
}

/// A race of `laps` laps: karting races are short, the final the longest
/// (DISC§18.1), whatever the season's race length.
fn laps(laps: u32, s: Session) -> Session {
    Session {
        duration: Some(laps),
        ..s
    }
}

/// The sprint on the qualifying's first `n` reversed, then the feature race
/// on the qualifying: a qualifying on Friday, the sprint on Saturday.
fn sprint_feature(n: u32) -> Vec<Session> {
    use SessionKind::*;
    vec![
        on(Practice, -2, Some(11.0)),
        on(Qualifying, -2, Some(15.0)),
        with_grid(
            on(SprintRace, -1, Some(13.0)),
            GridRule::ReverseTopOfSession { session: 1, n },
        ),
        with_grid(on(Race, 0, Some(10.0)), GridRule::SessionResult { session: 1 }),
    ]
}

impl Template {
    pub const ALL: [Template; 30] = [
        Template::GrandPrix,
        Template::GrandPrixThreePractices,
        Template::GrandPrixTwoQualifying,
        Template::GrandPrixRaceApart,
        Template::GrandPrixKnockout,
        Template::GrandPrixOneLap,
        Template::GrandPrixOneLapSingle,
        Template::Sprint,
        Template::ModernSprint,
        Template::RaceOnly,
        Template::Endurance,
        Template::EnduranceByDriver,
        Template::Oval,
        Template::OneMakeDouble,
        Template::OneMakeDoubleTwoPractices,
        Template::OneMakeReverseGrid,
        Template::TouringTwoRaces,
        Template::TouringSprintFeature,
        Template::SprintFeatureTop10,
        Template::SprintFeatureTop12,
        Template::FeatureSprintTop8,
        Template::ThreeRacesReversed,
        Template::RegionalTwoRaces,
        Template::RegionalThreeRaces,
        Template::FormulaFourThreeRaces,
        Template::HeatsAndFinal,
        Template::TouringTwoStage,
        Template::OvalHeatsAndFinal,
        Template::KartingInternational,
        Template::KartingMonotype,
    ];

    /// The template's sessions, with the days and start times a spread
    /// weekend gives them (CHAMP§6.1, CHAMP§14.2). Lengths are left to the
    /// season, but for the endurance's longer practice and qualifying.
    pub fn sessions(self) -> Vec<Session> {
        use SessionKind::*;
        match self {
            Template::GrandPrixThreePractices => vec![
                on(Practice, -2, Some(11.5)),
                on(Practice, -2, Some(15.0)),
                on(Practice, -1, Some(11.5)),
                on(Qualifying, -1, Some(15.0)),
                on(Race, 0, Some(15.0)),
            ],
            // Friday, Saturday, Sunday (CHAMP§6.3).
            Template::GrandPrixTwoQualifying => vec![
                on(Practice, -2, Some(10.0)),
                session(Qualifying, None),
                on(Qualifying, -1, Some(13.0)),
                on(Race, 0, Some(14.0)),
            ],
            Template::GrandPrix | Template::GrandPrixRaceApart => vec![
                on(Practice, -1, Some(11.0)),
                session(Qualifying, None),
                on(Race, 0, Some(14.0)),
            ],
            // Q1 18 min, Q2 15, Q3 12, seven minutes apart, as a modern
            // Saturday runs them; each stage its own launch (Quick Drive runs
            // one qualifying per launch), the race in its own.
            Template::GrandPrixKnockout => vec![
                on(Practice, -2, Some(13.5)),
                on(Practice, -2, Some(17.0)),
                on(Practice, -1, Some(12.5)),
                Session {
                    duration: Some(18),
                    ..on(Qualifying, -1, Some(16.0))
                },
                Session {
                    duration: Some(15),
                    ..on(Qualifying, -1, Some(16.0 + 25.0 / 60.0))
                },
                Session {
                    duration: Some(12),
                    ..on(Qualifying, -1, Some(16.0 + 47.0 / 60.0))
                },
                with_grid(on(Race, 0, Some(15.0)), GridRule::Knockout { last: 10 }),
            ],
            // As 2003 ran them, Friday and Saturday; 2004 ran both on
            // Saturday, and says so in its real weekend.
            Template::GrandPrixOneLap => vec![
                on(Practice, -2, Some(11.0)),
                on(OneLapQualifying, -2, Some(13.0)),
                on(Practice, -1, Some(9.0)),
                on(OneLapQualifying, -1, Some(13.0)),
                on(Race, 0, Some(14.0)),
            ],
            Template::GrandPrixOneLapSingle => vec![
                on(Practice, -2, Some(11.0)),
                on(Practice, -1, Some(9.0)),
                on(OneLapQualifying, -1, Some(13.0)),
                on(Race, 0, Some(14.0)),
            ],
            Template::Sprint => vec![
                on(Practice, -1, Some(11.0)),
                session(Qualifying, None),
                session(SprintRace, None),
                on(Race, 0, Some(14.0)),
            ],
            // The sprint starts from the sprint qualifying, the race from the
            // qualifying: each the latest one run before it (CHAMP§8.2).
            Template::ModernSprint => vec![
                on(Practice, -2, Some(12.5)),
                on(Qualifying, -2, Some(16.5)),
                on(SprintRace, -1, Some(11.0)),
                on(Qualifying, -1, Some(15.0)),
                on(Race, 0, Some(14.0)),
            ],
            Template::RaceOnly => vec![session(Race, None)],
            // Longer practice and qualifying than a Grand Prix; the race takes
            // the round's laps like every other, set long by the author.
            Template::Endurance => vec![
                Session {
                    duration: Some(60),
                    ..on(Practice, -1, Some(11.0))
                },
                session(Qualifying, Some(20)),
                on(Race, 0, Some(14.0)),
            ],
            // Three qualifying sessions of 15 min, ten minutes apart, as the
            // real endurance cup runs them; each its own launch (CHAMP§6.2).
            Template::EnduranceByDriver => vec![
                Session {
                    duration: Some(60),
                    ..on(Practice, -1, Some(11.0))
                },
                Session {
                    duration: Some(15),
                    ..on(Qualifying, -1, Some(15.0))
                },
                Session {
                    duration: Some(15),
                    ..on(Qualifying, -1, Some(15.0 + 25.0 / 60.0))
                },
                Session {
                    duration: Some(15),
                    ..on(Qualifying, -1, Some(15.0 + 50.0 / 60.0))
                },
                on(Race, 0, Some(14.0)),
            ],
            Template::Oval => vec![
                session(Practice, None),
                session(QualifyingByExit, None),
                session(Race, None),
            ],
            // Each race starts from the qualifying just before it, in its own
            // launch, so the game builds both grids (CHAMP§8.3).
            Template::OneMakeDouble => vec![
                on(Practice, -1, Some(10.0)),
                session(Qualifying, None),
                session(Race, None),
                on(Qualifying, 0, Some(10.0)),
                session(Race, None),
            ],
            Template::OneMakeDoubleTwoPractices => vec![
                on(Practice, -1, Some(9.0)),
                on(Practice, -1, Some(11.5)),
                session(Qualifying, None),
                session(Race, None),
                on(Qualifying, 0, Some(10.0)),
                session(Race, None),
            ],
            Template::OneMakeReverseGrid => vec![
                on(Practice, -1, Some(10.0)),
                session(Qualifying, None),
                session(Race, None),
                Session {
                    grid: Some(crate::grid::GridRule::ReverseDrawnTopOfPreviousRace { min: 4, max: 6 }),
                    ..on(Race, 0, Some(11.0))
                },
            ],
            Template::TouringTwoRaces => vec![
                on(Practice, -1, Some(10.0)),
                session(Qualifying, None),
                on(Race, 0, Some(11.0)),
                Session {
                    grid: Some(crate::grid::GridRule::PreviousRaceOrder),
                    ..on(Race, 0, Some(15.0))
                },
            ],
            Template::SprintFeatureTop10 => sprint_feature(10),
            Template::SprintFeatureTop12 => sprint_feature(12),
            Template::FeatureSprintTop8 => vec![
                on(Practice, -2, Some(11.0)),
                on(Qualifying, -2, Some(15.0)),
                on(Race, -1, Some(14.0)),
                with_grid(
                    on(SprintRace, 0, Some(10.0)),
                    GridRule::ReverseTopOfPreviousRace { n: 8 },
                ),
            ],
            Template::ThreeRacesReversed => vec![
                on(Practice, -2, Some(11.0)),
                on(Qualifying, -2, Some(15.0)),
                with_grid(
                    on(SprintRace, -1, Some(10.0)),
                    GridRule::ReverseTopOfSession { session: 1, n: 12 },
                ),
                with_grid(
                    on(SprintRace, -1, Some(16.0)),
                    GridRule::ReverseTopOfPreviousRace { n: 12 },
                ),
                with_grid(on(Race, 0, Some(14.0)), GridRule::SessionResult { session: 1 }),
            ],
            // Each qualifying in its own launch, the game chaining none
            // (CHAMP§6.2); the cars run together, classified in two groups.
            Template::RegionalTwoRaces => vec![
                on(Practice, -2, Some(14.0)),
                in_groups(on(Qualifying, -1, Some(9.0))),
                in_groups(on(Qualifying, -1, Some(9.75))),
                with_grid(on(Race, -1, Some(15.0)), GridRule::SessionResult { session: 1 }),
                with_grid(on(Race, 0, Some(11.0)), GridRule::SessionResult { session: 2 }),
            ],
            Template::RegionalThreeRaces => vec![
                on(Practice, -2, Some(14.0)),
                in_groups(on(Qualifying, -1, Some(9.0))),
                in_groups(on(Qualifying, -1, Some(9.75))),
                with_grid(on(Race, -1, Some(15.0)), GridRule::SessionResult { session: 1 }),
                with_grid(
                    on(Race, 0, Some(9.5)),
                    GridRule::ReverseTopOfSession { session: 1, n: 12 },
                ),
                with_grid(on(Race, 0, Some(14.0)), GridRule::SessionResult { session: 2 }),
            ],
            Template::FormulaFourThreeRaces => vec![
                on(Practice, -2, Some(11.0)),
                on(Qualifying, -1, Some(9.5)),
                with_grid(on(Race, -1, Some(14.0)), GridRule::SessionResult { session: 1 }),
                with_grid(on(Race, 0, Some(9.5)), GridRule::ReverseTopOfPreviousRace { n: 10 }),
                with_grid(on(Race, 0, Some(15.0)), GridRule::SecondBestQualifyingLap),
            ],
            Template::HeatsAndFinal => vec![
                on(Practice, -1, Some(10.0)),
                on(Qualifying, -1, Some(14.0)),
                with_grid(
                    on(SprintRace, 0, Some(9.0)),
                    GridRule::Heat {
                        heat: 1,
                        of: 2,
                        against: None,
                    },
                ),
                with_grid(
                    on(SprintRace, 0, Some(10.5)),
                    GridRule::Heat {
                        heat: 2,
                        of: 2,
                        against: None,
                    },
                ),
                with_grid(
                    on(Race, 0, Some(14.0)),
                    GridRule::HeatsFinal {
                        qualified: 20,
                        part: None,
                        repechage: 0,
                    },
                ),
            ],
            Template::OvalHeatsAndFinal => vec![
                on(Practice, 0, Some(10.0)),
                with_grid(on(SprintRace, 0, Some(13.0)), GridRule::Random),
                with_grid(on(SprintRace, 0, Some(14.0)), GridRule::ReverseGridOf { session: 1 }),
                with_grid(on(Race, 0, Some(15.5)), GridRule::ReverseRoundPoints),
            ],
            // The groups meet in an order that rests each between its heats,
            // as the real timetables do: A-B, C-D, A-C, B-D, A-D, B-C.
            Template::KartingInternational => vec![
                on(Practice, -2, Some(10.0)),
                on(Qualifying, -2, Some(14.0)),
                laps(12, heat_of(1, 2, 4, on(SprintRace, -1, Some(9.0)))),
                laps(12, heat_of(3, 4, 4, on(SprintRace, -1, Some(9.5)))),
                laps(12, heat_of(1, 3, 4, on(SprintRace, -1, Some(11.0)))),
                laps(12, heat_of(2, 4, 4, on(SprintRace, -1, Some(11.5)))),
                laps(12, heat_of(1, 4, 4, on(SprintRace, -1, Some(14.0)))),
                laps(12, heat_of(2, 3, 4, on(SprintRace, -1, Some(14.5)))),
                laps(15, half_of(1, 24, on(SprintRace, 0, Some(10.0)))),
                laps(15, half_of(2, 24, on(SprintRace, 0, Some(10.75)))),
                laps(
                    20,
                    with_grid(
                        on(Race, 0, Some(14.0)),
                        GridRule::HeatsFinal {
                            qualified: 24,
                            part: None,
                            repechage: 0,
                        },
                    ),
                ),
            ],
            Template::KartingMonotype => vec![
                on(Practice, -2, Some(10.0)),
                on(Qualifying, -2, Some(14.0)),
                laps(12, heat_of(1, 2, 3, on(SprintRace, -1, Some(9.0)))),
                laps(12, heat_of(1, 3, 3, on(SprintRace, -1, Some(11.0)))),
                laps(12, heat_of(2, 3, 3, on(SprintRace, -1, Some(14.0)))),
                laps(15, half_of(1, 36, on(SprintRace, 0, Some(9.0)))),
                laps(15, half_of(2, 36, on(SprintRace, 0, Some(9.75)))),
                laps(
                    10,
                    with_grid(on(SprintRace, 0, Some(11.0)), GridRule::Repechage { qualified: 10 }),
                ),
                laps(
                    20,
                    with_grid(
                        on(Race, 0, Some(14.0)),
                        GridRule::PrefinalsFinal {
                            qualified: 10,
                            repechage: 4,
                        },
                    ),
                ),
            ],
            // The sprint starts from the one-lap qualifying run just before
            // it; the feature race from the first qualifying, two sessions back.
            Template::TouringSprintFeature => vec![
                on(Practice, -1, Some(10.0)),
                session(Qualifying, None),
                on(OneLapQualifying, 0, Some(9.5)),
                on(SprintRace, 0, Some(11.0)),
                Session {
                    grid: Some(crate::grid::GridRule::SessionResult { session: 1 }),
                    ..on(Race, 0, Some(15.0))
                },
            ],
            // The qualifying race is a sprint the ruleset scores at nothing,
            // run by the cars the one lap does not place.
            Template::TouringTwoStage => vec![
                on(Practice, -1, Some(10.0)),
                session(Qualifying, None),
                Session {
                    grid: Some(crate::grid::GridRule::QualifyingAfterTop { top: 16 }),
                    ..session(SprintRace, Some(5))
                },
                on(OneLapQualifying, 0, Some(9.5)),
                Session {
                    grid: Some(crate::grid::GridRule::TwoStageQualifying { top: 16 }),
                    ..on(Race, 0, Some(11.0))
                },
                Session {
                    grid: Some(crate::grid::GridRule::PreviousRaceOrder),
                    ..on(Race, 0, Some(15.0))
                },
            ],
        }
    }

    /// The same sessions, everything on the race's day: the weekend when the
    /// season does not spread it (CHAMP§14.2).
    pub fn chained(self) -> Vec<Session> {
        self.sessions()
            .into_iter()
            .map(|s| Session {
                day: None,
                start_hours: None,
                placed: None,
                ..s
            })
            .collect()
    }

    /// The launches the seven earlier templates were, as earlier versions
    /// stored them: what a converted season must still run.
    #[cfg(test)]
    pub fn legacy_launches(self) -> Vec<Vec<Session>> {
        use SessionKind::*;
        let s = |k| session(k, None);
        match self {
            Template::GrandPrix => vec![vec![s(Practice), s(Qualifying), s(Race)]],
            Template::GrandPrixTwoQualifying => {
                vec![vec![s(Practice), s(Qualifying)], vec![s(Qualifying)], vec![s(Race)]]
            }
            Template::GrandPrixRaceApart => vec![vec![s(Practice), s(Qualifying)], vec![s(Race)]],
            Template::Sprint => vec![vec![s(Practice), s(Qualifying), s(SprintRace)], vec![s(Race)]],
            Template::RaceOnly => vec![vec![s(Race)]],
            Template::Endurance => vec![vec![
                session(Practice, Some(60)),
                session(Qualifying, Some(20)),
                s(Race),
            ]],
            Template::Oval => vec![vec![s(Practice), s(QualifyingByExit), s(Race)]],
            Template::GrandPrixThreePractices
            | Template::GrandPrixKnockout
            | Template::GrandPrixOneLap
            | Template::GrandPrixOneLapSingle
            | Template::ModernSprint
            | Template::OneMakeDouble
            | Template::OneMakeDoubleTwoPractices
            | Template::OneMakeReverseGrid
            | Template::TouringTwoRaces
            | Template::TouringSprintFeature
            | Template::SprintFeatureTop10
            | Template::SprintFeatureTop12
            | Template::FeatureSprintTop8
            | Template::ThreeRacesReversed
            | Template::RegionalTwoRaces
            | Template::RegionalThreeRaces
            | Template::FormulaFourThreeRaces
            | Template::HeatsAndFinal
            | Template::TouringTwoStage
            | Template::OvalHeatsAndFinal
            | Template::KartingInternational
            | Template::KartingMonotype
            | Template::EnduranceByDriver => Vec::new(),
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
pub fn quick_drive_shape(kinds: &[SessionKind]) -> Option<QuickDriveShape> {
    let mut shape = QuickDriveShape {
        practice: None,
        qualifying: None,
        race: None,
    };
    // 0 practice, 1 qualifying, 2 race: each at most once, in that order.
    let mut stage = 0;
    for (i, kind) in kinds.iter().enumerate() {
        let (slot, at) = match kind {
            SessionKind::Practice => (&mut shape.practice, 0),
            SessionKind::Qualifying | SessionKind::QualifyingByExit | SessionKind::OneLapQualifying => {
                (&mut shape.qualifying, 1)
            }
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

    fn launch(kinds: &[SessionKind]) -> Vec<SessionKind> {
        kinds.to_vec()
    }

    /// CHAMP§6.1: every shipped template, spread or chained, makes launches
    /// Quick Drive can start.
    #[test]
    fn every_template_runs_in_quick_drive() {
        for t in Template::ALL {
            for sessions in [t.sessions(), t.chained()] {
                for l in crate::weekend::launches(&sessions, &|_| false) {
                    let kinds: Vec<SessionKind> = l.sessions.iter().map(|r| sessions[*r].kind).collect();
                    assert!(
                        quick_drive_shape(&kinds).is_some(),
                        "{t:?} has a launch Quick Drive cannot start"
                    );
                }
            }
        }
    }

    /// CHAMP§6.1: spread, the earlier templates keep the launches they had;
    /// the two that had no days have them since, and keep theirs chained.
    #[test]
    fn spread_templates_keep_their_former_launches() {
        for t in Template::ALL {
            let legacy = t.legacy_launches();
            if legacy.is_empty() {
                continue;
            }
            let sessions = match t {
                Template::GrandPrix | Template::Endurance => t.chained(),
                _ => t.sessions(),
            };
            let got = crate::weekend::launches(&sessions, &|_| false);
            let sizes: Vec<usize> = got.iter().map(|l| l.sessions.len()).collect();
            let want: Vec<usize> = legacy.iter().map(Vec::len).collect();
            assert_eq!(sizes, want, "{t:?}");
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
