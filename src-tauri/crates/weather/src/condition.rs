//! The closed vocabulary of weather conditions (METEO§7).
//!
//! Each variant is keyed by its `ac.WeatherType` id, the id CSP itself uses.
//! The ids below were read from `extension/weather-controllers/base-schedule/
//! settings.ini` (its `SLOT_0` option list), and they are also what Pure plan
//! files store in `weather.index` (METEO§4.1). `pureCtrl`'s own `CM_WEATHER`
//! setting uses a different, 1-based list: never mix the two.
//!
//! Persisted as a name, never as the integer (METEO§7): a name survives a
//! renumbering, an integer silently changes meaning.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherCondition {
    LightThunderstorm,
    Thunderstorm,
    HeavyThunderstorm,
    LightDrizzle,
    Drizzle,
    HeavyDrizzle,
    LightRain,
    Rain,
    HeavyRain,
    LightSnow,
    Snow,
    HeavySnow,
    LightSleet,
    Sleet,
    HeavySleet,
    Clear,
    FewClouds,
    ScatteredClouds,
    BrokenClouds,
    OvercastClouds,
    Fog,
    Mist,
    Smoke,
    Haze,
    Sand,
    Dust,
    Squalls,
    Tornado,
    Hurricane,
    Cold,
    Hot,
    Windy,
    Hail,
}

use WeatherCondition::*;

/// Every condition, in `ac.WeatherType` order: `ALL[i].ac_type_id() == i`.
pub const ALL: [WeatherCondition; 33] = [
    LightThunderstorm,
    Thunderstorm,
    HeavyThunderstorm,
    LightDrizzle,
    Drizzle,
    HeavyDrizzle,
    LightRain,
    Rain,
    HeavyRain,
    LightSnow,
    Snow,
    HeavySnow,
    LightSleet,
    Sleet,
    HeavySleet,
    Clear,
    FewClouds,
    ScatteredClouds,
    BrokenClouds,
    OvercastClouds,
    Fog,
    Mist,
    Smoke,
    Haze,
    Sand,
    Dust,
    Squalls,
    Tornado,
    Hurricane,
    Cold,
    Hot,
    Windy,
    Hail,
];

/// What a condition is about, to group them on screen (METEO§9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionFamily {
    Sky,
    Visibility,
    Rain,
    Storm,
    Snow,
    Temperature,
}

/// Every condition in the order the session screen lists them, family by
/// family and mildest first within each — `ALL` is CSP's numbering, which
/// mixes thunderstorms with drizzle.
pub const DISPLAY_ORDER: [(WeatherCondition, ConditionFamily); 33] = {
    use ConditionFamily as F;
    [
        (Clear, F::Sky),
        (FewClouds, F::Sky),
        (ScatteredClouds, F::Sky),
        (BrokenClouds, F::Sky),
        (OvercastClouds, F::Sky),
        (Windy, F::Sky),
        (Mist, F::Visibility),
        (Fog, F::Visibility),
        (Haze, F::Visibility),
        (Smoke, F::Visibility),
        (Dust, F::Visibility),
        (Sand, F::Visibility),
        (LightDrizzle, F::Rain),
        (Drizzle, F::Rain),
        (HeavyDrizzle, F::Rain),
        (LightRain, F::Rain),
        (Rain, F::Rain),
        (HeavyRain, F::Rain),
        (LightThunderstorm, F::Storm),
        (Thunderstorm, F::Storm),
        (HeavyThunderstorm, F::Storm),
        (Squalls, F::Storm),
        (Hail, F::Storm),
        (Tornado, F::Storm),
        (Hurricane, F::Storm),
        (LightSnow, F::Snow),
        (Snow, F::Snow),
        (HeavySnow, F::Snow),
        (LightSleet, F::Snow),
        (Sleet, F::Snow),
        (HeavySleet, F::Snow),
        (Cold, F::Temperature),
        (Hot, F::Temperature),
    ]
};

/// The severity scale of METEO§5.4, mildest first. It bounds the intents of a
/// generated plan and measures how far the weather may jump between two slots.
pub const SEVERITY_SCALE: [WeatherCondition; 11] = [
    Clear,
    FewClouds,
    ScatteredClouds,
    BrokenClouds,
    OvercastClouds,
    LightDrizzle,
    Drizzle,
    HeavyDrizzle,
    LightRain,
    Rain,
    HeavyRain,
];

