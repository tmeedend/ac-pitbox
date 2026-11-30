//! Pit Box's own slots as a Pure Planner "stamp" plan (METEO§4.2).
//!
//! pureCtrl only plays Pure plan files, so slots of unequal durations reach it
//! through one. This module builds that file's content; it reads and writes
//! nothing — the caller hands in Pure's preset table and writes the result.
//!
//! What was verified in game (2026-11-30, METEO§4.2), and why each value below
//! is what it is:
//! - a stamp plan sets the game's clock to its first timestamp, whatever the
//!   session asked for: the first timestamp must be the session's start;
//! - the plan's own `timemulti` drives its clock, the session's is ignored:
//!   it must be the session's multiplier;
//! - a stamp plan's durations are game seconds, not real ones.

use std::collections::HashMap;

use serde::Serialize;
use serde_json::Value;

use crate::condition::WeatherCondition;
use crate::plan::WeatherSlot;

/// Pure's plan type for "stamp". Type 1 (daycycle) would have every duration
/// rescaled to fill 86 400 s when Pure loads it.
const STAMP_TYPE: u8 = 3;

/// The values a segment takes from Pure's preset for its condition: the rain
/// a condition means is in the preset, not in its index — Pure loads plans
/// with a dry preset as defaults, so `index: 7` alone would be a dry sky.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct PresetValues {
    pub rain_amount: f64,
    pub rain_probability: f64,
    pub rain_variance: f64,
    pub rain_wetness: f64,
    pub rain_water: f64,
    pub wind_strength: f64,
    pub humidity: f64,
    pub mist: f64,
}

/// Pure's `WeatherPresets/Default_WeatherPresets.json`, by `ac.WeatherType` id.
/// It belongs to Pure and is read at each launch, never copied into Pit Box.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PurePresetTable {
    by_index: HashMap<u8, PresetValues>,
}

impl PurePresetTable {
    /// The table of Pure's preset file. Each preset is a positional array:
    /// name, `ac.WeatherType` id, then the eight values of `PresetValues` in
    /// this order (further columns are Pure's own, and unused here). A row of
    /// another shape is left out rather than guessed; `None` when the file is
    /// not an array at all.
    pub fn parse(json: &str) -> Option<Self> {
        let rows: Vec<Value> = serde_json::from_str(json).ok()?;
        let by_index = rows.iter().filter_map(preset_row).collect();
        Some(Self { by_index })
    }

    pub fn get(&self, ac_type_id: u8) -> Option<&PresetValues> {
        self.by_index.get(&ac_type_id)
    }

    /// The conditions a stamp plan can carry: those with a preset.
    pub fn conditions(&self) -> Vec<WeatherCondition> {
        crate::condition::ALL
            .into_iter()
            .filter(|c| self.by_index.contains_key(&c.ac_type_id()))
            .collect()
    }
}

fn preset_row(row: &Value) -> Option<(u8, PresetValues)> {
    let cells = row.as_array()?;
    let index = u8::try_from(cells.get(1)?.as_u64()?).ok()?;
    let number = |i: usize| cells.get(i)?.as_f64();
    let values = PresetValues {
        rain_amount: number(2)?,
        rain_probability: number(3)?,
        rain_variance: number(4)?,
        rain_wetness: number(5)?,
        rain_water: number(6)?,
        wind_strength: number(7)?,
        humidity: number(8)?,
        mist: number(9)?,
    };
    Some((index, values))
}

/// What a stamp plan takes from the session rather than from the slots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StampSession {
    /// The session's start, as Pure reads it: the track's local clock written
    /// as if it were UTC (Le Mans 2020, started at 14:30 local, is stamped
    /// 14:30 UTC).
    pub start_timestamp: i64,
    /// The session's time multiplier; 0 counts as 1.
    pub time_multiplier: u32,
    pub air_c: f32,
    pub road_c: f32,
    /// Where the wind comes from, degrees.
    pub wind_direction_deg: f32,
}

/// The key that marks a plan file as Pit Box's: Pure ignores it, and Pit Box
/// never writes over a file of its reserved name that does not carry it — a
/// plan the user saved under that name in Pure Planner stays theirs.
const MARK_KEY: &str = "pitbox";

#[derive(Serialize)]
struct StampPlan {
    container: Vec<Segment>,
    control: Control,
    #[serde(rename = "pitbox")]
    mark: Mark,
}

#[derive(Serialize)]
struct Mark {
    written_by: &'static str,
}

/// Whether this plan file was written by Pit Box (`stamp_plan_json`).
pub fn is_pit_box_plan(json: &str) -> bool {
    serde_json::from_str::<Value>(json).is_ok_and(|v| v.get(MARK_KEY).is_some_and(Value::is_object))
}

