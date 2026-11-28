//! The real weather at a track right now, as Open-Meteo reports it
//! (METEO§9.1) — what the Live mode of the session screen shows.
//!
//! **Shown, not sent.** In game, real weather comes from CSP's base-live, which
//! asks OpenWeather with a key of its own that Pit Box cannot use (and a key of
//! ours in a public repository would be a key burned). Open-Meteo needs none,
//! so the screen shows its reading, close to what the game will play but not
//! identical: two services, two sets of models and stations.
//!
//! Open-Meteo refreshes its "current" values every 15 minutes (the `interval`
//! of its answer: 900 s); asking more often would bring nothing new.

use std::path::Path;

use pitbox_weather::condition::WeatherCondition;
use pitbox_weather::live::condition_of_wmo;
use serde::Serialize;
use serde_json::Value;

const HOST: &str = "api.open-meteo.com";
const TIMEOUT_MS: i32 = 8000;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WeatherNow {
    /// None for a WMO code outside Open-Meteo's table.
    pub condition: Option<WeatherCondition>,
    pub temperature_c: f64,
    pub wind_kmh: f64,
    /// Where the wind comes from, degrees.
    pub wind_direction_deg: f64,
}

/// Reads Open-Meteo's answer. None when a value the screen needs is missing.
fn parse(body: &[u8]) -> Option<WeatherNow> {
    let json: Value = serde_json::from_slice(body).ok()?;
    let current = json.get("current")?;
    let num = |key: &str| current.get(key).and_then(Value::as_f64);
    Some(WeatherNow {
        condition: current
            .get("weather_code")
            .and_then(Value::as_u64)
            .and_then(|code| u16::try_from(code).ok())
            .and_then(condition_of_wmo),
        temperature_c: num("temperature_2m")?,
        wind_kmh: num("wind_speed_10m")?,
        wind_direction_deg: num("wind_direction_10m")?,
    })
}

/// The weather now at the track's position. None when the track has no known
/// position or Open-Meteo could not be asked — the screen then shows nothing
/// rather than a guess. Blocking: call it off the window thread.
pub fn weather_now(ac_root: &Path, track_id: &str, layout: Option<&str>) -> Option<WeatherNow> {
    let location = crate::sun::track_location(ac_root, track_id, layout)?;
    let path = format!(
        "/v1/forecast?latitude={:.4}&longitude={:.4}\
         &current=temperature_2m,weather_code,wind_speed_10m,wind_direction_10m&wind_speed_unit=kmh",
        location.latitude, location.longitude
    );
    let Some(response) = crate::http::get(HOST, &path, &crate::http::app_user_agent(), TIMEOUT_MS) else {
        log::warn!("weather now: Open-Meteo could not be reached for {track_id}");
        return None;
    };
    if response.status != 200 {
        log::warn!("weather now: Open-Meteo answered {} for {track_id}", response.status);
        return None;
    }
    let now = parse(&response.body);
    if now.is_none() {
        log::warn!("weather now: Open-Meteo's answer for {track_id} did not read");
    }
    now
}

#[cfg(test)]
mod tests {
    use super::*;

    /// METEO§9.1: Open-Meteo's answer, as received for the Red Bull Ring on
    /// 2026-11-28 — fog, −1.9 °C — reads into what the screen shows.
    #[test]
    fn a_real_answer_reads() {
        let body = br#"{"latitude":47.22473,"longitude":14.7687025,"current_units":{"temperature_2m":"C"},
            "current":{"time":"2026-11-28T10:00","interval":900,"temperature_2m":-1.9,"weather_code":45,
            "wind_speed_10m":3.0,"wind_direction_10m":194,"precipitation":0.00}}"#;
        assert_eq!(
            parse(body),
            Some(WeatherNow {
                condition: Some(WeatherCondition::Fog),
                temperature_c: -1.9,
                wind_kmh: 3.0,
                wind_direction_deg: 194.0,
            })
        );
    }

    /// An answer missing what the screen shows is no answer — never zeros.
    #[test]
    fn an_incomplete_answer_is_none() {
        assert_eq!(parse(br#"{"current":{"weather_code":3}}"#), None);
        assert_eq!(parse(b"not json"), None);
    }
}
