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
use crate::ruleset::{EventScale, Judged, Ruleset};

/// What a drive-through not served costs, added to the race time.
pub const DRIVE_THROUGH_SECONDS: u32 = 20;
/// The laps the app paces before the green of a rolling start (DISC§6.3):
/// the game counts them, so a launch adds them to the race and its result
/// drops them: nobody leads them.
pub const FORMATION_LAPS: u32 = 1;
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
    /// A drive-through, called in the race.
    DriveThrough,
    /// By the lead taken (Grand Prix 2020–, and today's): time added on the
    /// way back, or beyond `JUMP_HEAVY_M` a drive-through called in the race.
    Graduated,
    /// By the lead taken (Grand Prix 2002–2019, DISC§6.6): a drive-through,
    /// or beyond `JUMP_HEAVY_M` a stop-and-go, called in the race.
    DriveThroughOrStopAndGo,
    /// A minute added to the race time (Grand Prix before 1991, DISC§6.6).
    MinuteAdded,
    /// A stop-and-go of `PERIOD_STOP_AND_GO_SECONDS`, called in the race
    /// (Grand Prix 1991–2001, DISC§6.6).
    StopAndGo,
}

/// The stop-and-go of the 1990s, for a jump start or speeding in the pit
/// lane (DISC§6.6).
pub const PERIOD_STOP_AND_GO_SECONDS: u32 = 10;
/// The minute a jump start cost before 1991 (DISC§6.6).
const MINUTE_ADDED_SECONDS: u32 = 60;
/// A jump start of this lead or more takes the heavier sanction of its
/// scale (DISC§6.6), where the period sets none. Pit Box's line: the sources
/// give the sanctions, not where the stewards drew it. The app holds the
/// same number.
pub const JUMP_HEAVY_M: f64 = 5.0;

/// A place gained off the track and kept, where excursions are counted:
/// today's time (Grand Prix from 2024, DISC§6.6), unsourced elsewhere.
pub const TRACK_GAIN_SECONDS: u32 = 10;
/// The 2025 pit-lane scale: under this excess, `GRADUATED_PIT_LANE_SECONDS`;
/// up to `GRADUATED_STOP_AND_GO_KMH`, a drive-through; beyond, a stop-and-go.
pub const GRADUATED_DRIVE_THROUGH_KMH: f64 = 6.0;
pub const GRADUATED_STOP_AND_GO_KMH: f64 = 15.0;
const GRADUATED_PIT_LANE_SECONDS: u32 = 5;

/// What speeding in the pit lane costs in the race (DISC§6.6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PitLanePenalty {
    #[default]
    DriveThrough,
    /// A stop-and-go of `PERIOD_STOP_AND_GO_SECONDS` (1994–2001).
    StopAndGo,
    /// By the excess, the 2025 scale: under 6 km/h 5 s, up to 15 a
    /// drive-through, beyond a stop-and-go.
    Graduated,
}

/// The fine for speeding in the pit lane in practice and qualifying, in
/// euros: an amount only where it is sourced (DISC§6.6), else none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fine {
    /// Per km/h over the limit, begun.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_kmh: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<u32>,
}

/// How a season sanctioned, by its period (DISC§6.6): what changes from
/// today's sanctions. A ruleset without one sanctions as today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Period {
    /// The jump start's sanction; absent, the usual one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jump_start: Option<JumpStart>,
    /// Speeding in the pit lane in the race; absent, a drive-through.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pit_lane: Option<PitLanePenalty>,
    /// Speeding in the pit lane in practice and qualifying; absent, nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pit_lane_fine: Option<Fine>,
    /// The limit arrives at this round of the season (Grand Prix 1994:
    /// Monaco, the fourth); before it, no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pit_lane_from_round: Option<u32>,
    /// Excursions counted in the race; otherwise only a place gained off the
    /// track is judged. In qualifying, the game alone judges the lap.
    pub track_limits_counted: bool,
    /// What an excursion over the warnings costs; absent, today's seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_limits_seconds: Option<u32>,
    /// Where excursions are counted, what a place gained off the track and
    /// kept costs; absent, `TRACK_GAIN_SECONDS`, unsourced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_gain_seconds: Option<u32>,
    /// A cut the game counts, in the race: a 10 s stop-and-go.
    #[serde(default)]
    pub cut_stop_and_go: bool,
    /// The lead from which a jump start takes the heavier sanction of its
    /// scale, in metres; absent, `JUMP_HEAVY_M`. Never sourced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jump_heavy_m: Option<u32>,
    /// A jump at the restart behind the safety car disqualifies.
    #[serde(default)]
    pub restart_disqualifies: bool,
    /// The values not found in the season's regulations or races, kept from
    /// today's or from a neighbouring season (`docs/rules/sanctions-par-saison.md`
    /// marks them).
    #[serde(default, skip_serializing_if = "Unsourced::is_empty")]
    pub unsourced: Unsourced,
}

/// One value of a period's sanctions, as the table of the seasons shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cell {
    JumpStart,
    /// Speeding in the pit lane, in the race.
    PitLane,
    /// And in practice and qualifying.
    PitLaneFine,
    /// Excursions counted, or the place gained to give back.
    TrackLimits,
    /// The safety car or the yellow flags.
    Neutralised,
    /// The time a penalty called too late to be served costs.
    LatePenalty,
}

/// The values of a period not sourced, a list in the data.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Vec<Cell>", into = "Vec<Cell>")]
pub struct Unsourced(u8);

const CELLS: [Cell; 6] = [
    Cell::JumpStart,
    Cell::PitLane,
    Cell::PitLaneFine,
    Cell::TrackLimits,
    Cell::Neutralised,
    Cell::LatePenalty,
];

impl Unsourced {
    fn bit(cell: Cell) -> u8 {
        1 << CELLS.iter().position(|&c| c == cell).unwrap_or_default()
    }

    pub fn has(self, cell: Cell) -> bool {
        self.0 & Self::bit(cell) != 0
    }

    pub fn is_empty(&self) -> bool {
        self.0 == 0
    }
}

impl From<Vec<Cell>> for Unsourced {
    fn from(cells: Vec<Cell>) -> Self {
        Self(cells.into_iter().fold(0, |bits, c| bits | Self::bit(c)))
    }
}

impl From<Unsourced> for Vec<Cell> {
    fn from(u: Unsourced) -> Self {
        CELLS.into_iter().filter(|&c| u.has(c)).collect()
    }
}

/// What the player's « Penalties: modern » puts back over a period's
/// sanctions: today's (DISC§6.6). The rest of a period's changes are off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Modern {
    // Absent rather than `null`: the app reads a missing rule as off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jump_start: Option<JumpStart>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_limits: Option<TrackLimits>,
    pub pit_lane_speed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_gain_seconds: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Drs {
    /// The gap to the car ahead, at the zone, under which DRS opens.
    pub gap_ms: u32,
    /// The first lap DRS may open on (laps completed + 1).
    pub from_lap: u32,
}

/// The mandatory stops (DISC§6.1): their window, in milliseconds of race from
/// the start, how many, the least time each takes and the sanctions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MandatoryStop {
    pub from_ms: u64,
    pub to_ms: u64,
    pub min_ms: u64,
    #[serde(default = "one")]
    pub count: u32,
    #[serde(default)]
    pub measure: StopMeasure,
    /// The minimum of each car by its index in the game, when it is not the
    /// same for all (a category's, DISC§6.1); empty: `min_ms` for every car.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub min_ms_by_car: Vec<u64>,
    #[serde(default)]
    pub sanctions: StopSanctions,
    /// A crew changes driver at it: a car of several drivers that does not
    /// has not made a mandatory stop (DISC§6.1).
    #[serde(default)]
    pub driver_change: bool,
    /// The window in percent of the race distance, in place of `from_ms` and
    /// `to_ms` (DISC§6.1): the car's laps over the race's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_percent: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_percent: Option<u32>,
    /// A stop that changes fewer tyres has not made a mandatory stop.
    #[serde(default)]
    pub min_tyres: u32,
}

