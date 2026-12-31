//! The entities of a championship, as the application stores them (CHAMP§3).
//!
//! Ids are strings the application draws at random: a championship exported
//! from one machine and imported on another keeps its ids, and nothing in it
//! collides with what is already there (CHAMP§12).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::conditions::{ConditionOverrides, SeasonConditions};
use crate::format::SessionKind;
use crate::grid::GridRule;
use crate::weekend::{flatten, LegacyLaunch};
use pitbox_weather::archive::WeatherArchive;

/// CHAMP§3: a draft is prepared (or proposed by an importer) and not run yet;
/// an active season is being run; a finished one is kept for its standings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChampionshipState {
    #[default]
    Draft,
    Active,
    Finished,
}

impl ChampionshipState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Finished => "finished",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "active" => Self::Active,
            "finished" => Self::Finished,
            _ => Self::Draft,
        }
    }
}

/// What the season sets for every round (CHAMP§5.3). Stored as one JSON
/// object: every field has a default, so a setting added later reads from an
/// older row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, from = "SettingsIn")]
pub struct SeasonSettings {
    /// The weekend applied to every round that does not have its own
    /// (CHAMP§6.1): its sessions, with the days and start times of its model.
    pub format: Vec<Session>,
    /// The weekend spread over its days (CHAMP§14.2): the days and start times
    /// of `format` apply to the rounds that follow it. Off, everything runs on
    /// the race's day, chained.
    pub spread: bool,
    pub conditions: SeasonConditions,
    /// The grid rule of a race that does not name its own (CHAMP§8.2).
    pub grid: GridRule,
    /// Reverse only for the second race of a weekend (CHAMP§8.1): the first
    /// race of a round then starts from its qualifying, or the standings.
    pub reverse_second_race_only: bool,
    /// Grid penalties carried to the next session whose grid Pit Box builds
    /// (CHAMP§8.1, CHAMP§10.2).
    pub carry_grid_penalties: bool,
    /// The 107 % rule at the grids Pit Box builds from a qualifying (DISC§9.3).
    pub rule_107: bool,
    /// AI strength: a centre and a spread, as on the session screen.
    pub ai_level: u32,
    pub ai_spread: u32,
    pub aggression: u32,
    pub aggression_spread: u32,
    /// The season's music (CHAMP§14.6): owned by the application's music,
    /// opaque here — sources by screen, and the hints an import brought.
    pub music: Option<serde_json::Value>,
    /// The first round's date, `YYYY-MM-DD` (CHAMP§5.6). `None`: the second
    /// Sunday of March of the year the library dates the season by.
    pub first_date: Option<String>,
    /// Days between two rounds a date is given to (CHAMP§5.6).
    pub cadence_days: u32,
    /// The qualifying session of an AI teammate of the player's car, under a
    /// ruleset that qualifies by driver (DISC§11.3).
    pub teammate_qualifying: crate::crew::TeammateQualifying,
    /// How far the driver categories' AI bands are moved from the ruleset's
    /// (CHAMP§14.1bis): every band together, within the game's range. 0 in a
    /// season saved before it.
    pub category_shift: i32,
}

impl Default for SeasonSettings {
    fn default() -> Self {
        Self {
            format: crate::format::Template::GrandPrix.sessions(),
            spread: false,
            conditions: SeasonConditions::default(),
            grid: GridRule::Qualifying,
            reverse_second_race_only: false,
            carry_grid_penalties: false,
            rule_107: false,
            ai_level: 95,
            ai_spread: 0,
            aggression: 0,
            aggression_spread: 0,
            music: None,
            first_date: None,
            cadence_days: crate::calendar::DEFAULT_CADENCE_DAYS,
            teammate_qualifying: Default::default(),
            category_shift: 0,
        }
    }
}

/// A season's weekend as stored: sessions, or the launches of an earlier
/// version (CHAMP§3).
#[derive(Deserialize)]
#[serde(untagged)]
enum FormatIn {
    Sessions(Vec<Session>),
    Launches(Vec<LegacyLaunch>),
}

/// The settings as read: an earlier version's format is flattened, and a
/// season whose weekend had several launches keeps them spread — it runs as
/// it ran.
#[derive(Deserialize, Default)]
#[serde(default)]
struct SettingsIn {
    format: Option<FormatIn>,
    spread: Option<bool>,
    #[serde(flatten)]
    rest: SettingsRest,
}

