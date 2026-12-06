//! The weather a track really had on a past day, read from Open-Meteo's
//! archive (CHAMP§5.5) — what a championship round under real weather keeps.
//!
//! Same service as the Live mode's reading (`now.rs`): no key, and archives
//! back to 1940. Measured on 2026-11-28: the archive answers up to the current
//! day, today's hours to come being a forecast, and refuses the next day
//! (`400`, "out of allowed range"). A day is therefore read only once it is
//! over — the day before today, UTC.

use std::path::Path;

use chrono::NaiveDate;
use pitbox_weather::archive::{ArchiveHour, WeatherArchive};
use serde_json::Value;

const HOST: &str = "archive-api.open-meteo.com";
/// An archive request is slower than a forecast's: 5 s measured for a day of
/// 1985, against 0.15 s for last week.
const TIMEOUT_MS: i32 = 20_000;
/// The archive's first day.
const FIRST_DAY: (i32, u32, u32) = (1940, 1, 1);

/// The days to ask for: from `days_before` days before the date — a round's
/// launches before its race (CHAMP§6.3) — to the date, and the next one when
/// it is over too: a launch that starts late or runs long goes past midnight.
/// Fails with an error key for a date that is not one, or a day the archive
/// cannot have.
fn days_to_read(date: &str, days_before: u32, today: NaiveDate) -> Result<(NaiveDate, NaiveDate), &'static str> {
    let day = NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d").map_err(|_| crate::errors::REAL_WEATHER_NO_DATE)?;
    let start = day - chrono::Duration::days(i64::from(days_before));
    let first = NaiveDate::from_ymd_opt(FIRST_DAY.0, FIRST_DAY.1, FIRST_DAY.2).expect("a valid date");
    if start < first || day >= today {
        return Err(crate::errors::REAL_WEATHER_OUT_OF_RANGE);
    }
    let next = day.succ_opt().filter(|d| *d < today).unwrap_or(day);
    Ok((start, next))
}

/// The hours of Open-Meteo's answer, from the first: an hour without a
/// temperature or a wind ends the reading there — nothing is filled in. An
/// hour without a weather code is kept, its condition taken from its
/// neighbours when the plan is made.
fn parse_hours(body: &[u8]) -> Option<Vec<ArchiveHour>> {
    let json: Value = serde_json::from_slice(body).ok()?;
    let hourly = json.get("hourly")?;
    let column = |key: &str| -> Option<Vec<Option<f64>>> {
        Some(hourly.get(key)?.as_array()?.iter().map(Value::as_f64).collect())
    };
    let temperature = column("temperature_2m")?;
    let code = column("weather_code")?;
    let wind = column("wind_speed_10m")?;
    let direction = column("wind_direction_10m")?;
    let hours: Vec<ArchiveHour> = (0..temperature.len())
        .map_while(|i| {
            Some(ArchiveHour {
                code: code
                    .get(i)
                    .copied()
                    .flatten()
                    .and_then(|c| u16::try_from(c as i64).ok()),
                temperature_c: temperature[i]? as f32,
                wind_kmh: (*wind.get(i)?)? as f32,
                wind_direction_deg: (*direction.get(i)?)? as f32,
            })
        })
        .collect();
    (!hours.is_empty()).then_some(hours)
}

