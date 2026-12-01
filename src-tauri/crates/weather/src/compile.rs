//! From a plan to what the launch preset carries (METEO§11).
//!
//! The plan is the durable entity; the controller is the execution target,
//! resolved at launch from what is installed. A generated plan is drawn first:
//! resolution only ever sees concrete slots.

use serde::{Deserialize, Serialize};

use crate::condition::SEVERITY_SCALE;
use crate::controller::{
    ControllerInfo, KnownController, StartPuddles, StartWetness, SCHEDULE_MAX_SLOTS, SCHEDULE_SLOT_MINUTES,
};
use crate::generate::{generate_free_slots, generate_slots, intent_bounds};
use crate::plan::{PlanContent, PlanOrigin, PurePlanKind, SessionSpan, WeatherIntent, WeatherPlan, WeatherSlot};
use crate::preset::PresetWeather;
use crate::validate::WeatherContext;

/// The one plan file Pit Box writes for pureCtrl, in `Plans/Stamp/`:
/// rewritten before each launch, like a build output (METEO§4.2).
pub const PITBOX_SESSION_PLAN: &str = "pitbox-session";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControllerTarget {
    /// One condition. CM picks base or pureCtrl static from its own global
    /// setting: a preset cannot choose (METEO§3.1).
    Static,
    /// base-schedule: up to five slots of equal duration — the plan's own,
    /// or the plan's cut by the greatest common divisor of its durations.
    Schedule { slots: Vec<WeatherSlot> },
    /// pureCtrl playing Pit Box's own slots, through the stamp plan Pit Box
    /// writes for the launch (METEO§4.2).
    PitBoxPlanOnPure,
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

impl CompiledWeather {
    /// Whether this launch plays Pit Box's slots on pureCtrl, through the
    /// session plan the launch writes before CM starts (METEO§4.2). Read from
    /// the preset itself: what the game will be told is what decides.
    pub fn plays_session_plan(&self) -> bool {
        let plan = format!("{}/{PITBOX_SESSION_PLAN}", PurePlanKind::Stamp.folder());
        matches!(&self.preset, PresetWeather::Controller { id, settings, .. }
            if id == KnownController::PureCtrl.id()
                && settings.iter().any(|(key, value)| key == "PLAN" && *value == plan))
    }
}

fn installed(controllers: &[ControllerInfo], known: KnownController) -> Option<&ControllerInfo> {
    controllers.iter().find(|c| c.known == Some(known))
}

/// METEO§11, first matching rule wins. None means no installed controller can
/// play these slots (`NoControllerForPlan`).
///
/// base-schedule comes before pureCtrl whenever it can play the slots, cut by
/// their common divisor if need be: it ships with CSP and needs no file
/// written in the game's folder.
pub fn resolve_controller(
    origin: &PlanOrigin,
    slots: &[WeatherSlot],
    ctx: &WeatherContext,
) -> Option<ControllerTarget> {
    let controllers = &ctx.controllers;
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
        _ => {
            let schedule = installed(controllers, KnownController::BaseSchedule)
                .and_then(|_| schedule_slots(slots))
                .map(|slots| ControllerTarget::Schedule { slots });
            schedule.or_else(|| pure_plays(slots, ctx).then_some(ControllerTarget::PitBoxPlanOnPure))
        }
    }
}

/// Whether pureCtrl can play these slots through the session plan
/// (METEO§4.2): installed, and every condition carried by the plan.
pub fn pure_plays(slots: &[WeatherSlot], ctx: &WeatherContext) -> bool {
    installed(&ctx.controllers, KnownController::PureCtrl).is_some()
        && slots.iter().all(|s| ctx.pure_plan_conditions.contains(&s.condition))
}

/// Whether a generated plan is drawn for pureCtrl (METEO§5.4): pureCtrl is
/// installed and the session plan can carry every condition the intent may
/// draw. Then the draw is free — unequal lengths, more than five slots, the
/// whole launch covered; otherwise it stays within what base-schedule plays.
///
/// The same seed therefore draws other lengths on an install with Pure than
/// on one without: a round replays as it ran on the same install.
pub fn draws_for_pure(intent: WeatherIntent, ctx: &WeatherContext) -> bool {
    let (lo, hi) = intent_bounds(intent);
    installed(&ctx.controllers, KnownController::PureCtrl).is_some()
        && SEVERITY_SCALE[lo..=hi]
            .iter()
            .all(|c| ctx.pure_plan_conditions.contains(c))
}

