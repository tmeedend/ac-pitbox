//! The weather a track really had on a past day (CHAMP§5.5), and the plan a
//! championship launch makes of it.
//!
//! The hours are read once from Open-Meteo's archive and kept with the round;
//! the plan is made from them at each launch, because it depends on what the
//! round may still change without a new reading — the hour of the start, the
//! clock's speed, the length of the sessions. The same hours and the same
//! launch always give the same slots: a round replays as it ran (CHAMP§13.1).

use serde::{Deserialize, Serialize};

use crate::compile::pure_plays;
use crate::condition::WeatherCondition;
use crate::controller::{SCHEDULE_MAX_SLOTS, SCHEDULE_SLOT_MINUTES};
use crate::live::condition_of_wmo;
use crate::plan::{PlanContent, PlanOrigin, SessionSpan, WeatherPlan, WeatherPlanId, WeatherSlot};
use crate::validate::WeatherContext;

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

/// The hours of a past day at a track: `hours[0]` is midnight of the day
/// `days_before` days before `date`, local time of the track, and the hours
/// run on into the day after `date` when the archive had it — a launch that
/// starts late or runs long does not end at midnight. A championship round
/// reads its whole weekend, the launches before the race included
/// (CHAMP§5.5); a free session reads its one day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeatherArchive {
    pub track_id: String,
    #[serde(default)]
    pub track_layout: Option<String>,
    /// `YYYY-MM-DD`: the race's day for a round.
    pub date: String,
    /// The days read before `date`. Absent in a reading kept before
    /// weekends were read whole: it starts on `date`.
    #[serde(default)]
    pub days_before: u32,
    pub hours: Vec<ArchiveHour>,
}