fn one() -> u32 {
    1
}

impl MandatoryStop {
    /// Whether a stop begun there is in the window: by distance when the
    /// window is in percent, else by time.
    pub fn holds(&self, s: &StopMade) -> bool {
        match (self.from_percent, self.to_percent) {
            (Some(from), Some(to)) => s.distance_permille.is_some_and(|d| (from * 10..to * 10).contains(&d)),
            _ => (self.from_ms..self.to_ms).contains(&s.from_ms),
        }
    }

    /// The least time car `car` takes at a mandatory stop.
    pub fn min_of(&self, car: usize) -> u64 {
        self.min_ms_by_car.get(car).copied().unwrap_or(self.min_ms)
    }

    /// The minimum held by one driver category only (GT: Bronze): the
    /// others' is none. `categories`: each car's, by its index in the game.
    pub fn only_for(&mut self, category: &str, categories: &[Option<&str>]) {
        self.min_ms_by_car = categories
            .iter()
            .map(|c| if *c == Some(category) { self.min_ms } else { 0 })
            .collect();
    }
}

/// What the minimum of a mandatory stop measures (DISC§6.1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopMeasure {
    /// The time stationary at the stop.
    #[default]
    Stationary,
    /// From the pit-lane entry to its exit.
    PitLane,
}

/// What becomes of the lapped cars under the safety car (DISC§6.4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lapped {
    /// They keep their place in the queue, and their lap down.
    #[default]
    Stay,
    /// They go round to the back of the queue, and take their lap back.
    Unlap,
    /// Only the first of them takes its lap back.
    LuckyDog,
}

/// The safety car's variant, for the app (DISC§6.4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SafetyCar {
    pub pits_closed: bool,
    pub lapped: Lapped,
    /// Once the pit road opens, the cars on the leader's lap use it first
    /// and the lapped ones wait for the last of them (stock car, DISC§16).
    pub lapped_wait: bool,
}

/// One sanction of the mandatory stop, as the real regulations give it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StopSanction {
    None,
    Seconds {
        seconds: u32,
    },
    /// Seconds, plus the time missing at the stop.
    SecondsPlusMissing {
        seconds: u32,
    },
    /// Served in the race; unserved, a drive-through's time plus its length.
    StopAndGo {
        seconds: u32,
    },
    /// A stop-and-go of the time missing at the stop.
    StopAndGoOfMissing,
}

/// The sanctions of the mandatory stop (DISC§6.1). The default is the one-make
/// cup's, the one sourced regulation it has (DISC§10.2): 5 s begun outside
/// the window, 1 s a second short or less, 20 s more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StopSanctions {
    /// A counted stop begun outside the window.
    pub outside: StopSanction,
    /// The first counted stop of the race short by a second or less; the
    /// later ones take `short` (GT: a joker, once).
    pub short_within_second: StopSanction,
    pub short: StopSanction,
}

impl Default for StopSanctions {
    fn default() -> Self {
        Self {
            outside: StopSanction::Seconds { seconds: 5 },
            short_within_second: StopSanction::Seconds { seconds: 1 },
            short: StopSanction::Seconds { seconds: 20 },
        }
    }
}

const STOP_TOLERANCE_MS: u64 = 1000;

/// What the app enforces, with the season's numbers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sanctions {
    // Absent rather than `null`: the app reads a missing rule as off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track_limits: Option<TrackLimits>,
    // Absent rather than `null`: the app reads a missing rule as off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jump_start: Option<JumpStart>,
    /// The lead from which a jump start takes the heavier sanction of its
    /// scale, in metres; absent, `JUMP_HEAVY_M`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jump_heavy_m: Option<f64>,
    /// A formation lap the app paces before the green (DISC§6.3).
    pub rolling_start: bool,
    /// Where each stage of a race ends, as a share of its racing laps
    /// (DISC§4.8): the app neutralises the race there.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stages: Vec<f64>,
    /// After a serious incident or at the player's call (DISC§6.4); a stage
    /// end neutralises with this variant too.
    // Absent rather than `null`: the app reads a missing rule as off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub safety_car: Option<SafetyCar>,
    /// The series' words and units (DISC§6.5): stock car and American
    /// open-wheel say pass-through, pit road, pace car, caution, in mph.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub american: bool,
    /// The pit road closes this many laps before the end of each stage, in
    /// the race under green (DISC§16, NASCAR rule 10.9.1.1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_pits_closed_laps: Option<u32>,
    /// A caution this close to the end of a stage, in laps, ends it where the
    /// caution comes out (DISC§16, Cup Series from August 2026).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_ends_at_caution_laps: Option<u32>,
    /// Over the session's pit-lane limit: a drive-through.
    pub pit_lane_speed: bool,
    /// What speeding in the pit lane costs in the race.
    pub pit_lane_penalty: PitLanePenalty,
    /// And in practice and qualifying; absent, nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pit_lane_fine: Option<Fine>,
    /// A penalty unserved three laps after its call: the black flag, in
    /// every discipline (DISC§6.6).
    pub black_flag: bool,
    /// A place gained off the track to give back within the lap (DISC§6.6),
    /// wherever track limits are judged.
    pub track_gain: bool,
    /// Kept, what it costs where excursions are counted; absent, the period's
    /// jump start sanction, where they are not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track_gain_seconds: Option<u32>,
    /// A cut the game counts, in the race: a 10 s stop-and-go (DISC§6.6).
    pub cut_stop_and_go: bool,
    /// A jump at the restart behind the safety car: the black flag
    /// (DISC§6.6).
    pub restart_disqualifies: bool,
    /// No safety car: the player neutralises the race with yellow flags,
    /// which every period had (DISC§6.6).
    pub yellow_flags: bool,
    /// Today's sanctions, for the player who chooses them over the period's
    /// (DISC§6.6); absent, the two are the same.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modern: Option<Modern>,
    pub refuelling_banned: bool,
    pub tyre_change_banned: bool,
    pub two_dry_compounds: bool,
    // Absent rather than `null`: the app reads a missing rule as off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drs: Option<Drs>,
    // Absent rather than `null`: the app reads a missing rule as off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mandatory_stop: Option<MandatoryStop>,
    // Absent rather than `null`: the app reads a missing rule as off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub driving: Option<Driving>,
    /// Each car's crew by its index in the game, its own driver first
    /// (CHAMP§7.4); empty when no car has teammates.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub crews: Vec<Vec<Seat>>,
    // Absent rather than `null`: the app reads a missing rule as off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qualifying: Option<ByDriver>,
    /// Each car's fuel by its index in the game (DISC§12.3); `None` in the
    /// list: a car not held to one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fuel: Option<Vec<Option<CarFuel>>>,
    /// The grid is the best of the round's qualifying sessions (DISC§9.2):
    /// the app shows each car's best of them all, not the session's alone.
    // Absent rather than `false`: an older app, or job, reads none.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub best_of_qualifying: bool,
}

/// One car's fuel for the race played (DISC§12.3), as the app holds it: a
/// whole amount (a 24 h, brought to its share played), or an amount by km
/// that the app brings to the race's distance, which it alone knows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CarFuel {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub litres: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_km: Option<f64>,
    /// Refuels at most by km of race: rounded to the nearest, at least one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refuels_per_km: Option<f64>,
}

impl CarFuel {
    /// The fuel of class `class` in a race of `event`: the 24 h allocation
    /// in a race of 24 h, at the share `played` of it (unknown: nothing
    /// held), else the one for 1000 km. `None`: nothing known to hold.
    pub fn of(ruleset: &Ruleset, class: Option<&str>, event: Option<&EventScale>, played: Option<f64>) -> Option<Self> {
        let f = ruleset.fuel.iter().find(|f| Some(f.class.as_str()) == class)?;
        if event.is_some_and(|e| e.race_minutes.is_some_and(|m| m >= 24 * 60)) {
            return Some(Self {
                litres: Some(f64::from(f.per_24h?) * played?),
                per_km: None,
                refuels_per_km: None,
            });
        }
        Some(Self {
            litres: None,
            per_km: Some(f64::from(f.per_1000_km?) / 1000.0),
            refuels_per_km: f.max_refuels_per_1000_km.map(|n| f64::from(n) / 1000.0),
        })
    }
}

