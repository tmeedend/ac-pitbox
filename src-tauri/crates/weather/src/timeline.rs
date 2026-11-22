//! The sessions of one launch on the minutes axis (METEO§2.2) — what lets a
//! plan put its switch where practice ends and the race begins, since no
//! controller reacts to a change of session (METEO§2.1).

use crate::plan::{SessionKind, SessionSpan};

/// A race is slower than a flying lap: the estimate is the best known lap
/// times this margin. A starting point, to adjust against real races.
pub const RACE_PACE_MARGIN: f32 = 1.08;

/// What the timeline needs to know of a launch. Practice and qualifying come in
/// minutes (exact, `DURATION_MINUTES` of race.ini), the race in laps.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LaunchShape {
    pub practice_min: Option<u32>,
    pub qualifying_min: Option<u32>,
    pub race_laps: Option<u32>,
}

/// Pure: the race estimate comes from `best_lap_ms`, looked up by the caller in
/// the lap history (this car on this track, else any car on it).
///
/// Without any history there is no invented duration: the race span keeps 0
/// minutes and `estimated`, and validation reports `RaceDurationUnknown`.
pub fn session_timeline(shape: &LaunchShape, best_lap_ms: Option<u64>) -> Vec<SessionSpan> {
    let mut spans = Vec::new();
    let mut start = 0.0;
    for (kind, minutes) in [
        (SessionKind::FreePractice, shape.practice_min),
        (SessionKind::Qualifying, shape.qualifying_min),
    ] {
        if let Some(minutes) = minutes.filter(|m| *m > 0) {
            spans.push(SessionSpan {
                kind,
                start_min: start,
                duration_min: minutes as f32,
                estimated: false,
            });
            start += minutes as f32;
        }
    }
    if let Some(laps) = shape.race_laps.filter(|l| *l > 0) {
        let duration_min = best_lap_ms
            .filter(|ms| *ms > 0)
            .map(|ms| laps as f32 * ms as f32 / 60_000.0 * RACE_PACE_MARGIN)
            .unwrap_or(0.0);
        spans.push(SessionSpan {
            kind: SessionKind::Race,
            start_min: start,
            duration_min,
            estimated: true,
        });
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    /// METEO§2.2: practice and qualifying are exact and follow each other; the
    /// race is laps × best lap × margin, and always flagged as an estimate.
    #[test]
    fn a_weekend_is_laid_end_to_end_with_the_race_estimated() {
        let shape = LaunchShape {
            practice_min: Some(20),
            qualifying_min: Some(10),
            race_laps: Some(5),
        };
        let spans = session_timeline(&shape, Some(138_000));
        let summary: Vec<(SessionKind, f32, bool)> = spans.iter().map(|s| (s.kind, s.start_min, s.estimated)).collect();
        assert_eq!(
            summary,
            vec![
                (SessionKind::FreePractice, 0.0, false),
                (SessionKind::Qualifying, 20.0, false),
                (SessionKind::Race, 30.0, true),
            ]
        );
        let race = spans[2].duration_min;
        assert!((race - 12.42).abs() < 0.01, "5 × 2:18 × 1.08 = 12.42 min, got {race}");
    }

    /// METEO§2.2: no history, no invented duration.
    #[test]
    fn a_race_without_history_has_no_duration() {
        let shape = LaunchShape {
            race_laps: Some(10),
            ..LaunchShape::default()
        };
        let spans = session_timeline(&shape, None);
        assert_eq!(spans.len(), 1, "the race alone");
        assert_eq!(spans[0].duration_min, 0.0, "unknown, not guessed");
        assert!(spans[0].estimated, "and flagged");
    }

    /// A practice-only launch in Quick Drive has no set length: no timeline.
    #[test]
    fn an_open_practice_has_no_timeline() {
        assert!(session_timeline(&LaunchShape::default(), Some(90_000)).is_empty());
    }
}