/// Every setting but the weekend, read as it is.
#[derive(Deserialize)]
#[serde(default)]
struct SettingsRest {
    conditions: SeasonConditions,
    grid: GridRule,
    reverse_second_race_only: bool,
    carry_grid_penalties: bool,
    rule_107: bool,
    ai_level: u32,
    ai_spread: u32,
    aggression: u32,
    aggression_spread: u32,
    music: Option<serde_json::Value>,
    first_date: Option<String>,
    cadence_days: u32,
    teammate_qualifying: crate::crew::TeammateQualifying,
    category_shift: i32,
}

impl Default for SettingsRest {
    fn default() -> Self {
        let d = SeasonSettings::default();
        Self {
            conditions: d.conditions,
            grid: d.grid,
            reverse_second_race_only: d.reverse_second_race_only,
            carry_grid_penalties: d.carry_grid_penalties,
            rule_107: d.rule_107,
            ai_level: d.ai_level,
            ai_spread: d.ai_spread,
            aggression: d.aggression,
            aggression_spread: d.aggression_spread,
            music: d.music,
            first_date: d.first_date,
            cadence_days: d.cadence_days,
            teammate_qualifying: d.teammate_qualifying,
            category_shift: d.category_shift,
        }
    }
}

impl From<SettingsIn> for SeasonSettings {
    fn from(i: SettingsIn) -> Self {
        let (format, was_spread) = match i.format {
            None => (crate::format::Template::GrandPrix.sessions(), false),
            Some(FormatIn::Sessions(s)) => (s, false),
            Some(FormatIn::Launches(l)) => (flatten(&l).0, l.len() > 1),
        };
        let r = i.rest;
        Self {
            format,
            spread: i.spread.unwrap_or(was_spread),
            conditions: r.conditions,
            grid: r.grid,
            reverse_second_race_only: r.reverse_second_race_only,
            carry_grid_penalties: r.carry_grid_penalties,
            rule_107: r.rule_107,
            ai_level: r.ai_level,
            ai_spread: r.ai_spread,
            aggression: r.aggression,
            aggression_spread: r.aggression_spread,
            music: r.music,
            first_date: r.first_date,
            cadence_days: r.cadence_days,
            teammate_qualifying: r.teammate_qualifying,
            category_shift: r.category_shift,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Championship {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// Where the season comes from (calendar, points, entry list) and the
    /// liberties taken, as the AI connector wrote them (MCP§5). The user may
    /// edit them like the description.
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub state: ChampionshipState,
    /// A built-in ruleset (`builtin-…`) or one of the user's.
    pub ruleset_id: String,
    /// The teams entered, strongest first: the order the hierarchy editor
    /// spreads ballast along (CHAMP§4.2).
    #[serde(default)]
    pub team_ids: Vec<String>,
    #[serde(default)]
    pub settings: SeasonSettings,
    /// Content Manager's grid generator, kept as read (CHAMP§7.1, CHAMP§11.6).
    #[serde(default)]
    pub generator: Option<serde_json::Value>,
    /// What an import read and keeps without effect on the model (CHAMP§11.7):
    /// `maxCars`, `difficulty`, `championshipRankingGoal`, the source file.
    #[serde(default)]
    pub source: Option<serde_json::Value>,
    #[serde(default)]
    pub rounds: Vec<Round>,
    #[serde(default)]
    pub entries: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "RoundIn")]
pub struct Round {
    pub id: String,
    pub track_id: String,
    #[serde(default)]
    pub track_layout: Option<String>,
    /// `YYYY-MM-DD`, once settled (CHAMP§5.6): every round has one, and the
    /// rounds are in its order. `None` only on the way in (a `.champ`, a draft
    /// of the AI connector), which `calendar::settle` dates.
    #[serde(default)]
    pub date: Option<String>,
    /// A date written as free text (« Mai 1966 ») by an older version or in a
    /// proposed draft, kept to be shown beside the date given (CHAMP§5.5).
    #[serde(default)]
    pub date_note: Option<String>,
    /// The date the real season ran the round, `YYYY-MM-DD`, kept so that
    /// spaced dates can be put back (CHAMP§5.6). `None`: a round of no real
    /// season, or one saved before it was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub real_date: Option<String>,
    /// The round's own name (« Australian GP »), when its author gave one.
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub overrides: ConditionOverrides,
    /// The round's weather seed (CHAMP§13.1): every launch derives its own.
    /// A string in JSON: the frontend reads numbers as doubles, and a seed
    /// rounded on its way back no longer replays the round (METEO§5.5).
    #[serde(with = "pitbox_weather::plan::seed_string")]
    pub weather_seed: u64,
    /// The real weather of the round's track and date, read once from the
    /// archive and kept, never read again at launch (CHAMP§5.5): an archive
    /// does not change after the fact, and a round replays as it ran.
    #[serde(default)]
    pub real_weather: Option<WeatherArchive>,
    /// The round has its own weekend; otherwise `sessions` follows the
    /// season's format and is rewritten when it changes.
    #[serde(default)]
    pub format_overridden: bool,
    /// What each day of the weekend overrides, by its offset from the
    /// round's date (CHAMP§5.3): the launches of one day share it.
    #[serde(default)]
    pub days: BTreeMap<i32, ConditionOverrides>,
    /// The event of the ruleset the round runs (DISC§4.5): its scale and its
    /// points on the way. `None`, or an event the ruleset lacks: the usual scale.
    #[serde(default)]
    pub event: Option<String>,
    /// The season's `teammate_qualifying`, for this round (DISC§11.3).
    #[serde(default)]
    pub teammate_qualifying: Option<crate::crew::TeammateQualifying>,
    /// The round counts this many times the points of its races (DISC§14.2,
    /// DISC§4.2): over its event's factor and the ruleset's
    /// `last_round_factor`. A decimal (1.3, a half); an earlier version's
    /// whole number reads as is. `None`: as the ruleset says.
    #[serde(default)]
    pub points_factor: Option<f64>,
    /// The weekend's sessions, in order (CHAMP§6); the launches follow.
    pub sessions: Vec<Session>,
}

/// A round as read: an earlier version's launches are flattened (CHAMP§3).
#[derive(Deserialize)]
struct RoundIn {
    id: String,
    track_id: String,
    #[serde(default)]
    track_layout: Option<String>,
    #[serde(default)]
    date: Option<String>,
    #[serde(default)]
    date_note: Option<String>,
    #[serde(default)]
    real_date: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    overrides: ConditionOverrides,
    #[serde(with = "pitbox_weather::plan::seed_string")]
    weather_seed: u64,
    #[serde(default)]
    real_weather: Option<WeatherArchive>,
    #[serde(default)]
    format_overridden: bool,
    #[serde(default)]
    days: BTreeMap<i32, ConditionOverrides>,
    #[serde(default)]
    event: Option<String>,
    #[serde(default)]
    teammate_qualifying: Option<crate::crew::TeammateQualifying>,
    #[serde(default)]
    points_factor: Option<f64>,
    #[serde(default)]
    sessions: Option<Vec<Session>>,
    #[serde(default)]
    launches: Option<Vec<LegacyLaunch>>,
}

impl From<RoundIn> for Round {
    fn from(r: RoundIn) -> Self {
        let (sessions, days) = match (r.sessions, r.launches) {
            (Some(s), _) => (s, r.days),
            (None, Some(l)) => flatten(&l),
            (None, None) => (Vec::new(), r.days),
        };
        Self {
            id: r.id,
            track_id: r.track_id,
            track_layout: r.track_layout,
            date: r.date,
            date_note: r.date_note,
            real_date: r.real_date,
            name: r.name,
            overrides: r.overrides,
            weather_seed: r.weather_seed,
            real_weather: r.real_weather,
            format_overridden: r.format_overridden,
            days,
            sessions,
            event: r.event,
            teammate_qualifying: r.teammate_qualifying,
            points_factor: r.points_factor,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub kind: SessionKind,
    /// Minutes for practice and qualifying, laps for a race. `None` takes the
    /// season's (or, for a race, the round's laps).
    #[serde(default)]
    pub duration: Option<u32>,
    /// The race's own grid rule; `None` takes the season's.
    #[serde(default)]
    pub grid: Option<GridRule>,
    /// Days from the round's date, never after it: 0 the race's day, -1 the
    /// day before (CHAMP§6.3). `None`: the weekend's default, else the
    /// previous session's day.
    #[serde(default)]
    pub day: Option<i32>,
    /// A start of its own, clock hours: the session then opens a launch
    /// (CHAMP§6). `None`: chained to the previous session, or the day's time
    /// when it opens one anyway.
    #[serde(default)]
    pub start_hours: Option<f32>,
    /// A qualifying classified in this many groups (DISC§14.3): the cars
    /// run together, and a grid read from it takes each group in turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups: Option<u32>,
    /// Where its day and start come from when nobody typed them: they then
    /// apply only while the season spreads its weekend (CHAMP§6.3). `None`:
    /// set by hand, or by a version that did not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placed: Option<Placed>,
}

/// Where a session's day and start come from (CHAMP§6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Placed {
    /// The template's: a plausible hour no source gives.
    Typical,
    /// The real season's timetable.
    Sourced,
    /// The real season's, from one source that does not say whether it is the
    /// scheduled hour (`RealRound::race_start_unconfirmed`).
    Unconfirmed,
}

impl Session {
    pub fn new(kind: SessionKind, duration: Option<u32>) -> Self {
        Self {
            kind,
            duration,
            grid: None,
            day: None,
            start_hours: None,
            groups: None,
            placed: None,
        }
    }
}

/// A field of an entry the user typed by hand, which a new spread or a new
/// generation asks before overwriting (CHAMP§4.2, CHAMP§7.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HandField {
    Ballast,
    Restrictor,
    Car,
    Skin,
    Name,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    #[serde(default)]
    pub is_player: bool,
    /// Empty for the player and for an `Auto` name: the livery's driver then.
    #[serde(default)]
    pub driver_name: String,
    /// As written by the author (CHAMP§11.5); resolved to a country for the
    /// flag on display only.
    #[serde(default)]
    pub nationality: Option<String>,
    pub car_id: String,
    #[serde(default)]
    pub skin: Option<String>,
    #[serde(default)]
    pub team_id: Option<String>,
    #[serde(default)]
    pub ballast: u32,
    #[serde(default)]
    pub restrictor: u32,
    /// `None` is `Auto`: the season's band.
    #[serde(default)]
    pub ai_level: Option<u32>,
    #[serde(default)]
    pub aggression: Option<u32>,
    #[serde(default)]
    pub hand_edited: Vec<HandField>,
    /// Its car class when the ruleset has several (CHAMP§7.3): set by hand,
    /// else deduced from the car when the season is read.
    #[serde(default)]
    pub car_class: Option<String>,
    /// Its driver category, chosen.
    #[serde(default)]
    pub category: Option<String>,
    /// Its teammates, after its own driver (CHAMP§7.4): the whole season's
    /// crew. Empty: a driver alone.
    #[serde(default)]
    pub crew: Vec<CrewMember>,
    /// Outside the classification (DISC§4.7): it races and scores nothing,
    /// its points going to the next car.
    #[serde(default)]
    pub guest: bool,
}

/// A teammate of a crew (CHAMP§7.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrewMember {
    pub name: String,
    /// `None`: the entry's own level.
    #[serde(default)]
    pub ai_level: Option<u32>,
    /// Driven by a player: in qualifying, they drive their own session
    /// (DISC§11.3); in the race, AC cannot change driver at the wheel, so the
    /// car is driven on autopilot under their name (DISC§6.2).
    #[serde(default)]
    pub human: bool,
}

/// One car's line in one session run (CHAMP§3, `championship_result`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResultLine {
    pub round_id: String,
    /// The session's rank in its round (CHAMP§3).
    pub session: usize,
    pub kind: SessionKind,
    pub entry_id: String,
    /// 1-based, as the game classified.
    pub position: u32,
    pub laps: u32,
    #[serde(default)]
    pub best_lap_ms: Option<u32>,
    pub total_ms: u64,
    #[serde(default)]
    pub dnf: bool,
    /// Laps the car led, read from the game's laps (DISC§10.2); 0 outside a
    /// race.
    #[serde(default)]
    pub laps_led: u32,
    /// When the car completed each of its laps, from the start, in a race:
    /// its order at a share of the race comes from it (DISC§4.5).
    #[serde(default)]
    pub lap_ends_ms: Vec<u64>,
    /// The second best valid lap, in a qualifying (DISC§14.3): a grid may
    /// be set on it.
    #[serde(default)]
    pub second_best_lap_ms: Option<u32>,
    /// The leader's lap each stage of a race ended on, in order, as the
    /// referee saw it (DISC§4.8): a caution near the end of a stage ends it
    /// early. Empty, or short: the stage's scheduled lap.
    #[serde(default)]
    pub stage_laps: Vec<u32>,
    /// The player, in a race drawn without them or a qualifying they passed
    /// (CHAMP§14.4bis): not a retirement, and no points, even where every
    /// starter scores.
    #[serde(default)]
    pub absent: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PenaltyKind {
    /// Seconds added to the race time.
    TimeAdded {
        seconds: u32,
    },
    /// Places lost at the finish.
    PlacesAtFinish {
        places: u32,
    },
    /// Championship points taken away.
    PointsDeducted {
        points: u32,
    },
    /// Places lost on the grid of the next session whose grid Pit Box builds.
    GridPlaces {
        places: u32,
    },
    Disqualified,
    /// Scored no more to the end (DISC§6.6): out of the classification as
    /// disqualified, under the American series' own word. `after`: the laps
    /// scored before; absent in a penalty of an earlier version.
    NotScored {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<u32>,
    },
    /// Laps run while the scoring was stopped (DISC§6.6), before it resumed:
    /// not counted. `after`: the laps scored before them.
    LapsLost {
        laps: u32,
        after: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PenaltySource {
    #[default]
    Manual,
    Auto,
}

/// CHAMP§10.2: driver · session · type · value · reason · source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Penalty {
    pub id: String,
    pub entry_id: String,
    pub round_id: String,
    /// The session's rank in its round (CHAMP§3).
    pub session: usize,
    pub kind: PenaltyKind,
    #[serde(default)]
    pub reason: String,
    #[serde(default)]
    pub source: PenaltySource,
}

/// A team, a library entity on a par with brands (CHAMP§4): reused from one
/// season to the next, never owned by a championship.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Team {
    pub id: String,
    pub name: String,
    /// `#rrggbb`.
    pub color: String,
    #[serde(default)]
    pub has_logo: bool,
}

impl Round {
    /// The real-weather reading, if it is still the one of this round's
    /// track and date and goes back to its first day (CHAMP§5.5): a round
    /// moved elsewhere or to another day has none, and a weekend that gained
    /// an earlier day reads again.
    pub fn current_real_weather(&self, settings: &SeasonSettings) -> Option<&WeatherArchive> {
        let first = self.days_run(settings).first().copied().unwrap_or(0);
        self.real_weather.as_ref().filter(|a| {
            a.is_for(&self.track_id, self.track_layout.as_deref(), self.date.as_deref())
                && i64::from(a.days_before) >= -i64::from(first)
        })
    }