#[derive(Serialize)]
struct Control {
    #[serde(rename = "type")]
    kind: u8,
    /// The plan stops on its last segment instead of starting over.
    #[serde(rename = "loop")]
    looping: bool,
    timemulti: u32,
}

#[derive(Serialize)]
struct Segment {
    data: SegmentData,
}

#[derive(Serialize)]
struct SegmentData {
    weather: SegmentWeather,
    timestamp: i64,
    /// Game seconds.
    duration: i64,
}

/// Only these fields are written. Pure builds every field with its default
/// first and copies over only the keys it knows, so a missing field takes
/// Pure's default and an extra one is ignored (METEO§4.2).
#[derive(Serialize)]
struct SegmentWeather {
    index: u8,
    #[serde(flatten)]
    preset: PresetValues,
    temp_air: f32,
    temp_road: f32,
    wind_direction: f32,
}

/// The stamp plan playing these slots, as the JSON Pure reads. `None` when a
/// slot's condition has no preset in the table — Pure ships none for `Cold`
/// and `Hot` — or when there is no slot: nothing is invented, the caller falls
/// back to what base-schedule can play.
pub fn stamp_plan_json(slots: &[WeatherSlot], session: &StampSession, presets: &PurePresetTable) -> Option<String> {
    if slots.is_empty() {
        return None;
    }
    let multiplier = session.time_multiplier.max(1);
    let mut timestamp = session.start_timestamp;
    let mut container = Vec::with_capacity(slots.len());
    for slot in slots {
        let index = slot.condition.ac_type_id();
        let duration = i64::from(slot.duration_min) * 60 * i64::from(multiplier);
        container.push(Segment {
            data: SegmentData {
                weather: SegmentWeather {
                    index,
                    preset: *presets.get(index)?,
                    temp_air: session.air_c,
                    temp_road: session.road_c,
                    wind_direction: session.wind_direction_deg,
                },
                timestamp,
                duration,
            },
        });
        timestamp += duration;
    }
    let plan = StampPlan {
        container,
        control: Control {
            kind: STAMP_TYPE,
            looping: false,
            timemulti: multiplier,
        },
        mark: Mark { written_by: "Pit Box" },
    };
    serde_json::to_string_pretty(&plan).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::condition::WeatherCondition::{self, *};

    /// Three rows of Pure's `Default_WeatherPresets.json` (Pure Planner 1.78),
    /// verbatim — the test data, not a table Pit Box carries.
    const PRESETS: &str = r#"[
        ["rain", 7, 0.125, 0.8, 0.6, 0.125, 0.6, 20, 0.7, 0, 0.05, -4, -6],
        ["clear", 15, 0, 0, 0, 0, 0, 5, 0.5, 0, 1, 4, 8],
        ["overcast_clouds", 19, 0, 0, 0, 0, 0, 15, 0.5, 0, 0.2, -4, -6]
    ]"#;

    fn presets() -> PurePresetTable {
        PurePresetTable::parse(PRESETS).expect("the sample reads")
    }

    fn slot(condition: WeatherCondition, duration_min: u16) -> WeatherSlot {
        WeatherSlot {
            condition,
            duration_min,
        }
    }

    fn session(time_multiplier: u32) -> StampSession {
        StampSession {
            start_timestamp: 1_781_964_000, // 2026-06-20 14:00
            time_multiplier,
            air_c: 22.0,
            road_c: 30.0,
            wind_direction_deg: 225.0,
        }
    }

    fn build(slots: &[WeatherSlot], session: &StampSession) -> Value {
        let json = stamp_plan_json(slots, session, &presets()).expect("a plan");
        serde_json::from_str(&json).expect("valid JSON")
    }

    /// METEO§4.2: a rain segment carries the rain values of Pure's own preset,
    /// since `index` alone would load Pure's dry defaults.
    #[test]
    fn a_segment_takes_the_rain_of_pure_s_preset() {
        let plan = build(&[slot(Rain, 10)], &session(1));
        let weather = &plan["container"][0]["data"]["weather"];
        assert_eq!(weather["index"], 7, "the ac.WeatherType id");
        assert_eq!(weather["rain_amount"], 0.125, "rain amount from the preset");
        assert_eq!(weather["rain_wetness"], 0.125, "wetness from the preset");
        assert_eq!(weather["rain_water"], 0.6, "water from the preset");
        assert_eq!(weather["wind_strength"], 20.0, "wind strength from the preset");
        assert_eq!(weather["humidity"], 0.7, "humidity from the preset");
    }

    /// METEO§4.2: temperatures and wind direction are the session's, and
    /// nothing else is written — the ranges, dynamics and transitions keep
    /// Pure's defaults.
    #[test]
    fn a_segment_carries_the_session_s_temperatures_and_nothing_more() {
        let plan = build(&[slot(Clear, 10)], &session(1));
        let weather = plan["container"][0]["data"]["weather"].as_object().unwrap();
        assert_eq!(weather["temp_air"], 22.0, "air from the session");
        assert_eq!(weather["temp_road"], 30.0, "road from the session");
        assert_eq!(weather["wind_direction"], 225.0, "wind direction from the session");
        let mut keys: Vec<&str> = weather.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "humidity",
                "index",
                "mist",
                "rain_amount",
                "rain_probability",
                "rain_variance",
                "rain_water",
                "rain_wetness",
                "temp_air",
                "temp_road",
                "wind_direction",
                "wind_strength"
            ],
            "the twelve fields, no range, dynamic or transition"
        );
    }

    /// METEO§4.2: unequal durations are kept, the first segment starts at the
    /// session's start, and each next one where the previous ends.
    #[test]
    fn segments_follow_each_other_from_the_session_s_start() {
        let plan = build(&[slot(Clear, 3), slot(Rain, 2), slot(OvercastClouds, 5)], &session(1));
        let segments = plan["container"].as_array().unwrap();
        let stamps: Vec<(i64, i64)> = segments
            .iter()
            .map(|s| {
                (
                    s["data"]["timestamp"].as_i64().unwrap(),
                    s["data"]["duration"].as_i64().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            stamps,
            [(1_781_964_000, 180), (1_781_964_180, 120), (1_781_964_300, 300)],
            "chained timestamps, durations in seconds"
        );
    }

    /// METEO§4.2: a stamp plan's durations are game seconds and the plan's own
    /// multiplier drives the clock — verified in game, the session's ×10 was
    /// ignored. The plan carries the session's multiplier, and a slot of real
    /// minutes lasts that many times longer in game seconds.
    #[test]
    fn the_session_s_multiplier_drives_the_plan_and_scales_its_durations() {
        let plan = build(&[slot(Clear, 3), slot(Rain, 2)], &session(10));
        assert_eq!(plan["control"]["timemulti"], 10, "the session's multiplier");
        assert_eq!(plan["container"][0]["data"]["duration"], 1800, "3 real minutes at ×10");
        assert_eq!(
            plan["container"][1]["data"]["timestamp"], 1_781_965_800,
            "the second segment starts 1800 game seconds later"
        );
        let stopped = build(&[slot(Clear, 3)], &session(0));
        assert_eq!(stopped["control"]["timemulti"], 1, "a stopped clock is never sent");
    }

    /// METEO§4.2: type 3, because Pure rescales a type-1 plan to a full day;
    /// and no loop, the very reason for using Pure.
    #[test]
    fn the_plan_is_a_stamp_plan_that_does_not_loop() {
        let plan = build(&[slot(Clear, 10)], &session(1));
        assert_eq!(plan["control"]["type"], 3, "stamp");
        assert_eq!(plan["control"]["loop"], false, "no loop");
    }

    /// METEO§4.2: a condition Pure ships no preset for gives no plan, rather
    /// than a segment with invented values.
    #[test]
    fn a_condition_without_a_preset_gives_no_plan() {
        let plan = stamp_plan_json(&[slot(Clear, 10), slot(Hot, 10)], &session(1), &presets());
        assert_eq!(plan, None, "Hot has no preset in Pure's table");
        assert_eq!(stamp_plan_json(&[], &session(1), &presets()), None, "no slot, no plan");
    }

    /// METEO§4.2: a preset row of another shape is left out, a file that is not
    /// an array is unreadable — neither is guessed.
    #[test]
    fn a_malformed_preset_table_is_never_guessed() {
        assert_eq!(PurePresetTable::parse("{}"), None, "not an array");
        assert_eq!(PurePresetTable::parse("not json"), None, "not JSON");
        let table =
            PurePresetTable::parse(r#"[["rain", 7, 0.1], ["clear", 15, 0, 0, 0, 0, 0, 5, 0.5, 0]]"#).expect("an array");
        assert!(table.get(7).is_none(), "a short row is left out");
        assert!(table.get(15).is_some(), "a complete row is kept");
        assert_eq!(table.conditions(), vec![Clear], "only the complete row's condition");
    }

    /// METEO§4.2: the plan Pit Box writes carries its mark; a plan of the
    /// community (no mark) or an unreadable file is not Pit Box's.
    #[test]
    fn a_written_plan_is_recognised_as_pit_box_s() {
        let json = stamp_plan_json(&[slot(Clear, 10)], &session(1), &presets()).expect("a plan");
        assert!(is_pit_box_plan(&json), "Pit Box's own plan");
        let community = r#"{"container":[],"control":{"type":3,"loop":false,"timemulti":17}}"#;
        assert!(!is_pit_box_plan(community), "a plan without the mark");
        assert!(!is_pit_box_plan("not json"), "an unreadable file");
    }
}