/// The slots base-schedule plays for these, or None when it cannot: at most
/// five slots of one duration, 1 to 30 minutes (METEO§11).
///
/// Unequal durations are cut by their greatest common divisor, the condition
/// repeated: 20 minutes of Clear then 10 of Rain play as Clear, Clear, Rain of
/// 10 minutes each. The weather is the same; only its encoding changes.
pub fn schedule_slots(slots: &[WeatherSlot]) -> Option<Vec<WeatherSlot>> {
    // A slot of no length would be cut into no piece and vanish unsaid.
    if slots.iter().any(|s| s.duration_min == 0) {
        return None;
    }
    let step = slots.iter().map(|s| s.duration_min).reduce(gcd)?;
    if !SCHEDULE_SLOT_MINUTES.contains(&step) {
        return None;
    }
    let count: usize = slots.iter().map(|s| usize::from(s.duration_min / step)).sum();
    if count > SCHEDULE_MAX_SLOTS {
        return None;
    }
    let cut = slots.iter().flat_map(|s| {
        let piece = WeatherSlot {
            condition: s.condition,
            duration_min: step,
        };
        std::iter::repeat_n(piece, usize::from(s.duration_min / step))
    });
    Some(cut.collect())
}

fn gcd(a: u16, b: u16) -> u16 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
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
        ControllerTarget::Schedule { slots } => {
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
        ControllerTarget::PurePlan { kind, file_stem } => pure_ctrl_plan(controllers, *kind, file_stem, pure),
        ControllerTarget::PitBoxPlanOnPure => {
            pure_ctrl_plan(controllers, PurePlanKind::Stamp, PITBOX_SESSION_PLAN, pure)
        }
    }
}

/// pureCtrl playing the plan file `Plans/<kind>/<file_stem>.json`.
fn pure_ctrl_plan(
    controllers: &[ControllerInfo],
    kind: PurePlanKind,
    file_stem: &str,
    pure: PureStartOptions,
) -> PresetWeather {
    PresetWeather::Controller {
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
    }
}

