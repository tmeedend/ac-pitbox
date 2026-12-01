//! Sunrise and sunset for the session time slider (SESSION§3.3).
//!
//! Picking "the lap that starts at sunset" is only useful if the times shown
//! are the ones the game will actually render. So this module does not invent
//! its own daylight model: it reads the very inputs Custom Shaders Patch reads,
//! and applies the standard solar equations to them.
//!
//! What CSP uses, verified in an actual install:
//!
//! - **Coordinates and timezone**: `extension/config/data_track_params.ini`,
//!   one section per track id (`[ks_nordschleife]` → `LATITUDE`, `LONGITUDE`,
//!   `TIMEZONE=Europe/Berlin`, plus `HEADING_ANGLE` which only rotates the
//!   world, not the sun's schedule). 445 tracks are listed there, layouts
//!   included in their parent's section — there is no per-layout entry. The
//!   Kunos `ui_track.json` files are *not* a source: their `geotags` field is
//!   the literal placeholder `["lat", "lon"]`. Mod tracks packaged with CM do
//!   carry real geotags, so those serve as a fallback for a track CSP does not
//!   list (it then has no timezone, see `TZ_FROM_LONGITUDE`).
//! - **Which date the sun trajectory follows**: `[SEASONS] ALLOW_ADJUSTMENTS`
//!   in `track_adjustments.ini` — user value in `Documents/Assetto Corsa/cfg/
//!   extension/`, shipped default in `<AC>/extension/config/`. The shipped
//!   file documents its own values: `0` = "Never (use midsummer sun
//!   trajectory)", `0.5` = "Never (use actual sun trajectory)", `1` = "With
//!   date set" (the default), `2` = "Always on (use current date if not set)".
//!   Only `0` pins the sun to midsummer; every other value follows the date
//!   the session carries (Pit Box writes one as `udt`/`dtv` in the Quick Drive
//!   preset whenever a season is picked — see `quickdrive.rs`), and today's
//!   real date without one. See `effective_date`, whose comment records how
//!   that was measured — the wording of `1` says otherwise, and the game says
//!   what it says.
//!
//! CSP computes the sun direction natively (`ac.getSunDirectionTo`); the
//! weather scripts (Sol, Pure) only *react* to its height, so they change
//! nothing here — a Pure install and a Sol install put sunset at the same
//! minute.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Datelike, NaiveDate, Offset, TimeZone, Timelike, Utc};
use serde::Serialize;

/// Sun altitude, in degrees, that defines sunrise/sunset: the upper limb of
/// the disc touching the horizon, refraction included. Standard value.
const HORIZON_DEG: f64 = -0.833;
/// Civil twilight: the sky is still lit enough to drive without headlights.
/// It is what makes the gradient readable — sunrise alone would show a hard
/// cut between night and day where the real change takes half an hour.
const CIVIL_TWILIGHT_DEG: f64 = -6.0;
/// Earth's axial tilt (obliquity of the ecliptic).
const OBLIQUITY_DEG: f64 = 23.4397;

/// Where the coordinates came from, so the UI can say whether the times are
/// the ones CSP will use or a best guess.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CoordSource {
    /// `data_track_params.ini` — the file CSP itself reads.
    Csp,
    /// Content Manager's copy of the same table (`Track Params.ini` in its
    /// data): same values, timezone included.
    Cm,
    /// `ui_track.json` geotags — a track no table knows about.
    Geotags,
    /// Given by the user (§6.5): wins over every file, carries no timezone.
    User,
}

/// Which date the sun trajectory follows, once `ALLOW_ADJUSTMENTS` has had
/// its say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DateBasis {
    /// The date the session carries.
    Session,
    /// No date in the session, and CSP falls back to today's real date.
    Today,
    /// CSP ignores the date and keeps the midsummer trajectory: either
    /// seasonal adjustments are off, or none is set and the setting only
    /// applies them "with date set".
    Midsummer,
}

/// Everything the launch screen needs to draw a day/night band.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackSun {
    pub latitude: f64,
    pub longitude: f64,
    /// IANA name as CSP has it, when it has one.
    pub timezone: Option<String>,
    /// Offset actually applied, summer time included, for `date`.
    pub utc_offset_hours: f64,
    pub source: CoordSource,
    /// `[SEASONS] ALLOW_ADJUSTMENTS` as read.
    pub seasonal_setting: f64,
    pub date_basis: DateBasis,
    /// Date the times below are computed for (`YYYY-MM-DD`).
    pub date: String,
    /// Local clock hours, `None` when the sun stays under or over the horizon
    /// all day (polar night / midnight sun — Rovaniemi and Kiruna both exist
    /// as AC tracks).
    pub sunrise: Option<f64>,
    pub sunset: Option<f64>,
    pub dawn: Option<f64>,
    pub dusk: Option<f64>,
    pub solar_noon: f64,
    /// True when the sun never rises that day (as opposed to never setting).
    pub polar_night: bool,
}

/// Midsummer in the northern hemisphere — the trajectory CSP falls back to
/// when seasons are off. June solstice, not July: the setting says "midsummer
/// sun trajectory", which is the longest day, not the middle of the season.
const MIDSUMMER: (u32, u32) = (6, 21);

