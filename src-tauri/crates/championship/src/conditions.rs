//! Season settings and round overrides (CHAMP§5.3): a round inherits every
//! condition of the season and may override it; a day of its weekend may override its
//! round's. Every value read says where it came from — that line under each
//! field is what makes the screen readable.

use serde::{Deserialize, Serialize};

use crate::format::SessionKind;

/// The weather of a launch: a weather folder, a plan of the library
/// (METEO§4) — referenced, never copied —, or the weather the round's track
/// really had on the round's date (CHAMP§5.5).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WeatherChoice {
    Simple {
        weather: String,
    },
    Plan {
        id: String,
        /// Last known name, shown if the plan has disappeared.
        name: String,
    },
    /// The hours read from the archive are kept with the round
    /// (`Round::real_weather`): this only says to run them.
    Real,
}

impl Default for WeatherChoice {
    fn default() -> Self {
        // The one weather every installation has.
        WeatherChoice::Simple {
            weather: "3_clear".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SeasonConditions {
    pub practice_min: u32,
    pub qualifying_min: u32,
    pub race_laps: u32,
    pub weather: WeatherChoice,
    pub time_hours: f32,
    /// `None`: implied by the weather, as on the session screen.
    pub ambient_c: Option<i32>,
    pub road_c: Option<i32>,
    /// A track state as the session screen stores it (`TrackStateRef`),
    /// opaque here. `None`: the game's default.
    pub track_state: Option<serde_json::Value>,
    /// `None`: not set — never read as a stopped clock (CHAMP§11.7).
    pub time_multiplier: Option<u32>,
    /// How long the weather runs when a race has no known length, in minutes
    /// (METEO§2.2, CHAMP§5.5). `None`: an hour.
    pub weather_minutes: Option<u32>,
    /// Tyre wear and fuel consumption are the real ones multiplied by the time
    /// multiplier (CHAMP§5.3): `fuel_rate` and `tyre_wear` are then not read.
    /// `None`: they do not follow it.
    pub wear_follows_time: Option<bool>,
    /// The simulation's rates in percent and the tyre blankets, as the
    /// session screen sets them (CHAMP§5.3). `None`: the player's own, read
    /// from the session screen at launch — what every season did before they
    /// could be set here.
    pub damage: Option<u32>,
    pub fuel_rate: Option<u32>,
    pub tyre_wear: Option<u32>,
    pub tyre_blankets: Option<bool>,
}

impl Default for SeasonConditions {
    fn default() -> Self {
        Self {
            practice_min: 20,
            qualifying_min: 10,
            race_laps: 10,
            weather: WeatherChoice::default(),
            time_hours: 13.0,
            ambient_c: None,
            road_c: None,
            track_state: None,
            time_multiplier: None,
            weather_minutes: None,
            wear_follows_time: None,
            damage: None,
            fuel_rate: None,
            tyre_wear: None,
            tyre_blankets: None,
        }
    }
}

impl SeasonConditions {
    /// What a new season starts with beyond the defaults read from older ones
    /// (CHAMP§5.3): wear and fuel follow the time multiplier, so a shortened
    /// race keeps its pit strategy. Not in `Default`: a season saved before
    /// the setting existed reads as it ran. A rate already chosen is kept: following
    /// the time would leave it unread.
    pub fn for_new_season(mut self) -> Self {
        let chosen = self.fuel_rate.is_some() || self.tyre_wear.is_some();
        self.wear_follows_time.get_or_insert(!chosen);
        self
    }
}

/// What a round or a day of its weekend changes. Absent = inherited.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConditionOverrides {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub practice_min: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qualifying_min: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub race_laps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weather: Option<WeatherChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_hours: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ambient_c: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub road_c: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track_state: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_multiplier: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weather_minutes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wear_follows_time: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub damage: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fuel_rate: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tyre_wear: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tyre_blankets: Option<bool>,
}

impl ConditionOverrides {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Where a value comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    Season,
    Round,
    Day,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sourced<T> {
    pub value: T,
    pub from: Origin,
}

/// Every condition of one day of a weekend, resolved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resolved {
    pub practice_min: Sourced<u32>,
    pub qualifying_min: Sourced<u32>,
    pub race_laps: Sourced<u32>,
    pub weather: Sourced<WeatherChoice>,
    pub time_hours: Sourced<f32>,
    pub ambient_c: Sourced<Option<i32>>,
    pub road_c: Sourced<Option<i32>>,
    pub track_state: Sourced<Option<serde_json::Value>>,
    pub time_multiplier: Sourced<Option<u32>>,
    pub weather_minutes: Sourced<Option<u32>>,
    pub wear_follows_time: Sourced<Option<bool>>,
    pub damage: Sourced<Option<u32>>,
    pub fuel_rate: Sourced<Option<u32>>,
    pub tyre_wear: Sourced<Option<u32>>,
    pub tyre_blankets: Sourced<Option<bool>>,
}

fn pick<T: Clone>(season: T, round: Option<&T>, day: Option<&T>) -> Sourced<T> {
    match (day, round) {
        (Some(v), _) => Sourced {
            value: v.clone(),
            from: Origin::Day,
        },
        (None, Some(v)) => Sourced {
            value: v.clone(),
            from: Origin::Round,
        },
        (None, None) => Sourced {
            value: season,
            from: Origin::Season,
        },
    }
}

/// Season, then round, then day: the nearest override wins (CHAMP§5.3).
pub fn resolve(season: &SeasonConditions, round: &ConditionOverrides, day: &ConditionOverrides) -> Resolved {
    // An optional season value overridden below becomes `Some`.
    fn opt<T: Clone>(season: &Option<T>, round: &Option<T>, day: &Option<T>) -> Sourced<Option<T>> {
        let r = round.as_ref().map(|v| Some(v.clone()));
        let l = day.as_ref().map(|v| Some(v.clone()));
        pick(season.clone(), r.as_ref(), l.as_ref())
    }
    Resolved {
        practice_min: pick(
            season.practice_min,
            round.practice_min.as_ref(),
            day.practice_min.as_ref(),
        ),
        qualifying_min: pick(
            season.qualifying_min,
            round.qualifying_min.as_ref(),
            day.qualifying_min.as_ref(),
        ),
        race_laps: pick(season.race_laps, round.race_laps.as_ref(), day.race_laps.as_ref()),
        weather: pick(season.weather.clone(), round.weather.as_ref(), day.weather.as_ref()),
        time_hours: pick(season.time_hours, round.time_hours.as_ref(), day.time_hours.as_ref()),
        ambient_c: opt(&season.ambient_c, &round.ambient_c, &day.ambient_c),
        road_c: opt(&season.road_c, &round.road_c, &day.road_c),
        track_state: opt(&season.track_state, &round.track_state, &day.track_state),
        time_multiplier: opt(&season.time_multiplier, &round.time_multiplier, &day.time_multiplier),
        weather_minutes: opt(&season.weather_minutes, &round.weather_minutes, &day.weather_minutes),
        wear_follows_time: opt(
            &season.wear_follows_time,
            &round.wear_follows_time,
            &day.wear_follows_time,
        ),
        damage: opt(&season.damage, &round.damage, &day.damage),
        fuel_rate: opt(&season.fuel_rate, &round.fuel_rate, &day.fuel_rate),
        tyre_wear: opt(&season.tyre_wear, &round.tyre_wear, &day.tyre_wear),
        tyre_blankets: opt(&season.tyre_blankets, &round.tyre_blankets, &day.tyre_blankets),
    }
}

impl Resolved {
    /// A session's length: its own, else the condition for its kind —
    /// minutes for practice and qualifying, laps for a race.
    pub fn duration_of(&self, kind: SessionKind, own: Option<u32>) -> u32 {
        own.unwrap_or(match kind {
            SessionKind::Practice => self.practice_min.value,
            SessionKind::Qualifying | SessionKind::QualifyingByExit | SessionKind::OneLapQualifying => {
                self.qualifying_min.value
            }
            SessionKind::Race | SessionKind::SprintRace => self.race_laps.value,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CHAMP§5.3: a new season has wear follow time; a saved one without the
    /// setting reads as it ran, and a choice already made is kept.
    #[test]
    fn a_new_season_has_wear_follow_time_an_old_one_reads_as_it_ran() {
        assert_eq!(
            SeasonConditions::default().for_new_season().wear_follows_time,
            Some(true),
            "new season"
        );
        let old: SeasonConditions = serde_json::from_str("{}").unwrap();
        assert_eq!(
            old.wear_follows_time, None,
            "a season saved before the setting is unchanged"
        );
        let chosen = SeasonConditions {
            wear_follows_time: Some(false),
            ..Default::default()
        };
        assert_eq!(
            chosen.for_new_season().wear_follows_time,
            Some(false),
            "an explicit choice is kept"
        );
        let rate = SeasonConditions {
            fuel_rate: Some(50),
            ..Default::default()
        };
        assert_eq!(
            rate.for_new_season().wear_follows_time,
            Some(false),
            "a rate chosen is not silenced"
        );
    }

    /// CHAMP§5.3: the nearest override wins, and every value says where it
    /// came from.
    #[test]
    fn the_nearest_override_wins_and_says_so() {
        let season = SeasonConditions::default();
        let round = ConditionOverrides {
            time_hours: Some(18.0),
            race_laps: Some(20),
            ..Default::default()
        };
        let launch = ConditionOverrides {
            time_hours: Some(9.0),
            ..Default::default()
        };
        let r = resolve(&season, &round, &launch);
        assert_eq!(r.time_hours.value, 9.0, "the launch's");
        assert_eq!(r.time_hours.from, Origin::Day);
        assert_eq!(r.race_laps.value, 20, "the round's");
        assert_eq!(r.race_laps.from, Origin::Round);
        assert_eq!(r.qualifying_min.from, Origin::Season, "inherited");
        assert_eq!(r.ambient_c.value, None, "implied by the weather");
    }

    /// Persisted format: an empty object reads as "nothing overridden", and an
    /// override round-trips without the absent fields.
    #[test]
    fn overrides_read_from_an_empty_object() {
        let o: ConditionOverrides = serde_json::from_str("{}").unwrap();
        assert!(o.is_empty(), "nothing overridden");
        let s = serde_json::to_string(&ConditionOverrides {
            race_laps: Some(5),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(s, r#"{"race_laps":5}"#, "only what is overridden is written");
        let c: SeasonConditions = serde_json::from_str("{}").unwrap();
        assert_eq!(c, SeasonConditions::default(), "an older season reads with defaults");
    }

    /// CHAMP§5.3, METEO§2.2: a season or an override written before the
    /// weather's length existed reads as an hour — no length set — and a
    /// launch's own length wins over the round's.
    #[test]
    fn the_weather_length_reads_from_older_files_and_inherits() {
        let season: SeasonConditions = serde_json::from_str(r#"{"practice_min":20,"race_laps":10}"#).unwrap();
        assert_eq!(season.weather_minutes, None, "an older season sets none");
        let round: ConditionOverrides = serde_json::from_str(r#"{"time_hours":18.0}"#).unwrap();
        assert_eq!(round.weather_minutes, None, "an older override sets none");
        let round = ConditionOverrides {
            weather_minutes: Some(40),
            ..ConditionOverrides::default()
        };
        let launch = ConditionOverrides {
            weather_minutes: Some(25),
            ..ConditionOverrides::default()
        };
        let r = resolve(&season, &round, &ConditionOverrides::default());
        assert_eq!(
            (r.weather_minutes.value, r.weather_minutes.from),
            (Some(40), Origin::Round)
        );
        let l = resolve(&season, &round, &launch);
        assert_eq!(
            (l.weather_minutes.value, l.weather_minutes.from),
            (Some(25), Origin::Day)
        );
        assert!(
            !serde_json::to_string(&ConditionOverrides::default())
                .unwrap()
                .contains("weather_minutes"),
            "an override without it writes nothing"
        );
    }

    /// CHAMP§5.3: whether wear follows the time multiplier reads from a file
    /// written before it existed as not set, and a launch's own choice wins
    /// over the round's.
    #[test]
    fn wear_following_time_reads_from_older_files_and_inherits() {
        let season: SeasonConditions = serde_json::from_str(r#"{"practice_min":20,"race_laps":10}"#).unwrap();
        assert_eq!(season.wear_follows_time, None, "an older season sets none");
        let round = ConditionOverrides {
            wear_follows_time: Some(true),
            ..ConditionOverrides::default()
        };
        let launch = ConditionOverrides {
            wear_follows_time: Some(false),
            ..ConditionOverrides::default()
        };
        let r = resolve(&season, &round, &ConditionOverrides::default());
        assert_eq!(
            (r.wear_follows_time.value, r.wear_follows_time.from),
            (Some(true), Origin::Round)
        );
        let l = resolve(&season, &round, &launch);
        assert_eq!(
            (l.wear_follows_time.value, l.wear_follows_time.from),
            (Some(false), Origin::Day)
        );
    }

    /// CHAMP§5.3: the simulation's rates are unset in a season written before
    /// they existed — the player's own then go — and inherit like the rest.
    #[test]
    fn the_simulation_rates_read_from_older_files_and_inherit() {
        let season: SeasonConditions = serde_json::from_str(r#"{"practice_min":20,"wear_follows_time":true}"#).unwrap();
        assert_eq!(
            (season.damage, season.fuel_rate, season.tyre_wear, season.tyre_blankets),
            (None, None, None, None),
            "an older season sets none: the session screen's go"
        );
        let season = SeasonConditions {
            fuel_rate: Some(150),
            tyre_blankets: Some(true),
            ..Default::default()
        };
        let round: ConditionOverrides = serde_json::from_str(r#"{"fuel_rate":100}"#).unwrap();
        let launch = ConditionOverrides {
            tyre_blankets: Some(false),
            ..Default::default()
        };
        let r = resolve(&season, &round, &launch);
        assert_eq!(
            (r.fuel_rate.value, r.fuel_rate.from),
            (Some(100), Origin::Round),
            "the round's"
        );
        assert_eq!(
            (r.tyre_blankets.value, r.tyre_blankets.from),
            (Some(false), Origin::Day),
            "the launch's"
        );
        assert_eq!(
            (r.damage.value, r.damage.from),
            (None, Origin::Season),
            "still the player's"
        );
    }
}
