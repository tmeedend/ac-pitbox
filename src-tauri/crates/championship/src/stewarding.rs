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

/// The seconds a penalty not served by the finish costs (DISC§6.6); by
/// default, the Grand Prix's since 2010.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LatePenalty {
    pub drive_through: u32,
    /// A 10 s stop-and-go's; one of another length, as much longer or shorter.
    pub stop_and_go: u32,
}

impl Default for LatePenalty {
    fn default() -> Self {
        Self {
            drive_through: DRIVE_THROUGH_SECONDS,
            stop_and_go: DRIVE_THROUGH_SECONDS + 10,
        }
    }
}

impl LatePenalty {
    fn of_stop_and_go(self, seconds: u32) -> u32 {
        (self.stop_and_go + seconds).saturating_sub(10)
    }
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
    /// A pass under the safety car: a 10 s stop-and-go; otherwise a
    /// drive-through.
    #[serde(default)]
    pub safety_car_stop_and_go: bool,
    /// The lead from which a jump start takes the heavier sanction of its
    /// scale, in metres; absent, `JUMP_HEAVY_M`. Never sourced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jump_heavy_m: Option<u32>,
    /// A jump at the restart behind the safety car disqualifies.
    #[serde(default)]
    pub restart_disqualifies: bool,
    /// The laps a penalty may stay unserved before the black flag; 0, no
    /// penalty was served in the race: the black flag at once. Absent,
    /// `BLACK_FLAG_LAPS`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub black_flag_laps: Option<u32>,
    /// A black flag ignored stops the car's scoring instead of disqualifying
    /// it: the American series' black flag with a white cross.
    #[serde(default)]
    pub black_flag_stops_scoring: bool,
    /// The time a penalty called too late to be served costs; absent, today's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub late_penalty: Option<LatePenalty>,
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
    /// What a pass under the safety car costs.
    SafetyCarPass,
    /// The laps before the black flag for a penalty unserved.
    BlackFlag,
    /// What a black flag ignored costs: scored no more, or disqualified.
    BlackFlagIgnored,
}

/// The values of a period not sourced, a list in the data.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Vec<Cell>", into = "Vec<Cell>")]
pub struct Unsourced(u16);

const CELLS: [Cell; 9] = [
    Cell::JumpStart,
    Cell::PitLane,
    Cell::PitLaneFine,
    Cell::TrackLimits,
    Cell::Neutralised,
    Cell::LatePenalty,
    Cell::SafetyCarPass,
    Cell::BlackFlag,
    Cell::BlackFlagIgnored,
];