/// Reads `key` inside `[section]` of an INI text. Section names are compared
/// case-insensitively (track ids are lowercase in practice, but nothing
/// guarantees it), and a trailing `; comment` is stripped — the shipped CSP
/// files document every value inline (`ALLOW_ADJUSTMENTS=1 ; Use seasons…`).
fn ini_value(text: &str, section: &str, key: &str) -> Option<String> {
    let mut in_section = false;
    for line in text.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            in_section = name.eq_ignore_ascii_case(section);
            continue;
        }
        if !in_section || line.starts_with(';') || line.starts_with('/') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if k.trim().eq_ignore_ascii_case(key) {
            let v = v.split(';').next().unwrap_or("").trim();
            return Some(v.to_string());
        }
    }
    None
}

/// Track coordinates as CSP knows them, or as the mod declares them.
pub struct TrackLocation {
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: Option<String>,
    /// The track's name as the table writes it (`NAME=Imola`): what the
    /// Online page matches a track it does not hold by, on Wikipedia. Not in
    /// every entry, and never in geotags.
    pub name: Option<String>,
    pub source: CoordSource,
}

/// The tables of track coordinates, most authoritative first: CSP's own (what
/// the game reads), then the copy Content Manager keeps in its data — its
/// user override (`Data (User)`) before the shipped one.
///
/// CM's copy is what Content Manager shows as "Geo tags" for a Kunos track,
/// whose `ui_track.json` only says `["lat", "lon"]`. It matters since CSP's
/// 0.3.0 previews stopped shipping their own table: without it, Spa and every
/// Kunos track lost the day/night band, and every other track its timezone.
fn params_tables(ac_install_path: &Path) -> Vec<(PathBuf, CoordSource)> {
    let mut tables = vec![(
        ac_install_path
            .join("extension")
            .join("config")
            .join("data_track_params.ini"),
        CoordSource::Csp,
    )];
    if let Some(cm) = crate::detect::cm_data_dir() {
        for data in ["Data (User)", "Data"] {
            tables.push((
                cm.join(data).join("Miscellaneous").join("Track Params.ini"),
                CoordSource::Cm,
            ));
        }
    }
    tables
}

/// The `NAME=` of every section of a table, by lowercase track id.
fn names_in(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut section: Option<String> = None;
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = Some(name.trim().to_lowercase());
            continue;
        }
        let (Some(id), Some((k, v))) = (&section, line.split_once('=')) else {
            continue;
        };
        let v = v.split(';').next().unwrap_or("").trim();
        if k.trim().eq_ignore_ascii_case("NAME") && !v.is_empty() {
            out.push((id.clone(), v.to_string()));
        }
    }
    out
}

/// The names the tables give tracks (`NAME=Imola`), by lowercase id - the
/// most authoritative table winning, as for coordinates. What the Online
/// page names a track the library does not hold by: 417 of CSP's 445
/// entries carry one.
pub fn track_names(ac_install_path: &Path) -> std::collections::HashMap<String, String> {
    let mut names = std::collections::HashMap::new();
    for (path, _) in params_tables(ac_install_path) {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for (id, name) in names_in(&text) {
            names.entry(id).or_insert(name);
        }
    }
    names
}

/// A track's coordinates as its files and CSP's tables give them, whatever
/// the user gave: what a position given by hand is compared with after an
/// update (§6.6).
pub fn files_location(ac_install_path: &Path, track_id: &str, layout: Option<&str>) -> Option<TrackLocation> {
    locate(&params_tables(ac_install_path), ac_install_path, track_id, layout)
}

/// A track's coordinates: the position the user gave first (§6.5) — the one a
/// person checked —, then the tables, the mod's `ui_track.json` last.
pub fn track_location(ac_install_path: &Path, track_id: &str, layout: Option<&str>) -> Option<TrackLocation> {
    let found = files_location(ac_install_path, track_id, layout);
    match crate::track_position::get(track_id) {
        // The table's name still serves the Online page; its timezone does
        // not follow a position it did not give.
        Some(p) => Some(TrackLocation {
            latitude: p.latitude,
            longitude: p.longitude,
            timezone: None,
            name: found.and_then(|f| f.name),
            source: CoordSource::User,
        }),
        None => found,
    }
}

fn locate(
    tables: &[(PathBuf, CoordSource)],
    ac_install_path: &Path,
    track_id: &str,
    layout: Option<&str>,
) -> Option<TrackLocation> {
    for (path, source) in tables {
        let Ok(text) = std::fs::read_to_string(path) else {
            continue;
        };
        let lat = ini_value(&text, track_id, "LATITUDE").and_then(|v| v.parse::<f64>().ok());
        let lon = ini_value(&text, track_id, "LONGITUDE").and_then(|v| v.parse::<f64>().ok());
        if let (Some(latitude), Some(longitude)) = (lat, lon) {
            return Some(TrackLocation {
                latitude,
                longitude,
                timezone: ini_value(&text, track_id, "TIMEZONE").filter(|s| !s.is_empty()),
                name: ini_value(&text, track_id, "NAME").filter(|s| !s.is_empty()),
                source: *source,
            });
        }
    }
    geotags(ac_install_path, track_id, layout).map(|(latitude, longitude)| TrackLocation {
        latitude,
        longitude,
        timezone: None,
        name: None,
        source: CoordSource::Geotags,
    })
}

