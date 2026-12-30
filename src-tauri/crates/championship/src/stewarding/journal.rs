//! The facts the Pit Box app notes during a race.

use serde::{Deserialize, Serialize};

/// A fact the app noted: which car, in which of the game's sessions, when.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Event {
    pub car: usize,
    #[serde(default)]
    pub lap: u32,
    /// The game's session index in the launch.
    #[serde(default)]
    pub session: usize,
    /// Not a time (the game's clock between two sessions reads -1.8e308,
    /// written by an older app): zero, rather than the whole journal lost.
    #[serde(default, deserialize_with = "lenient_ms")]
    pub time_ms: u64,
    #[serde(flatten)]
    pub fact: Fact,
}

fn lenient_ms<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
    let ms = f64::deserialize(d)?;
    Ok(if ms.is_finite() && ms > 0.0 { ms as u64 } else { 0 })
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
    /// lane, from the race's start, how long it stayed at its stop and in the
    /// pit lane. A stop that served a stop-and-go is not a mandatory stop.
    Stop {
        #[serde(default)]
        from_start_ms: u64,
        #[serde(default)]
        stationary_ms: u64,
        #[serde(default)]
        lane_ms: u64,
        #[serde(default)]
        serving: bool,
        /// Another driver of the crew took the wheel at it.
        #[serde(default)]
        driver_changed: bool,
        /// The car's laps over the race's when it entered, in thousandths:
        /// for a window by distance.
        #[serde(default)]
        distance_permille: Option<u32>,
        /// The tyres changed at it; `None`: not counted (an older app).
        #[serde(default)]
        tyres_changed: Option<u32>,
    },
    /// A stint ended, at a stop or the finish: which driver of the crew
    /// (0, the entry's own) drove it, and how long (DISC§6.2).
    Stint {
        #[serde(default)]
        driver: usize,
        #[serde(default)]
        ms: u64,
    },
    /// A stop-and-go called in the race (DISC§6.1), for `rule`; absent, the
    /// mandatory stop's.
    StopAndGo {
        #[serde(default)]
        seconds: u32,
        #[serde(default)]
        rule: Option<Rule>,
    },
    /// Over the pit lane's limit, by this much at the most.
    Speeding {
        #[serde(default)]
        over_kmh: f64,
    },
    /// The black flag: the car disqualified in the race or, `not_scored`, its
    /// scoring stopped (DISC§6.6).
    BlackFlag {
        rule: Rule,
        #[serde(default)]
        not_scored: bool,
    },
    /// The scoring stopped at the black flag resumes, the penalty served
    /// (DISC§6.6): the laps completed meanwhile are lost.
    ScoringResumed {
        laps_lost: u32,
    },
    /// A place gained off the track and not given back within the lap
    /// (DISC§6.6): the period's sanction, called in the race or, for a
    /// minute added, counted here.
    PlaceKept,
    /// The sanctions the player chose for the session (DISC§6.6): today's
    /// rather than the period's.
    Penalties {
        #[serde(default)]
        modern: bool,
    },
    /// A stop-and-go served: a stop at least its length.
    StopAndGoServed,
    /// The mandatory-stop window has closed in this race: a car that has
    /// not stopped by the finish is judged.
    StopWindowClosed,
    /// The pace car out (or a stage ended, `stage` its number, on the leader's
    /// `stage_lap`).
    SafetyCar {
        #[serde(default)]
        stage: Option<u32>,
        #[serde(default)]
        stage_lap: Option<u32>,
    },
    /// The player's one flying lap in a one-lap qualifying (DISC§13.2): its
    /// time, and whether it counts.
    OneLap {
        #[serde(default)]
        ms: u32,
        #[serde(default)]
        valid: bool,
    },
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
    DrivingTimes,
    /// A pass under the safety car, or the pits entered while closed (DISC§6.4).
    SafetyCar,
}

/// One stop a car made, as the app noted it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StopMade {
    pub from_ms: u64,
    pub stationary_ms: u64,
    pub lane_ms: u64,
    pub distance_permille: Option<u32>,
}
