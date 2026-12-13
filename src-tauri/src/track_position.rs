//! Where a track is, when the user had to say it (§6.5).
//!
//! A track's position comes from CSP's table, Content Manager's copy of it,
//! or the mod's own `ui_track.json` geotags (`sun::track_location`). Many mods
//! carry Kunos' literal `["lat", "lon"]` placeholder and are in neither table:
//! no real weather, no sunrise. The user places them here, and that position
//! wins over every other source — it is the one a person checked.
//!
//! **Stored in the base, read without it.** The entry is a decision of the
//! user's, so it lives in `overlay.sqlite` (`track_position_user`, keyed by
//! track id, no foreign key: a place survives a deletion and a reimport). But
//! its readers — the weather, the sun band, the Online page, the MCP catalog —
//! hold an AC path and no connection, through eight call sites. So the table
//! is mirrored in memory: filled at startup ([`load`]), after a library
//! import, and on every write ([`save`]), which keeps it exact without
//! threading a connection everywhere.
//!
//! **Placing a track by its town.** The mod's `ui_track.json` usually names
//! the town (`"city": "Biguglia"`) even when its geotags are the placeholder.
//! [`search_places`] asks Open-Meteo's geocoding — the provider the weather
//! already uses, free and without a key — and the user picks one result:
//! never placed automatically, homonyms are common.

use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const HOST: &str = "geocoding-api.open-meteo.com";
const TIMEOUT_MS: i32 = 8000;
/// Enough to tell homonyms apart, few enough to read at a glance.
const RESULTS: usize = 8;

/// A position given by the user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UserPosition {
    pub latitude: f64,
    pub longitude: f64,
    /// The place it was picked as (`Biguglia, France`), shown instead of the
    /// coordinates; `None` for coordinates pasted by hand.
    pub place: Option<String>,
}

impl UserPosition {
    fn is_valid(&self) -> bool {
        self.latitude.is_finite()
            && self.longitude.is_finite()
            && self.latitude.abs() <= 90.0
            && self.longitude.abs() <= 180.0
    }
}

fn mirror() -> &'static RwLock<HashMap<String, UserPosition>> {
    static MIRROR: OnceLock<RwLock<HashMap<String, UserPosition>>> = OnceLock::new();
    MIRROR.get_or_init(|| RwLock::new(HashMap::new()))
}

/// Track ids are folder names: compared without case, as Windows does.
fn key(track_id: &str) -> String {
    track_id.to_lowercase()
}

/// Reads every entry of the base into memory. At startup and after a library
/// import; a failure leaves the tracks where their files put them.
pub fn load(conn: &Connection) {
    let read = || -> rusqlite::Result<HashMap<String, UserPosition>> {
        let mut stmt = conn.prepare("SELECT track_id, latitude, longitude, place FROM track_position_user")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                key(&r.get::<_, String>(0)?),
                UserPosition {
                    latitude: r.get(1)?,
                    longitude: r.get(2)?,
                    place: r.get(3)?,
                },
            ))
        })?;
        rows.collect()
    };
    match read() {
        Ok(all) => {
            if let Ok(mut m) = mirror().write() {
                *m = all;
            }
        }
        Err(e) => log::warn!("track positions given by the user not read: {e}"),
    }
}

/// The position the user gave a track, if any.
pub fn get(track_id: &str) -> Option<UserPosition> {
    mirror().read().ok()?.get(&key(track_id)).cloned()
}

/// Gives a track its position, or with `None` takes it back — the track then
/// goes back to what its files say. Coordinates out of range are refused.
pub fn save(conn: &Connection, track_id: &str, position: Option<&UserPosition>) -> Result<(), String> {
    let id = key(track_id);
    let stored = match position {
        Some(p) => {
            if !p.is_valid() {
                return Err(crate::errors::TRACK_POSITION_INVALID.into());
            }
            let place = p.place.as_deref().map(str::trim).filter(|s| !s.is_empty());
            conn.execute(
                "INSERT INTO track_position_user (track_id, latitude, longitude, place, edited_at)
                 VALUES (?1, ?2, ?3, ?4, datetime('now'))
                 ON CONFLICT(track_id) DO UPDATE SET
                   latitude = ?2, longitude = ?3, place = ?4, edited_at = datetime('now')",
                params![id, p.latitude, p.longitude, place],
            )
            .map_err(|e| e.to_string())?;
            Some(UserPosition {
                place: place.map(str::to_string),
                ..p.clone()
            })
        }
        None => {
            conn.execute("DELETE FROM track_position_user WHERE track_id = ?1", [&id])
                .map_err(|e| e.to_string())?;
            None
        }
    };
    // Only the entry written: reloading the whole table here wiped what another
    // base had put in the mirror (the tests, one base each, ran into it).
    if let Ok(mut m) = mirror().write() {
        match stored {
            Some(p) => m.insert(id, p),
            None => m.remove(&id),
        };
    }
    Ok(())
}

/// A place Open-Meteo's geocoding knows.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlaceFound {
    pub name: String,
    /// Region (`admin1`): what tells two homonyms of a country apart.
    pub region: Option<String>,
    pub country: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
}

/// The places matching a name, in `language` (`fr`, `en`…). Fails with an
/// error key when the service cannot be reached; no match is an empty list.
/// Blocking: call it off the window thread.
pub fn search_places(query: &str, language: &str) -> Result<Vec<PlaceFound>, &'static str> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let path = format!(
        "/v1/search?name={}&count={RESULTS}&language={}&format=json",
        crate::http::encode_query_value(query),
        crate::http::encode_query_value(language),
    );
    let Some(response) = crate::http::get(HOST, &path, &crate::http::app_user_agent(), TIMEOUT_MS) else {
        log::warn!("place search: Open-Meteo could not be reached");
        return Err(crate::errors::PLACE_SEARCH_UNREACHABLE);
    };
    if response.status != 200 {
        log::warn!("place search: Open-Meteo answered {}", response.status);
        return Err(crate::errors::PLACE_SEARCH_UNREACHABLE);
    }
    Ok(parse_places(&response.body))
}

