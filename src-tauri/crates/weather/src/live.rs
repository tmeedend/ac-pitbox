//! Real weather (METEO§3.2, §9): CSP's `base-live` controller fetches the
//! weather at the track's coordinates from an online provider, and plays it.
//! Not a `WeatherPlan` — nothing is drawn, nothing is scheduled — so it does
//! not go through `resolve_controller` (METEO§11): it is a setting of the
//! launch, sent as is.
//!
//! Keys and values were read from `base-live/settings.ini`. The controller
//! ships with its own API keys (its `controller.lua` says so): nothing to ask
//! the user for.

use serde::{Deserialize, Serialize};

use crate::condition::WeatherCondition;
use crate::controller::{ControllerInfo, KnownController};
use crate::preset::PresetWeather;
use crate::validate::{IssueCode, RainFxSupport, Remedy, Severity, WeatherContext, WeatherPlanIssue};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LiveProvider {
    /// base-live's default.
    #[default]
    OpenWeather,
    Weatherbit,
    OpenMeteo,
}

impl LiveProvider {
    /// The value of `PROVIDER` in base-live's settings.
    pub fn setting_value(self) -> &'static str {
        match self {
            LiveProvider::OpenWeather => "OPENWEATHER",
            LiveProvider::Weatherbit => "WEATHERBITIO",
            LiveProvider::OpenMeteo => "OPENMETEO",
        }
    }

    pub fn from_setting_value(value: &str) -> Option<Self> {
        [
            LiveProvider::OpenWeather,
            LiveProvider::Weatherbit,
            LiveProvider::OpenMeteo,
        ]
        .into_iter()
        .find(|p| p.setting_value() == value)
    }
}

/// The four settings base-live exposes, all of them (METEO§3.2). Its defaults:
/// OpenWeather, and the three "real" switches on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveWeather {
    #[serde(default)]
    pub provider: LiveProvider,
    #[serde(default = "on")]
    pub real_temperature: bool,
    #[serde(default = "on")]
    pub real_wind: bool,
    #[serde(default = "on")]
    pub real_rain: bool,
}

fn on() -> bool {
    true
}

impl Default for LiveWeather {
    fn default() -> Self {
        LiveWeather {
            provider: LiveProvider::default(),
            real_temperature: true,
            real_wind: true,
            real_rain: true,
        }
    }
}

/// The condition of a WMO weather code, as Open-Meteo reports them (METEO§9.1):
/// what the session screen shows of the real weather at the track. The table
/// is Open-Meteo's "WMO Weather interpretation codes (WW)"; freezing drizzle
/// and freezing rain become sleet, the nearest CSP has. None for a code
/// outside it.
pub fn condition_of_wmo(code: u16) -> Option<WeatherCondition> {
    use WeatherCondition::*;
    Some(match code {
        0 => Clear,
        1 => FewClouds,
        2 => ScatteredClouds,
        3 => OvercastClouds,
        45 | 48 => Fog,
        51 => LightDrizzle,
        53 => Drizzle,
        55 => HeavyDrizzle,
        56 => LightSleet,
        57 => Sleet,
        61 | 80 => LightRain,
        63 | 81 => Rain,
        65 | 82 => HeavyRain,
        66 => Sleet,
        67 => HeavySleet,
        71 | 77 | 85 => LightSnow,
        73 => Snow,
        75 | 86 => HeavySnow,
        95 => Thunderstorm,
        96 | 99 => Hail,
        97 => HeavyThunderstorm,
        _ => return None,
    })
}

fn flag(on: bool) -> String {
    if on { "1" } else { "0" }.to_string()
}

/// The preset weather that runs base-live, every setting written (METEO§11).
/// None when base-live is not installed.
pub fn live_preset(live: &LiveWeather, controllers: &[ControllerInfo]) -> Option<PresetWeather> {
    let installed = controllers
        .iter()
        .find(|c| c.known == Some(KnownController::BaseLive))?;
    let display_name = if installed.display_name.is_empty() {
        KnownController::BaseLive.default_display_name().to_string()
    } else {
        installed.display_name.clone()
    };
    Some(PresetWeather::Controller {
        id: KnownController::BaseLive.id().to_string(),
        display_name,
        settings: vec![
            ("PROVIDER".into(), live.provider.setting_value().into()),
            ("REAL_TEMPERATURE".into(), flag(live.real_temperature)),
            ("REAL_WIND".into(), flag(live.real_wind)),
            ("REAL_RAIN".into(), flag(live.real_rain)),
        ],
    })
}

fn issue(code: IssueCode, severity: Severity) -> WeatherPlanIssue {
    WeatherPlanIssue {
        code,
        severity,
        slot_index: None,
        remedy: None,
    }
}