impl WeatherArchive {
    /// The reading seen from the day `back` days before `date`, which is
    /// `day` (`YYYY-MM-DD`, the caller's calendar): its hours from that
    /// day's midnight, as if it had been read alone. `None` when the reading
    /// does not go back that far.
    // shortcut: a day is taken as 24 hours, as everywhere the hours are
    // indexed — a change of clocks shifts the later days by an hour.
    pub fn day_before(&self, back: u32, day: String) -> Option<WeatherArchive> {
        let skip = self.days_before.checked_sub(back)? as usize * 24;
        let hours = self.hours.get(skip..).filter(|h| !h.is_empty())?.to_vec();
        Some(WeatherArchive {
            track_id: self.track_id.clone(),
            track_layout: self.track_layout.clone(),
            date: day,
            days_before: 0,
            hours,
        })
    }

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
    pub fn condition_at(&self, clock_hours: f32) -> Option<WeatherCondition> {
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

/// The slots of a launch pureCtrl plays (METEO§14): the hours as they were,
/// consecutive hours under the same condition merged into one slot — slots of
/// unequal lengths, covering the whole launch.
///
/// Each hour of the day lasts `60 / time_multiplier` real minutes. Slot ends
/// are rounded to the minute; a run shorter than half a minute disappears into
/// its neighbours rather than becoming a slot of no length.
pub fn archive_free_slots(
    archive: &WeatherArchive,
    start_hours: f32,
    time_multiplier: u32,
    timeline: &[SessionSpan],
) -> Option<Vec<WeatherSlot>> {
    let end = launch_end_min(timeline).max(1.0);
    let speed = time_multiplier.max(1) as f32;
    // Runs of one condition, as (condition, end in real minutes). Walked by
    // hour index, never by recomputing the clock from the minutes: a rounding
    // error just under an hour's boundary would otherwise never move on.
    let mut runs: Vec<(WeatherCondition, f32)> = Vec::new();
    let first_hour = start_hours.floor();
    let mut at = 0.0_f32;
    let mut hour = 0.0_f32;
    while at < end {
        let condition = archive.condition_at(first_hour + hour)?;
        hour += 1.0;
        let next = ((first_hour + hour - start_hours) * 60.0 / speed).min(end);
        match runs.last_mut() {
            Some((last, until)) if *last == condition => *until = next,
            _ => runs.push((condition, next)),
        }
        at = next;
    }
    let mut slots: Vec<WeatherSlot> = Vec::with_capacity(runs.len());
    let mut given = 0_u32;
    let count = runs.len();
    for (i, (condition, until)) in runs.into_iter().enumerate() {
        let until = if i + 1 == count { until.ceil() } else { until.round() } as u32;
        let Some(length) = until.checked_sub(given).filter(|l| *l > 0) else {
            continue;
        };
        given = until;
        let length = u16::try_from(length).unwrap_or(u16::MAX);
        match slots.last_mut() {
            Some(last) if last.condition == condition => last.duration_min = last.duration_min.saturating_add(length),
            _ => slots.push(WeatherSlot {
                condition,
                duration_min: length,
            }),
        }
    }
    Some(slots).filter(|s| !s.is_empty())
}

/// The plan of a launch under the archive's weather: Pit Box's own, fixed,
/// never stored in the library. `None` when the archive has no condition.
///
/// When pureCtrl can play the day as it was (`pure_plays`), the hours are
/// merged into slots of unequal lengths; otherwise the launch is cut into what
/// base-schedule plays, as before Pure could be used.
pub fn archive_plan(
    archive: &WeatherArchive,
    start_hours: f32,
    time_multiplier: u32,
    timeline: &[SessionSpan],
    ctx: &WeatherContext,
) -> Option<WeatherPlan> {
    let free = archive_free_slots(archive, start_hours, time_multiplier, timeline)?;
    let slots = if pure_plays(&free, ctx) {
        free
    } else {
        archive_slots(archive, start_hours, time_multiplier, timeline)?
    };
    Some(WeatherPlan {
        id: WeatherPlanId(format!("real-{}", archive.date)),
        name: archive.date.clone(),
        description: None,
        origin: PlanOrigin::PitBox,
        content: PlanContent::Fixed(slots),
        loop_at_end: false,
        proposed_by: None,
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
            days_before: 0,
            hours,
        }
    }

    /// CHAMP§5.5: a weekend read whole gives each launch its own day, from
    /// its midnight; a reading that does not go back that far gives none.
    #[test]
    fn a_weekend_reading_gives_each_day_from_its_midnight() {
        let mut weekend = day();
        weekend.days_before = 2;
        weekend.hours = (0..72).map(|h| hour(h / 24)).collect();
        let friday = weekend.day_before(2, "1998-08-28".into()).expect("friday is read");
        assert_eq!(friday.date, "1998-08-28", "the day's own date");
        assert_eq!(friday.hours.len(), 72, "the hours run on to the end of the reading");
        assert_eq!(friday.hours[0].code, Some(0), "friday's midnight");
        let sunday = weekend.day_before(0, "1998-08-30".into()).expect("sunday is read");
        assert_eq!(sunday.hours[0].code, Some(2), "sunday's midnight");
        assert_eq!(sunday.days_before, 0);
        assert!(
            weekend.day_before(3, "1998-08-27".into()).is_none(),
            "thursday was not read"
        );
        assert!(
            day().day_before(1, "1998-08-29".into()).is_none(),
            "an old reading has its day alone"
        );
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
        let csp = crate::compile::tests::ctx(
            crate::compile::tests::csp_controllers(),
            crate::validate::RainFxSupport::Supported,
        );
        assert_eq!(
            archive_plan(&a, 13.0, 1, &race(60.0), &csp),
            None,
            "no condition, no plan"
        );
    }

    /// METEO§14: played by Pure, the day keeps its hours — consecutive hours
    /// of one condition merged, slots of unequal lengths covering the launch.
    #[test]
    fn pure_plays_the_hours_as_they_were() {
        // 13:00 to 17:00: clear, then rain from 14:00, overcast from 16:00.
        let slots = archive_free_slots(&day(), 13.0, 1, &race(240.0)).unwrap();
        let shape: Vec<_> = slots.iter().map(|s| (s.condition, s.duration_min)).collect();
        assert_eq!(
            shape,
            [(Clear, 60), (Rain, 120), (OvercastClouds, 60)],
            "an hour of sun, two of rain, then cloud"
        );
        let halfway = archive_free_slots(&day(), 13.5, 1, &race(60.0)).unwrap();
        let shape: Vec<_> = halfway.iter().map(|s| (s.condition, s.duration_min)).collect();
        assert_eq!(
            shape,
            [(Clear, 30), (Rain, 30)],
            "starting at 13:30, half an hour of sun"
        );
    }

    /// METEO§14: a faster clock shortens each hour in real minutes — at ×4, an
    /// hour of the day lasts a quarter of an hour.
    #[test]
    fn a_faster_clock_shortens_the_hours_pure_plays() {
        let slots = archive_free_slots(&day(), 13.0, 4, &race(60.0)).unwrap();
        let shape: Vec<_> = slots.iter().map(|s| (s.condition, s.duration_min)).collect();
        assert_eq!(
            shape,
            [(Clear, 15), (Rain, 30), (OvercastClouds, 15)],
            "13:00 to 17:00 in one real hour"
        );
    }

    /// METEO§14: an awkward start and a fast clock still end, and the slots
    /// add up to the launch — the walk goes hour by hour, whatever the
    /// rounding of the minutes.
    #[test]
    fn an_awkward_start_and_a_fast_clock_still_cover_the_launch() {
        for start in [13.333_333, 0.1, 9.95, 23.7] {
            for multiplier in [1, 7, 17, 60] {
                let slots = archive_free_slots(&day(), start, multiplier, &race(1440.0)).unwrap();
                let total: u32 = slots.iter().map(|s| u32::from(s.duration_min)).sum();
                assert_eq!(total, 1440, "start {start}, ×{multiplier}: the whole launch");
                assert!(slots.iter().all(|s| s.duration_min > 0), "no empty slot");
            }
        }
    }

    /// METEO§14: the plan takes the day's own slots when Pure plays them, and
    /// base-schedule's cut otherwise.
    #[test]
    fn the_plan_follows_the_hours_only_when_pure_plays_them() {
        use crate::compile::tests::{csp_controllers, ctx, with_pure};
        use crate::validate::RainFxSupport;
        let pure = WeatherContext {
            pure_plan_conditions: vec![Clear, Rain, OvercastClouds],
            ..ctx(with_pure(), RainFxSupport::Supported)
        };
        let csp = ctx(csp_controllers(), RainFxSupport::Supported);
        let content = |c: &WeatherContext| archive_plan(&day(), 13.0, 1, &race(240.0), c).unwrap().content;
        assert_eq!(
            content(&pure).fixed_total_min(),
            Some(240),
            "the whole launch, in the day's slots"
        );
        let PlanContent::Fixed(cut) = content(&csp) else {
            panic!("a fixed plan")
        };
        assert!(
            cut.iter().all(|s| s.duration_min == cut[0].duration_min),
            "without Pure, equal slots for base-schedule"
        );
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
