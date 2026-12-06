//! Stewarding (DISC§5, DISC§6): what the Pit Box app enforces during a race,
//! with the season's numbers, and what Pit Box judges on the way back from
//! the facts the app noted.
//!
//! The app notes facts; the sanctions that need the whole race, or a time,
//! are decided here, where they are tested. What the app does on its own in
//! the race (DRS kept shut, fuel put back, a drive-through called) is said in
//! `resources/csp/pitbox_referee/pitbox_referee.lua`.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::format::SessionKind;
use crate::model::PenaltyKind;
use crate::ruleset::Judged;

/// What a drive-through not served costs, added to the race time.
pub const DRIVE_THROUGH_SECONDS: u32 = 20;
/// Fuel added at a stop below this is the gauge's noise, not refuelling.
const REFUEL_LITRES: f64 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackLimits {
    /// Excursions forgiven with a warning.
    pub warnings: u32,
    /// Added for every excursion after them.
    pub seconds: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JumpStart {
    /// A drive-through, called in the race (until 2019).
    DriveThrough,
    /// Graduated by the lead taken: time added on the way back (2020–).
    Graduated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Drs {
    /// The gap to the car ahead, at the zone, under which DRS opens.
    pub gap_ms: u32,
    /// The first lap DRS may open on (laps completed + 1).
    pub from_lap: u32,
}

/// The mandatory stop (DISC§10.2): its window, in milliseconds of race from
/// the start, and the least time at the stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MandatoryStop {
    pub from_ms: u64,
    pub to_ms: u64,
    pub min_ms: u64,
}

/// A stop this much short or less costs `STOP_SHORT_SECONDS`, more costs
/// `STOP_TOO_SHORT_SECONDS`; one begun outside the window
/// `STOP_OUTSIDE_SECONDS` (the one sourced regulation, DISC§10.2).
const STOP_TOLERANCE_MS: u64 = 1000;
const STOP_SHORT_SECONDS: u32 = 1;
const STOP_TOO_SHORT_SECONDS: u32 = 20;
const STOP_OUTSIDE_SECONDS: u32 = 5;

/// What the app enforces, with the season's numbers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sanctions {
    // Absent rather than `null`: the app reads a missing rule as off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track_limits: Option<TrackLimits>,
    // Absent rather than `null`: the app reads a missing rule as off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jump_start: Option<JumpStart>,
    /// Over the session's pit-lane limit: a drive-through.
    pub pit_lane_speed: bool,
    pub refuelling_banned: bool,
    pub tyre_change_banned: bool,
    pub two_dry_compounds: bool,
    // Absent rather than `null`: the app reads a missing rule as off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drs: Option<Drs>,
    // Absent rather than `null`: the app reads a missing rule as off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mandatory_stop: Option<MandatoryStop>,
}

/// The sanctions of a ruleset, by its season (`None`: today's).
pub fn sanctions(judged: &Judged, season: Option<u16>) -> Sanctions {
    let modern = season.is_none_or(|y| y >= 2020);
    let p = &judged.params;
    Sanctions {
        track_limits: judged.track_limits.then_some(TrackLimits {
            warnings: p.track_limit_warnings.unwrap_or(3),
            seconds: p.track_limit_seconds.unwrap_or(5),
        }),
        jump_start: judged
            .jump_start
            .then_some(if p.jump_start_drive_through.unwrap_or(!modern) {
                JumpStart::DriveThrough
            } else {
                JumpStart::Graduated
            }),
        pit_lane_speed: judged.pit_lane_speed,
        refuelling_banned: judged.refuelling_banned,
        tyre_change_banned: judged.tyre_change_banned,
        two_dry_compounds: judged.two_dry_compounds,
        drs: judged.drs_one_second.then_some(Drs {
            gap_ms: p.drs_gap_ms.unwrap_or(1000),
            from_lap: p.drs_from_lap.unwrap_or(3),
        }),
        mandatory_stop: judged.mandatory_stop.then(|| {
            let minutes = |m: u32| u64::from(m) * 60_000;
            MandatoryStop {
                from_ms: minutes(p.stop_from_minute.unwrap_or(20)),
                to_ms: minutes(p.stop_to_minute.unwrap_or(30)),
                min_ms: u64::from(p.stop_min_seconds.unwrap_or(60)) * 1000,
            }
        }),
    }
}

