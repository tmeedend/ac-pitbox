//! From a plan to what the launch preset carries (METEO§11).
//!
//! The plan is the durable entity; the controller is the execution target,
//! resolved at launch from what is installed. A generated plan is drawn first:
//! resolution only ever sees concrete slots.

use serde::{Deserialize, Serialize};

use crate::controller::{
    ControllerInfo, KnownController, StartPuddles, StartWetness, SCHEDULE_MAX_SLOTS, SCHEDULE_SLOT_MINUTES,
};
use crate::generate::generate_slots;
use crate::plan::{PlanContent, PlanOrigin, PurePlanKind, SessionSpan, WeatherPlan, WeatherSlot};
use crate::preset::PresetWeather;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControllerTarget {
    /// One condition. CM picks base or pureCtrl static from its own global
    /// setting: a preset cannot choose (METEO§3.1).
    Static,
    /// base-schedule: up to five slots of equal duration.
    Schedule,
    /// pureCtrl playing one of Pure's own plans.
    PurePlan { kind: PurePlanKind, file_stem: String },
}

/// Settings of the launch that are not part of the plan (METEO§3.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PureStartOptions {
    pub wetness: StartWetness,
    pub puddles: StartPuddles,
}

/// What a launch actually ran, archived with the session result (METEO§12).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompiledWeather {
    pub preset: PresetWeather,
    /// Slots actually sent. Empty for a Pure plan, whose content stays in Pure.
    pub resolved_slots: Vec<WeatherSlot>,
    /// Seed of the launch when the plan was generated.
    #[serde(default, with = "optional_seed_string")]
    pub resolved_seed: Option<u64>,
}

fn installed(controllers: &[ControllerInfo], known: KnownController) -> Option<&ControllerInfo> {
    controllers.iter().find(|c| c.known == Some(known))
}

/// METEO§11, first matching rule wins. None means no installed controller can
/// play these slots (`NoControllerForPlan`).
///
/// The spec's row "N slots otherwise → pureCtrl" is not here: pureCtrl only
/// plays Pure plan files, and Pit Box writes none (METEO§4.1), so there is no
/// channel to hand it Pit Box's own slots.
pub fn resolve_controller(
    origin: &PlanOrigin,
    slots: &[WeatherSlot],
    controllers: &[ControllerInfo],
) -> Option<ControllerTarget> {
    if let PlanOrigin::Pure { kind, file_stem } = origin {
        installed(controllers, KnownController::PureCtrl)?;
        return Some(ControllerTarget::PurePlan {
            kind: *kind,
            file_stem: file_stem.clone(),
        });
    }
    match slots {
        [] => None,
        [_] => Some(ControllerTarget::Static),
        [first, ..] => {
            let playable = slots.len() <= SCHEDULE_MAX_SLOTS
                && slots.iter().all(|s| s.duration_min == first.duration_min)
                && SCHEDULE_SLOT_MINUTES.contains(&first.duration_min);
            (playable && installed(controllers, KnownController::BaseSchedule).is_some())
                .then_some(ControllerTarget::Schedule)
        }
    }
}

fn display_name(controllers: &[ControllerInfo], known: KnownController) -> String {
    installed(controllers, known)
        .map(|c| c.display_name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| known.default_display_name().to_string())
}

fn kv(key: impl Into<String>, value: impl ToString) -> (String, String) {
    (key.into(), value.to_string())
}

