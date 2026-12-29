//! A round in a few words, for the banners (CHAMP§14.1, CHAMP§14.2): the sky
//! of each of its days, and when its races start. Read from the season alone, without any launch's
//! weather context, so the list can afford it.

use pitbox_championship::conditions::WeatherChoice;
use pitbox_championship::model::{Championship, Round};
use pitbox_weather::condition::WeatherCondition;
use serde::Serialize;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct RoundBrief {
    /// The first day first.
    pub days: Vec<DaySky>,
    pub races: Vec<RaceStart>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RaceStart {
    /// Its rank in the round.
    pub session: usize,
    pub hour: f32,
    pub laps: u32,
}

/// The sky a day of the weekend is announced under: at its race's hour, or
/// its first session's on a day without a race.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DaySky {
    /// Days from the round's date (CHAMP§6.3).
    pub day: i32,
    pub hour: f32,
    pub weather: WeatherChoice,
    /// What a real weather, once read, has at that hour.
    pub condition: Option<WeatherCondition>,
    /// The air at that hour: read, or set by the season or the round.
    pub air_c: Option<f32>,
}

pub fn brief(champ: &Championship, round: &Round) -> RoundBrief {
    let settings = &champ.settings;
    let weekend = round.weekend(settings);
    let mut out = RoundBrief::default();
    for l in round.launches(settings) {
        let cond = round.conditions_of(settings, &l);
        let race = l.sessions.iter().rposition(|&s| weekend[s].kind.is_race());
        // The sessions before the race in its own launch push it back.
        let minutes: u32 = l.sessions[..race.unwrap_or(0)]
            .iter()
            .map(|&s| cond.duration_of(weekend[s].kind, weekend[s].duration))
            .sum();
        let hour = cond.time_hours.value + (minutes * cond.time_multiplier.value.unwrap_or(1)) as f32 / 60.0;
        let real = match cond.weather.value {
            WeatherChoice::Real => round.day_real_weather(settings, l.day),
            _ => None,
        };
        let sky = DaySky {
            day: l.day,
            hour,
            condition: real.as_ref().and_then(|a| a.condition_at(hour)),
            air_c: match &real {
                Some(a) => a.hour_at(hour).map(|h| h.temperature_c),
                None => cond.ambient_c.value.map(|c| c as f32),
            },
            weather: cond.weather.value.clone(),
        };
        if let Some(session) = race.map(|at| l.sessions[at]) {
            out.races.push(RaceStart {
                session,
                hour,
                laps: cond.duration_of(weekend[session].kind, weekend[session].duration),
            });
        }
        match out.days.iter_mut().find(|d| d.day == l.day) {
            // The day's last race speaks for it.
            Some(d) if race.is_some() => *d = sky,
            Some(_) => {}
            None => out.days.push(sky),
        }
    }
    out.days.sort_by_key(|d| d.day);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn champ(weather: serde_json::Value, real: serde_json::Value) -> Championship {
        serde_json::from_value(serde_json::json!({
            "id": "c", "name": "c", "ruleset_id": "r", "entries": [],
            "settings": { "conditions": { "weather": weather, "time_hours": 10.0 } },
            "rounds": [{
                "id": "rd", "track_id": "spa", "track_layout": null, "date": "2025-06-15", "name": null,
                "weather_seed": "1", "real_weather": real, "format_overridden": true,
                "sessions": [
                    { "kind": "practice", "duration": 30, "day": -1, "start_hours": 11.0 },
                    { "kind": "qualifying", "duration": 60, "day": 0, "start_hours": 13.0 },
                    { "kind": "race", "duration": 10 }
                ]
            }]
        }))
        .expect("a season")
    }

    /// CHAMP§14.2: a day is announced under the sky of its race.
    #[test]
    fn a_day_shows_the_sky_of_its_race_or_of_its_first_session() {
        let hours: Vec<_> = (0..48)
            .map(|h| {
                let code = if h == 38 { 63 } else { 0 };
                serde_json::json!({ "code": code, "temperature_c": h, "wind_kmh": 0, "wind_direction_deg": 0 })
            })
            .collect();
        let real = serde_json::json!({
            "track_id": "spa", "track_layout": null, "date": "2025-06-15", "days_before": 1, "hours": hours
        });
        let c = champ(serde_json::json!({ "type": "real" }), real);
        let RoundBrief { days, races } = brief(&c, &c.rounds[0]);
        assert_eq!(days.iter().map(|d| d.day).collect::<Vec<_>>(), [-1, 0]);
        assert_eq!(days[0].hour, 11.0, "no race: its first session");
        assert_eq!(days[0].air_c, Some(11.0));
        assert_eq!(days[1].hour, 14.0, "after the hour of qualifying");
        let race = RaceStart {
            session: 2,
            hour: 14.0,
            laps: 10,
        };
        assert_eq!(races, [race]);
        assert_eq!(days[1].air_c, Some(38.0), "the second day's own hours");
        assert_ne!(days[1].condition, days[0].condition, "rain at the race alone");
    }

    /// CHAMP§5.5: a real weather not read yet says nothing it does not know.
    #[test]
    fn a_weather_not_read_has_no_sky() {
        let c = champ(serde_json::json!({ "type": "real" }), serde_json::Value::Null);
        assert!(brief(&c, &c.rounds[0])
            .days
            .iter()
            .all(|d| d.condition.is_none() && d.air_c.is_none()));
    }
}