/// A fact the app noted: which car, in which of the game's sessions, when.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Event {
    pub car: usize,
    #[serde(default)]
    pub lap: u32,
    /// The game's session index in the launch.
    #[serde(default)]
    pub session: usize,
    #[serde(default)]
    pub time_ms: u64,
    #[serde(flatten)]
    pub fact: Fact,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Fact {
    /// Four wheels out, from leaving to coming back.
    OffTrack {
        #[serde(default)]
        length_ms: u64,
    },
    /// The game's own cut counter went up.
    Cut,
    /// The car touched the track's walls (`with` absent) or another car.
    Contact {
        #[serde(default)]
        with: Option<usize>,
        #[serde(default)]
        speed_kmh: f64,
    },
    /// The race started: the compound the car started on.
    RaceStart {
        #[serde(default)]
        compound: i32,
    },
    PitStop {
        #[serde(default)]
        fuel_before: f64,
        #[serde(default)]
        fuel_after: f64,
        #[serde(default)]
        compound_before: i32,
        #[serde(default)]
        compound_after: i32,
        /// The fuel added was put back by the app (refuelling banned).
        #[serde(default)]
        reverted: bool,
    },
    PitLane {
        #[serde(default)]
        top_kmh: f64,
    },
    /// Moved before the start, by this much.
    JumpStart {
        #[serde(default)]
        distance_m: f64,
    },
    /// A drive-through called, for `rule`.
    DriveThrough {
        rule: Rule,
    },
    /// A drive-through served: the next pit-lane passage after it was called.
    DriveThroughServed,
    DrsOpen,
    /// The track got wet: the compound rule no longer holds.
    Wet,
    /// A stop under the mandatory-stop rule: when the car entered the pit
    /// lane, from the race's start, and how long it stayed at its stop.
    Stop {
        #[serde(default)]
        from_start_ms: u64,
        #[serde(default)]
        stationary_ms: u64,
    },
    /// The mandatory-stop window has closed in this race: a car that has
    /// not stopped by the finish is judged.
    StopWindowClosed,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rule {
    TrackLimits,
    JumpStart,
    PitLaneSpeed,
    Refuelling,
    TyreChange,
    TwoDryCompounds,
    MandatoryStop,
}

/// A sanction decided on the way back, before it becomes a penalty of the
/// championship (CHAMP§10.2).
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    /// The game's car index.
    pub car: usize,
    /// The championship session.
    pub session: usize,
    pub kind: PenaltyKind,
    pub rule: Rule,
}

/// The time a graduated jump start costs (DISC§6), by the lead taken.
fn jump_start_seconds(distance_m: f64) -> u32 {
    if distance_m < 2.0 {
        5
    } else {
        10
    }
}

