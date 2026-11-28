//! The weather a track really had on a past day (CHAMP§5.5), and the plan a
//! championship launch makes of it.
//!
//! The hours are read once from Open-Meteo's archive and kept with the round;
//! the plan is made from them at each launch, because it depends on what the
//! round may still change without a new reading — the hour of the start, the
//! clock's speed, the length of the sessions. The same hours and the same
//! launch always give the same slots: a round replays as it ran (CHAMP§13.1).

use serde::{Deserialize, Serialize};

use crate::condition::WeatherCondition;
use crate::controller::{SCHEDULE_MAX_SLOTS, SCHEDULE_SLOT_MINUTES};
use crate::live::condition_of_wmo;
use crate::plan::{PlanContent, PlanOrigin, SessionSpan, WeatherPlan, WeatherPlanId, WeatherSlot};

/// A race of unknown length counts for an hour, as on the band (METEO§9.1):
/// without lap history, the plan still covers a plausible race.
const UNKNOWN_RACE_MIN: f32 = 60.0;

/// One hour of the archive, at the track's local time.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ArchiveHour {
    /// The WMO weather code (`condition_of_wmo`); `None` when the archive
    /// has none for this hour.
    #[serde(default)]
    pub code: Option<u16>,
    pub temperature_c: f32,
    pub wind_kmh: f32,
    /// Where the wind comes from, degrees.
    pub wind_direction_deg: f32,
}

/// The hours of a past day at a track: `hours[0]` is midnight of `date`, local
/// time of the track, and the hours run on into the next day when the archive
/// had it — a launch that starts late or runs long does not end at midnight.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeatherArchive {
    pub track_id: String,
    #[serde(default)]
    pub track_layout: Option<String>,
    /// `YYYY-MM-DD`.
    pub date: String,
    pub hours: Vec<ArchiveHour>,
}

impl WeatherArchive {
    /// Whether this reading is the one of this track and this date: a round
    /// moved to another track or another day needs a new one.
    pub fn is_for(&self, track_id: &str, layout: Option<&str>, date: Option<&str>) -> bool {
        let layout = layout.filter(|l| !l.is_empty());
        self.track_id == track_id
            && self.track_layout.as_deref().filter(|l| !l.is_empty()) == layout
            && date.map(str::trim) == Some(self.date.as_str())
    }

    /// The hour that contains this local clock time (decimal hours from the
    /// date's midnight). Past the last hour read, the last one: the weather
    /// stays as it was last seen rather than looping.
    pub fn hour_at(&self, clock_hours: f32) -> Option<&ArchiveHour> {
        let index = clock_hours.max(0.0).floor() as usize;
        self.hours.get(index.min(self.hours.len().checked_sub(1)?))
    }

    /// The condition at this clock time. An hour without a code takes the
    /// nearest earlier one that has one, then the nearest later one; `None`
    /// when no hour has any — nothing is invented.
    fn condition_at(&self, clock_hours: f32) -> Option<WeatherCondition> {
        let last = self.hours.len().checked_sub(1)?;
        let index = (clock_hours.max(0.0).floor() as usize).min(last);
        let of = |h: &ArchiveHour| h.code.and_then(condition_of_wmo);
        self.hours[..=index]
            .iter()
            .rev()
            .find_map(of)
            .or_else(|| self.hours[index..].iter().find_map(of))
    }
}

/// When the last session of a launch ends, a race of unknown length counted
/// for an hour.
fn launch_end_min(timeline: &[SessionSpan]) -> f32 {
    timeline
        .iter()
        .map(|s| {
            let duration = if s.estimated && s.duration_min <= 0.0 {
                UNKNOWN_RACE_MIN
            } else {
                s.duration_min
            };
            s.start_min + duration
        })
        .fold(0.0, f32::max)
}

/// The slots of a launch that starts at `start_hours` (local clock) with a
/// clock `time_multiplier` times faster than real time.
///
/// base-schedule plays at most five equal slots of 1 to 30 minutes (METEO§11),
/// counted in real time: the launch is cut into as few slots of up to
/// 30 minutes as cover it, five at most, and each slot takes the weather of
/// the hour its middle falls in. A launch longer than five slots of
/// 30 minutes is covered only up to there, and the validation says so
/// (`PlanShorterThanLaunch`). A sky that does not change is one slot.
pub fn archive_slots(
    archive: &WeatherArchive,
    start_hours: f32,
    time_multiplier: u32,
    timeline: &[SessionSpan],
) -> Option<Vec<WeatherSlot>> {
    let max_minutes = *SCHEDULE_SLOT_MINUTES.end();
    let end = launch_end_min(timeline).max(1.0);
    let count = ((end / f32::from(max_minutes)).ceil() as usize).clamp(1, SCHEDULE_MAX_SLOTS);
    let minutes = ((end / count as f32).ceil() as u16).clamp(*SCHEDULE_SLOT_MINUTES.start(), max_minutes);
    let speed = time_multiplier.max(1) as f32;
    let conditions = (0..count)
        .map(|i| {
            let middle_min = (i as f32 + 0.5) * f32::from(minutes);
            archive.condition_at(start_hours + middle_min * speed / 60.0)
        })
        .collect::<Option<Vec<_>>>()?;
    if conditions.iter().all(|c| *c == conditions[0]) {
        return Some(vec![WeatherSlot {
            condition: conditions[0],
            duration_min: minutes * count as u16,
        }]);
    }
    Some(
        conditions
            .into_iter()
            .map(|condition| WeatherSlot {
                condition,
                duration_min: minutes,
            })
            .collect(),
    )
}

