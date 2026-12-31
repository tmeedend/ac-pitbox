//! The ruleset (CHAMP§9.1, DISC§2): points scales and what earns points, an
//! entity of its own chosen at creation — not fields of the championship, so a
//! series with other rules is a new ruleset, not a new editor.
//!
//! The built-in rulesets are those of the disciplines (`discipline`), one per
//! real season, read from the embedded data every time and never copied into
//! the user's base: a correction to them reaches everyone (the rule of shipped
//! tables, `CLAUDE.md`). The user's own live in `championship_ruleset`.

use serde::{Deserialize, Serialize};

use crate::format::SessionKind;

pub const BUILTIN_PREFIX: &str = "builtin-";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TeamScoring {
    /// Only the N best results of the team count in a session; `None` counts
    /// every driver (CHAMP§4.1). `Some(1)` is the « best car » rule of Grand
    /// Prix 1958–1978 (DISC§4.2).
    pub best_per_session: Option<u32>,
    /// No teams' title at all (Grand Prix before 1958): no teams' standings.
    pub no_standings: bool,
    /// The title is the makes' alone (DISC§17.2): the teams' table — a team
    /// is a make — is the official one and retains its results as the
    /// drivers' do; the drivers' table is Pit Box's, shown as unofficial.
    pub makes_title: bool,
}

/// Success ballast (DISC§4.6), applied from the following round.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SuccessBallast {
    /// Kilos added for each place of a race finish, first first.
    pub by_place: Vec<f64>,
    /// Kilos shed by a race finished out of the points.
    pub out_of_points_kg: f64,
    /// The most a car carries; no limit of its own when unset.
    pub max_kg: Option<u32>,
    /// A guest carries what the leading driver of its team carries.
    pub guest_takes_make_leader: bool,
}

/// One half of a season cut in two (DISC§4.1): `kept` best of its `rounds`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Half {
    pub rounds: u32,
    pub kept: u32,
}

/// Which round scores of a driver count (DISC§4.1). The counts are those of
/// the real season; `retained_rounds` transposes them to a calendar of
/// another length.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Retained {
    /// Every round, less `Ruleset::dropped_results` worst.
    #[default]
    All,
    /// The `n` best rounds of a season of `of` rounds.
    Best { n: u32, of: u32 },
    /// The best of each half of the season.
    Halves { first: Half, second: Half },
}

/// What a ruleset advises for the season, copied into it when the player
/// accepts, never linked (DISC§3).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Recommended {
    /// One of `recommended::ADVISED_FORMATS`: `grand_prix`,
    /// `grand_prix_knockout`, `grand_prix_or_sprint`…
    pub format: String,
    /// `qualifying`, `best_of_two_qualifying`.
    pub grid: String,
    pub rule_107: bool,
    /// The share of the pole time that rule allows, in percent; 107 when
    /// unset (DISC§9.3, Touring 1996: 105).
    pub qualifying_percent: Option<u32>,
    pub race_km: Option<u32>,
    pub race_max_hours: Option<u32>,
    /// A race run against the clock (DISC§10): its length, said on the sheet.
    /// A championship race still runs on laps.
    pub race_minutes: Option<u32>,
    pub sprint_km: Option<u32>,
    pub tyre_blankets: bool,
}

/// The size of a crew (CHAMP§7.4), its own driver included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrewSize {
    pub min: u32,
    pub max: u32,
}

/// What the Pit Box app judges during the race, or Pit Box on the way back
/// (DISC§5, DISC§6).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Judged {
    pub track_limits: bool,
    pub jump_start: bool,
    /// A rolling start rather than AC's standing one (DISC§6.3): a formation
    /// lap the app paces, the green on the line.
    pub rolling_start: bool,
    pub refuelling_banned: bool,
    pub tyre_change_banned: bool,
    pub two_dry_compounds: bool,
    pub drs_one_second: bool,
    pub pit_lane_speed: bool,
    /// The series says caution and mph (DISC§6.5): stock car and American
    /// open-wheel. Set from the ruleset's discipline by `Ruleset::judged_for`,
    /// never stored.
    #[serde(skip)]
    pub american: bool,
    /// And, of stock car alone, pass-through and pit road.
    #[serde(skip)]
    pub stock_car: bool,
    /// Stops in a window of the race, of a minimum length (DISC§6.1).
    pub mandatory_stop: bool,
    /// The relays of a crew and its drivers' times at the wheel (DISC§6.2).
    pub driving_times: bool,
    /// The fuel a car may take for the race, `Ruleset::fuel` (DISC§12.3).
    pub fuel_allocation: bool,
    /// A safety car after a serious incident or at the player's call
    /// (DISC§6.4); its variant is in `params`.
    pub safety_car: bool,
    /// What a user's ruleset sets apart from the season's usual values
    /// (DISC§6); a built-in season leaves them all unset.
    pub params: JudgedParams,
    /// How the season sanctioned, by its period (DISC§6.6); absent, as today.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<crate::stewarding::Period>,
}