/// The whole launch path (METEO§11): draw if generated, resolve, compile.
/// `seed` is the launch's seed — already derived for a championship round,
/// freshly drawn by the caller otherwise; ignored for explicit slots.
/// None when no installed controller can play the plan.
///
/// The slots archived are the plan's, not the cut base-schedule receives:
/// they say the same weather, in the plan's own words.
pub fn compile_for_launch(
    plan: &WeatherPlan,
    seed: u64,
    timeline: &[SessionSpan],
    ctx: &WeatherContext,
    pure: PureStartOptions,
) -> Option<CompiledWeather> {
    let (slots, resolved_seed) = match (&plan.origin, &plan.content) {
        (PlanOrigin::Pure { .. }, _) => (Vec::new(), None),
        (_, PlanContent::Fixed(slots)) => (slots.clone(), None),
        (_, PlanContent::Generated(recipe)) if draws_for_pure(recipe.intent, ctx) => {
            (generate_free_slots(recipe, seed, timeline), Some(seed))
        }
        (_, PlanContent::Generated(recipe)) => (generate_slots(recipe, seed, timeline), Some(seed)),
    };
    let target = resolve_controller(&plan.origin, &slots, ctx)?;
    Some(CompiledWeather {
        preset: compile_target(&target, &slots, &ctx.controllers, pure),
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
    use crate::validate::{RainFxSupport, TrackWeatherSupport};

    /// The context of an install with CSP: these controllers, this RainFX
    /// support, and no stamp plan written for pureCtrl.
    pub fn ctx(controllers: Vec<ControllerInfo>, rain_fx: RainFxSupport) -> WeatherContext {
        WeatherContext {
            csp_version: Some(3000),
            controllers,
            track: TrackWeatherSupport {
                track_id: "spa".into(),
                rain_fx,
            },
            pure_plan_conditions: Vec::new(),
        }
    }

    /// Pure installed, and Pit Box able to write the stamp plan of the launch.
    fn pure_writable() -> WeatherContext {
        WeatherContext {
            pure_plan_conditions: vec![Clear, Rain],
            ..ctx(with_pure(), RainFxSupport::Supported)
        }
    }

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
            proposed_by: None,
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
                &ctx(controllers, RainFxSupport::Supported),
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
            &ctx(csp_controllers(), RainFxSupport::Supported),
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

    /// METEO§11: unequal durations are cut by their common divisor for
    /// base-schedule, the condition repeated; the plan's own slots are archived.
    #[test]
    fn unequal_durations_are_cut_by_their_common_divisor() {
        let slots = vec![slot(Clear, 20), slot(Rain, 10)];
        let compiled = compile_for_launch(
            &plan(PlanContent::Fixed(slots.clone())),
            0,
            &[],
            &ctx(csp_controllers(), RainFxSupport::Supported),
            PureStartOptions::default(),
        )
        .expect("three slots of ten minutes");
        assert_eq!(
            compiled.preset.to_weather_id(),
            "*$base-schedule\tSchedule\t[SETTINGS]\nSLOTS=3\nSLOT_0=15\nSLOT_1=15\nSLOT_2=7\nRANDOM=0\nTIME_PER_SLOT=10"
        );
        assert_eq!(
            compiled.resolved_slots, slots,
            "the plan's slots are archived, not the cut"
        );
    }

    /// METEO§11: the cut is base-schedule's only when it stays within its
    /// limits — five slots, a step of 1 to 30 minutes.
    #[test]
    fn a_cut_past_base_schedule_s_limits_is_not_made() {
        assert_eq!(
            schedule_slots(&[slot(Clear, 30), slot(Rain, 15)]),
            Some(vec![slot(Clear, 15), slot(Clear, 15), slot(Rain, 15)]),
            "45 minutes in three slots of 15"
        );
        assert_eq!(
            schedule_slots(&[slot(Clear, 50), slot(Rain, 10)]),
            None,
            "six slots of ten"
        );
        assert_eq!(
            schedule_slots(&[slot(Clear, 7), slot(Rain, 30)]),
            None,
            "a step of one minute, 37 slots"
        );
        assert_eq!(
            schedule_slots(&[slot(Clear, 40), slot(Rain, 80)]),
            None,
            "a step of 40 minutes"
        );
        assert_eq!(
            schedule_slots(&[slot(Clear, 0), slot(Rain, 10)]),
            None,
            "a slot of no length is not dropped"
        );
    }

    /// METEO§11: what base-schedule cannot play, even cut, has no controller
    /// unless Pit Box can write the stamp plan pureCtrl would play.
    #[test]
    fn slots_base_schedule_cannot_play_have_no_controller_without_a_written_plan() {
        let cases = [
            vec![slot(Clear, 10); 6],
            vec![slot(Clear, 7), slot(Rain, 30)],
            vec![slot(Clear, 31), slot(Rain, 31)],
        ];
        for slots in cases {
            assert_eq!(
                resolve_controller(&PlanOrigin::PitBox, &slots, &ctx(with_pure(), RainFxSupport::Supported)),
                None,
                "{slots:?} has no controller while no plan can be written for Pure"
            );
            assert_eq!(
                resolve_controller(&PlanOrigin::PitBox, &slots, &pure_writable()),
                Some(ControllerTarget::PitBoxPlanOnPure),
                "{slots:?} goes to pureCtrl once its plan can be written"
            );
        }
    }

    /// METEO§4.2, METEO§11: a condition Pure has no preset for cannot go in the
    /// session plan, so those slots have no controller — refused by
    /// validation, rather than failing when the launch writes the plan.
    #[test]
    fn a_condition_without_a_pure_preset_does_not_go_to_pure() {
        let slots = [slot(Hot, 7), slot(Rain, 30)];
        assert_eq!(
            resolve_controller(&PlanOrigin::PitBox, &slots, &pure_writable()),
            None,
            "Hot has no Pure preset"
        );
    }

    /// METEO§11: base-schedule keeps what it can play, cut or not, even when
    /// pureCtrl could take it — it needs no file written in the game.
    #[test]
    fn base_schedule_is_preferred_to_a_written_plan() {
        let slots = [slot(Clear, 20), slot(Rain, 10)];
        assert!(
            matches!(
                resolve_controller(&PlanOrigin::PitBox, &slots, &pure_writable()),
                Some(ControllerTarget::Schedule { .. })
            ),
            "the cut plays on base-schedule"
        );
    }

    /// METEO§4.2, METEO§11: Pit Box's slots on pureCtrl name the one stamp
    /// plan Pit Box writes, with the same settings as any Pure plan.
    #[test]
    fn pit_box_slots_on_pure_name_the_session_plan() {
        let compiled = compile_for_launch(
            &plan(PlanContent::Fixed(vec![slot(Clear, 7), slot(Rain, 30)])),
            0,
            &[],
            &pure_writable(),
            PureStartOptions::default(),
        )
        .expect("pureCtrl plays it");
        assert_eq!(
            compiled.preset.to_weather_id(),
            "*$pureCtrl\tPure\t[SETTINGS]\nPLAN=Stamp/pitbox-session\nLAST_USED=0\nLIVE=0\nAUTOSTART=1\nSTART_WETNESS=1\nSTART_PUDDLES=1"
        );
        assert_eq!(compiled.resolved_slots.len(), 2, "the slots are archived");
        assert!(compiled.plays_session_plan(), "the launch must write the session plan");
        let cut = compile_for_launch(
            &plan(PlanContent::Fixed(vec![slot(Clear, 20), slot(Rain, 10)])),
            0,
            &[],
            &pure_writable(),
            PureStartOptions::default(),
        )
        .expect("base-schedule plays it");
        assert!(!cut.plays_session_plan(), "base-schedule needs no file");
        let community = compile_for_launch(&pure_plan(), 0, &[], &pure_writable(), PureStartOptions::default())
            .expect("a Pure plan");
        assert!(
            !community.plays_session_plan(),
            "a Pure plan of the user is never written"
        );
    }

    /// METEO§3.2, METEO§11: a Pure plan names its file, turns LAST_USED off and
    /// carries the two start options the screen exposes.
    #[test]
    fn a_pure_plan_targets_pure_ctrl_by_file() {
        let pure = PureStartOptions {
            wetness: StartWetness::Wet,
            puddles: StartPuddles::Some,
        };
        let compiled = compile_for_launch(&pure_plan(), 0, &[], &ctx(with_pure(), RainFxSupport::Supported), pure)
            .expect("Pure is installed");
        assert_eq!(
            compiled.preset.to_weather_id(),
            "*$pureCtrl\tPure\t[SETTINGS]\nPLAN=Stamp/LeMans24h2019v2\nLAST_USED=0\nLIVE=0\nAUTOSTART=1\nSTART_WETNESS=4\nSTART_PUDDLES=3"
        );
        assert!(compiled.resolved_slots.is_empty(), "the content stays in Pure");
        assert!(
            compile_for_launch(
                &pure_plan(),
                0,
                &[],
                &ctx(csp_controllers(), RainFxSupport::Supported),
                pure
            )
            .is_none(),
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
            &ctx(csp_controllers(), RainFxSupport::Supported),
            PureStartOptions::default(),
        )
        .expect("a draw always plays on base-schedule");
        assert_eq!(compiled.resolved_seed, Some(99), "the launch seed is archived");
        assert!(!compiled.resolved_slots.is_empty(), "the drawn slots are archived");
        let json = serde_json::to_string(&compiled).unwrap();
        assert!(json.contains(r#""resolved_seed":"99""#), "the seed is a string: {json}");
    }

    /// METEO§5.4: with Pure able to carry every condition of the intent, a
    /// generated plan is drawn free — the whole of a long launch, more than
    /// five slots — and played by pureCtrl. Without, it stays a schedule.
    #[test]
    fn a_generated_plan_is_drawn_free_when_pure_plays_it() {
        let recipe = WeatherRecipe {
            intent: WeatherIntent::Wet,
            volatility: 0.5,
            target_duration_min: Some(360),
        };
        let pure = WeatherContext {
            pure_plan_conditions: SEVERITY_SCALE.to_vec(),
            ..ctx(with_pure(), RainFxSupport::Supported)
        };
        let free = compile_for_launch(
            &plan(PlanContent::Generated(recipe)),
            7,
            &[],
            &pure,
            PureStartOptions::default(),
        )
        .expect("pureCtrl plays it");
        let total: u32 = free.resolved_slots.iter().map(|s| u32::from(s.duration_min)).sum();
        assert_eq!(total, 360, "the six hours, nothing left to a loop");
        assert!(free.resolved_slots.len() > 5, "more than five slots");
        assert!(free.plays_session_plan(), "on pureCtrl");

        let schedule = compile_for_launch(
            &plan(PlanContent::Generated(recipe)),
            7,
            &[],
            &pure_writable(),
            PureStartOptions::default(),
        )
        .expect("base-schedule plays it");
        assert!(
            schedule.resolved_slots.len() <= 5,
            "Pure cannot carry every condition of Wet here: a schedule"
        );
        assert!(!schedule.plays_session_plan(), "on base-schedule");
    }
}
