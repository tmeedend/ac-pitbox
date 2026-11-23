//! What weather a session actually ran under, told back from what was sent
//! (METEO§12: "after the race, the archive shows what really fell").
//!
//! The source is the `WeatherId` of the launch preset — Pit Box's own, or the
//! one Content Manager kept for a session started there — completed, for
//! Pit Box's launches, by the `CompiledWeather` journaled with them (the drawn
//! slots and the seed). Nothing is guessed: a controller Pit Box does not know
//! is named, not interpreted (METEO§3.4).

use serde::Serialize;

use crate::compile::CompiledWeather;
use crate::condition::WeatherCondition;
use crate::controller::{KnownController, SCHEDULE_MAX_SLOTS};
use crate::live::LiveProvider;
use crate::plan::WeatherSlot;
use crate::preset::PresetWeather;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WeatherRun {
    /// A weather folder (`sol_01_clear`): the simple weather before plans.
    Folder { name: String },
    /// One condition, for the whole launch.
    Condition { condition: WeatherCondition },
    /// A schedule of slots — a Pit Box plan, or CM's own Schedule.
    Schedule {
        /// The plan's name when Pit Box launched it.
        name: Option<String>,
        slots: Vec<WeatherSlot>,
        /// The launch seed of a generated plan, as a decimal string.
        seed: Option<String>,
    },
    /// One of Pure's own plans, by name.
    Pure { plan: Option<String> },
    /// Real weather.
    Live { provider: Option<LiveProvider> },
    /// Any other controller, by the name its manifest gives.
    Controller { name: String },
}

fn setting<'a>(settings: &'a [(String, String)], key: &str) -> Option<&'a str> {
    settings.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

/// base-schedule's slots read back from its settings: what a session of CM's
/// carries, which has no `CompiledWeather`. Missing keys take base-schedule's
/// own defaults, read from its settings.ini (3 slots, 15/18/19/7/20, 5 min).
fn schedule_slots(settings: &[(String, String)]) -> Vec<WeatherSlot> {
    const DEFAULTS: [u8; SCHEDULE_MAX_SLOTS] = [15, 18, 19, 7, 20];
    let count = setting(settings, "SLOTS")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(3)
        .clamp(1, SCHEDULE_MAX_SLOTS);
    let minutes = setting(settings, "TIME_PER_SLOT")
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(5);
    (0..count)
        .filter_map(|i| {
            let id = setting(settings, &format!("SLOT_{i}"))
                .and_then(|v| v.parse::<u8>().ok())
                .unwrap_or(DEFAULTS[i]);
            Some(WeatherSlot {
                condition: WeatherCondition::from_ac_type_id(id)?,
                duration_min: minutes,
            })
        })
        .collect()
}