/// The parameters of the judged rules; `None` is the usual value of the
/// season (`stewarding::sanctions`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct JudgedParams {
    /// Track limits: the warnings before the first sanction.
    pub track_limit_warnings: Option<u32>,
    /// Track limits: the seconds added per excursion beyond them.
    pub track_limit_seconds: Option<u32>,
    /// Jump start: a drive-through rather than the graduated time penalty.
    pub jump_start_drive_through: Option<bool>,
    /// DRS: the gap to the car ahead, in milliseconds.
    pub drs_gap_ms: Option<u32>,
    /// DRS: the first lap it may open.
    pub drs_from_lap: Option<u32>,
    /// Mandatory stop: the minute of the race its window opens, and closes.
    pub stop_from_minute: Option<u32>,
    pub stop_to_minute: Option<u32>,
    /// Mandatory stop: the seconds the car stays at its stop, at least.
    pub stop_min_seconds: Option<u32>,
    /// Mandatory stop: how many (DISC§6.1); one when unset.
    pub stop_count: Option<u32>,
    /// Mandatory stop: what the minimum measures; the time at the stop when unset.
    pub stop_measure: Option<crate::stewarding::StopMeasure>,
    /// Mandatory stop: the minimum holds for this driver category only (GT:
    /// Bronze); for every car when unset.
    pub stop_min_category: Option<String>,
    /// Mandatory stop: the sanctions of the real regulations; the one-make
    /// cup's when unset (DISC§10.2).
    pub stop_sanctions: Option<crate::stewarding::StopSanctions>,
    /// Mandatory stop: a crew changes driver at it (DISC§6.1).
    pub stop_driver_change: Option<bool>,
    /// Mandatory stop: a window in percent of the race distance, in place
    /// of the minutes (DISC§6.1, Touring: 15 to 70).
    pub stop_from_percent: Option<u32>,
    pub stop_to_percent: Option<u32>,
    /// Mandatory stop: the tyres it changes, at least (Touring: two).
    pub stop_min_tyres: Option<u32>,
    /// Driving times (DISC§6.2): the longest stint, the longest at the wheel
    /// without a break of a stint, and each driver's least and most in the
    /// race, in minutes.
    pub max_stint_minutes: Option<u32>,
    pub max_continuous_minutes: Option<u32>,
    pub min_driver_minutes: Option<u32>,
    pub max_driver_minutes: Option<u32>,
    /// Safety car (DISC§6.4): the pits closed until the leader's first
    /// passage on the line behind it; open when unset.
    pub safety_car_pits_closed: Option<bool>,
    /// Safety car: what becomes of the lapped cars; they stay when unset.
    pub safety_car_lapped: Option<crate::stewarding::Lapped>,
    /// Safety car: the lapped cars use the pit road after the lead lap's.
    pub safety_car_lapped_wait: Option<bool>,
    /// Safety car: how much longer than at the race pace its lap takes.
    pub safety_car_slower_percent: Option<u32>,
    /// Safety car: a virtual one first, for a short incident.
    pub virtual_safety_car: Option<bool>,
    /// Virtual safety car: the speed the rules fix, km/h (a full course
    /// yellow); at the safety car's pace when unset.
    pub virtual_safety_car_kmh: Option<u32>,
    /// Virtual safety car: the pit entry closed for its whole length.
    pub virtual_safety_car_pits_closed: Option<bool>,
    /// Stages: the pit road closes this many laps before the end of each.
    pub stage_pits_closed_laps: Option<u32>,
    /// Stages: a caution within this many laps of the end of one ends it.
    pub stage_ends_at_caution_laps: Option<u32>,
}

impl JudgedParams {
    /// These parameters where set, `base`'s elsewhere: an event's over its
    /// season's (DISC§4.5).
    pub fn over(&self, base: &Self) -> Self {
        // A struct literal, so that a new parameter cannot be forgotten here.
        macro_rules! over {
            ($($f:ident),*) => { Self { $($f: self.$f.clone().or_else(|| base.$f.clone())),* } };
        }
        over!(
            track_limit_warnings,
            track_limit_seconds,
            jump_start_drive_through,
            drs_gap_ms,
            drs_from_lap,
            stop_from_minute,
            stop_to_minute,
            stop_min_seconds,
            stop_count,
            stop_measure,
            stop_min_category,
            stop_sanctions,
            stop_driver_change,
            stop_from_percent,
            stop_to_percent,
            stop_min_tyres,
            max_stint_minutes,
            max_continuous_minutes,
            min_driver_minutes,
            max_driver_minutes,
            safety_car_pits_closed,
            safety_car_lapped,
            safety_car_lapped_wait,
            safety_car_slower_percent,
            virtual_safety_car,
            virtual_safety_car_kmh,
            virtual_safety_car_pits_closed,
            stage_pits_closed_laps,
            stage_ends_at_caution_laps
        )
    }
}

