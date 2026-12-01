//! A lap time where none was driven (METEO§2.2): the track's AI spline and the
//! car's power-to-weight ratio, read here and handed to the simulation of the
//! `pitbox-weather` crate, then brought to the user's own pace by the laps they
//! did drive elsewhere.
//!
//! Read only: the spline is read where the game has it, whether a hardlink to
//! the library or a file of the game's own, and never written.

use std::path::Path;

use pitbox_weather::laptime::{calibration, parse_ai_spline, simulate_lap};
use rusqlite::Connection;

/// How many real laps the calibration measures the model against: enough for
/// a median, few enough to stay quick on every preview.
const CALIBRATION_LAPS: usize = 12;

/// The AI spline of a track layout, the layout's own before the track's.
fn spline(ac_root: &Path, track_id: &str, layout: Option<&str>) -> Option<Vec<[f32; 3]>> {
    let track = ac_root.join("content").join("tracks").join(track_id);
    let mut files = Vec::new();
    if let Some(l) = layout.filter(|l| !l.is_empty()) {
        files.push(track.join(l).join("ai").join("fast_lane.ai"));
    }
    files.push(track.join("ai").join("fast_lane.ai"));
    files
        .into_iter()
        .find_map(|path| std::fs::read(path).ok())
        .and_then(|bytes| parse_ai_spline(&bytes))
}

/// The car's weight over power from its tech sheet (FICHE§4), in kg per
/// horsepower — a kg/cv or kg/ps is within 2 % of it, near enough here.
fn kg_per_hp(conn: &Connection, car_id: &str) -> Option<f32> {
    let sheet = crate::techsheet::effective(conn, car_id)
        .inspect_err(|e| log::warn!("lap estimate: tech sheet of {car_id} unreadable — {e}"))
        .ok()?;
    let value = &sheet.values.get(crate::techsheet::field::PWRATIO)?.value;
    let unit = value.get("unit")?.as_str()?;
    if !["kg/hp", "kg/cv", "kg/ps"].contains(&unit) {
        return None;
    }
    value.get("n")?.as_f64().map(|n| n as f32)
}

fn simulated_s(conn: &Connection, ac_root: &Path, car_id: &str, track_id: &str, layout: Option<&str>) -> Option<f32> {
    simulate_lap(&spline(ac_root, track_id, layout)?, kg_per_hp(conn, car_id)?)
}

/// A lap of this car on this layout, simulated then brought to the user's
/// pace, in milliseconds. `None` without a spline or a power-to-weight ratio:
/// the race then stays of unknown length, never invented.
pub fn simulated_lap_ms(
    conn: &Connection,
    ac_root: &Path,
    car_id: &str,
    track_id: &str,
    layout: Option<&str>,
) -> Option<u64> {
    let lap = simulated_s(conn, ac_root, car_id, track_id, layout)?;
    let laps = crate::overlay::recent_best_laps(conn, CALIBRATION_LAPS)
        .inspect_err(|e| log::warn!("lap estimate: lap history unreadable — {e}"))
        .unwrap_or_default();
    let pairs: Vec<(f32, f32)> = laps
        .iter()
        .filter_map(|lap| {
            let simulated = simulated_s(conn, ac_root, &lap.car_id, &lap.track_id, lap.layout.as_deref())?;
            Some((lap.best_lap_ms as f32 / 1000.0, simulated))
        })
        .collect();
    Some((lap * calibration(&pairs) * 1000.0).round() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::temp_dir;

    /// A square of 400 m sides, rounded, written as a version-7 spline.
    fn write_spline(ac: &Path, track: &str) {
        let mut points = Vec::new();
        for side in 0..4 {
            for k in 0..400 {
                let t = k as f32;
                let (x, z) = match side {
                    0 => (t, 0.0),
                    1 => (400.0, t),
                    2 => (400.0 - t, 400.0),
                    _ => (0.0, 400.0 - t),
                };
                points.push([x, 0.0, z]);
            }
        }
        let mut bytes = Vec::new();
        for v in [7_i32, points.len() as i32, 0, 0] {
            bytes.extend(v.to_le_bytes());
        }
        for (i, p) in points.iter().enumerate() {
            for v in [p[0], p[1], p[2], i as f32] {
                bytes.extend(v.to_le_bytes());
            }
            bytes.extend((i as i32).to_le_bytes());
        }
        let dir = ac.join("content").join("tracks").join(track).join("ai");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("fast_lane.ai"), bytes).unwrap();
    }

    /// METEO§2.2: without the track's spline, or without the car's ratio,
    /// there is no estimate — the race stays of unknown length.
    #[test]
    fn no_spline_or_no_ratio_gives_no_estimate() {
        let base = temp_dir("laptime-none");
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        assert_eq!(
            simulated_lap_ms(&conn, &base, "car", "nowhere", None),
            None,
            "no spline"
        );
        write_spline(&base, "square");
        assert_eq!(
            simulated_lap_ms(&conn, &base, "car", "square", None),
            None,
            "a car without a tech sheet has no ratio"
        );
    }

    /// METEO§2.2: the spline is the layout's own before the track's.
    #[test]
    fn the_layout_s_spline_comes_first() {
        let base = temp_dir("laptime-layout");
        write_spline(&base, "square");
        assert!(
            spline(&base, "square", Some("gp")).is_some(),
            "falls back to the track's"
        );
        assert!(spline(&base, "square", None).is_some(), "the track's");
        assert!(spline(&base, "other", None).is_none(), "none elsewhere");
    }
}