/// The preset weather of a resolved target.
///
/// Every setting of the target is written, defaults included, rather than only
/// the differences CM itself keeps: the result then does not depend on
/// knowing each controller's defaults, and CM rewrites the settings file from
/// the fragment on every launch (METEO§11.1), so nothing stale survives.
pub fn compile_target(
    target: &ControllerTarget,
    slots: &[WeatherSlot],
    controllers: &[ControllerInfo],
    pure: PureStartOptions,
) -> PresetWeather {
    match target {
        ControllerTarget::Static => PresetWeather::Static(slots[0].condition),
        ControllerTarget::Schedule => {
            let mut settings = vec![kv("SLOTS", slots.len())];
            settings.extend(
                slots
                    .iter()
                    .enumerate()
                    .map(|(i, s)| kv(format!("SLOT_{i}"), s.condition.ac_type_id())),
            );
            settings.push(kv("RANDOM", 0));
            settings.push(kv("TIME_PER_SLOT", slots[0].duration_min));
            PresetWeather::Controller {
                id: KnownController::BaseSchedule.id().to_string(),
                display_name: display_name(controllers, KnownController::BaseSchedule),
                settings,
            }
        }
        ControllerTarget::PurePlan { kind, file_stem } => PresetWeather::Controller {
            id: KnownController::PureCtrl.id().to_string(),
            display_name: display_name(controllers, KnownController::PureCtrl),
            settings: vec![
                // METEO§3.2: Pure appends ".json" itself; LAST_USED must be off
                // for PLAN to be read at all.
                kv("PLAN", format!("{}/{file_stem}", kind.folder())),
                kv("LAST_USED", 0),
                kv("LIVE", 0),
                kv("AUTOSTART", 1),
                kv("START_WETNESS", pure.wetness.setting_value()),
                kv("START_PUDDLES", pure.puddles.setting_value()),
            ],
        },
    }
}

/// The whole launch path (METEO§11): draw if generated, resolve, compile.
/// `seed` is the launch's seed — already derived for a championship round,
/// freshly drawn by the caller otherwise; ignored for explicit slots.
/// None when no installed controller can play the plan.
pub fn compile_for_launch(
    plan: &WeatherPlan,
    seed: u64,
    timeline: &[SessionSpan],
    controllers: &[ControllerInfo],
    pure: PureStartOptions,
) -> Option<CompiledWeather> {
    let (slots, resolved_seed) = match (&plan.origin, &plan.content) {
        (PlanOrigin::Pure { .. }, _) => (Vec::new(), None),
        (_, PlanContent::Fixed(slots)) => (slots.clone(), None),
        (_, PlanContent::Generated(recipe)) => (generate_slots(recipe, seed, timeline), Some(seed)),
    };
    let target = resolve_controller(&plan.origin, &slots, controllers)?;
    Some(CompiledWeather {
        preset: compile_target(&target, &slots, controllers, pure),
        resolved_slots: slots,
        resolved_seed,
    })
}