fn one() -> f64 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ruleset {
    pub id: String,
    pub name: String,
    /// By position, first first. Kept exactly as read (CHAMP§9.2): a scale
    /// shorter than the grid gives nothing to the cars after it, a longer one
    /// has no effect.
    #[serde(default)]
    pub points: Vec<f64>,
    /// How far the scales reach (DISC§4.2): as written, or every starter
    /// scoring, its place included when it retired.
    #[serde(default)]
    pub reach: ScaleReach,
    /// To the winner of a race, on top of the scale (DISC§4.2, stock car).
    #[serde(default)]
    pub win_points: u32,
    /// The stages of a race (DISC§4.8): at each share of its racing laps the
    /// order scores, and the app neutralises the race.
    #[serde(default)]
    pub stages: Vec<Intermediate>,
    /// The scale of a sprint race; empty uses `points`.
    #[serde(default)]
    pub sprint_points: Vec<f64>,
    /// The scale of each race of a round that runs several, in their order
    /// (DISC§10.2). A round of one race, a race past the list or an empty
    /// scale take `points`.
    #[serde(default)]
    pub points_by_race: Vec<Vec<f64>>,
    /// To the fastest of each qualifying (DISC§10.2), where the pole rewards
    /// one per round.
    #[serde(default)]
    pub qualifying_points: u32,
    /// Points at every place of each qualifying, as a race scale (DISC§12.2);
    /// when set, in place of `qualifying_points`.
    #[serde(default)]
    pub qualifying_scale: Vec<f64>,
    /// To the fastest lap of all the races of a round (DISC§10.2).
    #[serde(default)]
    pub round_fastest_lap_points: u32,
    /// To the driver who led the most laps of a race (DISC§10.2).
    #[serde(default)]
    pub most_laps_led_points: u32,
    /// To every driver who led at least one lap of a race; a sprint race
    /// gives none (DISC§4.2, Touring 1998–1999).
    #[serde(default)]
    pub lap_led_points: u32,
    /// To every car that took part in a race and was not disqualified.
    #[serde(default)]
    pub participation_points: u32,
    #[serde(default)]
    pub pole_points: u32,
    #[serde(default)]
    pub fastest_lap_points: u32,
    /// The fastest lap scores only when its driver is classified in the N
    /// first (Grand Prix 2019–2024: 10). `None`: whoever sets it.
    #[serde(default)]
    pub fastest_lap_within: Option<u32>,
    /// The fastest lap scores only when its driver covered at least this
    /// share of the winner's laps, in percent (GP2: 90). `None`: any.
    #[serde(default)]
    pub fastest_lap_min_laps_percent: Option<u32>,
    /// The pole and fastest lap of each race of a round, in their order
    /// (DISC§14.2): when set, in place of `pole_points` and
    /// `fastest_lap_points`; a race past the list gives neither.
    #[serde(default)]
    pub race_bonuses: Vec<RaceBonus>,
    /// Worst round scores dropped once the season is over, when `retained`
    /// is `All`.
    #[serde(default)]
    pub dropped_results: u32,
    #[serde(default)]
    pub retained: Retained,
    /// The retained results of one class table, by its class or category id
    /// (DISC§4.1, the muscle cars' Pro/Am: its 9 best); the others as `retained`.
    #[serde(default)]
    pub retained_by_table: std::collections::BTreeMap<String, Retained>,
    /// The points of the calendar's last round are multiplied by this (Grand
    /// Prix 2014: 2). A decimal since rounds count 1.3 or half their points
    /// (DISC§4.2); a whole number written by an earlier version reads as is.
    #[serde(default = "one")]
    pub last_round_factor: f64,
    #[serde(default)]
    pub team: TeamScoring,
    /// Kilos a car gains or loses from its results (DISC§4.6).
    #[serde(default)]
    pub success_ballast: Option<SuccessBallast>,
    #[serde(default)]
    pub builtin: bool,
    /// `grand_prix`, `one_make_cup`; `None` for a ruleset that belongs to no
    /// discipline.
    #[serde(default)]
    pub discipline: Option<String>,
    /// The format of a discipline cut by format rather than by season
    /// (`double_sprint`, DISC§10), kept by a copy.
    #[serde(default)]
    pub variant: Option<String>,
    /// The car families the ruleset advises, taxonomy ids (DISC§2, DISC§10).
    #[serde(default)]
    pub car_families: Vec<String>,
    /// Cars advised by name, with where to get them (DISC§13): the period
    /// cars of a mod maker, never in the ruleset's name.
    #[serde(default)]
    pub suggested_cars: Vec<SuggestedCar>,
    /// The car classes of a multiclass season (CHAMP§7.3, DISC§4.4).
    #[serde(default)]
    pub car_classes: Vec<crate::classes::CarClass>,
    /// The driver categories, each with its band of AI level.
    #[serde(default)]
    pub categories: Vec<crate::classes::DriverCategory>,
    /// The cars of this driver category start every race from the back, in
    /// their order (DISC§16.1: the rookies on a short oval).
    #[serde(default)]
    pub back_of_grid: Option<String>,
    /// Whether a multiclass season also has an overall table (DISC§4.4).
    #[serde(default = "overall_by_default")]
    pub overall_classification: bool,
    /// The car classes that get a table of their own, and no category table
    /// (DISC§12.2: Group C classes only its C2 cup); `None`: every class and
    /// category, as `classes::tables` deduces them.
    #[serde(default)]
    pub class_tables: Option<Vec<String>>,
    /// The fuel each car class may take for the whole race (DISC§12.3).
    #[serde(default)]
    pub fuel: Vec<FuelAllocation>,
    /// Scales of their own for some events of the season, which a round
    /// chooses (DISC§4.5): an endurance season scores its 24 h unlike its 3 h.
    #[serde(default)]
    pub events: Vec<EventScale>,
    /// How many drivers a car has, at least and at most (CHAMP§7.4); a
    /// driver each when unset.
    #[serde(default)]
    pub crew: Option<CrewSize>,
    /// Qualifying by driver (DISC§11.3): each qualifying session of a round
    /// is driven by one driver of each crew, the grid is at the average of
    /// their times and the qualifying points go to the best average.
    #[serde(default)]
    pub qualifying_by_driver: bool,
    /// The order and the fuel of its one-lap qualifying (DISC§9.5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub one_lap: Option<crate::one_lap::OneLapRules>,
    /// The real season the ruleset is, kept by a copy (DISC§2).
    #[serde(default)]
    pub season: Option<u16>,
    /// The years a format of no single season covers (`[2014, 2016]`): a
    /// band of its own on the wizard's frieze (CHAMP§14.1bis); `None` for a
    /// season, a format of today, or the user's own.
    #[serde(default)]
    pub years: Option<[u16; 2]>,
    /// The era's id in the discipline's data (`1981-1990`).
    #[serde(default)]
    pub era: Option<String>,
    /// The season has a line of its own in the explanation sheet.
    #[serde(default)]
    pub has_note: bool,
    #[serde(default)]
    pub recommended: Option<Recommended>,
    #[serde(default)]
    pub judged: Judged,
    /// Rules of the season the app does not judge in this version, said as such
    /// on the sheet (`safety_car`, `knockout_qualifying`…, DISC§9.1).
    #[serde(default)]
    pub unjudged: Vec<String>,
    /// Where the season's facts come from, shown on the sheet (DISC§2).
    #[serde(default)]
    pub sources: Vec<String>,
    /// The title decided by a final phase (DISC§4.9).
    #[serde(default)]
    pub playoffs: Option<crate::playoffs::Playoffs>,
    /// How the qualifying heats of a round classify their cars (DISC§18.2);
    /// `None`: by place, every heat's first, then every heat's second (DISC§14.4).
    #[serde(default)]
    pub heats: Option<HeatScoring>,
    /// What the real season ran — its weekend, its field, its calendar —,
    /// shipped sourced or not at all (CHAMP§7); `None` for the others and
    /// for a user's ruleset.
    #[serde(default)]
    pub real: Option<RealSeason>,
}

