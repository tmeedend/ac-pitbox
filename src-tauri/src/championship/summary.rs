//! A season in a few figures (MCP§5): how many rounds, how long it plays,
//! which rounds run in the dark or in the wet. Computed for the AI connector,
//! which says it back to the user in a sentence of its own: Pit Box hands
//! figures, never phrases (MCP§1).
//!
//! **Nothing here is guessed.** A race whose lap time Pit Box cannot estimate
//! leaves the total marked incomplete; a track without a known position is
//! never called dark; a weather drawn at launch or read after the save is
//! said unknown. No pit-stop count either: the tank is readable, the fuel a
//! lap burns is not (`CONSUMPTION` of `car.ini` is a rate, not litres).

use chrono::NaiveDate;
use pitbox_championship::conditions::{resolve, WeatherChoice};
use pitbox_championship::model::Championship;
use pitbox_weather::plan::{PlanContent, SessionSpan, WeatherIntent, WeatherPlanId};
use serde::Serialize;

use super::Places;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Summary {
    pub rounds: usize,
    /// Real minutes of driving, every session of every round.
    pub play_minutes: u32,
    /// False when a race's length could not be estimated (no lap time to go
    /// on): `play_minutes` is then a floor.
    pub play_minutes_complete: bool,
    /// Rounds (numbered from 1) with a session before sunrise or after
    /// sunset, the time multiplier included.
    pub night_rounds: Vec<usize>,
    /// Rounds with rain or drizzle in their weather.
    pub wet_rounds: Vec<usize>,
    /// Rounds whose weather is only known later: the real weather, read after
    /// the save, or a recipe whose draw may or may not rain.
    pub weather_unknown_rounds: Vec<usize>,
}

/// The summary of a season, from the launch timelines its validation built
/// (`draft_issues`): one per launch, round by round.
pub fn summary(
    champ: &Championship,
    timelines: &[Vec<Vec<SessionSpan>>],
    places: &Places,
    today: NaiveDate,
) -> Summary {
    let mut out = Summary {
        rounds: champ.rounds.len(),
        play_minutes_complete: true,
        ..Summary::default()
    };
    let mut minutes = 0.0_f32;
    for (ri, round) in champ.rounds.iter().enumerate() {
        let n = ri + 1;
        let layout = round.track_layout.as_deref().filter(|l| !l.is_empty());
        let sun = places
            .cfg
            .ac_install_path
            .as_deref()
            .and_then(|ac| crate::sun::track_sun(ac, &round.track_id, layout, round.date.as_deref(), today));
        let (mut dark, mut wet, mut unknown) = (false, false, false);
        for (li, launch) in round.launches.iter().enumerate() {
            let spans = timelines
                .get(ri)
                .and_then(|t| t.get(li))
                .map(Vec::as_slice)
                .unwrap_or_default();
            let length = spans.iter().map(SessionSpan::end_min).fold(0.0, f32::max);
            minutes += length;
            if spans.is_empty() || spans.iter().any(|s| s.estimated && s.duration_min == 0.0) {
                out.play_minutes_complete = false;
            }
            let c = resolve(&champ.settings.conditions, &round.overrides, &launch.overrides);
            let start = f64::from(c.time_hours.value);
            let end = start + f64::from(length) * f64::from(c.time_multiplier.value.unwrap_or(1)) / 60.0;
            dark |= sun
                .as_ref()
                .is_some_and(|s| in_the_dark(start, end, s.sunrise, s.sunset, s.polar_night));
            match wetness(&c.weather.value, places) {
                Some(w) => wet |= w,
                None => unknown = true,
            }
        }
        for (flag, list) in [
            (dark, &mut out.night_rounds),
            (wet, &mut out.wet_rounds),
            (unknown, &mut out.weather_unknown_rounds),
        ] {
            if flag {
                list.push(n);
            }
        }
    }
    out.play_minutes = minutes.round() as u32;
    out
}