/// `Option<u64>` as an optional decimal string — see `plan::WeatherSeed`.
mod optional_seed_string {
    use serde::{de::Error, Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(seed: &Option<u64>, s: S) -> Result<S::Ok, S::Error> {
        match seed {
            Some(seed) => s.serialize_some(&seed.to_string()),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u64>, D::Error> {
        Option::<String>::deserialize(d)?
            .map(|s| s.parse().map_err(D::Error::custom))
            .transpose()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::condition::WeatherCondition::{self, *};
    use crate::plan::{WeatherIntent, WeatherPlanId, WeatherRecipe};

    pub fn csp_controllers() -> Vec<ControllerInfo> {
        vec![
            ControllerInfo::new("base", "Default"),
            ControllerInfo::new("base-schedule", "Schedule"),
            ControllerInfo::new("base-live", "Live"),
        ]
    }

    pub fn with_pure() -> Vec<ControllerInfo> {
        let mut all = csp_controllers();
        all.push(ControllerInfo::new("pureCtrl", "Pure"));
        all.push(ControllerInfo::new("pureCtrl static", "Pure Static"));
        all
    }

    pub fn slot(condition: WeatherCondition, duration_min: u16) -> WeatherSlot {
        WeatherSlot {
            condition,
            duration_min,
        }
    }

    pub fn plan(content: PlanContent) -> WeatherPlan {
        WeatherPlan {
            id: WeatherPlanId("p".into()),
            name: "Plan".into(),
            description: None,
            origin: PlanOrigin::PitBox,
            content,
            loop_at_end: false,
        }
    }

    fn pure_plan() -> WeatherPlan {
        WeatherPlan {
            origin: PlanOrigin::Pure {
                kind: PurePlanKind::Stamp,
                file_stem: "LeMans24h2019v2".into(),
            },
            ..plan(PlanContent::Fixed(vec![]))
        }
    }

    /// METEO§11: constant weather is a static condition, whatever is installed —
    /// CM's own setting then decides between base and pureCtrl static.
    #[test]
    fn one_slot_is_a_static_condition() {
        for controllers in [csp_controllers(), with_pure()] {
            let compiled = compile_for_launch(
                &plan(PlanContent::Fixed(vec![slot(Rain, 40)])),
                0,
                &[],
                &controllers,
                PureStartOptions::default(),
            )
            .expect("one slot always plays");
            assert_eq!(compiled.preset.to_weather_id(), "*7", "a star and Rain's id");
        }
    }

    /// METEO§11, METEO§11.1: equal slots go to base-schedule, every setting written.
    #[test]
    fn equal_slots_go_to_base_schedule_with_every_setting() {
        let slots = vec![slot(Clear, 13), slot(BrokenClouds, 13), slot(Rain, 13)];
        let compiled = compile_for_launch(
            &plan(PlanContent::Fixed(slots.clone())),
            0,
            &[],
            &csp_controllers(),
            PureStartOptions::default(),
        )
        .expect("playable by base-schedule");
        assert_eq!(
            compiled.preset.to_weather_id(),
            "*$base-schedule\tSchedule\t[SETTINGS]\nSLOTS=3\nSLOT_0=15\nSLOT_1=18\nSLOT_2=7\nRANDOM=0\nTIME_PER_SLOT=13"
        );
        assert_eq!(compiled.resolved_slots, slots, "the slots sent are archived");
        assert_eq!(compiled.resolved_seed, None, "no seed for explicit slots");
    }

    /// METEO§11: what base-schedule cannot play has no controller — six slots,
    /// unequal durations, or a slot past thirty minutes.
    #[test]
    fn slots_base_schedule_cannot_play_have_no_controller() {
        let cases = [
            vec![slot(Clear, 10); 6],
            vec![slot(Clear, 10), slot(Rain, 20)],
            vec![slot(Clear, 31), slot(Rain, 31)],
        ];
        for slots in cases {
            assert_eq!(
                resolve_controller(&PlanOrigin::PitBox, &slots, &with_pure()),
                None,
                "{slots:?} has no controller, Pure installed or not"
            );
        }
    }

    /// METEO§3.2, METEO§11: a Pure plan names its file, turns LAST_USED off and
    /// carries the two start options the screen exposes.
    #[test]
    fn a_pure_plan_targets_pure_ctrl_by_file() {
        let pure = PureStartOptions {
            wetness: StartWetness::Wet,
            puddles: StartPuddles::Some,
        };
        let compiled = compile_for_launch(&pure_plan(), 0, &[], &with_pure(), pure).expect("Pure is installed");
        assert_eq!(
            compiled.preset.to_weather_id(),
            "*$pureCtrl\tPure\t[SETTINGS]\nPLAN=Stamp/LeMans24h2019v2\nLAST_USED=0\nLIVE=0\nAUTOSTART=1\nSTART_WETNESS=4\nSTART_PUDDLES=3"
        );
        assert!(compiled.resolved_slots.is_empty(), "the content stays in Pure");
        assert!(
            compile_for_launch(&pure_plan(), 0, &[], &csp_controllers(), pure).is_none(),
            "no Pure, no Pure plan"
        );
    }

    /// METEO§11: a generated plan is drawn first, and its seed is archived.
    #[test]
    fn a_generated_plan_is_drawn_then_compiled() {
        let recipe = WeatherRecipe {
            intent: WeatherIntent::Wet,
            volatility: 1.0,
            target_duration_min: Some(60),
        };
        let compiled = compile_for_launch(
            &plan(PlanContent::Generated(recipe)),
            99,
            &[],
            &csp_controllers(),
            PureStartOptions::default(),
        )
        .expect("a draw always plays on base-schedule");
        assert_eq!(compiled.resolved_seed, Some(99), "the launch seed is archived");
        assert!(!compiled.resolved_slots.is_empty(), "the drawn slots are archived");
        let json = serde_json::to_string(&compiled).unwrap();
        assert!(json.contains(r#""resolved_seed":"99""#), "the seed is a string: {json}");
    }
}