/// `geotags` of a `ui_track.json`: the layout's first, then the track's, then
/// any other layout's — every layout of a track is the same place, and many
/// tracks declare their position only in some of their layout files. Values
/// are strings in every file seen, but numbers are accepted too; Kunos' literal
/// `["lat", "lon"]` placeholder simply fails to parse, which is exactly the
/// wanted outcome.
fn geotags(ac_install_path: &Path, track_id: &str, layout: Option<&str>) -> Option<(f64, f64)> {
    let ui = ac_install_path.join("content").join("tracks").join(track_id).join("ui");
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(l) = layout.filter(|l| !l.is_empty()) {
        candidates.push(ui.join(l).join("ui_track.json"));
    }
    candidates.push(ui.join("ui_track.json"));
    let mut others: Vec<PathBuf> = std::fs::read_dir(&ui)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join("ui_track.json"))
        .filter(|p| p.is_file() && !candidates.contains(p))
        .collect();
    others.sort();
    candidates.extend(others);
    for path in candidates {
        // The lenient reader of every `ui_*.json`: BOM, Latin-1 bytes and raw
        // line breaks in strings are routine in mods.
        let Some(value) = crate::uijson::read_ui_json(&path) else {
            continue;
        };
        let Some(tags) = value.get("geotags").and_then(|v| v.as_array()) else {
            continue;
        };
        let number = |v: &serde_json::Value, max: f64| -> Option<f64> {
            v.as_f64()
                .or_else(|| v.as_str().and_then(parse_coordinate))
                .filter(|c| c.abs() <= max)
        };
        if let (Some(lat), Some(lon)) = (
            tags.first().and_then(|v| number(v, 90.0)),
            tags.get(1).and_then(|v| number(v, 180.0)),
        ) {
            return Some((lat, lon));
        }
    }
    None
}

/// One geotag as authors write it, in signed decimal degrees.
///
/// Only plain decimals (`"45.9541"`) were read, and that cost nothing while
/// CSP shipped its own table of track coordinates: the band was drawn from it.
/// Its 0.3.0 previews ship none, and 67 of the 140 tracks of a real install
/// turned out to declare a perfectly usable position in another form — the
/// band vanished from all of them at once. Forms met in that install:
/// `42° 25′ 57″ N`, `50°59′26″N`, `49.443 N`, `45.9541° N`, `52 25.054`
/// (degrees, decimal minutes), and the degree sign mangled by an encoding
/// (`50� 13' 57 N`, `35° 22? 18? N`).
///
/// Numbers are degrees, minutes, seconds in that order; any symbol between
/// them is a separator. A single `N`/`S`/`E`/`W` gives the sign. Any other
/// word — Kunos' literal `"lat"` placeholder first — means no coordinate.
fn parse_coordinate(text: &str) -> Option<f64> {
    let mut numbers: Vec<f64> = Vec::new();
    let mut negative = false;
    let mut hemisphere: Option<char> = None;
    let mut chars = text.trim().chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() || c == '.' {
            let mut token = String::new();
            while let Some(&d) = chars.peek().filter(|d| d.is_ascii_digit() || **d == '.') {
                token.push(d);
                chars.next();
            }
            numbers.push(token.parse().ok()?);
        } else if c.is_ascii_alphabetic() {
            let mut word = String::new();
            while let Some(&l) = chars.peek().filter(|l| l.is_ascii_alphabetic()) {
                word.push(l);
                chars.next();
            }
            let letter = word.to_ascii_uppercase();
            if hemisphere.is_some() || !matches!(letter.as_str(), "N" | "S" | "E" | "W") {
                return None;
            }
            hemisphere = letter.chars().next();
        } else {
            // A leading minus is a sign; everything else (°, its look-alike º,
            // ′, ″, ', ", the replacement character, spaces) only separates numbers.
            negative |= c == '-' && numbers.is_empty();
            chars.next();
        }
    }
    let (degrees, minutes, seconds) = match numbers[..] {
        [d] => (d, 0.0, 0.0),
        [d, m] => (d, m, 0.0),
        [d, m, s] => (d, m, s),
        _ => return None,
    };
    if minutes >= 60.0 || seconds >= 60.0 {
        return None;
    }
    let value = degrees + minutes / 60.0 + seconds / 3600.0;
    let south_or_west = matches!(hemisphere, Some('S' | 'W'));
    Some(if negative || south_or_west { -value } else { value })
}

/// `[SEASONS] ALLOW_ADJUSTMENTS`: the user's value wins over the shipped
/// default, and `1` (CSP's own default) applies when neither file is there —
/// a CSP-less install never reaches this code anyway, the launch screen only
/// asks once a track is chosen.
pub fn seasonal_setting(ac_install_path: &Path) -> f64 {
    let user = dirs::document_dir().map(|d| {
        d.join("Assetto Corsa")
            .join("cfg")
            .join("extension")
            .join("track_adjustments.ini")
    });
    let shipped = ac_install_path
        .join("extension")
        .join("config")
        .join("track_adjustments.ini");
    for path in user.into_iter().chain(std::iter::once(shipped)) {
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Some(v) = ini_value(&text, "SEASONS", "ALLOW_ADJUSTMENTS").and_then(|v| v.parse::<f64>().ok()) {
                return v;
            }
        }
    }
    1.0
}