/// Qualifying by driver (DISC§11.3), as the app applies it: which of the
/// round's qualifying sessions each of the game's sessions is — the driver
/// of that rank in each crew drives it — and how the player's AI teammate
/// qualifies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ByDriver {
    /// By the game's session index; `None`: not a qualifying.
    pub index_by_session: Vec<Option<usize>>,
    pub teammate: crate::crew::TeammateQualifying,
    /// By car, the driver of every qualifying: the one its class imposes
    /// (DISC§12.2), its own (0) outside qualifying by driver; -1: the driver
    /// of the rank.
    #[serde(default)]
    pub drivers: Vec<i32>,
}

impl Sanctions {
    /// The minutes of the regulation brought to a race `factor` times its
    /// length (DISC§6.1): the stop window and the driving times keep their
    /// share of the race. The stop minimum, a time in the pit lane, stays.
    pub fn fit(&mut self, factor: f64) {
        let scale = |ms: u64| (ms as f64 * factor).round() as u64;
        if let Some(stop) = self.mandatory_stop.as_mut() {
            stop.from_ms = scale(stop.from_ms);
            stop.to_ms = scale(stop.to_ms);
        }
        if let Some(d) = self.driving.as_mut() {
            for ms in [
                &mut d.max_stint_ms,
                &mut d.max_continuous_ms,
                &mut d.min_driver_ms,
                &mut d.max_driver_ms,
            ] {
                *ms = ms.map(scale);
            }
        }
    }

    /// How many drivers car `car` has.
    pub fn crew_size(&self, car: usize) -> usize {
        self.crews.get(car).map_or(1, |c| c.len().max(1))
    }
}

/// One driver of a crew, as the app relays them (DISC§6.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seat {
    /// Empty: the name the car starts the race with.
    pub name: String,
    /// `None`: the level the car starts the race with.
    #[serde(default)]
    pub ai_level: Option<u32>,
    #[serde(default)]
    pub human: bool,
}

/// The driving times of a crew (DISC§6.2), in milliseconds; `None`: no limit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Driving {
    /// Between two stops.
    pub max_stint_ms: Option<u64>,
    /// At the wheel without a break, stops without a driver change included.
    pub max_continuous_ms: Option<u64>,
    /// Each driver's in the race.
    pub min_driver_ms: Option<u64>,
    pub max_driver_ms: Option<u64>,
}

/// Over a driving time by this much or less: a drive-through; beyond, a
/// stop-and-go (DISC§6.2), here of `STINT_STOP_AND_GO_SECONDS`.
const STINT_GRACE_MS: u64 = 5 * 60_000;
const STINT_STOP_AND_GO_SECONDS: u32 = 10;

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
        jump_heavy_m: None,
        rolling_start: judged.rolling_start,
        stages: Vec::new(),
        safety_car: judged.safety_car.then_some(SafetyCar {
            pits_closed: p.safety_car_pits_closed.unwrap_or(false),
            lapped: p.safety_car_lapped.unwrap_or_default(),
            lapped_wait: p.safety_car_lapped_wait.unwrap_or(false),
        }),
        american: judged.american,
        stage_pits_closed_laps: p.stage_pits_closed_laps,
        stage_ends_at_caution_laps: p.stage_ends_at_caution_laps,
        pit_lane_speed: judged.pit_lane_speed,
        pit_lane_penalty: PitLanePenalty::default(),
        pit_lane_fine: None,
        black_flag: true,
        track_gain: judged.track_limits,
        track_gain_seconds: judged.track_limits.then_some(TRACK_GAIN_SECONDS),
        cut_stop_and_go: false,
        restart_disqualifies: false,
        yellow_flags: !judged.safety_car,
        modern: None,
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
                count: p.stop_count.unwrap_or(1).max(1),
                measure: p.stop_measure.unwrap_or_default(),
                min_ms_by_car: Vec::new(),
                sanctions: p.stop_sanctions.unwrap_or_default(),
                driver_change: p.stop_driver_change.unwrap_or(false),
                from_percent: p.stop_from_percent.filter(|_| p.stop_to_percent.is_some()),
                to_percent: p.stop_to_percent.filter(|_| p.stop_from_percent.is_some()),
                min_tyres: p.stop_min_tyres.unwrap_or(0),
            }
        }),
        driving: judged.driving_times.then(|| {
            let ms = |m: Option<u32>| m.map(|m| u64::from(m) * 60_000);
            Driving {
                max_stint_ms: ms(p.max_stint_minutes),
                max_continuous_ms: ms(p.max_continuous_minutes),
                min_driver_ms: ms(p.min_driver_minutes),
                max_driver_ms: ms(p.max_driver_minutes),
            }
        }),
        crews: Vec::new(),
        qualifying: None,
        fuel: None,
        best_of_qualifying: false,
    }
    .in_period(judged)
}

impl Sanctions {
    /// The season's period over today's sanctions (DISC§6.6); a value the
    /// user's ruleset sets stays theirs. Today's are kept in `modern`.
    fn in_period(mut self, judged: &Judged) -> Self {
        let Some(period) = judged.period else {
            return self;
        };
        let modern = Modern {
            jump_start: self.jump_start,
            track_limits: self.track_limits,
            pit_lane_speed: self.pit_lane_speed,
            track_gain_seconds: self.track_gain_seconds,
        };
        let p = &judged.params;
        if p.jump_start_drive_through.is_none() {
            self.jump_start = self.jump_start.and(period.jump_start.or(self.jump_start));
        }
        if !period.track_limits_counted && p.track_limit_warnings.is_none() && p.track_limit_seconds.is_none() {
            self.track_limits = None;
        }
        if let (Some(seconds), None) = (period.track_limits_seconds, p.track_limit_seconds) {
            self.track_limits = self.track_limits.map(|t| TrackLimits { seconds, ..t });
        }
        self.cut_stop_and_go = period.cut_stop_and_go;
        self.jump_heavy_m = period.jump_heavy_m.map(f64::from);
        self.restart_disqualifies = period.restart_disqualifies && self.safety_car.is_some();
        self.pit_lane_penalty = period.pit_lane.unwrap_or_default();
        self.pit_lane_fine = period.pit_lane_fine.filter(|_| self.pit_lane_speed);
        self.track_gain = judged.track_limits;
        self.track_gain_seconds = self
            .track_limits
            .map(|_| period.track_gain_seconds.unwrap_or(TRACK_GAIN_SECONDS));
        let differs = modern.jump_start != self.jump_start
            || modern.track_limits != self.track_limits
            || modern.track_gain_seconds != self.track_gain_seconds
            || self.pit_lane_penalty != PitLanePenalty::default()
            || self.pit_lane_fine.is_some()
            || self.cut_stop_and_go
            || self.restart_disqualifies;
        self.modern = differs.then_some(modern);
        self
    }

    /// The limit not arrived yet at this round, 1 the first (DISC§6.6):
    /// no limit in the period's sanctions; today's keep theirs.
    pub fn at_round(&mut self, judged: &Judged, round: usize) {
        let from = judged.period.and_then(|p| p.pit_lane_from_round);
        if from.is_some_and(|from| (round as u32) < from) && self.pit_lane_speed {
            if self.modern.is_none() {
                self.modern = Some(Modern {
                    jump_start: self.jump_start,
                    track_limits: self.track_limits,
                    pit_lane_speed: true,
                    track_gain_seconds: self.track_gain_seconds,
                });
            }
            self.pit_lane_speed = false;
            self.pit_lane_fine = None;
        }
    }