/// What a real season ran (CHAMP§7): each piece sourced, or absent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealSeason {
    /// The sessions of its weekend, in order; empty when not sourced.
    #[serde(default)]
    pub weekend: Vec<RealSession>,
    #[serde(default)]
    pub field: Option<RealField>,
    /// Its rounds, in order; empty when not sourced.
    #[serde(default)]
    pub calendar: Vec<RealRound>,
}

/// A session of a real weekend: its length in minutes, or its distance as
/// the regulations' range in km; neither when they do not say.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealSession {
    pub kind: SessionKind,
    #[serde(default)]
    pub minutes: Option<u32>,
    #[serde(default)]
    pub km: Option<(u32, u32)>,
    /// Days from the race's, 0 or less.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<i32>,
    /// Its start, the track's clock, in hours (13.5: half past one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<f32>,
    /// The grid of a race of a round's own weekend, by rank in it, when it is
    /// not the advised one: a sprint sets the 2021 grid, not the 2026 one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grid: Option<crate::grid::GridRule>,
}

/// The shape of a real field: its teams and their size, then the cars
/// outside them by driver category (`independent`: 5) — or, in a multiclass
/// season, the same per car class in `classes`, never both.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealField {
    #[serde(default)]
    pub teams: u32,
    #[serde(default)]
    pub cars_per_team: u32,
    #[serde(default)]
    pub others: std::collections::BTreeMap<String, u32>,
    /// By the ruleset's car class id.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub classes: std::collections::BTreeMap<String, RealClassField>,
}

/// The field of one car class (CHAMP§7).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RealClassField {
    #[serde(default)]
    pub teams: u32,
    #[serde(default)]
    pub cars_per_team: u32,
    /// The driver category of its teams' cars; without it, the first one
    /// `others` does not name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default)]
    pub others: std::collections::BTreeMap<String, u32>,
}

impl RealField {
    /// What a shipped field must hold against its ruleset: a misspelt class
    /// or category would otherwise drop its cars without a word.
    pub fn check(
        &self,
        classes: &[crate::classes::CarClass],
        categories: &[crate::classes::DriverCategory],
    ) -> Result<(), String> {
        let shape = |teams: u32, size: u32, others: &std::collections::BTreeMap<String, u32>| {
            if teams > 0 && size == 0 {
                return Err(format!("{teams} teams of no car"));
            }
            match others
                .keys()
                .find(|k| !categories.is_empty() && !categories.iter().any(|c| &c.id == *k))
            {
                Some(k) => Err(format!("unknown driver category {k}")),
                None => Ok(()),
            }
        };
        if self.classes.is_empty() {
            if self.teams == 0 {
                return Err("neither teams nor classes".into());
            }
            return shape(self.teams, self.cars_per_team, &self.others);
        }
        if self.teams != 0 || self.cars_per_team != 0 || !self.others.is_empty() {
            return Err("teams both inside and outside the classes".into());
        }
        for (id, c) in &self.classes {
            if !classes.iter().any(|k| &k.id == id) {
                return Err(format!("unknown car class {id}"));
            }
            shape(c.teams, c.cars_per_team, &c.others).map_err(|e| format!("class {id}: {e}"))?;
            // With no categories at all, naming one would be dropped silently.
            if let Some(k) = c.category.as_ref().filter(|k| !categories.iter().any(|x| &x.id == *k)) {
                return Err(format!("class {id}: unknown driver category {k}"));
            }
        }
        Ok(())
    }
}

/// A real round: its circuit and layout as the source names them, its date,
/// and the length of its race when it has its own (CHAMP§7: in endurance,
/// 6 h, 1812 km, 24 h), over the real weekend's. One of the two at most.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealRound {
    pub track: String,
    /// Its event's own name (« Chinese Grand Prix »), when its season gives
    /// its rounds one: the round created from it takes it (CHAMP§5.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default)]
    pub layout: Option<String>,
    /// `YYYY-MM-DD`.
    pub date: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub race_minutes: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub race_km: Option<u32>,
    /// When its race started, the track's clock, in hours.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub race_start: Option<f32>,
    /// `race_start` has a single source, which does not say whether it is the
    /// scheduled hour: shown with an asterisk (CHAMP§6.3).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub race_start_unconfirmed: bool,
    /// Its whole weekend, when it is not the season's — its hours, or other
    /// sessions (a sprint); a length left out is the season's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weekend: Vec<RealSession>,
}

/// How far a scale reaches (DISC§4.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScaleReach {
    /// As written: a place past the scale scores nothing, a car that retired
    /// only its participation.
    #[default]
    Listed,
    /// Every starter scores: a place past the scale takes its last value, and
    /// a car that retired its place (American open-wheel: 5 from the 25th).
    RepeatLast,
    /// Every starter scores one point more than the cars it beat: the field's
    /// size to the winner (stock car 2011–2016: 43 to 1). The scale is unused.
    FieldSize,
    /// Every car that finished scores: a place past the scale takes its last
    /// value, a car that retired its participation only (endurance
    /// 2014–2016: half a point to every other classified car).
    RepeatLastFinishers,
}

/// The scales of a round's heats (DISC§18.2): they make the intermediate
/// classification, which sets the grids after them and scores in its turn.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeatScoring {
    /// By place in a qualifying heat, first first.
    pub heat: Vec<f64>,
    /// The fewest points lead (penalty points, 0 to the winner), not the most.
    pub fewest_first: bool,
    /// By place in a super heat, added to the heats' (the final intermediate
    /// classification); empty, the races after the heats add nothing.
    pub super_heat: Vec<f64>,
    /// Championship points by place in each intermediate classification: the
    /// heats', and the super heats' when they count.
    pub classification: Vec<f64>,
}

