//! The `WeatherId` field of a Content Manager Quick Drive preset — the only
//! channel through which Pit Box tells the game what weather to run
//! (METEO§11.1). CM writes race.ini and the controller's settings file from it.
//!
//! The three shapes below were read from presets saved by CM itself, then
//! launched for real (2026-11-22):
//!
//! - a weather folder: `sol_01_clear` — what Pit Box sent before plans;
//! - a static condition: `*7` — CM adds the controller chosen in its own global
//!   setting (Default or Pure Static), not the preset's;
//! - a controller: `*$base-schedule\tSchedule\t[SETTINGS]\nSLOT_2=7` — id, display
//!   name, then an INI fragment that is empty when there is nothing to set.

use serde::{Deserialize, Serialize};

use crate::condition::WeatherCondition;

const STATIC_PREFIX: &str = "*";
const CONTROLLER_PREFIX: &str = "*$";
const SETTINGS_HEADER: &str = "[SETTINGS]";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresetWeather {
    /// A weather folder id (`sol_01_clear`).
    Folder(String),
    /// One condition, played by the controller CM's global setting picks.
    Static(WeatherCondition),
    /// A CSP weather controller and its settings.
    Controller {
        id: String,
        display_name: String,
        settings: Vec<(String, String)>,
    },
}

impl PresetWeather {
    pub fn to_weather_id(&self) -> String {
        match self {
            PresetWeather::Folder(folder) => folder.clone(),
            PresetWeather::Static(condition) => format!("{STATIC_PREFIX}{}", condition.ac_type_id()),
            PresetWeather::Controller {
                id,
                display_name,
                settings,
            } => {
                let mut out = format!("{CONTROLLER_PREFIX}{id}\t{display_name}\t");
                if !settings.is_empty() {
                    // Exactly as CM writes it: LF separators, no trailing newline.
                    out.push_str(SETTINGS_HEADER);
                    for (key, value) in settings {
                        out.push('\n');
                        out.push_str(key);
                        out.push('=');
                        out.push_str(value);
                    }
                }
                out
            }
        }
    }

    /// Reads a `WeatherId` back — from a `.cmpreset` imported from CM, say.
    /// None for a shape this module does not know: better no weather than a
    /// wrong one.
    pub fn parse(weather_id: &str) -> Option<Self> {
        if let Some(rest) = weather_id.strip_prefix(CONTROLLER_PREFIX) {
            let mut fields = rest.splitn(3, '\t');
            let id = fields.next().filter(|s| !s.is_empty())?.to_string();
            let display_name = fields.next()?.to_string();
            let fragment = fields.next().unwrap_or("");
            let mut settings = Vec::new();
            for line in fragment.lines() {
                let line = line.trim();
                if line.is_empty() || line == SETTINGS_HEADER {
                    continue;
                }
                let (key, value) = line.split_once('=')?;
                settings.push((key.trim().to_string(), value.trim().to_string()));
            }
            return Some(PresetWeather::Controller {
                id,
                display_name,
                settings,
            });
        }
        if let Some(rest) = weather_id.strip_prefix(STATIC_PREFIX) {
            return WeatherCondition::from_ac_type_id(rest.parse().ok()?).map(PresetWeather::Static);
        }
        if weather_id.is_empty() {
            return None;
        }
        Some(PresetWeather::Folder(weather_id.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kv(key: &str, value: &str) -> (String, String) {
        (key.to_string(), value.to_string())
    }

    /// METEO§11.1: byte for byte the WeatherId CM saved for a Schedule with the
    /// third slot set to Rain and thirteen minutes per slot.
    #[test]
    fn a_controller_is_encoded_like_cm_does() {
        let weather = PresetWeather::Controller {
            id: "base-schedule".into(),
            display_name: "Schedule".into(),
            settings: vec![kv("SLOT_2", "7"), kv("TIME_PER_SLOT", "13")],
        };
        assert_eq!(
            weather.to_weather_id(),
            "*$base-schedule\tSchedule\t[SETTINGS]\nSLOT_2=7\nTIME_PER_SLOT=13"
        );
    }

    /// METEO§11.1: with nothing to set, the fragment is empty — and CM then
    /// rewrites the controller's settings file empty, which is what clears the
    /// values a previous launch left there.
    #[test]
    fn a_controller_without_settings_keeps_its_trailing_tab() {
        let weather = PresetWeather::Controller {
            id: "base-schedule".into(),
            display_name: "Schedule".into(),
            settings: vec![],
        };
        assert_eq!(weather.to_weather_id(), "*$base-schedule\tSchedule\t");
    }

    /// METEO§11.1: a static condition is its ac.WeatherType id after a star.
    #[test]
    fn a_static_condition_is_a_star_and_its_id() {
        assert_eq!(PresetWeather::Static(WeatherCondition::Rain).to_weather_id(), "*7");
    }

    /// The three shapes seen in real presets read back to what wrote them,
    /// the Pure one included.
    #[test]
    fn real_weather_ids_read_back() {
        let pure = "*$pureCtrl\tPure\t[SETTINGS]\nCM_WEATHER=19";
        assert_eq!(
            PresetWeather::parse(pure),
            Some(PresetWeather::Controller {
                id: "pureCtrl".into(),
                display_name: "Pure".into(),
                settings: vec![kv("CM_WEATHER", "19")],
            })
        );
        assert_eq!(PresetWeather::parse(pure).unwrap().to_weather_id(), pure, "round trip");
        assert_eq!(
            PresetWeather::parse("*7"),
            Some(PresetWeather::Static(WeatherCondition::Rain))
        );
        assert_eq!(
            PresetWeather::parse("sol_01_clear"),
            Some(PresetWeather::Folder("sol_01_clear".into()))
        );
        assert_eq!(PresetWeather::parse("*99"), None, "an unknown static id is refused");
        assert_eq!(PresetWeather::parse(""), None, "no weather at all");
    }
}