/// What will not play as asked with real weather (METEO§10): no CSP, no
/// base-live, real rain on a track without RainFX. And always the reminder
/// that the session's tiles have no effect (METEO§3.3).
pub fn validate_live(live: &LiveWeather, ctx: &WeatherContext) -> Vec<WeatherPlanIssue> {
    if ctx.csp_version.is_none() {
        return vec![issue(IssueCode::CspMissing, Severity::Blocking)];
    }
    let mut issues = Vec::new();
    if live_preset(live, &ctx.controllers).is_none() {
        let mut missing = issue(IssueCode::NoControllerForPlan, Severity::Blocking);
        missing.remedy = Some(Remedy::InstallController {
            id: KnownController::BaseLive.id().into(),
        });
        issues.push(missing);
    }
    if live.real_rain {
        match ctx.track.rain_fx {
            RainFxSupport::Supported => {}
            RainFxSupport::NotSupported => issues.push(issue(IssueCode::TrackHasNoRainFx, Severity::Warning)),
            RainFxSupport::ConfigNotDownloaded => {
                let mut fixable = issue(IssueCode::TrackConfigNotDownloaded, Severity::Warning);
                fixable.remedy = Some(Remedy::ForceTrackConfigDownload {
                    track_id: ctx.track.track_id.clone(),
                });
                issues.push(fixable);
            }
        }
    }
    issues.push(issue(IssueCode::ControllerOverridesWeather, Severity::Info));
    issues
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate::TrackWeatherSupport;

    fn ctx(controllers: Vec<ControllerInfo>, rain_fx: RainFxSupport) -> WeatherContext {
        WeatherContext {
            csp_version: Some(4305),
            controllers,
            track: TrackWeatherSupport {
                track_id: "spa".into(),
                rain_fx,
            },
        }
    }

    /// METEO§3.2: the four settings, by base-live's own names and values.
    #[test]
    fn real_weather_is_sent_to_base_live_with_its_four_settings() {
        let live = LiveWeather {
            provider: LiveProvider::OpenMeteo,
            real_temperature: true,
            real_wind: false,
            real_rain: true,
        };
        let preset = live_preset(&live, &[ControllerInfo::new("base-live", "Live")]).expect("installed");
        assert_eq!(
            preset.to_weather_id(),
            "*$base-live\tLive\t[SETTINGS]\nPROVIDER=OPENMETEO\nREAL_TEMPERATURE=1\nREAL_WIND=0\nREAL_RAIN=1"
        );
        assert_eq!(live_preset(&live, &[]), None, "not installed");
    }

    /// Open-Meteo's WMO codes land on CSP's conditions: the fog seen at the
    /// Red Bull Ring on 2026-11-28 (code 45), showers like rain, freezing rain
    /// as sleet, hail as hail; an unknown code is no condition.
    #[test]
    fn wmo_codes_become_conditions() {
        use WeatherCondition::*;
        assert_eq!(condition_of_wmo(45), Some(Fog));
        assert_eq!(condition_of_wmo(0), Some(Clear));
        assert_eq!(condition_of_wmo(81), Some(Rain), "moderate showers");
        assert_eq!(condition_of_wmo(66), Some(Sleet), "light freezing rain");
        assert_eq!(condition_of_wmo(99), Some(Hail));
        assert_eq!(condition_of_wmo(4), None, "not a code of the table");
    }

    /// base-live's defaults, also what an older session without the
    /// switches reads back as.
    #[test]
    fn the_defaults_are_base_live_s() {
        let read: LiveWeather = serde_json::from_str("{}").unwrap();
        assert_eq!(read, LiveWeather::default());
        assert_eq!(read.provider, LiveProvider::OpenWeather, "OpenWeather by default");
        assert!(
            read.real_temperature && read.real_wind && read.real_rain,
            "everything real"
        );
    }

    /// METEO§10: real rain checks RainFX; without base-live, the launch is
    /// refused and says what to install; the tiles are always overridden.
    #[test]
    fn live_validation_checks_rain_and_the_controller() {
        let live = LiveWeather::default();
        let codes = |issues: Vec<WeatherPlanIssue>| issues.into_iter().map(|i| i.code).collect::<Vec<_>>();
        assert_eq!(
            codes(validate_live(
                &live,
                &ctx(
                    vec![ControllerInfo::new("base-live", "Live")],
                    RainFxSupport::NotSupported
                )
            )),
            vec![IssueCode::TrackHasNoRainFx, IssueCode::ControllerOverridesWeather]
        );
        let no_rain = LiveWeather {
            real_rain: false,
            ..live
        };
        assert_eq!(
            codes(validate_live(&no_rain, &ctx(vec![], RainFxSupport::NotSupported))),
            vec![IssueCode::NoControllerForPlan, IssueCode::ControllerOverridesWeather],
            "no rain asked, no RainFX check; no base-live, refused"
        );
    }
}