impl HeatScoring {
    /// What place `place` (from 1) of a heat scored with `scale` is worth;
    /// past the scale, nothing — or, the fewest first, one more per place.
    pub(crate) fn value(&self, scale: &[f64], place: usize) -> f64 {
        match scale.get(place.saturating_sub(1)) {
            Some(v) => *v,
            None if self.fewest_first => scale.last().copied().unwrap_or(0.0) + (place - scale.len()) as f64,
            None => 0.0,
        }
    }
}

/// What one race of a round gives on top of its scale (DISC§14.2): to the
/// first of the latest qualifying run before it, and to its fastest lap.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RaceBonus {
    pub pole: u32,
    pub fastest_lap: u32,
}

/// A car a ruleset advises by name (DISC§13): its name as its maker gives
/// it, the folders it installs as, and its maker's page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SuggestedCar {
    pub name: String,
    pub ids: Vec<String>,
    pub url: String,
}

fn overall_by_default() -> bool {
    true
}

impl Default for Ruleset {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            points: Vec::new(),
            reach: ScaleReach::Listed,
            win_points: 0,
            stages: Vec::new(),
            sprint_points: Vec::new(),
            points_by_race: Vec::new(),
            qualifying_points: 0,
            qualifying_scale: Vec::new(),
            round_fastest_lap_points: 0,
            most_laps_led_points: 0,
            lap_led_points: 0,
            participation_points: 0,
            pole_points: 0,
            fastest_lap_points: 0,
            fastest_lap_within: None,
            fastest_lap_min_laps_percent: None,
            race_bonuses: Vec::new(),
            dropped_results: 0,
            retained: Retained::All,
            retained_by_table: Default::default(),
            last_round_factor: 1.0,
            team: TeamScoring::default(),
            success_ballast: None,
            builtin: false,
            discipline: None,
            variant: None,
            car_families: Vec::new(),
            suggested_cars: Vec::new(),
            car_classes: Vec::new(),
            categories: Vec::new(),
            back_of_grid: None,
            overall_classification: true,
            class_tables: None,
            fuel: Vec::new(),
            events: Vec::new(),
            crew: None,
            qualifying_by_driver: false,
            one_lap: None,
            season: None,
            years: None,
            era: None,
            has_note: false,
            recommended: None,
            judged: Judged::default(),
            unjudged: Vec::new(),
            sources: Vec::new(),
            playoffs: None,
            heats: None,
            real: None,
        }
    }
}

/// Rounds rounded to the nearest, half up — the transposition of DISC§4.1.
fn share(count: u32, part: u32, whole: u32) -> u32 {
    if whole == 0 {
        return count;
    }
    (2 * count * part + whole) / (2 * whole)
}

/// How the retained results of a ruleset fall on a calendar of `rounds`
/// rounds, in the calendar's order (DISC§4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RetainedRounds {
    /// Every round, less the `dropped` worst.
    All { dropped: u32 },
    /// The `n` best of the season.
    Best { n: u32 },
    /// The `kept` best of the `rounds` first, then of the rest.
    Halves { first: Half, second: Half },
}

/// The points of one kind of event (DISC§4.5): its own finish scale, and the
/// points given on the way at a share of the race.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EventScale {
    pub id: String,
    /// Shown as written; `None` for a built-in event, named from its length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The race length the event is (DISC§11): its name when it has none.
    #[serde(default)]
    pub race_minutes: Option<u32>,
    /// The same, for an event run over a distance (1812 km, DISC§12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub race_km: Option<u32>,
    /// Empty: the ruleset's own scale.
    #[serde(default)]
    pub points: Vec<f64>,
    #[serde(default)]
    pub intermediate: Vec<Intermediate>,
    /// Points at every place of its qualifying, in place of the season's pole
    /// and qualifying points (DISC§15.2: the 500 miles, 12 to the first).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub qualifying_scale: Vec<f64>,
    /// How many times a round running the event counts its points (DISC§4.2:
    /// the 24 h doubled, a short race halved), under the round's own factor
    /// and over the ruleset's last-round one. `None`: as the ruleset says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points_factor: Option<f64>,
    /// Whether the event has a mandatory stop; `None`: as the season.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mandatory_stop: Option<bool>,
    /// The judged parameters of its own (a 24 h's stop window, its driving
    /// times), over the season's.
    #[serde(default)]
    pub params: JudgedParams,
}

/// The fuel of one car class for a whole race (DISC§12.3), in litres: for
/// 1000 km, brought to the race's length, for a 24 h, or for a race whatever
/// its length (Grand Prix 1986). `None` is not known, and judges nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FuelAllocation {
    /// Empty: every car. Empty in the shipped data keyed by class too.
    #[serde(default)]
    pub class: String,
    #[serde(default)]
    pub per_1000_km: Option<u32>,
    #[serde(default)]
    pub per_24h: Option<u32>,
    #[serde(default)]
    pub per_race: Option<u32>,
    /// Refuels at most for 1000 km (Group C 1982–1983).
    #[serde(default)]
    pub max_refuels_per_1000_km: Option<u32>,
}

/// Points given to the order of the race at a share of it (24 h: at a
/// quarter and at half), as the leader crosses the line (DISC§4.5).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Intermediate {
    pub at_share: f64,
    pub points: Vec<f64>,
}

impl Ruleset {
    /// The event a round runs, if the ruleset knows it.
    pub fn event(&self, id: Option<&str>) -> Option<&EventScale> {
        id.and_then(|id| self.events.iter().find(|e| e.id == id))
    }