    /// The real weather of day \`day\` of the weekend: the kept reading, seen
    /// from that day (CHAMP§5.5).
    pub fn day_real_weather(&self, settings: &SeasonSettings, day: i32) -> Option<WeatherArchive> {
        let archive = self.current_real_weather(settings)?;
        let date = crate::calendar::parse(archive.date.as_str())?;
        let back = u32::try_from(-day).ok()?;
        let on = date - chrono::Duration::days(i64::from(back));
        archive.day_before(back, crate::calendar::format(on))
    }
}

impl Championship {
    pub fn round(&self, id: &str) -> Option<&Round> {
        self.rounds.iter().find(|r| r.id == id)
    }

    pub fn entry(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    pub fn player(&self) -> Option<&Entry> {
        self.entries.iter().find(|e| e.is_player)
    }
}

#[cfg(test)]
mod real_date_tests {
    use super::Round;

    /// CHAMP§5.6: a round saved before the real date was kept has none.
    #[test]
    fn a_round_saved_without_a_real_date_reads_as_before() {
        let old = r#"{"id":"r1","track_id":"spa","date":"2026-03-08","weather_seed":"1","sessions":[]}"#;
        let round: Round = serde_json::from_str(old).expect("the old format");
        assert_eq!(round.real_date, None, "no real date invented");
        assert_eq!(round.date.as_deref(), Some("2026-03-08"), "its date stays");
        let written = serde_json::to_string(&round).unwrap();
        assert!(!written.contains("real_date"), "and none is written");
    }
}