/// Open-Meteo's answer: `results` is absent, not empty, when nothing matches.
fn parse_places(body: &[u8]) -> Vec<PlaceFound> {
    let Ok(json) = serde_json::from_slice::<Value>(body) else {
        return Vec::new();
    };
    let text = |v: &Value, k: &str| {
        v.get(k)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    json.get("results")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|r| {
            Some(PlaceFound {
                name: text(r, "name")?,
                region: text(r, "admin1"),
                country: text(r, "country"),
                latitude: r.get("latitude")?.as_f64()?,
                longitude: r.get("longitude")?.as_f64()?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base(tag: &str) -> (crate::testutil::TempDir, Connection) {
        let dir = crate::testutil::temp_dir(tag);
        let conn = crate::overlay::open(&dir.join("overlay.sqlite")).unwrap();
        (dir, conn)
    }

    /// §6.5: a position given is read back by any reader, without case, and
    /// taking it back returns the track to its files.
    #[test]
    fn a_given_position_is_read_back_and_taken_back() {
        let (_dir, conn) = base("trackpos-save");
        let p = UserPosition {
            latitude: 42.6268,
            longitude: 9.4204,
            place: Some(" Biguglia, France ".into()),
        };
        save(&conn, "Test_Lancone_Save", Some(&p)).unwrap();
        let got = get("test_lancone_save").expect("read back without case");
        assert_eq!((got.latitude, got.longitude), (42.6268, 9.4204));
        assert_eq!(got.place.as_deref(), Some("Biguglia, France"), "trimmed");
        save(&conn, "test_lancone_save", None).unwrap();
        assert_eq!(get("test_lancone_save"), None, "taken back");
    }

    /// A position saved through one base does not wipe the mirror of what
    /// another base put there - the tests, one base each, ran into it.
    #[test]
    fn a_save_keeps_the_other_entries_of_the_mirror() {
        let (_a, conn_a) = base("trackpos-keep-a");
        let (_b, conn_b) = base("trackpos-keep-b");
        let p = UserPosition {
            latitude: 1.0,
            longitude: 2.0,
            place: None,
        };
        save(&conn_a, "test_keep_a", Some(&p)).unwrap();
        save(&conn_b, "test_keep_b", Some(&p)).unwrap();
        assert!(get("test_keep_a").is_some(), "the first entry survives the second save");
        save(&conn_a, "test_keep_a", None).unwrap();
        save(&conn_b, "test_keep_b", None).unwrap();
    }

    /// Coordinates out of range are refused, never stored.
    #[test]
    fn coordinates_out_of_range_are_refused() {
        let (_dir, conn) = base("trackpos-invalid");
        let p = UserPosition {
            latitude: 95.0,
            longitude: 9.0,
            place: None,
        };
        assert_eq!(
            save(&conn, "test_out_of_range", Some(&p)),
            Err(crate::errors::TRACK_POSITION_INVALID.to_string())
        );
        assert_eq!(get("test_out_of_range"), None, "nothing stored");
    }

    /// Open-Meteo's answer as received for "Biguglia" on 2026-12-01 reads into
    /// places; an answer without `results` is no place, not an error.
    #[test]
    fn a_real_geocoding_answer_reads() {
        let body = br#"{"results":[{"id":3032552,"name":"Biguglia","latitude":42.62678,"longitude":9.42038,
            "elevation":20.0,"feature_code":"PPL","country_code":"FR","admin1":"Corse","admin2":"Haute-Corse",
            "country":"France"}],"generationtime_ms":0.5}"#;
        assert_eq!(
            parse_places(body),
            vec![PlaceFound {
                name: "Biguglia".into(),
                region: Some("Corse".into()),
                country: Some("France".into()),
                latitude: 42.62678,
                longitude: 9.42038,
            }]
        );
        assert!(parse_places(br#"{"generationtime_ms":0.3}"#).is_empty());
        assert!(parse_places(b"not json").is_empty());
    }

    /// §6.5: the position given wins over the mod's own geotags — for the
    /// weather and the sun alike, which all read `sun::track_location`.
    #[test]
    fn the_given_position_wins_over_the_files() {
        let (dir, conn) = base("trackpos-wins");
        let ui = dir.join("content").join("tracks").join("test_wins").join("ui");
        std::fs::create_dir_all(&ui).unwrap();
        std::fs::write(ui.join("ui_track.json"), r#"{"geotags": ["45.0", "7.0"]}"#).unwrap();
        let before = crate::sun::track_location(&dir, "test_wins", None).expect("the files place it");
        assert_eq!(before.source, crate::sun::CoordSource::Geotags);
        let p = UserPosition {
            latitude: 42.6,
            longitude: 9.4,
            place: None,
        };
        save(&conn, "test_wins", Some(&p)).unwrap();
        let after = crate::sun::track_location(&dir, "test_wins", None).expect("placed");
        assert_eq!((after.latitude, after.longitude), (42.6, 9.4), "the user's position");
        assert_eq!(after.source, crate::sun::CoordSource::User);
        assert!(after.timezone.is_none(), "no timezone of its own");
        save(&conn, "test_wins", None).unwrap();
    }
}