    /// The sanctions the player drove under: today's when they chose them.
    pub fn chosen(&self, modern: bool) -> Self {
        let Some(m) = self.modern.filter(|_| modern) else {
            return self.clone();
        };
        Self {
            jump_start: m.jump_start,
            jump_heavy_m: None,
            track_limits: m.track_limits,
            pit_lane_speed: m.pit_lane_speed,
            pit_lane_penalty: PitLanePenalty::default(),
            pit_lane_fine: None,
            track_gain_seconds: m.track_gain_seconds,
            cut_stop_and_go: false,
            restart_disqualifies: false,
            modern: None,
            ..self.clone()
        }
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
    /// A penalty left unserved: the car disqualified in the race (DISC§6.6).
    BlackFlag {
        rule: Rule,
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

/// The time a graduated jump start costs (DISC§6.6), by the lead taken;
/// none from `heavy_m`, where the app called a drive-through.
fn jump_start_seconds(distance_m: f64, heavy_m: f64) -> Option<u32> {
    if distance_m < 2.0 {
        Some(5)
    } else if distance_m < heavy_m {
        Some(10)
    } else {
        None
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
        stops: Vec<StopMade>,
        stop_and_go_served: u32,
        /// The stop-and-goes called for a rule other than the mandatory stop.
        stop_and_go_called: Vec<(u32, Rule)>,
        over_kmh: Vec<f64>,
        black_flag: Option<Rule>,
        places_kept: u32,
        /// The stints, in order: driver and length.
        stints: Vec<(usize, u64)>,
    }
    let closed: BTreeSet<usize> = events
        .iter()
        .filter(|e| e.fact == Fact::StopWindowClosed)
        .map(|e| e.session)
        .collect();
    let modern: BTreeSet<usize> = events
        .iter()
        .filter(|e| e.fact == Fact::Penalties { modern: true })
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
                lane_ms,
                serving: false,
                driver_changed,
                distance_permille,
                tyres_changed,
            } => {
                let rule = sanctions.mandatory_stop.as_ref();
                let change_needed = rule.is_some_and(|r| r.driver_change) && sanctions.crew_size(e.car) > 1;
                // Tyres not counted are given the benefit of the doubt.
                let tyres_short = rule.is_some_and(|r| tyres_changed.is_some_and(|n| n < r.min_tyres));
                if (*driver_changed || !change_needed) && !tyres_short {
                    t.stops.push(StopMade {
                        from_ms: *from_start_ms,
                        stationary_ms: *stationary_ms,
                        lane_ms: *lane_ms,
                        distance_permille: *distance_permille,
                    });
                }
            }
            Fact::StopAndGoServed => t.stop_and_go_served += 1,
            Fact::StopAndGo {
                seconds,
                rule: Some(rule),
            } => t.stop_and_go_called.push((*seconds, *rule)),
            Fact::Speeding { over_kmh } => t.over_kmh.push(*over_kmh),
            Fact::BlackFlag { rule } => t.black_flag = t.black_flag.or(Some(*rule)),
            Fact::PlaceKept => t.places_kept += 1,
            Fact::Stint { driver, ms } => t.stints.push((*driver, *ms)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for ((car, game_session), t) in tally {
        let session = sessions[game_session].1;
        let chosen = sanctions.chosen(modern.contains(&game_session));
        let sanctions = &chosen;
        // Out of the race at the black flag: no time to add to it.
        if let Some(rule) = t.black_flag {
            out.push(Verdict {
                car,
                session,
                kind: PenaltyKind::Disqualified,
                rule,
            });
            continue;
        }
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
        match (sanctions.jump_start, t.jump) {
            (Some(JumpStart::Graduated), Some(d)) => {
                if let Some(seconds) = jump_start_seconds(d, sanctions.jump_heavy_m.unwrap_or(JUMP_HEAVY_M)) {
                    verdict(PenaltyKind::TimeAdded { seconds }, Rule::JumpStart)
                }
            }
            (Some(JumpStart::MinuteAdded), Some(_)) => verdict(
                PenaltyKind::TimeAdded {
                    seconds: MINUTE_ADDED_SECONDS,
                },
                Rule::JumpStart,
            ),
            _ => {}
        }
        // A place kept costs its own time where excursions are counted, else
        // the period's sanction, the jump start's: called in the race, but for
        // the minute, added here.
        let kept = match sanctions.track_gain_seconds {
            Some(seconds) => Some(seconds),
            None if sanctions.jump_start == Some(JumpStart::MinuteAdded) => Some(MINUTE_ADDED_SECONDS),
            None => None,
        };
        if let Some(seconds) = kept.filter(|_| sanctions.track_gain) {
            for _ in 0..t.places_kept {
                verdict(PenaltyKind::TimeAdded { seconds }, Rule::TrackLimits);
            }
        }
        // The 2025 scale's lightest step; the heavier ones were called.
        if sanctions.pit_lane_speed && sanctions.pit_lane_penalty == PitLanePenalty::Graduated {
            let light = t
                .over_kmh
                .iter()
                .filter(|&&o| o > 0.0 && o < GRADUATED_DRIVE_THROUGH_KMH);
            for _ in light {
                verdict(
                    PenaltyKind::TimeAdded {
                        seconds: GRADUATED_PIT_LANE_SECONDS,
                    },
                    Rule::PitLaneSpeed,
                );
            }
        }
        // A penalty unserved three laps after its call is the black flag
        // (above): one left at the finish fell too late to be served. It
        // becomes time: a drive-through's 20 s, a stop-and-go's 20 s plus its
        // length (DISC§6.6; sourced for the Grand Prix from 2014 only).
        // shortcut: a stop-and-go served is counted against the ones called
        // for a rule first, then the mandatory stop's; split by call order if
        // a race ever owes both.
        let served_for_rules = (t.stop_and_go_served as usize).min(t.stop_and_go_called.len());
        for (seconds, rule) in t.stop_and_go_called.iter().skip(served_for_rules) {
            verdict(
                PenaltyKind::TimeAdded {
                    seconds: DRIVE_THROUGH_SECONDS + seconds,
                },
                *rule,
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
        if let Some(rule) = sanctions.mandatory_stop.as_ref().filter(|_| t.started) {
            let judged = judge_stops(rule, rule.min_of(car), &t.stops, closed.contains(&game_session));
            for kind in judged.penalties {
                verdict(kind, Rule::MandatoryStop);
            }
            // A stop-and-go not served by the finish: a drive-through's time
            // plus its length (DISC§6.1), the last ones called first unserved.
            let served = t.stop_and_go_served as usize - served_for_rules;
            for seconds in judged.stop_and_go.iter().skip(served) {
                verdict(
                    PenaltyKind::TimeAdded {
                        seconds: DRIVE_THROUGH_SECONDS + seconds,
                    },
                    Rule::MandatoryStop,
                );
            }
        }
        if let Some(rule) = sanctions.driving.filter(|_| t.started) {
            for kind in judge_driving(&rule, sanctions.crew_size(car), &t.stints) {
                verdict(kind, Rule::DrivingTimes);
            }
        }
    }
    out
}

/// The sanctions of one crew's driving times (DISC§6.2), from its stints in
/// order. Over a limit, one sanction each time: a drive-through's time up to
/// five minutes over, a stop-and-go's beyond, as the real regulations call
/// them in the race; a driver short of the minimum, the time missing. A car
/// driven alone has no driving times.
pub fn judge_driving(rule: &Driving, crew_size: usize, stints: &[(usize, u64)]) -> Vec<PenaltyKind> {
    let mut out = Vec::new();
    if crew_size < 2 {
        return out;
    }
    let over = |limit: Option<u64>, ms: u64, out: &mut Vec<PenaltyKind>| {
        let Some(limit) = limit.filter(|l| ms > *l) else {
            return;
        };
        let seconds = if ms - limit <= STINT_GRACE_MS {
            DRIVE_THROUGH_SECONDS
        } else {
            DRIVE_THROUGH_SECONDS + STINT_STOP_AND_GO_SECONDS
        };
        out.push(PenaltyKind::TimeAdded { seconds });
    };
    let mut totals = vec![0u64; crew_size];
    // A run at the wheel: consecutive stints of one driver.
    let mut run: Option<(usize, u64)> = None;
    for &(driver, ms) in stints {
        over(rule.max_stint_ms, ms, &mut out);
        if let Some(total) = totals.get_mut(driver) {
            *total += ms;
        }
        run = match run {
            Some((d, total)) if d == driver => Some((d, total + ms)),
            Some((_, total)) => {
                over(rule.max_continuous_ms, total, &mut out);
                Some((driver, ms))
            }
            None => Some((driver, ms)),
        };
    }
    if let Some((_, total)) = run {
        over(rule.max_continuous_ms, total, &mut out);
    }
    for total in &totals {
        over(rule.max_driver_ms, *total, &mut out);
    }
    if let Some(min) = rule.min_driver_ms {
        for total in totals.iter().filter(|t| **t < min) {
            out.push(PenaltyKind::TimeAdded {
                seconds: (min - total).div_ceil(1000) as u32,
            });
        }
    }
    out
}

/// One stop a car made, as the app noted it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StopMade {
    pub from_ms: u64,
    pub stationary_ms: u64,
    pub lane_ms: u64,
    pub distance_permille: Option<u32>,
}

/// What one car's race owes under the mandatory stop.
#[derive(Debug, Default, PartialEq)]
pub struct JudgedStops {
    /// Time added, or a disqualification, on the way back.
    pub penalties: Vec<PenaltyKind>,
    /// The stop-and-go called, by length in seconds, in the order the app
    /// calls them (`pitbox_referee.lua` holds the same order).
    pub stop_and_go: Vec<u32>,
}

/// The sanctions of one car's race under the mandatory stop (DISC§6.1). The
/// stops that count are the first `count` begun in the window, then, short
/// of that, the earliest others, judged in that order. A stop missing once
/// the window has closed disqualifies, once.
pub fn judge_stops(rule: &MandatoryStop, min_ms: u64, stops: &[StopMade], window_closed: bool) -> JudgedStops {
    let inside = |s: &StopMade| rule.holds(s);
    let count = rule.count as usize;
    let mut counted: Vec<&StopMade> = stops.iter().filter(|s| inside(s)).take(count).collect();
    let missing = count - counted.len();
    counted.extend(stops.iter().filter(|s| !inside(s)).take(missing));
    let mut out = JudgedStops::default();
    if counted.len() < count && window_closed {
        out.penalties.push(PenaltyKind::Disqualified);
    }
    let mut joker = true;
    for s in counted {
        if !inside(s) {
            apply(rule.sanctions.outside, 0, &mut out);
        }
        let measured = match rule.measure {
            StopMeasure::Stationary => s.stationary_ms,
            StopMeasure::PitLane => s.lane_ms,
        };
        let short = min_ms.saturating_sub(measured);
        if short == 0 {
            continue;
        }
        let sanction = if short <= STOP_TOLERANCE_MS && joker {
            joker = false;
            rule.sanctions.short_within_second
        } else {
            rule.sanctions.short
        };
        apply(sanction, short, &mut out);
    }
    out
}

/// A sanction of the mandatory stop, `short_ms` missing at the stop.
fn apply(sanction: StopSanction, short_ms: u64, out: &mut JudgedStops) {
    let missing = short_ms.div_ceil(1000) as u32;
    match sanction {
        StopSanction::None => {}
        StopSanction::Seconds { seconds } => out.penalties.push(PenaltyKind::TimeAdded { seconds }),
        StopSanction::SecondsPlusMissing { seconds } => out.penalties.push(PenaltyKind::TimeAdded {
            seconds: seconds + missing,
        }),
        StopSanction::StopAndGo { seconds } => out.stop_and_go.push(seconds),
        StopSanction::StopAndGoOfMissing if missing > 0 => out.stop_and_go.push(missing),
        StopSanction::StopAndGoOfMissing => {}
    }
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

    /// DISC§12.3: the 24 h allocation at the share of it played, else the
    /// one for 1000 km by km, with its refuels; a class without one, or a
    /// 24 h of unknown length, holds nothing.
    #[test]
    fn a_car_is_held_to_its_class_allocation() {
        let y = |year| crate::ruleset::builtin_by_id(&format!("builtin-group-c-{year}")).unwrap();
        let s1983 = y(1983);
        let km = CarFuel::of(&s1983, Some("c1"), None, None).expect("the 1000 km allocation");
        assert_eq!(
            (km.litres, km.per_km, km.refuels_per_km),
            (None, Some(0.6), Some(0.005))
        );
        let le_mans = s1983.event(Some("24h"));
        let quarter = CarFuel::of(&s1983, Some("c2"), le_mans, Some(0.25));
        assert_eq!(quarter, None, "no C2 allocation for the 24 h in 1983");
        let c1 = CarFuel::of(&s1983, Some("c1"), le_mans, Some(0.25)).unwrap();
        assert_eq!(c1.litres, Some(650.0), "2600 L, a quarter of it");
        assert_eq!(CarFuel::of(&s1983, Some("c1"), le_mans, None), None, "length unknown");
        assert_eq!(
            CarFuel::of(&y(1986), Some("c1"), None, None),
            None,
            "1986: the 24 h only"
        );
        assert_eq!(CarFuel::of(&s1983, None, None, None), None, "no class");
    }

    fn all() -> Sanctions {
        sanctions(
            &Judged {
                track_limits: true,
                jump_start: true,
                rolling_start: false,
                refuelling_banned: true,
                tyre_change_banned: true,
                two_dry_compounds: true,
                drs_one_second: true,
                pit_lane_speed: true,
                american: false,
                mandatory_stop: false,
                params: Default::default(),
                driving_times: false,
                fuel_allocation: false,
                safety_car: false,
                period: None,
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
            Sanctions {
                black_flag: true,
                yellow_flags: true,
                ..Sanctions::default()
            },
            "nothing judged but the flags every race has"
        );
    }

    /// DISC§6.6: every discipline shows the black flag for a penalty left
    /// unserved, and the yellow flags where it has no safety car, under the
    /// period's sanctions and today's alike.
    #[test]
    fn the_black_and_yellow_flags_are_every_disciplines() {
        for r in crate::discipline::rulesets() {
            let s = sanctions(&r.judged, r.season);
            for (s, which) in [(s.clone(), "period"), (s.chosen(true), "today's")] {
                assert!(s.black_flag, "{}: the black flag ({which})", r.id);
                assert_eq!(
                    s.yellow_flags,
                    s.safety_car.is_none(),
                    "{}: the yellow flags, for want of a safety car ({which})",
                    r.id
                );
            }
        }
    }

    /// DISC§6.6: a jump start beyond `JUMP_HEAVY_M` under the graduated scale
    /// is a drive-through the app called, no time added on the way back.
    #[test]
    fn a_long_graduated_jump_start_adds_no_time() {
        let s = Sanctions {
            jump_start: Some(JumpStart::Graduated),
            ..Sanctions::default()
        };
        let jump = [at(1, 2, Fact::JumpStart { distance_m: 8.0 })];
        let v = judge(&s, &WEEKEND, &jump);
        assert!(v.is_empty(), "the drive-through called instead: {v:?}");
        let further = Sanctions {
            jump_heavy_m: Some(10.0),
            ..s
        };
        assert_eq!(
            judge(&further, &WEEKEND, &jump)[0].kind,
            PenaltyKind::TimeAdded { seconds: 10 },
            "the line the data sets"
        );
        let gp = gp(2005);
        assert_eq!(gp.jump_heavy_m, Some(5.0), "the Grand Prix's line, from its data");
        assert_eq!(gp.chosen(true).jump_heavy_m, None, "today's: the default");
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
    /// DISC§6.1: a window in percent of the distance judges a stop by the
    /// car's laps over the race's; a stop that changes fewer tyres than the
    /// rule asks does not count, one whose tyres were not counted does.
    #[test]
    fn a_window_by_distance_and_the_tyres_changed() {
        let judged = Judged {
            mandatory_stop: true,
            params: crate::ruleset::JudgedParams {
                stop_from_percent: Some(15),
                stop_to_percent: Some(70),
                stop_min_tyres: Some(2),
                stop_min_seconds: Some(0),
                ..crate::ruleset::JudgedParams::default()
            },
            ..Judged::default()
        };
        let s = sanctions(&judged, None);
        let rule = s.mandatory_stop.clone().expect("judged");
        let at = |d| StopMade {
            from_ms: 0,
            stationary_ms: 0,
            lane_ms: 0,
            distance_permille: d,
        };
        assert!(rule.holds(&at(Some(150))), "15 % opens it");
        assert!(!rule.holds(&at(Some(149))), "before 15 %");
        assert!(!rule.holds(&at(Some(700))), "70 % has closed it");
        assert!(!rule.holds(&at(None)), "no distance noted: outside");
        let event = |car, fact| Event {
            car,
            lap: 3,
            session: 0,
            time_ms: 0,
            fact,
        };
        let stop = |tyres| Fact::Stop {
            from_start_ms: 0,
            stationary_ms: 20_000,
            lane_ms: 0,
            serving: false,
            driver_changed: false,
            distance_permille: Some(400),
            tyres_changed: tyres,
        };
        let mut events = Vec::new();
        for (car, tyres) in [(0, Some(1)), (1, Some(2)), (2, None)] {
            events.push(event(car, Fact::RaceStart { compound: 0 }));
            events.push(event(car, stop(tyres)));
        }
        events.push(event(0, Fact::StopWindowClosed));
        let verdicts = judge(&s, &[(SessionKind::Race, 0)], &events);
        assert_eq!(
            verdicts.iter().map(|v| (v.car, v.kind)).collect::<Vec<_>>(),
            [(0, PenaltyKind::Disqualified)],
            "one tyre is no mandatory stop; two, or tyres not counted, are"
        );
    }

    #[test]
    fn the_mandatory_stop_is_judged_by_its_window_and_length() {
        let s = sanctions(
            &Judged {
                mandatory_stop: true,
                ..Judged::default()
            },
            None,
        );
        let rule = s.mandatory_stop.clone().expect("judged");
        assert_eq!((rule.from_ms, rule.to_ms, rule.min_ms), (1_200_000, 1_800_000, 60_000));
        let started = |car| at(car, 2, Fact::RaceStart { compound: 1 });
        let stop = |car, minute: u64, seconds: u64| {
            at(
                car,
                2,
                Fact::Stop {
                    from_start_ms: minute * 60_000,
                    stationary_ms: seconds * 1000,
                    lane_ms: 0,
                    serving: false,
                    driver_changed: false,
                    distance_permille: None,
                    tyres_changed: None,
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

    /// DISC§6.1, the GT's rules: measured through the pit lane, a minimum
    /// for some cars only, the first second missing forgiven once, ten
    /// seconds plus the time missing beyond; a stop begun outside the window
    /// calls a stop-and-go, which costs a drive-through's time plus its length
    /// only when not served; a stop-and-go of the time missing.
    #[test]
    fn the_shared_mandatory_stop_takes_the_rulesets_sanctions() {
        let mut s = sanctions(
            &Judged {
                mandatory_stop: true,
                params: crate::ruleset::JudgedParams {
                    stop_from_minute: Some(25),
                    stop_to_minute: Some(35),
                    stop_min_seconds: Some(80),
                    stop_measure: Some(StopMeasure::PitLane),
                    stop_sanctions: Some(StopSanctions {
                        outside: StopSanction::StopAndGo { seconds: 0 },
                        short_within_second: StopSanction::None,
                        short: StopSanction::SecondsPlusMissing { seconds: 10 },
                    }),
                    ..Default::default()
                },
                ..Judged::default()
            },
            None,
        );
        let bronze = Some("bronze");
        s.mandatory_stop
            .as_mut()
            .expect("judged")
            .only_for("bronze", &[None, bronze, bronze, Some("pro"), None]);
        let rule = s.mandatory_stop.clone().expect("judged");
        let started = |car| at(car, 2, Fact::RaceStart { compound: 1 });
        let stop = |car, minute: u64, lane_s: f64| {
            at(
                car,
                2,
                Fact::Stop {
                    from_start_ms: minute * 60_000,
                    stationary_ms: 30_000,
                    lane_ms: (lane_s * 1000.0) as u64,
                    serving: false,
                    driver_changed: false,
                    distance_permille: None,
                    tyres_changed: None,
                },
            )
        };
        let mut events: Vec<Event> = (0..5).map(started).collect();
        events.extend([
            stop(0, 26, 40.0),
            stop(1, 26, 79.5),
            stop(2, 26, 70.0),
            stop(3, 20, 40.0),
            at(3, 2, Fact::StopAndGoServed),
            stop(4, 20, 40.0),
            at(0, 2, Fact::StopWindowClosed),
        ]);
        let v = judge(&s, &WEEKEND, &events);
        let of = |car| v.iter().filter(|x| x.car == car).map(|x| x.kind).collect::<Vec<_>>();
        assert!(of(0).is_empty(), "no minimum for this car");
        assert!(of(1).is_empty(), "half a second short, forgiven once");
        assert_eq!(
            of(2),
            [PenaltyKind::TimeAdded { seconds: 20 }],
            "10 s plus the 10 s missing"
        );
        assert!(of(3).is_empty(), "outside the window, the stop-and-go served");
        assert_eq!(
            of(4),
            [PenaltyKind::TimeAdded { seconds: 20 }],
            "not served: a drive-through's time"
        );

        let missing = MandatoryStop {
            sanctions: StopSanctions {
                outside: StopSanction::StopAndGoOfMissing,
                short_within_second: StopSanction::StopAndGoOfMissing,
                short: StopSanction::StopAndGoOfMissing,
            },
            count: 2,
            ..rule.clone()
        };
        let made = [StopMade {
            from_ms: 26 * 60_000,
            stationary_ms: 0,
            lane_ms: 50_000,
            distance_permille: None,
        }];
        let judged = judge_stops(&missing, 80_000, &made, true);
        assert_eq!(judged.stop_and_go, [30], "a stop-and-go of the 30 s missing");
        assert_eq!(
            judged.penalties,
            [PenaltyKind::Disqualified],
            "the second stop never made"
        );
    }

    /// DISC§6.2: a crew's driving times — a stint or a run at the wheel
    /// over its limit costs a drive-through's time up to five minutes over,
    /// a stop-and-go's beyond; a driver short of the minimum, the time
    /// missing. A driver alone is held to none.
    #[test]
    fn a_crews_driving_times_are_judged_on_the_way_back() {
        let min = 60_000;
        let rule = Driving {
            max_stint_ms: Some(65 * min),
            max_continuous_ms: Some(100 * min),
            min_driver_ms: Some(30 * min),
            max_driver_ms: Some(150 * min),
        };
        let fine = [(0, 60 * min), (1, 60 * min), (2, 60 * min)];
        assert!(judge_driving(&rule, 3, &fine).is_empty(), "every limit kept");
        assert!(judge_driving(&rule, 1, &[(0, 300 * min)]).is_empty(), "alone, no limit");

        let long_stint = [(0, 68 * min), (1, 60 * min), (2, 60 * min)];
        assert_eq!(
            judge_driving(&rule, 3, &long_stint),
            [PenaltyKind::TimeAdded { seconds: 20 }]
        );
        let longer = [(0, 75 * min), (1, 60 * min), (2, 60 * min)];
        assert_eq!(
            judge_driving(&rule, 3, &longer),
            [PenaltyKind::TimeAdded { seconds: 30 }]
        );

        // Two stints of one driver without a change: one run of 120 min.
        let run = [(0, 60 * min), (0, 60 * min), (1, 40 * min), (2, 40 * min)];
        assert_eq!(judge_driving(&rule, 3, &run), [PenaltyKind::TimeAdded { seconds: 30 }]);

        let short = [(0, 64 * min), (1, 64 * min), (0, 40 * min), (2, 29 * min)];
        assert_eq!(
            judge_driving(&rule, 3, &short),
            [PenaltyKind::TimeAdded { seconds: 60 }],
            "a minute short of the minimum"
        );
    }

    /// DISC§6.1: with a driver change, a crew's stop where the same driver
    /// goes on is not its mandatory stop; a driver alone makes it anyway.
    #[test]
    fn a_crew_changes_driver_at_its_mandatory_stop() {
        let mut s = sanctions(
            &Judged {
                mandatory_stop: true,
                params: crate::ruleset::JudgedParams {
                    stop_driver_change: Some(true),
                    ..Default::default()
                },
                ..Judged::default()
            },
            None,
        );
        let seat = |name: &str| Seat {
            name: name.into(),
            ai_level: None,
            human: false,
        };
        s.crews = vec![vec![seat("a"), seat("b")], vec![seat("c")], vec![seat("d"), seat("e")]];
        let stop = |car, changed| {
            at(
                car,
                2,
                Fact::Stop {
                    from_start_ms: 25 * 60_000,
                    stationary_ms: 70_000,
                    lane_ms: 0,
                    serving: false,
                    driver_changed: changed,
                    distance_permille: None,
                    tyres_changed: None,
                },
            )
        };
        let mut events: Vec<Event> = (0..3).map(|c| at(c, 2, Fact::RaceStart { compound: 1 })).collect();
        events.extend([
            stop(0, false),
            stop(1, false),
            stop(2, true),
            at(0, 2, Fact::StopWindowClosed),
        ]);
        let v = judge(&s, &WEEKEND, &events);
        let of = |car| v.iter().filter(|x| x.car == car).map(|x| x.kind).collect::<Vec<_>>();
        assert_eq!(
            of(0),
            [PenaltyKind::Disqualified],
            "no driver change, no mandatory stop"
        );
        assert!(of(1).is_empty(), "a driver alone");
        assert!(of(2).is_empty(), "changed driver");
    }

    /// A job and a stop written before DISC§6.1 read back as the cup's rule:
    /// one stop, measured at the stop, the cup's sanctions.
    #[test]
    fn an_older_mandatory_stop_reads_as_the_cups() {
        let stop: MandatoryStop =
            serde_json::from_str(r#"{"from_ms":1200000,"to_ms":1800000,"min_ms":60000}"#).expect("older job");
        assert_eq!(stop.count, 1);
        assert_eq!(stop.measure, StopMeasure::Stationary);
        assert_eq!(stop.sanctions, StopSanctions::default());
        assert_eq!(stop.min_of(3), 60_000, "the same minimum for every car");
        let e: Event =
            serde_json::from_str(r#"{"car":0,"kind":"stop","from_start_ms":5,"stationary_ms":7}"#).expect("older stop");
        assert_eq!(
            e.fact,
            Fact::Stop {
                from_start_ms: 5,
                stationary_ms: 7,
                lane_ms: 0,
                serving: false,
                driver_changed: false,
                distance_permille: None,
                tyres_changed: None,
            }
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
            {"kind":"pit_stop","car":1,"fuel_before":10.5,"fuel_after":10.5,"compound_before":1,"compound_after":2,"reverted":false},
            {"kind":"one_lap","car":0,"lap":2,"session":0,"time_ms":200000,"ms":90500,"valid":true},
            {"kind":"cut","car":0,"lap":4,"session":1,"time_ms":-1.7976931348623e+308}]"#;
        let events: Vec<Event> = serde_json::from_str(raw).unwrap();
        assert_eq!(events[0].fact, Fact::OffTrack { length_ms: 500 });
        assert_eq!(
            events[7].time_ms, 0,
            "a clock between two sessions reads as zero, the journal kept"
        );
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
        assert_eq!(
            events[6].fact,
            Fact::OneLap {
                ms: 90_500,
                valid: true
            }
        );
    }

    /// The Grand Prix of a season, its sanctions as its period gave them.
    fn gp(year: u16) -> Sanctions {
        let r = crate::ruleset::builtin_by_id(&format!("builtin-gp-{year}")).expect("a shipped season");
        sanctions(&r.judged, r.season)
    }

    /// DISC§6.6: each period of the Grand Prix sanctions its own way, and
    /// today's sanctions stay at hand for the player who prefers them.
    #[test]
    fn each_grand_prix_period_sanctions_its_own_way() {
        let s = gp(1975);
        assert_eq!(s.jump_start, Some(JumpStart::MinuteAdded), "1975: a minute added");
        assert!(s.track_limits.is_none(), "1975: no excursion counted");
        assert!(
            !s.pit_lane_speed && s.pit_lane_fine.is_none(),
            "1975: no pit lane limit"
        );
        assert!(
            s.black_flag && s.yellow_flags,
            "1975: black flag, yellow flags for want of a safety car"
        );
        let m = s.modern.expect("today's kept");
        assert_eq!(m.jump_start, Some(JumpStart::DriveThrough), "today's: a drive-through");
        assert!(m.track_limits.is_some(), "today's: excursions counted");

        let s = gp(1998);
        assert_eq!(s.jump_start, Some(JumpStart::StopAndGo), "1998: a stop-and-go");
        assert_eq!(
            s.pit_lane_penalty,
            PitLanePenalty::StopAndGo,
            "1998: a stop-and-go in the pit lane"
        );
        assert_eq!(
            s.pit_lane_fine,
            Some(Fine::default()),
            "1998: a fine of no known amount"
        );
        assert!(!s.yellow_flags, "1998 has its safety car");

        let s = gp(2005);
        assert_eq!(
            s.jump_start,
            Some(JumpStart::DriveThroughOrStopAndGo),
            "2005: by the lead"
        );
        assert_eq!(s.pit_lane_penalty, PitLanePenalty::DriveThrough);

        let s = gp(2015);
        assert_eq!(s.pit_lane_penalty, PitLanePenalty::Graduated, "2015: by the excess");
        let fine = Fine {
            per_kmh: Some(100),
            max: Some(1000),
        };
        assert_eq!(s.pit_lane_fine, Some(fine), "2015: the sourced fine");
        assert!(s.track_limits.is_none(), "2015: not counted yet");
        assert!(gp(2016).track_limits.is_some(), "2016: counted");
        assert_eq!(
            gp(2024).jump_start,
            Some(JumpStart::Graduated),
            "2024: 5 s, 10 s or a drive-through by the lead"
        );
    }

    /// DISC§6.6: in 1994 the pit lane limit arrives at Monaco, the fourth
    /// round; today's sanctions judge it all season.
    #[test]
    fn the_1994_pit_lane_limit_arrives_at_monaco() {
        let r = crate::ruleset::builtin_by_id("builtin-gp-1994").expect("1994");
        let at = |round| {
            let mut s = sanctions(&r.judged, r.season);
            s.at_round(&r.judged, round);
            s
        };
        let imola = at(3);
        assert!(
            !imola.pit_lane_speed && imola.pit_lane_fine.is_none(),
            "no limit before Monaco"
        );
        assert!(imola.chosen(true).pit_lane_speed, "today's judge it");
        assert!(at(4).pit_lane_speed, "Monaco: the limit");
    }

    /// DISC§6.6: the Touring seasons sanction as their real races did, a
    /// rule known from one season holding from it on; a value not known is
    /// marked unsourced, value by value.
    #[test]
    fn touring_seasons_sanction_as_their_races_did() {
        let of = |id: &str| {
            let r = crate::ruleset::builtin_by_id(id).unwrap_or_else(|| panic!("{id} shipped"));
            let unsourced = r.judged.period.map(|p| p.unsourced).unwrap_or_default();
            (sanctions(&r.judged, r.season), unsourced)
        };
        let (s, u) = of("builtin-touring-1998");
        assert!(
            !u.has(Cell::JumpStart) && !u.has(Cell::PitLane) && u.has(Cell::TrackLimits),
            "1998: from its races, but the warnings"
        );
        assert_eq!(
            s.jump_start,
            Some(JumpStart::StopAndGo),
            "1998: a stop-and-go at the jump"
        );
        assert_eq!(
            s.pit_lane_penalty,
            PitLanePenalty::StopAndGo,
            "1998: a stop-and-go in the pit lane"
        );
        assert_eq!(
            s.track_limits.map(|t| (t.warnings, t.seconds)),
            Some((3, 30)),
            "1998: 30 s an excursion"
        );
        assert!(s.safety_car.is_some() && !s.yellow_flags, "1998: the safety car");
        let (s, u) = of("builtin-touring-1995");
        assert!(
            s.safety_car.is_none() && s.yellow_flags && u.has(Cell::Neutralised),
            "1995: no safety car known, the yellow flags, unsourced"
        );
        assert!(!u.has(Cell::JumpStart), "the jump start's stop-and-go: Rouse, 1994");
        assert_eq!(
            s.pit_lane_penalty,
            PitLanePenalty::StopAndGo,
            "1995: 1998's stop-and-go in the pit lane"
        );
        assert!(u.has(Cell::PitLane), "unsourced");
        assert_eq!(s.track_limits.map(|t| t.seconds), Some(5), "1995: today's 5 s");
        let (s, u) = of("builtin-german-touring-1988");
        assert_eq!(s.jump_start, Some(JumpStart::MinuteAdded), "German 1988: the minute");
        assert!(s.safety_car.is_none() && s.yellow_flags, "German 1988: yellow flags");
        assert_eq!(
            Vec::<Cell>::from(u),
            vec![
                Cell::PitLane,
                Cell::PitLaneFine,
                Cell::TrackLimits,
                Cell::Neutralised,
                Cell::LatePenalty
            ],
            "German 1984-1990: only the minute sourced"
        );
        let (s, u) = of("builtin-german-touring-1992");
        assert!(
            u.has(Cell::JumpStart) && s.jump_start == Some(JumpStart::MinuteAdded),
            "1992: the minute kept, not sourced"
        );
        assert!(
            s.safety_car.is_some() && s.restart_disqualifies,
            "from 1991: the restart disqualifies"
        );
        let (s, _) = of("builtin-german-touring-1994");
        assert_eq!(s.jump_start, Some(JumpStart::StopAndGo), "German 1994: a stop-and-go");
        assert!(!s.cut_stop_and_go, "1994: cuts not judged yet");
        assert!(
            of("builtin-german-touring-1995").0.cut_stop_and_go,
            "from 1995: a cut is a stop-and-go"
        );
        let today = of("builtin-german-touring-1995").0.chosen(true);
        assert!(
            !today.cut_stop_and_go && !today.restart_disqualifies,
            "today's: neither"
        );
    }

    /// A value the user's ruleset sets wins over the period's.
    #[test]
    fn a_users_value_wins_over_the_period() {
        let r = crate::ruleset::builtin_by_id("builtin-gp-1998").expect("1998");
        let mut judged = r.judged.clone();
        judged.params.jump_start_drive_through = Some(true);
        judged.params.track_limit_warnings = Some(5);
        let s = sanctions(&judged, r.season);
        assert_eq!(s.jump_start, Some(JumpStart::DriveThrough), "the user's drive-through");
        assert_eq!(s.track_limits.map(|t| t.warnings), Some(5), "the user's warnings");
    }

    /// DISC§6.6, on the way back: a minute for a jump start before 1991, a
    /// stop-and-go unserved becomes time, the black flag disqualifies alone,
    /// the light pit-lane excess costs 5 s; « modern » judges by today's.
    #[test]
    fn period_sanctions_are_judged_on_the_way_back() {
        let jump = |car| at(car, 2, Fact::JumpStart { distance_m: 3.0 });
        let v = judge(&gp(1975), &WEEKEND, &[jump(0)]);
        let minute = PenaltyKind::TimeAdded { seconds: 60 };
        assert_eq!(
            v.iter().map(|v| &v.kind).collect::<Vec<_>>(),
            [&minute],
            "a minute: {v:?}"
        );

        let modern = [at(0, 2, Fact::Penalties { modern: true }), jump(0)];
        assert!(
            judge(&gp(1975), &WEEKEND, &modern).is_empty(),
            "today's: the drive-through was called in the race"
        );

        let called = Fact::StopAndGo {
            seconds: 10,
            rule: Some(Rule::JumpStart),
        };
        let v = judge(&gp(1998), &WEEKEND, &[at(0, 2, called.clone())]);
        assert_eq!(
            v[0].kind,
            PenaltyKind::TimeAdded {
                seconds: DRIVE_THROUGH_SECONDS + 10
            },
            "unserved: {v:?}"
        );
        assert_eq!(v[0].rule, Rule::JumpStart);
        let served = [at(0, 2, called.clone()), at(0, 2, Fact::StopAndGoServed)];
        assert!(judge(&gp(1998), &WEEKEND, &served).is_empty(), "served");

        let flagged = [at(0, 2, called), at(0, 2, Fact::BlackFlag { rule: Rule::JumpStart })];
        let v = judge(&gp(1998), &WEEKEND, &flagged);
        assert_eq!(v.len(), 1, "the black flag alone: {v:?}");
        assert_eq!(v[0].kind, PenaltyKind::Disqualified);

        let light = [
            at(0, 2, Fact::Speeding { over_kmh: 4.0 }),
            at(1, 2, Fact::Speeding { over_kmh: 9.0 }),
        ];
        let v = judge(&gp(2024), &WEEKEND, &light);
        assert_eq!(v.len(), 1, "only the light excess is time: {v:?}");
        assert_eq!((v[0].car, v[0].kind), (0, PenaltyKind::TimeAdded { seconds: 5 }));
    }

    /// DISC§6.6: a place gained off the track is to give back; kept, it
    /// costs the period's sanction before 2016 — a minute before 1991, on the
    /// way back —, then 5 s, and 10 s from 2024, beside the excursions.
    #[test]
    fn a_place_kept_off_the_track_costs_the_periods_sanction() {
        assert!(gp(1975).track_gain && gp(2010).track_gain, "before 2016");
        assert_eq!(gp(2010).track_gain_seconds, None, "before 2016: the jump start's");
        assert!(
            gp(2016).track_gain && gp(2016).track_limits.is_some(),
            "2016: beside the count"
        );
        assert_eq!(gp(2016).track_gain_seconds, Some(5), "2016-2023: 5 s");
        assert_eq!(gp(2024).track_gain_seconds, Some(10), "from 2024: 10 s");
        assert_eq!(gp(1975).chosen(true).track_gain_seconds, Some(10), "today's: 10 s");
        let kept = [at(0, 2, Fact::PlaceKept)];
        assert_eq!(
            judge(&gp(2016), &WEEKEND, &kept)[0].kind,
            PenaltyKind::TimeAdded { seconds: 5 },
            "2016: added on the way back"
        );
        let v = judge(&gp(1975), &WEEKEND, &[at(0, 2, Fact::PlaceKept)]);
        assert_eq!(v.len(), 1, "{v:?}");
        assert_eq!(
            (v[0].kind, v[0].rule),
            (PenaltyKind::TimeAdded { seconds: 60 }, Rule::TrackLimits)
        );
        assert!(
            judge(&gp(1998), &WEEKEND, &[at(0, 2, Fact::PlaceKept)]).is_empty(),
            "1998: the stop-and-go was called"
        );
    }

    /// A journal from before the period sanctions still reads: its
    /// stop-and-goes are the mandatory stop's.
    #[test]
    fn a_stop_and_go_noted_without_its_rule_still_reads() {
        let e: Event = serde_json::from_str(r#"{"car":0,"session":2,"kind":"stop_and_go","seconds":10}"#).unwrap();
        assert_eq!(
            e.fact,
            Fact::StopAndGo {
                seconds: 10,
                rule: None
            }
        );
    }
}