/// The sanctions of one launch, from the facts its app noted. `sessions` maps
/// the game's session index to the championship's (`LaunchDetail::sessions`):
/// only a race is judged, and a session it does not hold (the race a lone
/// qualifying ends on) is not. Only the player (car 0) is held to the
/// compound rule: AC's AI makes no stop of its own in most races.
pub fn judge(sanctions: &Sanctions, sessions: &[(SessionKind, usize)], events: &[Event]) -> Vec<Verdict> {
    let wet: BTreeSet<usize> = events
        .iter()
        .filter(|e| e.fact == Fact::Wet)
        .map(|e| e.session)
        .collect();
    // Per car and game session: what adds up.
    #[derive(Default)]
    struct Tally {
        excursions: u32,
        called: u32,
        served: u32,
        compounds: BTreeSet<i32>,
        started: bool,
        laps: u32,
        jump: Option<f64>,
        refuelled: bool,
        changed_tyres: bool,
        /// The stops under the mandatory-stop rule, in order.
        stops: Vec<(u64, u64)>,
    }
    let closed: BTreeSet<usize> = events
        .iter()
        .filter(|e| e.fact == Fact::StopWindowClosed)
        .map(|e| e.session)
        .collect();
    let mut tally: BTreeMap<(usize, usize), Tally> = BTreeMap::new();
    for e in events {
        let Some(&(kind, _)) = sessions.get(e.session) else {
            continue;
        };
        if !kind.is_race() {
            continue;
        }
        let t = tally.entry((e.car, e.session)).or_default();
        t.laps = t.laps.max(e.lap);
        match &e.fact {
            Fact::OffTrack { .. } => t.excursions += 1,
            Fact::DriveThrough { .. } => t.called += 1,
            Fact::DriveThroughServed => t.served += 1,
            Fact::RaceStart { compound } => {
                t.started = true;
                t.compounds.insert(*compound);
            }
            Fact::JumpStart { distance_m } => t.jump = Some(t.jump.unwrap_or(0.0).max(*distance_m)),
            Fact::PitStop {
                fuel_before,
                fuel_after,
                compound_before,
                compound_after,
                reverted,
            } => {
                t.compounds.insert(*compound_after);
                t.refuelled |= !reverted && fuel_after - fuel_before > REFUEL_LITRES;
                t.changed_tyres |= compound_before != compound_after;
            }
            Fact::Stop {
                from_start_ms,
                stationary_ms,
            } => t.stops.push((*from_start_ms, *stationary_ms)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for ((car, game_session), t) in tally {
        let session = sessions[game_session].1;
        let mut verdict = |kind, rule| {
            out.push(Verdict {
                car,
                session,
                kind,
                rule,
            })
        };
        if let Some(limits) = sanctions.track_limits {
            let over = t.excursions.saturating_sub(limits.warnings);
            if over > 0 {
                verdict(
                    PenaltyKind::TimeAdded {
                        seconds: over * limits.seconds,
                    },
                    Rule::TrackLimits,
                );
            }
        }
        if let (Some(JumpStart::Graduated), Some(d)) = (sanctions.jump_start, t.jump) {
            verdict(
                PenaltyKind::TimeAdded {
                    seconds: jump_start_seconds(d),
                },
                Rule::JumpStart,
            );
        }
        let unserved = t.called.saturating_sub(t.served);
        if unserved > 0 {
            verdict(
                PenaltyKind::TimeAdded {
                    seconds: unserved * DRIVE_THROUGH_SECONDS,
                },
                // The rule of the drive-through is in the journal; the time
                // is the same whatever called it.
                first_drive_through_rule(events, car, game_session),
            );
        }
        if sanctions.refuelling_banned && t.refuelled {
            verdict(PenaltyKind::Disqualified, Rule::Refuelling);
        }
        if sanctions.tyre_change_banned && t.changed_tyres {
            verdict(
                PenaltyKind::TimeAdded {
                    seconds: DRIVE_THROUGH_SECONDS,
                },
                Rule::TyreChange,
            );
        }
        if sanctions.two_dry_compounds
            && car == 0
            && t.started
            && t.laps > 0
            && !wet.contains(&game_session)
            && t.compounds.len() < 2
        {
            verdict(PenaltyKind::Disqualified, Rule::TwoDryCompounds);
        }
        if let Some(rule) = sanctions.mandatory_stop.filter(|_| t.started) {
            for kind in stop_sanctions(&rule, &t.stops, closed.contains(&game_session)) {
                verdict(kind, Rule::MandatoryStop);
            }
        }
    }
    out
}

/// The sanctions of one car's race under the mandatory stop (DISC§10.2):
/// the stop that counts is the first begun in the window, else the first.
/// No stop at all, once the window has closed, disqualifies.
fn stop_sanctions(rule: &MandatoryStop, stops: &[(u64, u64)], window_closed: bool) -> Vec<PenaltyKind> {
    let inside = |from: u64| (rule.from_ms..rule.to_ms).contains(&from);
    let Some(&(from, stationary)) = stops.iter().find(|(f, _)| inside(*f)).or(stops.first()) else {
        return if window_closed {
            vec![PenaltyKind::Disqualified]
        } else {
            Vec::new()
        };
    };
    let mut out = Vec::new();
    if !inside(from) {
        out.push(PenaltyKind::TimeAdded {
            seconds: STOP_OUTSIDE_SECONDS,
        });
    }
    let short = rule.min_ms.saturating_sub(stationary);
    if short > 0 {
        out.push(PenaltyKind::TimeAdded {
            seconds: if short <= STOP_TOLERANCE_MS {
                STOP_SHORT_SECONDS
            } else {
                STOP_TOO_SHORT_SECONDS
            },
        });
    }
    out
}

fn first_drive_through_rule(events: &[Event], car: usize, session: usize) -> Rule {
    events
        .iter()
        .find_map(|e| match e.fact {
            Fact::DriveThrough { rule } if e.car == car && e.session == session => Some(rule),
            _ => None,
        })
        .unwrap_or(Rule::PitLaneSpeed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Sanctions {
        sanctions(
            &Judged {
                track_limits: true,
                jump_start: true,
                refuelling_banned: true,
                tyre_change_banned: true,
                two_dry_compounds: true,
                drs_one_second: true,
                pit_lane_speed: true,
                mandatory_stop: false,
                params: Default::default(),
            },
            Some(2024),
        )
    }

    fn at(car: usize, session: usize, fact: Fact) -> Event {
        Event {
            car,
            lap: 5,
            session,
            time_ms: 0,
            fact,
        }
    }

    const WEEKEND: [(SessionKind, usize); 3] = [
        (SessionKind::Practice, 0),
        (SessionKind::Qualifying, 1),
        (SessionKind::Race, 2),
    ];

    fn stop(compound_after: i32, fuel_after: f64) -> Fact {
        Fact::PitStop {
            fuel_before: 10.0,
            fuel_after,
            compound_before: 1,
            compound_after,
            reverted: false,
        }
    }

    /// DISC§6: a jump start is a drive-through until 2019, graduated after.
    #[test]
    fn the_jump_start_sanction_follows_the_season() {
        let judged = Judged {
            jump_start: true,
            ..Judged::default()
        };
        assert_eq!(sanctions(&judged, Some(2019)).jump_start, Some(JumpStart::DriveThrough));
        assert_eq!(sanctions(&judged, Some(2020)).jump_start, Some(JumpStart::Graduated));
        assert_eq!(
            sanctions(&Judged::default(), Some(2020)),
            Sanctions::default(),
            "nothing judged"
        );
    }

    /// DISC§6: a user's ruleset sets the parameters of its rules; what it
    /// leaves unset keeps the season's usual value.
    #[test]
    fn a_ruleset_sets_the_parameters_of_its_rules() {
        let judged = Judged {
            track_limits: true,
            jump_start: true,
            drs_one_second: true,
            params: crate::ruleset::JudgedParams {
                track_limit_warnings: Some(1),
                jump_start_drive_through: Some(true),
                drs_from_lap: Some(2),
                ..Default::default()
            },
            ..Judged::default()
        };
        let s = sanctions(&judged, Some(2024));
        let limits = s.track_limits.expect("judged");
        assert_eq!((limits.warnings, limits.seconds), (1, 5), "warnings set, seconds usual");
        assert_eq!(
            s.jump_start,
            Some(JumpStart::DriveThrough),
            "a drive-through even in 2024"
        );
        let drs = s.drs.expect("judged");
        assert_eq!((drs.gap_ms, drs.from_lap), (1000, 2), "gap usual, first lap set");
    }

    /// DISC§6: three excursions are warnings, every one after costs 5 s; only
    /// in a race, and in a session the launch holds.
    #[test]
    fn track_limits_cost_time_after_the_warnings() {
        let mut events: Vec<Event> = (0..5).map(|_| at(1, 2, Fact::OffTrack { length_ms: 800 })).collect();
        events.extend((0..9).map(|_| at(1, 1, Fact::OffTrack { length_ms: 800 })));
        let v = judge(&all(), &WEEKEND, &events);
        assert_eq!(
            v,
            vec![Verdict {
                car: 1,
                session: 2,
                kind: PenaltyKind::TimeAdded { seconds: 10 },
                rule: Rule::TrackLimits
            }],
            "two over the warnings, in the race only"
        );
        let lone_qualifying = [(SessionKind::Qualifying, 0)];
        let unkept: Vec<Event> = (0..9).map(|_| at(1, 1, Fact::OffTrack { length_ms: 800 })).collect();
        assert!(
            judge(&all(), &lone_qualifying, &unkept).is_empty(),
            "the race a lone qualifying ends on is never judged"
        );
    }

    /// A drive-through not served by the end of the race becomes time.
    #[test]
    fn an_unserved_drive_through_becomes_time() {
        let called = |car| {
            at(
                car,
                2,
                Fact::DriveThrough {
                    rule: Rule::PitLaneSpeed,
                },
            )
        };
        let events = vec![called(0), called(1), at(1, 2, Fact::DriveThroughServed)];
        let v = judge(&all(), &WEEKEND, &events);
        assert_eq!(v.len(), 1, "car 1 served it: {v:?}");
        assert_eq!(v[0].car, 0);
        assert_eq!(
            v[0].kind,
            PenaltyKind::TimeAdded {
                seconds: DRIVE_THROUGH_SECONDS
            }
        );
        assert_eq!(v[0].rule, Rule::PitLaneSpeed);
    }

    /// Fuel added and not put back disqualifies; a tyre change costs a
    /// drive-through; a graduated jump start costs 5 or 10 s.
    #[test]
    fn refuelling_tyres_and_jump_start() {
        let events = vec![
            at(1, 2, stop(1, 40.0)),
            at(2, 2, stop(2, 10.0)),
            at(3, 2, Fact::JumpStart { distance_m: 3.0 }),
            at(
                4,
                2,
                Fact::PitStop {
                    fuel_before: 10.0,
                    fuel_after: 40.0,
                    compound_before: 1,
                    compound_after: 1,
                    reverted: true,
                },
            ),
        ];
        let v = judge(&all(), &WEEKEND, &events);
        let of = |car| {
            v.iter()
                .filter(|x| x.car == car)
                .map(|x| (x.rule, x.kind))
                .collect::<Vec<_>>()
        };
        assert_eq!(of(1), vec![(Rule::Refuelling, PenaltyKind::Disqualified)]);
        assert_eq!(
            of(2),
            vec![(
                Rule::TyreChange,
                PenaltyKind::TimeAdded {
                    seconds: DRIVE_THROUGH_SECONDS
                }
            )]
        );
        assert_eq!(of(3), vec![(Rule::JumpStart, PenaltyKind::TimeAdded { seconds: 10 })]);
        assert!(of(4).is_empty(), "the fuel was put back");
    }

    /// The player must race two dry compounds, unless the track got wet.
    #[test]
    fn the_player_races_two_compounds_in_the_dry() {
        let sanctions = Sanctions {
            two_dry_compounds: true,
            ..Sanctions::default()
        };
        let one = vec![
            at(0, 2, Fact::RaceStart { compound: 1 }),
            at(1, 2, Fact::RaceStart { compound: 1 }),
        ];
        let v = judge(&sanctions, &WEEKEND, &one);
        assert_eq!(v.len(), 1, "the player only: {v:?}");
        assert_eq!((v[0].car, v[0].rule), (0, Rule::TwoDryCompounds));
        let mut two = one.clone();
        two.push(at(0, 2, stop(2, 10.0)));
        assert!(judge(&sanctions, &WEEKEND, &two).is_empty(), "two compounds");
        let mut wet = one;
        wet.push(at(0, 2, Fact::Wet));
        assert!(judge(&sanctions, &WEEKEND, &wet).is_empty(), "a wet race");
    }

    /// DISC§10.2: the mandatory stop — in the window and long enough costs
    /// nothing; a second short costs 1 s, more 20 s; begun outside the window
    /// 5 s; none at all, once the window has closed, disqualifies.
    #[test]
    fn the_mandatory_stop_is_judged_by_its_window_and_length() {
        let s = sanctions(
            &Judged {
                mandatory_stop: true,
                ..Judged::default()
            },
            None,
        );
        let rule = s.mandatory_stop.expect("judged");
        assert_eq!((rule.from_ms, rule.to_ms, rule.min_ms), (1_200_000, 1_800_000, 60_000));
        let started = |car| at(car, 2, Fact::RaceStart { compound: 1 });
        let stop = |car, minute: u64, seconds: u64| {
            at(
                car,
                2,
                Fact::Stop {
                    from_start_ms: minute * 60_000,
                    stationary_ms: seconds * 1000,
                },
            )
        };
        let mut events: Vec<Event> = (0..5).map(started).collect();
        events.extend([
            stop(0, 25, 61),
            stop(1, 25, 59),
            stop(2, 25, 50),
            stop(3, 31, 60),
            at(0, 2, Fact::StopWindowClosed),
        ]);
        let v = judge(&s, &WEEKEND, &events);
        let of = |car| v.iter().filter(|x| x.car == car).map(|x| x.kind).collect::<Vec<_>>();
        assert!(of(0).is_empty(), "in the window, long enough");
        assert_eq!(of(1), [PenaltyKind::TimeAdded { seconds: 1 }], "one second short");
        assert_eq!(of(2), [PenaltyKind::TimeAdded { seconds: 20 }], "ten seconds short");
        assert_eq!(of(3), [PenaltyKind::TimeAdded { seconds: 5 }], "after the window");
        assert_eq!(of(4), [PenaltyKind::Disqualified], "never stopped");
        assert!(v.iter().all(|x| x.rule == Rule::MandatoryStop));
        let short_race: Vec<Event> = (0..2).map(started).collect();
        assert!(
            judge(&s, &WEEKEND, &short_race).is_empty(),
            "a race over before the window closed asks no stop"
        );
    }

    /// The journal as the app writes it reads back, unknown facts included.
    #[test]
    fn the_journal_events_read_back() {
        let raw = r#"[{"kind":"off_track","car":2,"lap":3,"session":2,"time_ms":1000,"length_ms":500},
            {"kind":"contact","car":1,"lap":1,"session":2,"time_ms":5,"with":3,"depth":0.1,"speed_kmh":120},
            {"kind":"drive_through","car":0,"session":2,"rule":"jump_start"},
            {"kind":"something_new","car":0},
            {"kind":"cut","car":0,"lap":2,"count":3},
            {"kind":"pit_stop","car":1,"fuel_before":10.5,"fuel_after":10.5,"compound_before":1,"compound_after":2,"reverted":false}]"#;
        let events: Vec<Event> = serde_json::from_str(raw).unwrap();
        assert_eq!(events[0].fact, Fact::OffTrack { length_ms: 500 });
        assert_eq!(
            events[1].fact,
            Fact::Contact {
                with: Some(3),
                speed_kmh: 120.0
            }
        );
        assert_eq!(events[2].fact, Fact::DriveThrough { rule: Rule::JumpStart });
        assert_eq!(events[3].fact, Fact::Other);
        assert_eq!(events[4].fact, Fact::Cut, "extra fields of a fact are ignored");
        assert!(matches!(events[5].fact, Fact::PitStop { compound_after: 2, .. }));
    }
}