    /// What is judged in a round running `event`: the season's rules, the
    /// event's own parameters over them (DISC§4.5).
    pub fn judged_for(&self, event: Option<&str>) -> Judged {
        let mut judged = self.judged.clone();
        judged.american = matches!(
            self.discipline.as_deref(),
            Some(crate::discipline::STOCK_CAR | crate::discipline::AMERICAN_OPENWHEEL)
        );
        judged.stock_car = self.discipline.as_deref() == Some(crate::discipline::STOCK_CAR);
        if let Some(e) = self.event(event) {
            judged.mandatory_stop = e.mandatory_stop.unwrap_or(judged.mandatory_stop);
            judged.params = e.params.over(&self.judged.params);
        }
        judged
    }

    /// The race length, in minutes, the judged minutes are written for: the
    /// event's, else the one the ruleset advises (DISC§6.1).
    pub fn reference_minutes(&self, event: Option<&str>) -> Option<u32> {
        self.event(event)
            .and_then(|e| e.race_minutes)
            .or_else(|| self.recommended.as_ref()?.race_minutes)
    }

    /// The length written for the round standing for the real one of
    /// `real_date`, its own or else the season's, in km.
    pub fn reference_km(&self, real_date: Option<&str>) -> Option<u32> {
        real_date
            .and_then(|d| self.real.as_ref()?.calendar.iter().find(|c| c.date == d)?.race_km)
            .or_else(|| self.recommended.as_ref()?.race_km)
    }

    /// The share of the written race a race of `race_minutes` plays, to which
    /// the judged minutes are brought (DISC§6.1); `None` keeps them as written.
    pub fn played_share(&self, event: Option<&str>, race_minutes: Option<f32>) -> Option<f64> {
        match (race_minutes, self.reference_minutes(event)) {
            (Some(real), Some(written)) if real > 0.0 && written > 0 => Some(f64::from(real) / f64::from(written)),
            _ => None,
        }
    }

    /// The points of a race finish: the race `race` (0-based) of a round of
    /// `races` races, in a field of `field` cars. A position the scale does
    /// not reach scores nothing, unless the ruleset's reach says otherwise;
    /// participation comes on top.
    pub fn finish_points(
        &self,
        kind: SessionKind,
        event: Option<&EventScale>,
        race: usize,
        races: usize,
        position: u32,
        field: u32,
    ) -> f64 {
        let own = (races > 1)
            .then(|| self.points_by_race.get(race))
            .flatten()
            .filter(|s| !s.is_empty());
        let event = event.map(|e| &e.points).filter(|s| !s.is_empty());
        let scale = if kind == SessionKind::SprintRace && !self.sprint_points.is_empty() {
            &self.sprint_points
        } else {
            event.or(own).unwrap_or(&self.points)
        };
        let listed = position.checked_sub(1).and_then(|i| scale.get(i as usize)).copied();
        let placed = match self.reach {
            _ if position == 0 => 0.0,
            ScaleReach::Listed => listed.unwrap_or(0.0),
            ScaleReach::RepeatLast | ScaleReach::RepeatLastFinishers => {
                listed.or_else(|| scale.last().copied()).unwrap_or(0.0)
            }
            ScaleReach::FieldSize => f64::from((field + 1).saturating_sub(position)),
        };
        placed + f64::from(self.participation_points)
    }

    /// The positions that score, for display: the scale up to its last
    /// non-zero value (CHAMP§9.2 — the screen stops there).
    pub fn scoring_positions(&self) -> usize {
        if self.reach != ScaleReach::Listed {
            return usize::MAX;
        }
        self.points.iter().rposition(|p| *p > 0.0).map_or(0, |i| i + 1)
    }

    /// The retained results on a calendar of `rounds` rounds: the real rule
    /// when the calendar has the real season's length, the same proportion,
    /// rounded to the nearest and never below one, otherwise (DISC§4.1).
    pub fn retained_rounds(&self, rounds: u32) -> RetainedRounds {
        match self.retained {
            Retained::All => RetainedRounds::All {
                dropped: self.dropped_results,
            },
            Retained::Best { n, of } => RetainedRounds::Best {
                n: share(n, rounds, of).clamp(1.min(rounds), rounds),
            },
            Retained::Halves { first, second } => {
                let whole = first.rounds + second.rounds;
                let f = share(first.rounds, rounds, whole).min(rounds);
                let s = rounds - f;
                let kept = |h: Half, n: u32| share(h.kept, n, h.rounds).clamp(1.min(n), n);
                RetainedRounds::Halves {
                    first: Half {
                        rounds: f,
                        kept: kept(first, f),
                    },
                    second: Half {
                        rounds: s,
                        kept: kept(second, s),
                    },
                }
            }
        }
    }
}

/// Every built-in ruleset: the seasons of every discipline (DISC§2).
pub fn builtins() -> Vec<Ruleset> {
    crate::discipline::rulesets().to_vec()
}

pub fn builtin_by_id(id: &str) -> Option<Ruleset> {
    crate::discipline::rulesets().iter().find(|r| r.id == id).cloned()
}

/// The default of a new championship: the latest Grand Prix season.
pub fn default_id() -> String {
    crate::discipline::rulesets()
        .iter()
        .filter(|r| r.discipline.as_deref() == Some(crate::discipline::GRAND_PRIX))
        .max_by_key(|r| r.season)
        .map(|r| r.id.clone())
        .expect("the Grand Prix seasons are built in")
}