impl Unsourced {
    fn bit(cell: Cell) -> u16 {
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
    #[serde(default = "black_flag_laps")]
    pub black_flag_laps: u32,
}

/// The laps a penalty may stay unserved before the black flag, the one it is
/// called on included: the Grand Prix's, kept wherever none is sourced.
pub const BLACK_FLAG_LAPS: u32 = 3;

/// A round launched before the seasons had their own.
fn black_flag_laps() -> u32 {
    BLACK_FLAG_LAPS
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
    /// How much longer than at the race pace a neutralised lap takes.
    pub slower_percent: u32,
    /// A short incident brings the virtual one (Grand Prix from 2015).
    #[serde(rename = "virtual")]
    pub virtual_first: bool,
    /// The speed published for the round's circuit (stock car), which the
    /// launch sets (`caution_speeds`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mph: Option<u32>,
}

/// 30 to 40 % in the sources, for a Grand Prix (DISC§6.4): the middle.
pub const SAFETY_CAR_SLOWER_PERCENT: u32 = 35;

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
    /// open-wheel say pace car and caution, in mph.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub american: bool,
    /// Stock car alone says pass-through and pit road; IndyCar keeps
    /// drive-through and pit lane.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub stock_car: bool,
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
    /// A penalty left unserved: the black flag, in every discipline
    /// (DISC§6.6).
    pub black_flag: bool,
    /// This many laps after its call; 0, at once.
    #[serde(default = "black_flag_laps")]
    pub black_flag_laps: u32,
    /// And scored no more rather than disqualified.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub black_flag_stops_scoring: bool,
    /// The time a penalty called too late to be served costs.
    pub late_penalty: LatePenalty,
    /// A place gained off the track to give back within the lap (DISC§6.6),
    /// wherever track limits are judged.
    pub track_gain: bool,
    /// Kept, what it costs where excursions are counted; absent, the period's
    /// jump start sanction, where they are not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track_gain_seconds: Option<u32>,
    /// A cut the game counts, in the race: a 10 s stop-and-go (DISC§6.6).
    pub cut_stop_and_go: bool,
    /// A pass under the safety car, once a neutralisation: a 10 s
    /// stop-and-go; otherwise a drive-through (DISC§6.6).
    #[serde(default)]
    pub safety_car_stop_and_go: bool,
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

fn mandatory_stop(p: &crate::ruleset::JudgedParams) -> MandatoryStop {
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
        jump_heavy_m: None,
        rolling_start: judged.rolling_start,
        stages: Vec::new(),
        safety_car: judged.safety_car.then_some(SafetyCar {
            pits_closed: p.safety_car_pits_closed.unwrap_or(false),
            lapped: p.safety_car_lapped.unwrap_or_default(),
            lapped_wait: p.safety_car_lapped_wait.unwrap_or(false),
            slower_percent: p.safety_car_slower_percent.unwrap_or(SAFETY_CAR_SLOWER_PERCENT),
            virtual_first: p.virtual_safety_car.unwrap_or(false),
            mph: None,
        }),
        american: judged.american,
        stock_car: judged.stock_car,
        stage_pits_closed_laps: p.stage_pits_closed_laps,
        stage_ends_at_caution_laps: p.stage_ends_at_caution_laps,
        pit_lane_speed: judged.pit_lane_speed,
        pit_lane_penalty: PitLanePenalty::default(),
        pit_lane_fine: None,
        black_flag: true,
        black_flag_laps: BLACK_FLAG_LAPS,
        black_flag_stops_scoring: false,
        late_penalty: LatePenalty::default(),
        track_gain: judged.track_limits,
        track_gain_seconds: judged.track_limits.then_some(TRACK_GAIN_SECONDS),
        cut_stop_and_go: false,
        safety_car_stop_and_go: false,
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
        mandatory_stop: judged.mandatory_stop.then(|| mandatory_stop(p)),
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
        self.black_flag_laps = period.black_flag_laps.unwrap_or(BLACK_FLAG_LAPS);
        self.black_flag_stops_scoring = period.black_flag_stops_scoring;
        self.late_penalty = period.late_penalty.unwrap_or_default();
        let modern = Modern {
            jump_start: self.jump_start,
            track_limits: self.track_limits,
            pit_lane_speed: self.pit_lane_speed,
            track_gain_seconds: self.track_gain_seconds,
            // The series' own laps hold today; without any, today's.
            black_flag_laps: match self.black_flag_laps {
                0 => BLACK_FLAG_LAPS,
                laps => laps,
            },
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
        self.safety_car_stop_and_go = period.safety_car_stop_and_go && self.safety_car.is_some();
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
            || modern.black_flag_laps != self.black_flag_laps
            || self.late_penalty != LatePenalty::default()
            || self.pit_lane_penalty != PitLanePenalty::default()
            || self.pit_lane_fine.is_some()
            || self.cut_stop_and_go
            || self.safety_car_stop_and_go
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
                    black_flag_laps: self.black_flag_laps,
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
            black_flag_laps: m.black_flag_laps,
            late_penalty: LatePenalty::default(),
            cut_stop_and_go: false,
            safety_car_stop_and_go: false,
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

/// What adds up for one car in one game session of a race, from the facts the
/// app noted.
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
    black_flag: Option<(Rule, PenaltyKind)>,
    /// What each stop of the scoring cost, once resumed.
    laps_lost: Vec<(Rule, PenaltyKind)>,
    places_kept: u32,
    /// The stints, in order: driver and length.
    stints: Vec<(usize, u64)>,
}

impl Tally {
    /// Counts one fact noted by this car.
    fn count(&mut self, sanctions: &Sanctions, e: &Event) {
        self.laps = self.laps.max(e.lap);
        match &e.fact {
            Fact::OffTrack { .. } => self.excursions += 1,
            Fact::DriveThrough { .. } => self.called += 1,
            Fact::DriveThroughServed => self.served += 1,
            Fact::RaceStart { compound } => {
                self.started = true;
                self.compounds.insert(*compound);
            }
            Fact::JumpStart { distance_m } => self.jump = Some(self.jump.unwrap_or(0.0).max(*distance_m)),
            Fact::PitStop {
                fuel_before,
                fuel_after,
                compound_before,
                compound_after,
                reverted,
            } => {
                self.compounds.insert(*compound_after);
                self.refuelled |= !reverted && fuel_after - fuel_before > REFUEL_LITRES;
                self.changed_tyres |= compound_before != compound_after;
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
                    self.stops.push(StopMade {
                        from_ms: *from_start_ms,
                        stationary_ms: *stationary_ms,
                        lane_ms: *lane_ms,
                        distance_permille: *distance_permille,
                    });
                }
            }
            Fact::StopAndGoServed => self.stop_and_go_served += 1,
            Fact::StopAndGo {
                seconds,
                rule: Some(rule),
            } => self.stop_and_go_called.push((*seconds, *rule)),
            Fact::Speeding { over_kmh } => self.over_kmh.push(*over_kmh),
            Fact::BlackFlag { rule, not_scored } => {
                let kind = if *not_scored {
                    // The game counts the formation lap of a rolling start.
                    let formation = if sanctions.rolling_start { FORMATION_LAPS } else { 0 };
                    PenaltyKind::NotScored {
                        after: Some(e.lap.saturating_sub(formation)),
                    }
                } else {
                    PenaltyKind::Disqualified
                };
                self.black_flag = self.black_flag.or(Some((*rule, kind)));
            }
            Fact::ScoringResumed { laps_lost } => {
                if let Some((rule, PenaltyKind::NotScored { after })) = self.black_flag {
                    self.black_flag = None;
                    if *laps_lost > 0 {
                        let kind = PenaltyKind::LapsLost {
                            laps: *laps_lost,
                            after: after.unwrap_or(0),
                        };
                        self.laps_lost.push((rule, kind));
                    }
                }
            }
            Fact::PlaceKept => self.places_kept += 1,
            Fact::Stint { driver, ms } => self.stints.push((*driver, *ms)),
            _ => {}
        }
    }
}

/// Per car and game session of a race: what adds up. A session `sessions`
/// does not hold, or that is not a race, is not judged.
fn tallies(
    sanctions: &Sanctions,
    sessions: &[(SessionKind, usize)],
    events: &[Event],
) -> BTreeMap<(usize, usize), Tally> {
    let mut tally: BTreeMap<(usize, usize), Tally> = BTreeMap::new();
    for e in events {
        let Some(&(kind, _)) = sessions.get(e.session) else {
            continue;
        };
        if kind.is_race() {
            tally.entry((e.car, e.session)).or_default().count(sanctions, e);
        }
    }
    tally
}

/// The game sessions where `fact` was noted.
fn noted_in(events: &[Event], fact: &Fact) -> BTreeSet<usize> {
    events.iter().filter(|e| &e.fact == fact).map(|e| e.session).collect()
}

/// One car's race, and where its verdicts go.
struct Verdicts<'a> {
    car: usize,
    /// The game's session, then the championship's.
    game_session: usize,
    session: usize,
    out: &'a mut Vec<Verdict>,
}