/// The date the sun trajectory actually follows, given the setting and the
/// date the session carries (`None` when no season is picked).
fn effective_date(setting: f64, session_date: Option<NaiveDate>, today: NaiveDate) -> (NaiveDate, DateBasis) {
    let midsummer = || {
        (
            NaiveDate::from_ymd_opt(today.year(), MIDSUMMER.0, MIDSUMMER.1).unwrap_or(today),
            DateBasis::Midsummer,
        )
    };
    // Only "Never (use midsummer sun trajectory)" detaches the sun from the
    // calendar. Everything else follows a real date.
    if setting <= 0.0 {
        return midsummer();
    }
    match session_date {
        Some(d) => (d, DateBasis::Session),
        // MEASURED, not deduced. The wording of `1` ("With date set") reads as
        // if no date meant no adjustment at all, so this first returned the
        // midsummer trajectory. Checked in game on 29 August: at Barcelona
        // with no season, the sun rose at 07:14 on the clock — the sunrise of
        // that very day (the June solstice would have been 06:17, and a
        // missing summer time 06:14 or 05:17, in the other direction). CSP
        // takes today's date whenever the session carries none.
        None => (today, DateBasis::Today),
    }
}

/// Julian day at 00:00 UT of a calendar date.
fn julian_day(date: NaiveDate) -> f64 {
    let seconds = date
        .and_hms_opt(0, 0, 0)
        .map(|dt| dt.and_utc().timestamp())
        .unwrap_or(0) as f64;
    seconds / 86_400.0 + 2_440_587.5
}

/// Sun altitude crossings for one day, as fractional hours on the track's
/// local clock. Standard low-precision solar equations (mean anomaly →
/// equation of the centre → ecliptic longitude → declination), accurate to
/// about a minute over the years AC sessions live in — far below what a
/// gradient can show.
///
/// `None` means the sun never reaches `altitude_deg` that day; the caller
/// tells polar night from midnight sun by the sign of the cosine.
fn crossings(lat: f64, lon: f64, tz_hours: f64, date: NaiveDate, altitude_deg: f64) -> (Option<f64>, Option<f64>, f64) {
    let rad = |d: f64| d.to_radians();
    // Day number since 2000-01-01 12:00 UT, shifted by longitude: the sun
    // transits earlier in UT the further east the track is (12:00 UT minus
    // longitude/15 hours), so the shift is subtracted, not added. Getting that
    // sign wrong costs twice the longitude correction — 75 minutes at Monza,
    // which is exactly the kind of error this whole module exists to avoid.
    let n = (julian_day(date) - 2_451_545.0 + 0.0008).ceil() - lon / 360.0;
    let mean_anomaly = (357.5291 + 0.985_600_28 * n).rem_euclid(360.0);
    let m = rad(mean_anomaly);
    let center = 1.9148 * m.sin() + 0.02 * (2.0 * m).sin() + 0.0003 * (3.0 * m).sin();
    let ecliptic = rad((mean_anomaly + center + 282.9372).rem_euclid(360.0));
    let transit = 2_451_545.0 + n + 0.0053 * m.sin() - 0.0069 * (2.0 * ecliptic).sin();

    let declination = (ecliptic.sin() * rad(OBLIQUITY_DEG).sin()).asin();
    let lat = rad(lat);
    let cos_hour_angle = (rad(altitude_deg).sin() - lat.sin() * declination.sin()) / (lat.cos() * declination.cos());

    // Julian date → hours on the local clock, folded back into [0, 24).
    let local = |jd: f64| ((jd - 2_440_587.5) * 24.0 + tz_hours).rem_euclid(24.0);
    let noon = local(transit);
    if !(-1.0..=1.0).contains(&cos_hour_angle) {
        return (None, None, noon);
    }
    let hour_angle = cos_hour_angle.acos().to_degrees() / 360.0;
    (
        Some(local(transit - hour_angle)),
        Some(local(transit + hour_angle)),
        noon,
    )
}

/// UTC offset for that date at that place, summer time included. Falls back to
/// the longitude's nominal zone when CSP gives no timezone (a mod track known
/// only by its geotags): wrong by an hour here and there, but never by the
/// four hours a missing offset would cost.
fn utc_offset_hours(timezone: Option<&str>, longitude: f64, date: NaiveDate) -> f64 {
    let from_name = timezone
        .and_then(|name| name.parse::<chrono_tz::Tz>().ok())
        .and_then(|tz| {
            // Noon, not midnight: a DST transition happens at night, and the
            // hour that midnight may fall into does not exist (or exists
            // twice) on those two days a year.
            let naive = date.and_hms_opt(12, 0, 0)?;
            tz.from_local_datetime(&naive)
                .earliest()
                .map(|dt| dt.offset().fix().local_minus_utc() as f64 / 3600.0)
        });
    from_name.unwrap_or_else(|| (longitude / 15.0).round())
}

/// What time and date it is now at a track (METEO§9.1): real weather runs on
/// the real clock of the place, not on the session's.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TrackNow {
    /// Local time, decimal hours.
    pub time_hours: f64,
    /// Local date, `YYYY-MM-DD` — what `season_date` takes.
    pub date: String,
}

/// `now` is passed in, so the rule is testable; callers give `Utc::now()`.
pub fn track_now(ac_install_path: &Path, track_id: &str, layout: Option<&str>, now: DateTime<Utc>) -> Option<TrackNow> {
    let location = track_location(ac_install_path, track_id, layout)?;
    Some(local_now(location.timezone.as_deref(), location.longitude, now))
}