/// The built-in ruleset of a discipline for a year, if there is one (DISC§7.1,
/// DISC§8).
pub fn builtin_for(discipline: &str, year: u16) -> Option<Ruleset> {
    crate::discipline::rulesets()
        .iter()
        .find(|r| r.discipline.as_deref() == Some(discipline) && r.season == Some(year))
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scale(points: &[f64]) -> Ruleset {
        Ruleset {
            points: points.to_vec(),
            ..Ruleset::default()
        }
    }

    /// CHAMP§9.2: a scale shorter than the grid gives zero after it, and a
    /// scale is never normalised.
    #[test]
    fn a_short_scale_gives_nothing_after_it() {
        let r = scale(&[9.0, 6.0, 4.0, 3.0, 2.0, 1.0]);
        assert_eq!(r.finish_points(SessionKind::Race, None, 0, 1, 1, 20), 9.0);
        assert_eq!(r.finish_points(SessionKind::Race, None, 0, 1, 6, 20), 1.0);
        assert_eq!(
            r.finish_points(SessionKind::Race, None, 0, 1, 7, 20),
            0.0,
            "beyond the scale"
        );
        assert_eq!(
            r.finish_points(SessionKind::Race, None, 0, 1, 0, 20),
            0.0,
            "no position 0"
        );
        let padded = scale(&[9.0, 6.0, 0.0, 0.0, 0.0]);
        assert_eq!(padded.points.len(), 5, "trailing zeros are kept");
        assert_eq!(
            padded.scoring_positions(),
            2,
            "the screen stops at the last that scores"
        );
    }

    /// DISC§4.5: a scale saved with whole points by an older version reads
    /// back the same, and a half point is kept.
    #[test]
    fn a_whole_scale_reads_and_a_half_point_is_kept() {
        let old: Ruleset = serde_json::from_str(r#"{"id":"x","name":"x","points":[10,8,6]}"#).expect("old body");
        assert_eq!(old.points, [10.0, 8.0, 6.0]);
        assert_eq!(
            scale(&[16.5, 12.0]).finish_points(SessionKind::Race, None, 0, 1, 1, 20),
            16.5
        );
    }

    /// A sprint uses its own scale when the ruleset has one.
    #[test]
    fn a_sprint_uses_its_own_scale() {
        let gp = builtin_by_id("builtin-gp-2025").expect("built in");
        assert_eq!(gp.finish_points(SessionKind::SprintRace, None, 0, 1, 1, 20), 8.0);
        assert_eq!(gp.finish_points(SessionKind::Race, None, 0, 1, 1, 20), 25.0);
        let old = builtin_by_id("builtin-gp-1988").unwrap();
        assert_eq!(
            old.finish_points(SessionKind::SprintRace, None, 0, 1, 1, 20),
            9.0,
            "no sprint scale: the race's"
        );
    }

    /// DISC§4.1: the real rule on a calendar of the real length, the same
    /// proportion otherwise — 11 of 16 is 6 of 8, never fewer than one.
    #[test]
    fn retained_results_follow_the_calendar() {
        let r = builtin_by_id("builtin-gp-1988").unwrap();
        assert_eq!(r.retained_rounds(16), RetainedRounds::Best { n: 11 }, "the real season");
        assert_eq!(r.retained_rounds(8), RetainedRounds::Best { n: 6 }, "5.5 rounds up");
        assert_eq!(r.retained_rounds(1), RetainedRounds::Best { n: 1 }, "never zero");
        assert_eq!(
            r.retained_rounds(30),
            RetainedRounds::Best { n: 21 },
            "longer: same share"
        );
        assert_eq!(
            builtin_by_id("builtin-gp-2000").unwrap().retained_rounds(5),
            RetainedRounds::All { dropped: 0 }
        );
    }

    /// DISC§4.1: a season cut in two keeps the share of its halves and of what
    /// each retains.
    #[test]
    fn halves_keep_their_share() {
        // 1967: 5 of the first 6, 4 of the last 5.
        let r = builtin_by_id("builtin-gp-1967").unwrap();
        let real = Half { rounds: 6, kept: 5 };
        assert_eq!(
            r.retained_rounds(11),
            RetainedRounds::Halves {
                first: real,
                second: Half { rounds: 5, kept: 4 }
            }
        );
        // 8 rounds: 8×6/11 = 4.36 → 4 and 4; 5/6×4 = 3.33 → 3; 4/5×4 = 3.2 → 3.
        assert_eq!(
            r.retained_rounds(8),
            RetainedRounds::Halves {
                first: Half { rounds: 4, kept: 3 },
                second: Half { rounds: 4, kept: 3 }
            }
        );
    }

    /// The default of a new championship is a Grand Prix season, and a year
    /// finds its season.
    #[test]
    fn a_year_finds_its_season() {
        assert!(builtin_by_id(&default_id()).is_some(), "the default exists");
        let r = builtin_for(crate::discipline::GRAND_PRIX, 1988).expect("1988 is shipped");
        assert_eq!(r.id, "builtin-gp-1988");
        assert!(
            builtin_for(crate::discipline::GRAND_PRIX, 1949).is_none(),
            "no season before 1950"
        );
    }

    /// A user ruleset written before the disciplines reads back unchanged.
    #[test]
    fn an_older_user_ruleset_reads_back() {
        let old = r#"{"id":"rs-1","name":"Mine","points":[10,6,4],"sprint_points":[],
            "participation_points":0,"pole_points":1,"fastest_lap_points":0,
            "dropped_results":2,"team":{"best_per_session":null},"builtin":false}"#;
        let r: Ruleset = serde_json::from_str(old).expect("reads");
        assert_eq!(r.dropped_results, 2, "the drops survive");
        assert_eq!(r.retained_rounds(10), RetainedRounds::All { dropped: 2 });
        assert_eq!(r.last_round_factor, 1.0, "no factor: the last round counts once");
        assert!(!r.team.makes_title, "the drivers' title is the official one");
        assert!(r.discipline.is_none());
    }

    /// DISC§6.4: a ruleset saved before the safety car reads without one, and
    /// the app is sent none.
    #[test]
    fn a_ruleset_saved_before_the_safety_car_has_none() {
        let r: Ruleset = serde_json::from_value(serde_json::json!({
            "id": "mine", "name": "Mine", "points": [10, 6],
            "judged": { "track_limits": true, "rolling_start": true, "params": { "drs_gap_ms": 800 } }
        }))
        .expect("reads");
        assert!(!r.judged.safety_car, "no safety car");
        assert_eq!(r.judged.params.safety_car_lapped, None, "no variant");
        assert!(
            crate::stewarding::sanctions(&r.judged, None).safety_car.is_none(),
            "nothing for the app"
        );
        assert!(
            r.judged.track_limits && r.judged.rolling_start,
            "the rest read as written"
        );
    }

    /// DISC§12: a ruleset saved before the prototypes reads with no full
    /// qualifying scale, every class and category tabled, no fuel to judge.
    #[test]
    fn a_ruleset_saved_before_the_prototypes_reads_as_before() {
        let r: Ruleset = serde_json::from_value(serde_json::json!({
            "id": "mine", "name": "Mine", "points": [10, 6], "qualifying_points": 1,
            "car_classes": [{ "id": "gt3", "tags": ["gt3"] }],
            "events": [{ "id": "6h", "race_minutes": 360 }]
        }))
        .expect("reads");
        assert!(r.qualifying_scale.is_empty() && r.qualifying_points == 1);
        assert_eq!(r.class_tables, None, "tables as the classes deduce them");
        assert!(r.fuel.is_empty() && !r.judged.fuel_allocation);
        assert_eq!(r.car_classes[0].qualifying_category, None);
        assert_eq!(r.events[0].race_km, None);
    }

    /// CHAMP§7: a user's ruleset saved before the real seasons' data reads
    /// with none.
    #[test]
    fn a_ruleset_saved_before_the_real_season_data_reads_with_none() {
        let r: Ruleset = serde_json::from_value(serde_json::json!({
            "id": "mine", "name": "Mine", "points": [10, 6]
        }))
        .unwrap();
        assert_eq!(r.real, None, "no real season");
    }

    /// CHAMP§14.1bis: a user's ruleset saved before the frieze's years reads
    /// with none, a band of no year.
    #[test]
    fn a_ruleset_saved_before_its_years_reads_with_none() {
        let r: Ruleset = serde_json::from_value(serde_json::json!({
            "id": "mine", "name": "Mine", "points": [10, 6]
        }))
        .unwrap();
        assert_eq!(r.years, None, "no years");
    }

    /// CHAMP§7: a real round may carry its own race length; one saved
    /// before it had one reads without, and keeps the weekend's.
    #[test]
    fn a_real_round_reads_with_or_without_its_own_race_length() {
        let read = |v: serde_json::Value| serde_json::from_value::<RealRound>(v).unwrap();
        let old = read(serde_json::json!({ "track": "Spa", "date": "2024-05-11" }));
        assert_eq!((old.race_minutes, old.race_km), (None, None), "the weekend's length");
        let six = read(serde_json::json!({ "track": "Spa", "date": "2024-05-11", "race_minutes": 360 }));
        assert_eq!(six.race_minutes, Some(360), "six hours of its own");
        let qatar = read(serde_json::json!({ "track": "Lusail", "date": "2024-03-02", "race_km": 1812 }));
        assert_eq!(qatar.race_km, Some(1812), "1812 km of its own");
    }

    /// CHAMP§5.1: a real round saved before events had names reads without
    /// one; every shipped Grand Prix has its own, no two alike in a season.
    #[test]
    fn a_real_round_reads_with_or_without_its_events_name() {
        let old: RealRound =
            serde_json::from_value(serde_json::json!({ "track": "Spa", "date": "2024-05-11" })).unwrap();
        assert_eq!(old.name, None);
        let gp = crate::discipline::rulesets()
            .iter()
            .filter(|r| r.id.starts_with("builtin-gp-"));
        let mut calendars = 0;
        for r in gp {
            let rounds = r.real.as_ref().map(|real| real.calendar.as_slice()).unwrap_or_default();
            let names: std::collections::BTreeSet<_> = rounds.iter().filter_map(|c| c.name.clone()).collect();
            assert_eq!(names.len(), rounds.len(), "{}: a round without a name of its own", r.id);
            calendars += usize::from(!rounds.is_empty());
        }
        assert!(calendars >= 9, "the Grand Prix calendars are there: {calendars}");
    }

    /// CHAMP§7: no shipped real round says its race length twice.
    #[test]
    fn no_shipped_real_round_has_both_a_race_time_and_a_race_distance() {
        for r in crate::discipline::rulesets() {
            for c in r.real.iter().flat_map(|real| &real.calendar) {
                assert!(
                    c.race_minutes.is_none() || c.race_km.is_none(),
                    "{}: {} has both",
                    r.id,
                    c.track
                );
            }
        }
    }

    /// DISC§6: a user's ruleset saved before the rules had parameters reads
    /// with every parameter at the season's usual value.
    #[test]
    fn a_ruleset_saved_without_parameters_reads_with_none() {
        let r: Ruleset = serde_json::from_value(serde_json::json!({
            "id": "mine", "name": "Mine", "points": [10, 6],
            "judged": { "track_limits": true }
        }))
        .unwrap();
        assert!(r.judged.track_limits);
        assert_eq!(r.judged.params, JudgedParams::default(), "nothing set");
    }

    /// DISC§4.2, DISC§4.8, DISC§4.9, DISC§6.3: a user's ruleset saved before
    /// the American disciplines reads as before: its scale as written, a
    /// standing start, no stage, no final phase.
    #[test]
    fn a_ruleset_saved_before_the_american_disciplines_reads_as_before() {
        let r: Ruleset = serde_json::from_value(serde_json::json!({
            "id": "mine", "name": "Mine", "points": [10, 6],
            "judged": { "jump_start": true },
            "events": [{ "id": "6h", "race_minutes": 360 }]
        }))
        .unwrap();
        assert_eq!(r.reach, ScaleReach::Listed);
        assert_eq!(
            r.finish_points(SessionKind::Race, None, 0, 1, 3, 20),
            0.0,
            "past the scale: nothing"
        );
        assert!(!r.judged.rolling_start, "a standing start");
        assert!(r.stages.is_empty() && r.playoffs.is_none() && r.win_points == 0);
        assert!(r.retained_by_table.is_empty() && r.back_of_grid.is_none());
        assert!(r.events[0].qualifying_scale.is_empty());
    }
}