impl Verdicts<'_> {
    fn add(&mut self, kind: PenaltyKind, rule: Rule) {
        self.out.push(Verdict {
            car: self.car,
            session: self.session,
            kind,
            rule,
        });
    }
}

fn judge_track_limits(v: &mut Verdicts, sanctions: &Sanctions, t: &Tally) {
    if let Some(limits) = sanctions.track_limits {
        let over = t.excursions.saturating_sub(limits.warnings);
        if over > 0 {
            v.add(
                PenaltyKind::TimeAdded {
                    seconds: over * limits.seconds,
                },
                Rule::TrackLimits,
            );
        }
    }
}

fn judge_jump_start(v: &mut Verdicts, sanctions: &Sanctions, t: &Tally) {
    match (sanctions.jump_start, t.jump) {
        (Some(JumpStart::Graduated), Some(d)) => {
            if let Some(seconds) = jump_start_seconds(d, sanctions.jump_heavy_m.unwrap_or(JUMP_HEAVY_M)) {
                v.add(PenaltyKind::TimeAdded { seconds }, Rule::JumpStart)
            }
        }
        (Some(JumpStart::MinuteAdded), Some(_)) => v.add(
            PenaltyKind::TimeAdded {
                seconds: MINUTE_ADDED_SECONDS,
            },
            Rule::JumpStart,
        ),
        _ => {}
    }
}