/// Whether a stretch of game clock, `start` to `end` in local hours (`end`
/// may pass midnight), meets the night: before sunrise or after sunset. A day
/// with no sunrise is all night; one with no sunset (midnight sun) never is.
fn in_the_dark(start: f64, end: f64, sunrise: Option<f64>, sunset: Option<f64>, polar_night: bool) -> bool {
    match (sunrise, sunset) {
        (Some(rise), Some(set)) => start < rise || end > set,
        _ => polar_night,
    }
}

/// Whether a weather rains: `Some` when the weather says so before the race,
/// `None` when only the launch or the save will know.
fn wetness(weather: &WeatherChoice, places: &Places) -> Option<bool> {
    match weather {
        WeatherChoice::Simple { weather } => crate::weather::options(places.cfg)
            .into_iter()
            .find(|o| o.weather.as_deref() == Some(weather.as_str()))
            .map(|o| o.wet),
        WeatherChoice::Plan { id, .. } => {
            let ac = places.cfg.ac_install_path.as_deref()?;
            let plan = crate::weather::plans::find_plan(places.config_dir, ac, &WeatherPlanId(id.clone()))?;
            plan_wetness(&plan.content)
        }
        WeatherChoice::Real => None,
    }
}

/// A plan's slots rain or not; a recipe only says so when its intent does.
/// A Pure plan keeps its slots in Pure: unknown.
fn plan_wetness(content: &PlanContent) -> Option<bool> {
    match content {
        PlanContent::Fixed(slots) if slots.is_empty() => None,
        PlanContent::Fixed(slots) => Some(slots.iter().any(|s| s.condition.is_precipitation())),
        PlanContent::Generated(r) => match r.intent {
            WeatherIntent::Dry => Some(false),
            WeatherIntent::Wet => Some(true),
            WeatherIntent::Overcast | WeatherIntent::Unpredictable => None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitbox_weather::condition::WeatherCondition;
    use pitbox_weather::plan::{WeatherRecipe, WeatherSlot};

    /// MCP§5: a session runs in the dark when it starts before sunrise or ends
    /// after sunset, the time multiplier already in `end`; polar days follow
    /// the sun that never rises or never sets.
    #[test]
    fn a_session_meets_the_night_before_sunrise_or_after_sunset() {
        let (rise, set) = (Some(6.5), Some(20.0));
        assert!(!in_the_dark(14.0, 16.0, rise, set, false), "an afternoon race");
        assert!(
            in_the_dark(14.0, 22.0, rise, set, false),
            "eight hours of game clock reach the night"
        );
        assert!(in_the_dark(5.0, 7.0, rise, set, false), "a start before sunrise");
        assert!(in_the_dark(12.0, 14.0, None, None, true), "polar night");
        assert!(!in_the_dark(12.0, 30.0, None, None, false), "midnight sun");
    }

    /// MCP§5: rain is said only when the weather says it before the race.
    #[test]
    fn a_plan_says_rain_only_when_its_content_does() {
        let slot = |condition| WeatherSlot {
            condition,
            duration_min: 30,
        };
        let recipe = |intent| {
            PlanContent::Generated(WeatherRecipe {
                intent,
                volatility: 0.5,
                target_duration_min: None,
            })
        };
        let dry_then_rain = PlanContent::Fixed(vec![slot(WeatherCondition::Clear), slot(WeatherCondition::Rain)]);
        assert_eq!(plan_wetness(&dry_then_rain), Some(true));
        assert_eq!(
            plan_wetness(&PlanContent::Fixed(vec![slot(WeatherCondition::Clear)])),
            Some(false)
        );
        assert_eq!(plan_wetness(&PlanContent::Fixed(vec![])), None, "a Pure plan");
        assert_eq!(plan_wetness(&recipe(WeatherIntent::Wet)), Some(true));
        assert_eq!(plan_wetness(&recipe(WeatherIntent::Dry)), Some(false));
        assert_eq!(
            plan_wetness(&recipe(WeatherIntent::Unpredictable)),
            None,
            "drawn at launch"
        );
    }
}