impl WeatherCondition {
    /// The `ac.WeatherType` id CSP uses for this condition.
    pub fn ac_type_id(self) -> u8 {
        ALL.iter().position(|c| *c == self).expect("ALL lists every variant") as u8
    }

    pub fn from_ac_type_id(id: u8) -> Option<Self> {
        ALL.get(id as usize).copied()
    }

    /// Rank on `SEVERITY_SCALE`, or None for a condition outside the scale
    /// (fog, snow, tornado…), which generated plans never produce.
    pub fn severity_rank(self) -> Option<usize> {
        SEVERITY_SCALE.iter().position(|c| *c == self)
    }

    /// Something falls from the sky — what needs RainFX on the track to show
    /// on the asphalt (METEO§10).
    pub fn is_precipitation(self) -> bool {
        matches!(
            self,
            LightThunderstorm
                | Thunderstorm
                | HeavyThunderstorm
                | LightDrizzle
                | Drizzle
                | HeavyDrizzle
                | LightRain
                | Rain
                | HeavyRain
                | LightSnow
                | Snow
                | HeavySnow
                | LightSleet
                | Sleet
                | HeavySleet
                | Squalls
                | Hail
        )
    }

    /// Actual rain, not drizzle: what a `Wet` intent promises (METEO§5.3).
    pub fn is_rain(self) -> bool {
        matches!(
            self,
            LightRain | Rain | HeavyRain | LightThunderstorm | Thunderstorm | HeavyThunderstorm
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// METEO§7: the ids are CSP's. Spot checks against the option list of
    /// base-schedule's settings.ini ("Clear is 15", "Rain is 7", "Windy is 31",
    /// "Hail is 32"…), and against what a real launch wrote in race.ini
    /// (`SLOT_2=7` for a slot set to Rain).
    #[test]
    fn ids_are_the_ones_of_ac_weather_type() {
        let expected = [
            (Clear, 15),
            (FewClouds, 16),
            (ScatteredClouds, 17),
            (BrokenClouds, 18),
            (OvercastClouds, 19),
            (Fog, 20),
            (Mist, 21),
            (LightDrizzle, 3),
            (LightRain, 6),
            (Rain, 7),
            (HeavyRain, 8),
            (LightThunderstorm, 0),
            (LightSnow, 9),
            (LightSleet, 12),
            (Tornado, 27),
            (Smoke, 22),
            (Windy, 31),
            (Hail, 32),
        ];
        for (condition, id) in expected {
            assert_eq!(condition.ac_type_id(), id, "{condition:?} has ac.WeatherType id {id}");
            assert_eq!(
                WeatherCondition::from_ac_type_id(id),
                Some(condition),
                "id {id} reads back"
            );
        }
        assert_eq!(
            WeatherCondition::from_ac_type_id(33),
            None,
            "33 is past the end of the enum"
        );
    }

    /// METEO§7: stored as a name, so a plan file stays readable by a human and
    /// immune to a renumbering.
    #[test]
    fn a_condition_is_persisted_by_name() {
        assert_eq!(serde_json::to_string(&OvercastClouds).unwrap(), "\"overcast_clouds\"");
        let back: WeatherCondition = serde_json::from_str("\"heavy_rain\"").unwrap();
        assert_eq!(back, HeavyRain, "the name reads back");
    }

    /// METEO§9: the screen's list holds every condition once — a condition
    /// forgotten there would be one the player can never pick.
    #[test]
    fn the_display_order_lists_every_condition_once() {
        let listed: std::collections::HashSet<_> = DISPLAY_ORDER.iter().map(|(c, _)| *c).collect();
        assert_eq!(listed.len(), ALL.len(), "no condition twice, none missing");
        assert!(
            ALL.iter().all(|c| listed.contains(c)),
            "every condition of CSP is listed"
        );
    }

    /// METEO§5.4: the scale goes from clear to heavy rain, and rain sits at its
    /// top end, after every drizzle.
    #[test]
    fn the_severity_scale_puts_rain_after_drizzle() {
        assert_eq!(Clear.severity_rank(), Some(0), "clear is the mildest");
        assert_eq!(HeavyRain.severity_rank(), Some(10), "heavy rain is the worst");
        assert!(
            HeavyDrizzle.severity_rank() < LightRain.severity_rank(),
            "drizzle before rain"
        );
        assert_eq!(Fog.severity_rank(), None, "fog is outside the scale");
        assert!(
            LightDrizzle.is_precipitation() && !LightDrizzle.is_rain(),
            "drizzle wets but is not rain"
        );
    }
}