/// A place kept costs its own time where excursions are counted, else the
/// period's sanction, the jump start's: called in the race, but for the
/// minute, added here.
fn judge_places_kept(v: &mut Verdicts, sanctions: &Sanctions, t: &Tally) {
    let kept = match sanctions.track_gain_seconds {
        Some(seconds) => Some(seconds),
        None if sanctions.jump_start == Some(JumpStart::MinuteAdded) => Some(MINUTE_ADDED_SECONDS),
        None => None,
    };
    if let Some(seconds) = kept.filter(|_| sanctions.track_gain) {
        for _ in 0..t.places_kept {
            v.add(PenaltyKind::TimeAdded { seconds }, Rule::TrackLimits);
        }
    }
}

/// The 2025 scale's lightest step; the heavier ones were called.
fn judge_light_pit_speeding(v: &mut Verdicts, sanctions: &Sanctions, t: &Tally) {
    if sanctions.pit_lane_speed && sanctions.pit_lane_penalty == PitLanePenalty::Graduated {
        let light = t
            .over_kmh
            .iter()
            .filter(|&&o| o > 0.0 && o < GRADUATED_DRIVE_THROUGH_KMH);
        for _ in light {
            v.add(
                PenaltyKind::TimeAdded {
                    seconds: GRADUATED_PIT_LANE_SECONDS,
                },
                Rule::PitLaneSpeed,
            );
        }
    }
}

/// A penalty left unserved past its laps is the black flag (above):
/// one left at the finish fell too late to be served. It becomes the
/// season's time (`LatePenalty`, DISC§6.6). Returns the stop-and-goes
/// served for a rule rather than the mandatory stop.
// shortcut: a stop-and-go served is counted against the ones called for a
// rule first, then the mandatory stop's; split by call order if a race ever
// owes both.
fn judge_unserved(v: &mut Verdicts, late: LatePenalty, t: &Tally, events: &[Event]) -> usize {
    let served_for_rules = (t.stop_and_go_served as usize).min(t.stop_and_go_called.len());
    for (seconds, rule) in t.stop_and_go_called.iter().skip(served_for_rules) {
        v.add(
            PenaltyKind::TimeAdded {
                seconds: late.of_stop_and_go(*seconds),
            },
            *rule,
        );
    }
    let unserved = t.called.saturating_sub(t.served);
    if unserved > 0 {
        v.add(
            PenaltyKind::TimeAdded {
                seconds: unserved * late.drive_through,
            },
            // The rule of the drive-through is in the journal; the time is
            // the same whatever called it.
            first_drive_through_rule(events, v.car, v.game_session),
        );
    }
    served_for_rules
}