/// The plan of a launch under the archive's weather: Pit Box's own, fixed,
/// never stored in the library. `None` when the archive has no condition.
pub fn archive_plan(
    archive: &WeatherArchive,
    start_hours: f32,
    time_multiplier: u32,
    timeline: &[SessionSpan],
) -> Option<WeatherPlan> {
    let slots = archive_slots(archive, start_hours, time_multiplier, timeline)?;
    Some(WeatherPlan {
        id: WeatherPlanId(format!("real-{}", archive.date)),
        name: archive.date.clone(),
        description: None,
        origin: PlanOrigin::PitBox,
        content: PlanContent::Fixed(slots),
        loop_at_end: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::SessionKind;
    use WeatherCondition::*;

    fn hour(code: u16) -> ArchiveHour {
        ArchiveHour {
            code: Some(code),
            temperature_c: 12.0,
            wind_kmh: 10.0,
            wind_direction_deg: 200.0,
        }
    }

    /// 24 hours: dry until 14:00, rain from 14:00, overcast from 16:00.
    fn day() -> WeatherArchive {
        let hours = (0..24)
            .map(|h| match h {
                14 | 15 => hour(63),
                16.. => hour(3),
                _ => hour(0),
            })
            .collect();
        WeatherArchive {
            track_id: "spa".into(),
            track_layout: None,
            date: "1998-08-30".into(),
            hours,
        }
    }

    fn span(kind: SessionKind, start_min: f32, duration_min: f32, estimated: bool) -> SessionSpan {
        SessionSpan {
            kind,
            start_min,
            duration_min,
            estimated,
        }
    }

    fn race(minutes: f32) -> Vec<SessionSpan> {
        vec![span(SessionKind::Race, 0.0, minutes, true)]
    }

    /// CHAMP§5.5: a two-hour race from 13:00 is cut into four half-hour slots,
    /// each under the weather of the hour its middle falls in.
    #[test]
    fn a_race_takes_the_weather_of_its_hours() {
        let slots = archive_slots(&day(), 13.0, 1, &race(120.0)).unwrap();
        let conditions: Vec<_> = slots.iter().map(|s| s.condition).collect();
        assert_eq!(conditions, [Clear, Clear, Rain, Rain], "dry, then the 14:00 rain");
        assert!(slots.iter().all(|s| s.duration_min == 30), "equal half-hour slots");
    }

    /// A faster clock runs through more of the day in the same real minutes:
    /// at ×4, one real hour from 13:00 reaches 17:00.
    #[test]
    fn a_faster_clock_reads_further_into_the_day() {
        let slots = archive_slots(&day(), 13.0, 4, &race(60.0)).unwrap();
        let conditions: Vec<_> = slots.iter().map(|s| s.condition).collect();
        assert_eq!(
            conditions,
            [Rain, OvercastClouds],
            "13:00 + 4 × 15 min = 14:00, + 4 × 45 min = 16:00"
        );
    }

    /// A sky that does not change is one slot: constant weather, never a
    /// schedule of identical slots.
    #[test]
    fn an_unchanging_sky_is_one_slot() {
        let slots = archive_slots(&day(), 9.0, 1, &race(90.0)).unwrap();
        assert_eq!(slots.len(), 1, "clear all morning");
        assert_eq!(slots[0].condition, Clear);
    }

    /// METEO§11: never more than five slots of 30 minutes, whatever the length
    /// of the launch — beyond, the validation warns that the plan is shorter.
    #[test]
    fn a_long_launch_stays_within_what_base_schedule_plays() {
        let slots = archive_slots(&day(), 12.0, 1, &race(600.0)).unwrap();
        assert_eq!(slots.len(), 5, "five slots at most");
        assert!(slots.iter().all(|s| s.duration_min == 30), "30 minutes at most");
        let short = archive_slots(&day(), 13.5, 1, &race(10.0)).unwrap();
        assert_eq!(short[0].duration_min, 10, "a short launch, one short slot");
    }

    /// A race of unknown length counts for an hour after practice and
    /// qualifying, as on the band.
    #[test]
    fn an_unknown_race_counts_for_an_hour() {
        let weekend = vec![
            span(SessionKind::FreePractice, 0.0, 20.0, false),
            span(SessionKind::Qualifying, 20.0, 10.0, false),
            span(SessionKind::Race, 30.0, 0.0, true),
        ];
        let slots = archive_slots(&day(), 13.0, 1, &weekend).unwrap();
        assert_eq!(
            slots.iter().map(|s| u32::from(s.duration_min)).sum::<u32>(),
            90,
            "20 + 10 + an hour"
        );
    }

    /// Past the last hour read, the weather stays as last seen; an hour
    /// without a code takes its neighbour's; an archive without any code
    /// makes no plan — nothing is invented.
    #[test]
    fn missing_hours_are_never_invented() {
        let mut a = day();
        assert_eq!(a.hour_at(30.0), a.hours.last(), "past the end, the last hour");
        a.hours[13].code = None;
        assert_eq!(a.condition_at(13.5), Some(Clear), "the hour before");
        a.hours[0].code = None;
        assert_eq!(a.condition_at(0.0), Some(Clear), "the hour after, when none before");
        for h in &mut a.hours {
            h.code = None;
        }
        assert_eq!(archive_plan(&a, 13.0, 1, &race(60.0)), None, "no condition, no plan");
    }

    /// A reading belongs to its track and its date: moved, the round needs
    /// another. An empty layout is no layout.
    #[test]
    fn a_reading_is_for_its_track_and_date() {
        let a = day();
        assert!(a.is_for("spa", Some(""), Some(" 1998-08-30 ")));
        assert!(!a.is_for("spa", None, Some("1998-08-31")), "another day");
        assert!(!a.is_for("monza", None, Some("1998-08-30")), "another track");
        assert!(!a.is_for("spa", Some("gp"), Some("1998-08-30")), "another layout");
        assert!(!a.is_for("spa", None, None), "no date");
    }
}