/// The track's local clock: its named zone, summer time included, else the
/// longitude's nominal zone — the same fallback as `utc_offset_hours`.
fn local_now(timezone: Option<&str>, longitude: f64, now: DateTime<Utc>) -> TrackNow {
    let local = match timezone.and_then(|name| name.parse::<chrono_tz::Tz>().ok()) {
        Some(tz) => now.with_timezone(&tz).naive_local(),
        None => (now + chrono::Duration::hours((longitude / 15.0).round() as i64)).naive_utc(),
    };
    TrackNow {
        time_hours: f64::from(local.hour()) + f64::from(local.minute()) / 60.0,
        date: local.date().format("%Y-%m-%d").to_string(),
    }
}

/// Sun schedule for a track on the date the game will actually use.
/// `session_date` is the session's `season_date` (`YYYY-MM-DD`), if any.
pub fn track_sun(
    ac_install_path: &Path,
    track_id: &str,
    layout: Option<&str>,
    session_date: Option<&str>,
    today: NaiveDate,
) -> Option<TrackSun> {
    let location = track_location(ac_install_path, track_id, layout)?;
    let setting = seasonal_setting(ac_install_path);
    let parsed = session_date.and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok());
    let (date, date_basis) = effective_date(setting, parsed, today);

    let tz_hours = utc_offset_hours(location.timezone.as_deref(), location.longitude, date);
    let (sunrise, sunset, solar_noon) = crossings(location.latitude, location.longitude, tz_hours, date, HORIZON_DEG);
    let (dawn, dusk, _) = crossings(
        location.latitude,
        location.longitude,
        tz_hours,
        date,
        CIVIL_TWILIGHT_DEG,
    );
    // No sunrise means one of two opposite days; the sun's height at noon
    // settles which, and the band drawn from it is all night or all day.
    let polar_night = sunrise.is_none() && noon_altitude(location.latitude, location.longitude, date) < HORIZON_DEG;

    Some(TrackSun {
        latitude: location.latitude,
        longitude: location.longitude,
        timezone: location.timezone,
        utc_offset_hours: tz_hours,
        source: location.source,
        seasonal_setting: setting,
        date_basis,
        date: date.format("%Y-%m-%d").to_string(),
        sunrise,
        sunset,
        dawn,
        dusk,
        solar_noon,
        polar_night,
    })
}