/// The weather of `date` at the track, and of the `days_before` days before
/// it, hour by hour from the first one's midnight, local time of the track
/// (Open-Meteo's `timezone=auto`). Fails with an error key.
/// Blocking: call it off the window thread.
pub fn read(
    ac_root: &Path,
    track_id: &str,
    layout: Option<&str>,
    date: &str,
    days_before: u32,
    today: NaiveDate,
) -> Result<WeatherArchive, String> {
    let (first, last) = days_to_read(date, days_before, today)?;
    let location =
        crate::sun::track_location(ac_root, track_id, layout).ok_or(crate::errors::REAL_WEATHER_NO_POSITION)?;
    let path = format!(
        "/v1/archive?latitude={:.4}&longitude={:.4}&start_date={first}&end_date={last}\
         &hourly=temperature_2m,weather_code,wind_speed_10m,wind_direction_10m&wind_speed_unit=kmh&timezone=auto",
        location.latitude, location.longitude
    );
    let Some(response) = crate::http::get(HOST, &path, &crate::http::app_user_agent(), TIMEOUT_MS) else {
        log::warn!("real weather: Open-Meteo's archive could not be reached for {track_id} on {first}");
        return Err(crate::errors::REAL_WEATHER_UNREACHABLE.into());
    };
    if response.status == 400 {
        log::warn!("real weather: no archive for {track_id} on {first}");
        return Err(crate::errors::REAL_WEATHER_OUT_OF_RANGE.into());
    }
    if response.status != 200 {
        log::warn!("real weather: Open-Meteo answered {} for {track_id}", response.status);
        return Err(crate::errors::REAL_WEATHER_UNREACHABLE.into());
    }
    let Some(hours) = parse_hours(&response.body) else {
        log::warn!("real weather: Open-Meteo's archive for {track_id} on {first} did not read");
        return Err(crate::errors::REAL_WEATHER_UNREACHABLE.into());
    };
    Ok(WeatherArchive {
        track_id: track_id.to_string(),
        track_layout: layout.filter(|l| !l.is_empty()).map(str::to_string),
        date: (first + chrono::Duration::days(i64::from(days_before))).to_string(),
        days_before,
        hours,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    /// CHAMP§5.5: a day is read once it is over, the next one with it when it
    /// is over too; a free-text date, today, the future and before 1940 have
    /// no archive.
    #[test]
    fn only_a_past_day_is_read() {
        let today = day("2026-11-28");
        assert_eq!(
            days_to_read("1998-08-30", 0, today),
            Ok((day("1998-08-30"), day("1998-08-31"))),
            "the day and the next"
        );
        assert_eq!(
            days_to_read(" 2026-11-27 ", 0, today),
            Ok((day("2026-11-27"), day("2026-11-27"))),
            "yesterday alone: today is not over"
        );
        assert_eq!(
            days_to_read("2026-11-28", 0, today),
            Err(crate::errors::REAL_WEATHER_OUT_OF_RANGE)
        );
        assert_eq!(
            days_to_read("1998-08-30", 2, today),
            Ok((day("1998-08-28"), day("1998-08-31"))),
            "a weekend from its Friday"
        );
        assert_eq!(
            days_to_read("1940-01-01", 1, today),
            Err(crate::errors::REAL_WEATHER_OUT_OF_RANGE),
            "its Friday before the archive's first day"
        );
        assert_eq!(
            days_to_read("1939-12-31", 0, today),
            Err(crate::errors::REAL_WEATHER_OUT_OF_RANGE)
        );
        assert_eq!(
            days_to_read("30 août 1998", 0, today),
            Err(crate::errors::REAL_WEATHER_NO_DATE)
        );
    }

    /// The archive's answer, as received for Spa on 2026-11-27 (three first
    /// hours), reads hour by hour.
    #[test]
    fn a_real_answer_reads() {
        let body = br#"{"latitude":50.439365,"longitude":6.0317464,"utc_offset_seconds":3600,
            "timezone":"Europe/Brussels","hourly":{"time":["2026-11-27T00:00","2026-11-27T01:00","2026-11-27T02:00"],
            "temperature_2m":[-2.8,-3.5,-4.1],"weather_code":[1,0,0],
            "wind_speed_10m":[7.2,6.8,6.1],"wind_direction_10m":[180,175,170]}}"#;
        let hours = parse_hours(body).unwrap();
        assert_eq!(hours.len(), 3);
        assert_eq!(
            hours[0],
            ArchiveHour {
                code: Some(1),
                temperature_c: -2.8,
                wind_kmh: 7.2,
                wind_direction_deg: 180.0,
            }
        );
    }

    /// An hour without its temperature ends the reading — never a zero in its
    /// place; one without a code is kept; an answer with no hour is none.
    #[test]
    fn missing_values_are_never_filled_in() {
        let body = br#"{"hourly":{"temperature_2m":[10.0,11.0,null,12.0],"weather_code":[3,null,3,3],
            "wind_speed_10m":[5,5,5,5],"wind_direction_10m":[90,90,90,90]}}"#;
        let hours = parse_hours(body).unwrap();
        assert_eq!(hours.len(), 2, "cut at the hour without temperature");
        assert_eq!(hours[1].code, None, "an hour without a code is kept");
        assert_eq!(parse_hours(br#"{"hourly":{"temperature_2m":[]}}"#), None);
        assert_eq!(parse_hours(b"not json"), None);
    }
}
