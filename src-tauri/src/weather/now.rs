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
    /// Where the weather was read: the track's position, and the town its
    /// `ui_track.json` names, when it names one — what tells the user which
    /// place the reading belongs to.
    pub latitude: f64,
    pub longitude: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
}

/// Reads Open-Meteo's answer. None when a value the screen needs is missing.
/// The place is filled in by the caller.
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
        latitude: 0.0,
        longitude: 0.0,
        place: None,
    })
}

/// Where a track is, in words: the place the user picked it as (§6.5), else
/// the town and country its `ui_track.json` names — the layout's first, then
/// the track's. Read only (golden rule 1); `None` when nothing names one.
/// Shown under a reading, now or of a past day (METEO§9.1, METEO§14), and in
/// the track's detail.
pub fn track_place(ac_root: &Path, track_id: &str, layout: Option<&str>) -> Option<String> {
    if let Some(place) = crate::track_position::get(track_id).and_then(|p| p.place) {
        return Some(place);
    }
    file_place(ac_root, track_id, layout)
}

/// The town and country the track's own files name, whatever the user gave.
fn file_place(ac_root: &Path, track_id: &str, layout: Option<&str>) -> Option<String> {
    file_fields(ac_root, track_id, layout).map(|(city, country)| match (city, country) {
        (Some(city), Some(country)) => format!("{city}, {country}"),
        (city, country) => city.or(country).unwrap_or_default(),
    })
}

/// What the place search starts from (§6.5): the town the track's files name,
/// alone — mods write the country in every shape (`France", "Corsica`), and
/// a query carrying one Open-Meteo cannot read finds nothing at all. The
/// country only when no town is named.
pub fn search_from(ac_root: &Path, track_id: &str, layout: Option<&str>) -> Option<String> {
    file_fields(ac_root, track_id, layout).and_then(|(city, country)| city.or(country))
}

/// `city` and `country` of the first `ui_track.json` naming either — the
/// layout's, then the track's.
fn file_fields(ac_root: &Path, track_id: &str, layout: Option<&str>) -> Option<(Option<String>, Option<String>)> {
    let ui = ac_root.join("content").join("tracks").join(track_id).join("ui");
    let mut files = Vec::new();
    if let Some(l) = layout.filter(|l| !l.is_empty()) {
        files.push(ui.join(l).join("ui_track.json"));
    }
    files.push(ui.join("ui_track.json"));
    files.into_iter().find_map(|path| {
        let json = crate::uijson::read_ui_json(&path)?;
        let field = |key: &str| {
            json.get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        };
        match (field("city"), field("country")) {
            (None, None) => None,
            fields => Some(fields),
        }
    })
}

/// The weather now at the track's position. Fails with an error key when the
/// track has no known position — the screen says why; `None` when Open-Meteo
/// could not be asked — the screen then shows nothing rather than a guess.
/// Blocking: call it off the window thread.
pub fn weather_now(ac_root: &Path, track_id: &str, layout: Option<&str>) -> Result<Option<WeatherNow>, &'static str> {
    let location =
        crate::sun::track_location(ac_root, track_id, layout).ok_or(crate::errors::REAL_WEATHER_NO_POSITION)?;
    let path = format!(
        "/v1/forecast?latitude={:.4}&longitude={:.4}\
         &current=temperature_2m,weather_code,wind_speed_10m,wind_direction_10m&wind_speed_unit=kmh",
        location.latitude, location.longitude
    );
    let Some(response) = crate::http::get(HOST, &path, &crate::http::app_user_agent(), TIMEOUT_MS) else {
        log::warn!("weather now: Open-Meteo could not be reached for {track_id}");
        return Ok(None);
    };
    if response.status != 200 {
        log::warn!("weather now: Open-Meteo answered {} for {track_id}", response.status);
        return Ok(None);
    }
    let Some(now) = parse(&response.body) else {
        log::warn!("weather now: Open-Meteo's answer for {track_id} did not read");
        return Ok(None);
    };
    Ok(Some(WeatherNow {
        latitude: location.latitude,
        longitude: location.longitude,
        place: track_place(ac_root, track_id, layout),
        ..now
    }))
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
                latitude: 0.0,
                longitude: 0.0,
                place: None,
            })
        );
    }

    /// The place shown under the reading is the town the track's own
    /// `ui_track.json` names, the layout's before the track's.
    #[test]
    fn the_place_is_the_town_the_track_names() {
        let ac = crate::testutil::temp_dir("weather-now-place");
        let ui = ac.join("content").join("tracks").join("lancone").join("ui");
        std::fs::create_dir_all(ui.join("gp")).unwrap();
        std::fs::write(ui.join("ui_track.json"), r#"{"city": "Lancone", "country": "France"}"#).unwrap();
        std::fs::write(
            ui.join("gp").join("ui_track.json"),
            r#"{"city": " ", "country": "Corse"}"#,
        )
        .unwrap();
        assert_eq!(track_place(&ac, "lancone", None).as_deref(), Some("Lancone, France"));
        assert_eq!(
            track_place(&ac, "lancone", Some("gp")).as_deref(),
            Some("Corse"),
            "the layout first"
        );
        assert_eq!(track_place(&ac, "nowhere", None), None, "no file, no place");
        assert_eq!(
            search_from(&ac, "lancone", None).as_deref(),
            Some("Lancone"),
            "the search starts from the town alone"
        );
        assert_eq!(
            search_from(&ac, "lancone", Some("gp")).as_deref(),
            Some("Corse"),
            "the country without a town"
        );
    }

    /// A track without a position says so, rather than showing nothing.
    #[test]
    fn a_track_without_a_position_says_so() {
        let ac = crate::testutil::temp_dir("weather-now-nowhere");
        assert_eq!(
            weather_now(&ac, "lancone", None),
            Err(crate::errors::REAL_WEATHER_NO_POSITION)
        );
    }

    /// An answer missing what the screen shows is no answer — never zeros.
    #[test]
    fn an_incomplete_answer_is_none() {
        assert_eq!(parse(br#"{"current":{"weather_code":3}}"#), None);
        assert_eq!(parse(b"not json"), None);
    }
}