fn judge_fuel_and_tyres(v: &mut Verdicts, sanctions: &Sanctions, t: &Tally) {
    if sanctions.refuelling_banned && t.refuelled {
        v.add(PenaltyKind::Disqualified, Rule::Refuelling);
    }
    if sanctions.tyre_change_banned && t.changed_tyres {
        v.add(
            PenaltyKind::TimeAdded {
                seconds: DRIVE_THROUGH_SECONDS,
            },
            Rule::TyreChange,
        );
    }
}

/// Only the player is held to the compound rule (see `judge`); in the wet,
/// no one is.
fn judge_two_compounds(v: &mut Verdicts, sanctions: &Sanctions, t: &Tally, wet: bool) {
    if sanctions.two_dry_compounds && v.car == 0 && t.started && t.laps > 0 && !wet && t.compounds.len() < 2 {
        v.add(PenaltyKind::Disqualified, Rule::TwoDryCompounds);
    }
}

fn judge_mandatory_stop(
    v: &mut Verdicts,
    sanctions: &Sanctions,
    t: &Tally,
    window_closed: bool,
    served_for_rules: usize,
) {
    if let Some(rule) = sanctions.mandatory_stop.as_ref().filter(|_| t.started) {
        let judged = judge_stops(rule, rule.min_of(v.car), &t.stops, window_closed);
        for kind in judged.penalties {
            v.add(kind, Rule::MandatoryStop);
        }
        // A stop-and-go not served by the finish: the season's time for its
        // length (DISC§6.1), the last ones called first unserved.
        let served = t.stop_and_go_served as usize - served_for_rules;
        for seconds in judged.stop_and_go.iter().skip(served) {
            v.add(
                PenaltyKind::TimeAdded {
                    seconds: sanctions.late_penalty.of_stop_and_go(*seconds),
                },
                Rule::MandatoryStop,
            );
        }
    }
}

fn judge_driving_times(v: &mut Verdicts, sanctions: &Sanctions, t: &Tally) {
    if let Some(rule) = sanctions.driving.filter(|_| t.started) {
        for kind in judge_driving(&rule, sanctions.crew_size(v.car), &t.stints) {
            v.add(kind, Rule::DrivingTimes);
        }
    }
}

/// The sanctions of one launch, from the facts its app noted. `sessions` maps
/// the game's session index to the championship's (`LaunchDetail::sessions`):
/// only a race is judged, and a session it does not hold (the race a lone
/// qualifying ends on) is not. Only the player (car 0) is held to the
/// compound rule: AC's AI makes no stop of its own in most races.
pub fn judge(sanctions: &Sanctions, sessions: &[(SessionKind, usize)], events: &[Event]) -> Vec<Verdict> {
    let wet = noted_in(events, &Fact::Wet);
    let closed = noted_in(events, &Fact::StopWindowClosed);
    let modern = noted_in(events, &Fact::Penalties { modern: true });
    let mut out = Vec::new();
    for ((car, game_session), t) in tallies(sanctions, sessions, events) {
        let chosen = sanctions.chosen(modern.contains(&game_session));
        let sanctions = &chosen;
        let mut v = Verdicts {
            car,
            game_session,
            session: sessions[game_session].1,
            out: &mut out,
        };
        for &(rule, kind) in &t.laps_lost {
            v.add(kind, rule);
        }
        // Out of the race at the black flag: no time to add to it.
        if let Some((rule, kind)) = t.black_flag {
            v.add(kind, rule);
            continue;
        }
        judge_track_limits(&mut v, sanctions, &t);
        judge_jump_start(&mut v, sanctions, &t);
        judge_places_kept(&mut v, sanctions, &t);
        judge_light_pit_speeding(&mut v, sanctions, &t);
        let served_for_rules = judge_unserved(&mut v, sanctions.late_penalty, &t, events);
        judge_fuel_and_tyres(&mut v, sanctions, &t);
        judge_two_compounds(&mut v, sanctions, &t, wet.contains(&game_session));
        judge_mandatory_stop(&mut v, sanctions, &t, closed.contains(&game_session), served_for_rules);
        judge_driving_times(&mut v, sanctions, &t);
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
mod tests;