/// What ran, from the preset's `WeatherId` and, when Pit Box launched it, what
/// it compiled and the plan's name. None for an empty or unreadable id.
pub fn describe_run(
    weather_id: &str,
    compiled: Option<&CompiledWeather>,
    plan_name: Option<&str>,
) -> Option<WeatherRun> {
    Some(match PresetWeather::parse(weather_id)? {
        PresetWeather::Folder(name) => WeatherRun::Folder { name },
        // A plan whose draw came out as one slot is compiled to a static
        // condition (METEO§11): with its name known, it is still told as the
        // plan it was.
        PresetWeather::Static(condition) => match (plan_name, compiled) {
            (Some(name), Some(compiled)) => WeatherRun::Schedule {
                name: Some(name.to_string()),
                slots: compiled.resolved_slots.clone(),
                seed: compiled.resolved_seed.map(|s| s.to_string()),
            },
            _ => WeatherRun::Condition { condition },
        },
        PresetWeather::Controller {
            id,
            display_name,
            settings,
        } => match KnownController::from_id(&id) {
            Some(KnownController::BaseSchedule) => WeatherRun::Schedule {
                name: plan_name.map(str::to_string),
                slots: compiled
                    .map(|c| c.resolved_slots.clone())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| schedule_slots(&settings)),
                seed: compiled.and_then(|c| c.resolved_seed).map(|s| s.to_string()),
            },
            Some(KnownController::PureCtrl) => WeatherRun::Pure {
                plan: setting(&settings, "PLAN")
                    .map(|p| p.rsplit('/').next().unwrap_or(p).to_string())
                    .or_else(|| plan_name.map(str::to_string)),
            },
            Some(KnownController::BaseLive) => WeatherRun::Live {
                provider: setting(&settings, "PROVIDER").and_then(LiveProvider::from_setting_value),
            },
            _ => WeatherRun::Controller { name: display_name },
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::condition::WeatherCondition::*;

    fn slot(condition: WeatherCondition, duration_min: u16) -> WeatherSlot {
        WeatherSlot {
            condition,
            duration_min,
        }
    }

    /// METEO§12: a Pit Box plan comes back with its name, the slots that were
    /// sent and the seed of the draw.
    #[test]
    fn a_launched_plan_reads_back_with_its_draw() {
        let slots = vec![slot(Clear, 20), slot(Rain, 20)];
        let compiled = CompiledWeather {
            preset: PresetWeather::Static(Clear),
            resolved_slots: slots.clone(),
            resolved_seed: Some(42),
        };
        let id = "*$base-schedule\tSchedule\t[SETTINGS]\nSLOTS=2\nSLOT_0=15\nSLOT_1=7\nRANDOM=0\nTIME_PER_SLOT=20";
        assert_eq!(
            describe_run(id, Some(&compiled), Some("Late shower")),
            Some(WeatherRun::Schedule {
                name: Some("Late shower".into()),
                slots,
                seed: Some("42".into()),
            })
        );
    }

    /// A session started in CM with its Schedule: the slots come from the
    /// settings, the missing ones from base-schedule's defaults — the very
    /// WeatherId CM saved in the readings of METEO§11.1.
    #[test]
    fn a_schedule_from_content_manager_reads_its_settings() {
        let id = "*$base-schedule\tSchedule\t[SETTINGS]\nSLOT_2=7\nTIME_PER_SLOT=13";
        assert_eq!(
            describe_run(id, None, None),
            Some(WeatherRun::Schedule {
                name: None,
                slots: vec![slot(Clear, 13), slot(BrokenClouds, 13), slot(Rain, 13)],
                seed: None,
            })
        );
    }

    /// A generated plan that drew a single slot was sent as a static condition:
    /// it still reads back as the plan, with its one slot.
    #[test]
    fn a_one_slot_draw_keeps_the_plan_name() {
        let compiled = CompiledWeather {
            preset: PresetWeather::Static(Clear),
            resolved_slots: vec![slot(Clear, 30)],
            resolved_seed: Some(7),
        };
        assert_eq!(
            describe_run("*15", Some(&compiled), Some("Fair day")),
            Some(WeatherRun::Schedule {
                name: Some("Fair day".into()),
                slots: vec![slot(Clear, 30)],
                seed: Some("7".into()),
            })
        );
        assert_eq!(
            describe_run("*15", None, None),
            Some(WeatherRun::Condition { condition: Clear }),
            "without a plan, a plain condition"
        );
    }

    /// Pure, Live, a static condition, a folder and an unknown controller are
    /// each told for what they are.
    #[test]
    fn every_kind_of_weather_is_told_for_what_it_is() {
        assert_eq!(
            describe_run(
                "*$pureCtrl\tPure\t[SETTINGS]\nPLAN=Stamp/LeMans\nLAST_USED=0",
                None,
                None
            ),
            Some(WeatherRun::Pure {
                plan: Some("LeMans".into())
            })
        );
        assert_eq!(
            describe_run("*$base-live\tLive\t[SETTINGS]\nPROVIDER=OPENMETEO", None, None),
            Some(WeatherRun::Live {
                provider: Some(LiveProvider::OpenMeteo)
            })
        );
        assert_eq!(
            describe_run("*7", None, None),
            Some(WeatherRun::Condition { condition: Rain })
        );
        assert_eq!(
            describe_run("sol_01_clear", None, None),
            Some(WeatherRun::Folder {
                name: "sol_01_clear".into()
            })
        );
        assert_eq!(
            describe_run("*$sol2\tSol 2.5 (Sol Planner) dynamic\t", None, None),
            Some(WeatherRun::Controller {
                name: "Sol 2.5 (Sol Planner) dynamic".into()
            }),
            "a controller Pit Box does not play is named, not interpreted"
        );
        assert_eq!(describe_run("", None, None), None);
    }
}