/// Sun altitude at solar noon — the highest it gets that day. Only used to
/// tell polar night from midnight sun.
fn noon_altitude(lat: f64, lon: f64, date: NaiveDate) -> f64 {
    let rad = |d: f64| d.to_radians();
    let n = (julian_day(date) - 2_451_545.0 + 0.0008).ceil() - lon / 360.0;
    let mean_anomaly = (357.5291 + 0.985_600_28 * n).rem_euclid(360.0);
    let m = rad(mean_anomaly);
    let center = 1.9148 * m.sin() + 0.02 * (2.0 * m).sin() + 0.0003 * (3.0 * m).sin();
    let ecliptic = rad((mean_anomaly + center + 282.9372).rem_euclid(360.0));
    let declination = (ecliptic.sin() * rad(OBLIQUITY_DEG).sin()).asin().to_degrees();
    90.0 - (lat - declination).abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    /// CSP's table of a synthetic install, and no other: the machine running
    /// the tests may have a real Content Manager whose table knows Spa.
    fn csp_table(ac: &Path) -> Vec<(PathBuf, CoordSource)> {
        params_tables(ac).into_iter().take(1).collect()
    }

    // Spa as Content Manager shows it: a Kunos track whose `ui_track.json`
    // says `["lat", "lon"]`, known only to CM's copy of the table once CSP
    // (0.3.0 previews) stopped shipping its own. CSP's still wins when there.
    #[test]
    fn content_managers_table_locates_a_track_after_csps() {
        let dir = crate::testutil::temp_dir("sun-cm");
        let ui = dir.join("content").join("tracks").join("spa").join("ui");
        std::fs::create_dir_all(&ui).unwrap();
        std::fs::write(ui.join("ui_track.json"), r#"{"geotags": ["lat", "lon"]}"#).unwrap();
        let cm = dir.join("cm").join("Track Params.ini");
        std::fs::create_dir_all(cm.parent().unwrap()).unwrap();
        std::fs::write(
            &cm,
            "[spa]\nHEADING_ANGLE=0\nLATITUDE=50.4552\nLONGITUDE=5.95238\nTIMEZONE=Europe/Paris\n",
        )
        .unwrap();
        let mut tables = csp_table(&dir);
        tables.push((cm, CoordSource::Cm));

        let loc = locate(&tables, &dir, "spa", None).expect("found in CM's table");
        assert_eq!(loc.source, CoordSource::Cm);
        assert_eq!(loc.timezone.as_deref(), Some("Europe/Paris"), "timezone comes with it");

        let csp = dir.join("extension").join("config");
        std::fs::create_dir_all(&csp).unwrap();
        std::fs::write(
            csp.join("data_track_params.ini"),
            "[spa]\nLATITUDE=50.44\nLONGITUDE=5.97\n",
        )
        .unwrap();
        let loc = locate(&tables, &dir, "spa", None).expect("found");
        assert_eq!(loc.source, CoordSource::Csp, "what the game reads comes first");
    }

    /// METEO§9.1: real weather takes the track's own clock — its named zone
    /// with summer time, else its longitude — and the local date can differ
    /// from the UTC one.
    #[test]
    fn the_track_clock_follows_its_time_zone() {
        let now = Utc.with_ymd_and_hms(2026, 7, 15, 22, 30, 0).unwrap();
        let paris = local_now(Some("Europe/Paris"), 5.95, now);
        assert_eq!(paris.date, "2026-07-16", "past midnight in summer time");
        assert!(
            (paris.time_hours - 0.5).abs() < 1e-9,
            "00:30 local, got {}",
            paris.time_hours
        );

        let nominal = local_now(None, -118.0, now);
        assert_eq!(nominal.date, "2026-07-15", "eight hours behind, same day");
        assert!(
            (nominal.time_hours - 14.5).abs() < 1e-9,
            "14:30 by the longitude, got {}",
            nominal.time_hours
        );
    }

    /// Minutes between an hour value and an expected `HH:MM`.
    fn minutes_off(hours: f64, expected_h: f64, expected_m: f64) -> f64 {
        (hours * 60.0 - (expected_h * 60.0 + expected_m)).abs()
    }

    // SESSION§3.3 — sunrise/sunset must match the real world within a couple of
    // minutes, otherwise "start at sunset" puts the car in the dark. Reference
    // values: Monza, 15 July 2026, CEST (UTC+2) — 05:47 / 21:07.
    #[test]
    fn monza_midsummer_matches_real_sunrise_and_sunset() {
        let (rise, set, noon) = crossings(45.464199, 9.19034, 2.0, date(2026, 7, 15), HORIZON_DEG);
        let (rise, set) = (rise.unwrap(), set.unwrap());
        assert!(
            minutes_off(rise, 5.0, 47.0) < 3.0,
            "sunrise {rise} should be near 05:47"
        );
        assert!(minutes_off(set, 21.0, 7.0) < 3.0, "sunset {set} should be near 21:07");
        assert!(
            minutes_off(noon, 13.0, 27.0) < 3.0,
            "solar noon {noon} should be near 13:27"
        );
    }

    // Same equations on a winter day and a different meridian: Silverstone,
    // 21 December 2026, GMT — 08:12 / 15:56.
    #[test]
    fn silverstone_winter_solstice_matches_real_times() {
        let (rise, set, _) = crossings(52.090672, -1.02193, 0.0, date(2026, 12, 21), HORIZON_DEG);
        let (rise, set) = (rise.unwrap(), set.unwrap());
        assert!(
            minutes_off(rise, 8.0, 12.0) < 3.0,
            "sunrise {rise} should be near 08:12"
        );
        assert!(minutes_off(set, 15.0, 56.0) < 3.0, "sunset {set} should be near 15:56");
    }

    // Civil twilight brackets the sun's crossing on both sides — the whole
    // point of the second pair of times.
    #[test]
    fn civil_twilight_brackets_sunrise_and_sunset() {
        let (rise, set, _) = crossings(45.464199, 9.19034, 2.0, date(2026, 7, 15), HORIZON_DEG);
        let (dawn, dusk, _) = crossings(45.464199, 9.19034, 2.0, date(2026, 7, 15), CIVIL_TWILIGHT_DEG);
        assert!(dawn.unwrap() < rise.unwrap(), "dawn comes before sunrise");
        assert!(dusk.unwrap() > set.unwrap(), "dusk comes after sunset");
    }

    // Above the polar circle the sun does not cross the horizon at all: no
    // times rather than nonsense ones.
    #[test]
    fn polar_day_and_night_have_no_crossings() {
        let (rise, set, _) = crossings(78.22, 15.65, 1.0, date(2026, 6, 21), HORIZON_DEG);
        assert!(
            rise.is_none() && set.is_none(),
            "midnight sun never crosses the horizon"
        );
        assert!(
            noon_altitude(78.22, 15.65, date(2026, 6, 21)) > HORIZON_DEG,
            "sun stays up"
        );
        let (rise, set, _) = crossings(78.22, 15.65, 1.0, date(2026, 12, 21), HORIZON_DEG);
        assert!(
            rise.is_none() && set.is_none(),
            "polar night never crosses the horizon either"
        );
        assert!(
            noon_altitude(78.22, 15.65, date(2026, 12, 21)) < HORIZON_DEG,
            "sun stays down"
        );
    }

    // Summer time is not optional: the same instant reads an hour later on the
    // clock, and that hour is exactly what makes a sunset lap start too early.
    #[test]
    fn timezone_offset_follows_summer_time() {
        assert_eq!(utc_offset_hours(Some("Europe/Berlin"), 9.19, date(2026, 7, 15)), 2.0);
        assert_eq!(utc_offset_hours(Some("Europe/Berlin"), 9.19, date(2026, 1, 15)), 1.0);
        assert_eq!(utc_offset_hours(Some("Europe/London"), -1.02, date(2026, 12, 21)), 0.0);
    }

    // A track known only by its geotags has no timezone; the nominal zone of
    // its meridian beats having none at all.
    #[test]
    fn missing_timezone_falls_back_to_longitude() {
        assert_eq!(utc_offset_hours(None, 9.19, date(2026, 7, 15)), 1.0);
        assert_eq!(utc_offset_hours(Some("Not/AZone"), 139.7, date(2026, 7, 15)), 9.0);
    }

    // SESSION§3.3 — ALLOW_ADJUSTMENTS decides which date the sun follows, and the
    // four documented values do not agree with each other.
    #[test]
    fn seasonal_setting_decides_the_date_basis() {
        let today = date(2026, 3, 10);
        let session = Some(date(2026, 12, 24));
        assert_eq!(
            effective_date(0.0, session, today).1,
            DateBasis::Midsummer,
            "0 ignores the date"
        );
        assert_eq!(
            effective_date(1.0, session, today).0,
            date(2026, 12, 24),
            "1 follows a date that is set"
        );
        assert_eq!(
            effective_date(1.0, None, today).1,
            DateBasis::Today,
            "1 without a date follows today (measured in game, see effective_date)"
        );
        assert_eq!(
            effective_date(0.5, None, today).1,
            DateBasis::Today,
            "0.5 keeps the actual trajectory"
        );
        assert_eq!(
            effective_date(2.0, None, today).1,
            DateBasis::Today,
            "2 falls back to the real date"
        );
        assert_eq!(
            effective_date(0.0, None, today).0,
            date(2026, 6, 21),
            "midsummer is the June solstice"
        );
    }

    // Not a check: reads the tracks of a real install and prints what the band
    // will draw for each. The equations are pinned by the tests above; what
    // this one exercises is the plumbing around them — sections found, summer
    // time applied, geotags picked up for the one mod track CSP ignores.
    // `PITBOX_AC_ROOT=D:\...\assettocorsa cargo test --lib sun -- --ignored --nocapture`
    #[test]
    #[ignore = "needs a real Assetto Corsa install; measurement, not a check"]
    fn every_installed_track_gives_up_its_sun() {
        let Ok(ac_root) = std::env::var("PITBOX_AC_ROOT") else {
            eprintln!("PITBOX_AC_ROOT unset, skipping");
            return;
        };
        let ac = std::path::PathBuf::from(ac_root);
        eprintln!("ALLOW_ADJUSTMENTS = {}", seasonal_setting(&ac));
        let mut entries: Vec<_> = std::fs::read_dir(ac.join("content").join("tracks"))
            .expect("tracks folder")
            .flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        entries.sort();
        let fmt = |h: Option<f64>| match h {
            // Total minutes, not truncated hours plus rounded minutes: the
            // latter prints "04:60" (Brands Hatch, mid-July).
            Some(h) => {
                let total = (h * 60.0).round() as u32;
                format!("{:02}:{:02}", (total / 60) % 24, total % 60)
            }
            None => "  —  ".to_string(),
        };
        for id in entries {
            match track_sun(&ac, &id, None, Some("2026-07-15"), date(2026, 7, 15)) {
                Some(s) => eprintln!(
                    "{id:<32} {:>8.3},{:>8.3} {:<18} UTC{:+.0} {} → {}  [{:?}]",
                    s.latitude,
                    s.longitude,
                    s.timezone.clone().unwrap_or_else(|| "-".into()),
                    s.utc_offset_hours,
                    fmt(s.sunrise),
                    fmt(s.sunset),
                    s.source
                ),
                None => eprintln!("{id:<32} no location"),
            }
        }
    }

    // The shipped CSP files document every value inline; a comment left in the
    // parsed value would make every number unparseable.
    #[test]
    fn a_table_names_its_tracks_by_lowercase_id() {
        let text = "[Imola]
LATITUDE=44.3
NAME=Imola ; the Kunos one

[nohesi]
LATITUDE=1
[ks_spa]
NAME=
";
        assert_eq!(
            names_in(text),
            vec![("imola".to_string(), "Imola".to_string())],
            "a section without a name, or an empty one, names nothing"
        );
    }

    #[test]
    fn ini_value_reads_sections_and_strips_comments() {
        let text = "[SEASONS]\nALLOW_ADJUSTMENTS=0.5 ; Use seasons; more prose\n\n[OTHER]\nALLOW_ADJUSTMENTS=2\n";
        assert_eq!(ini_value(text, "SEASONS", "ALLOW_ADJUSTMENTS").as_deref(), Some("0.5"));
        assert_eq!(ini_value(text, "OTHER", "ALLOW_ADJUSTMENTS").as_deref(), Some("2"));
        assert_eq!(ini_value(text, "MISSING", "ALLOW_ADJUSTMENTS"), None);
    }

    // Real shape of `data_track_params.ini`, and the layout of an install:
    // section per track id, no per-layout entry.
    #[test]
    fn track_location_reads_csp_params_before_geotags() {
        let dir = crate::testutil::temp_dir("sun-params");
        let cfg = dir.join("extension").join("config");
        std::fs::create_dir_all(&cfg).unwrap();
        std::fs::write(
            cfg.join("data_track_params.ini"),
            "[ks_nordschleife]\nHEADING_ANGLE=-10\nLATITUDE=50.3356\nLONGITUDE=6.9475\nTIMEZONE=Europe/Berlin\n",
        )
        .unwrap();
        let loc = locate(&csp_table(&dir), &dir, "ks_nordschleife", None).expect("track found");
        assert_eq!(loc.source, CoordSource::Csp, "CSP's own table is the reference");
        assert_eq!(loc.timezone.as_deref(), Some("Europe/Berlin"));
        assert!((loc.latitude - 50.3356).abs() < 1e-6, "latitude read as written");
    }

    // A mod track CSP does not list: its own geotags carry it. Kunos' literal
    // ["lat", "lon"] placeholder must NOT be taken for coordinates.
    #[test]
    fn geotags_fallback_ignores_the_kunos_placeholder() {
        let dir = crate::testutil::temp_dir("sun-geotags");
        let ui = dir.join("content").join("tracks").join("rmi_mdpietra").join("ui");
        std::fs::create_dir_all(&ui).unwrap();
        std::fs::write(
            ui.join("ui_track.json"),
            r#"{"name": "Montagna", "geotags": ["44.8976", "8.8637"]}"#,
        )
        .unwrap();
        let loc = locate(&csp_table(&dir), &dir, "rmi_mdpietra", None).expect("geotags found");
        assert_eq!(loc.source, CoordSource::Geotags);
        assert!(loc.timezone.is_none(), "geotags carry no timezone");

        let ui = dir.join("content").join("tracks").join("spa").join("ui");
        std::fs::create_dir_all(&ui).unwrap();
        std::fs::write(ui.join("ui_track.json"), r#"{"geotags": ["lat", "lon"]}"#).unwrap();
        assert!(
            locate(&csp_table(&dir), &dir, "spa", None).is_none(),
            "the placeholder is not a location"
        );
    }

    // Real geotags of one install, each in a form the plain-decimal reading
    // missed: without CSP's table (0.3.0 previews ship none), 67 tracks of 140
    // lost their day/night band although they declare where they are.
    #[test]
    fn geotags_read_in_every_form_authors_write_them() {
        let cases: &[(&str, f64)] = &[
            ("44.8976", 44.8976),
            ("45.9541° N", 45.9541),
            ("49.443 N", 49.443),
            ("42° 25′ 57″ N", 42.0 + 25.0 / 60.0 + 57.0 / 3600.0),
            ("18° 46′ 55″ E", 18.0 + 46.0 / 60.0 + 55.0 / 3600.0),
            ("50°59′26″N", 50.0 + 59.0 / 60.0 + 26.0 / 3600.0),
            ("27° 59′ 25″ S", -(27.0 + 59.0 / 60.0 + 25.0 / 3600.0)),
            ("52 25.054", 52.0 + 25.054 / 60.0),
            ("50\u{FFFD} 13' 57 N", 50.0 + 13.0 / 60.0 + 57.0 / 3600.0),
            ("35° 22? 18? N", 35.0 + 22.0 / 60.0 + 18.0 / 3600.0),
            ("1\u{FFFD} 21' 19.4 N", 1.0 + 21.0 / 60.0 + 19.4 / 3600.0),
            ("41º 53' 16\" N", 41.0 + 53.0 / 60.0 + 16.0 / 3600.0),
            ("-3.7038", -3.7038),
            ("W 3.7038", -3.7038),
        ];
        for &(text, expected) in cases {
            let got = parse_coordinate(text);
            assert!(
                got.is_some_and(|v| (v - expected).abs() < 1e-9),
                "{text:?} read as {got:?}, expected {expected}"
            );
        }
        for text in ["lat", "lon", "", "N", "12 34 56 78", "45 75", "50 N S", "near Spa 50.4"] {
            assert_eq!(parse_coordinate(text), None, "{text:?} is not a coordinate");
        }
    }

    // Kotor-Trojica, as shipped: a track whose position lives only in its
    // layout's `ui_track.json`, written in degrees, minutes and seconds.
    // A layout file without geotags must not hide the track's own ones either.
    #[test]
    fn geotags_in_dms_and_layout_files_give_a_location() {
        let dir = crate::testutil::temp_dir("sun-dms");
        let ui = dir
            .join("content")
            .join("tracks")
            .join("lemax_kotor-trojica")
            .join("ui");
        std::fs::create_dir_all(ui.join("trojica")).unwrap();
        std::fs::write(
            ui.join("trojica").join("ui_track.json"),
            "{\"name\": \"Kotor-Trojica\", \"geotags\": [\"42° 25′ 57″ N\", \"18° 46′ 55″ E\"]}",
        )
        .unwrap();
        let loc = locate(&csp_table(&dir), &dir, "lemax_kotor-trojica", Some("trojica")).expect("DMS geotags read");
        assert!((loc.latitude - 42.4325).abs() < 1e-3, "latitude {}", loc.latitude);
        assert!((loc.longitude - 18.7819).abs() < 1e-3, "longitude {}", loc.longitude);

        let ui = dir.join("content").join("tracks").join("two_files").join("ui");
        std::fs::create_dir_all(ui.join("short")).unwrap();
        std::fs::write(ui.join("short").join("ui_track.json"), r#"{"name": "Short"}"#).unwrap();
        std::fs::write(ui.join("ui_track.json"), r#"{"geotags": ["44.8976", "8.8637"]}"#).unwrap();
        assert!(
            locate(&csp_table(&dir), &dir, "two_files", Some("short")).is_some(),
            "the track's own file is read when the layout's says nothing"
        );
        assert!(
            locate(&csp_table(&dir), &dir, "lemax_kotor-trojica", None).is_some(),
            "no layout given: any layout's position is the track's"
        );
    }

    // A latitude beyond the pole is a typo or two values swapped: no band
    // rather than a sun computed for nowhere.
    #[test]
    fn geotags_out_of_range_are_not_a_location() {
        let dir = crate::testutil::temp_dir("sun-range");
        let ui = dir.join("content").join("tracks").join("swapped").join("ui");
        std::fs::create_dir_all(&ui).unwrap();
        std::fs::write(ui.join("ui_track.json"), r#"{"geotags": ["120.5", "45.2"]}"#).unwrap();
        assert!(locate(&csp_table(&dir), &dir, "swapped", None).is_none());
    }
}
