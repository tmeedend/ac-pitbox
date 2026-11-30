//! What will not play as asked (METEO§10). Pure: the caller collects the
//! context from disk, once per track; this module only reads it.
//!
//! Called once per launch, never once per season: the context depends on the
//! track and the timeline on the number of laps.
//!
//! An issue carries no text: the interface derives its message from the code,
//! so issues stay comparable, testable and translatable.

use serde::{Deserialize, Serialize};

use crate::compile::{draws_for_pure, resolve_controller, schedule_slots, ControllerTarget};
use crate::condition::{WeatherCondition, SEVERITY_SCALE};
use crate::controller::{ControllerInfo, KnownController, SCHEDULE_MAX_SLOTS, SCHEDULE_SLOT_MINUTES};
use crate::generate::{intent_bounds, GENERATED_MAX_COVERAGE_MIN};
use crate::plan::{timeline_end_min, PlanContent, PlanOrigin, SessionSpan, WeatherPlan, WeatherSeed, WeatherSlot};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeatherContext {
    /// None = CSP missing.
    pub csp_version: Option<u32>,
    /// One per folder of `extension/weather-controllers/`.
    pub controllers: Vec<ControllerInfo>,
    pub track: TrackWeatherSupport,
    /// The conditions Pit Box can hand to pureCtrl in the stamp plan of the
    /// launch (METEO§4.2): those Pure has a preset for. Empty when the plan
    /// cannot be written — no readable preset table, or the reserved name
    /// taken. pureCtrl itself is checked in `controllers`.
    #[serde(default)]
    pub pure_plan_conditions: Vec<WeatherCondition>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackWeatherSupport {
    pub track_id: String,
    pub rain_fx: RainFxSupport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RainFxSupport {
    /// `[RAIN_FX]` section found.
    Supported,
    /// CSP config present, no `[RAIN_FX]`.
    NotSupported,
    /// No CSP config: track never launched. Fixable, unlike `NotSupported`.
    ConfigNotDownloaded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanUsage {
    FreeSession,
    Championship,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeatherPlanIssue {
    pub code: IssueCode,
    pub severity: Severity,
    /// Slot concerned, when the issue is local. None for a generated plan.
    pub slot_index: Option<usize>,
    pub remedy: Option<Remedy>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// Prevents the launch.
    Blocking,
    /// The launch goes ahead, the result won't be the one asked for.
    Warning,
    /// Information, nothing broken.
    Info,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueCode {
    CspMissing,
    /// Not emitted yet: the CSP version that brought rain is not established,
    /// and a guessed threshold would warn the wrong people.
    RainNotSupportedByCsp,
    TrackHasNoRainFx,
    TrackConfigNotDownloaded,
    NoControllerForPlan,
    PurePlanButPureMissing,
    UnseededGeneratedPlan,
    UnequalSlotDurations,
    TooManySlots,
    SlotDurationOutOfRange,
    PlanShorterThanLaunch,
    RaceDurationUnknown,
    ControllerOverridesWeather,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Remedy {
    ForceTrackConfigDownload { track_id: String },
    EqualiseSlotDurations,
    ReduceSlotCount { max: u8 },
    ExtendLastSlot { to_min: u16 },
    FixSeed,
    InstallController { id: String },
}

fn issue(code: IssueCode, severity: Severity) -> WeatherPlanIssue {
    WeatherPlanIssue {
        code,
        severity,
        slot_index: None,
        remedy: None,
    }
}

impl WeatherPlanIssue {
    fn at(mut self, slot_index: usize) -> Self {
        self.slot_index = Some(slot_index);
        self
    }

    fn remedy(mut self, remedy: Remedy) -> Self {
        self.remedy = Some(remedy);
        self
    }
}

fn has(ctx: &WeatherContext, known: KnownController) -> bool {
    ctx.controllers.iter().any(|c| c.known == Some(known))
}

/// Pure: no disk access, no clock, deterministic. For a generated plan, the
/// recipe is validated — without drawing. `seed` is the one the launch's
/// reference carries (METEO§12).
pub fn validate_weather_plan(
    plan: &WeatherPlan,
    ctx: &WeatherContext,
    timeline: &[SessionSpan],
    usage: PlanUsage,
    seed: WeatherSeed,
) -> Vec<WeatherPlanIssue> {
    if ctx.csp_version.is_none() {
        // Nothing below means anything without CSP.
        return vec![issue(IssueCode::CspMissing, Severity::Blocking)];
    }
    let mut issues = Vec::new();

    match (&plan.origin, &plan.content) {
        (PlanOrigin::Pure { .. }, _) => {
            if !has(ctx, KnownController::PureCtrl) {
                issues.push(issue(IssueCode::PurePlanButPureMissing, Severity::Blocking).remedy(
                    Remedy::InstallController {
                        id: KnownController::PureCtrl.id().into(),
                    },
                ));
            } else {
                issues.push(issue(IssueCode::ControllerOverridesWeather, Severity::Info));
            }
            // The content of a Pure plan is not read (METEO§4.1): no rain nor
            // duration check can be made on it.
        }
        (PlanOrigin::PitBox, PlanContent::Fixed(slots)) => {
            check_fixed_slots(slots, ctx, &plan.origin, &mut issues);
            if slots.iter().any(|s| s.condition.is_precipitation()) {
                check_rain(ctx, &mut issues);
            }
            // Played by pureCtrl, the plan does not loop: past its end the
            // weather stays on its last slot (METEO§4.2), nothing to warn of.
            let loops = resolve_controller(&plan.origin, slots, ctx) != Some(ControllerTarget::PitBoxPlanOnPure);
            if loops {
                let total = plan.content.fixed_total_min().unwrap_or(0);
                check_coverage(total, timeline, slots, &mut issues);
            }
        }
        (PlanOrigin::PitBox, PlanContent::Generated(recipe)) => {
            if usage == PlanUsage::Championship && seed == WeatherSeed::Fresh {
                issues.push(issue(IssueCode::UnseededGeneratedPlan, Severity::Blocking).remedy(Remedy::FixSeed));
            }
            let (_, hi) = intent_bounds(recipe.intent);
            if SEVERITY_SCALE[hi].is_precipitation() {
                check_rain(ctx, &mut issues);
            }
            // A free draw covers the whole launch (METEO§5.4): nothing loops.
            let end = timeline_end_min(timeline).unwrap_or(0.0);
            if !draws_for_pure(recipe.intent, ctx) && end > GENERATED_MAX_COVERAGE_MIN as f32 {
                issues.push(issue(IssueCode::PlanShorterThanLaunch, Severity::Warning));
            }
        }
    }

    if timeline.iter().any(|s| s.estimated && s.duration_min <= 0.0) {
        issues.push(issue(IssueCode::RaceDurationUnknown, Severity::Info));
    }
    issues
}

/// Whether any installed controller plays these slots, and if none does, why.
///
/// Slots that base-schedule cannot play, even cut by their common divisor, and
/// that pureCtrl cannot take either, have no degraded way to run: each limit
/// of base-schedule then blocks the launch, slot by slot. The model keeps
/// allowing them (METEO§6) — compilation refuses, the model does not shrink.
/// `NoControllerForPlan` is added only when none of these causes explains the
/// refusal: the slots have a playable shape, the controller is missing.
fn check_fixed_slots(
    slots: &[WeatherSlot],
    ctx: &WeatherContext,
    origin: &PlanOrigin,
    issues: &mut Vec<WeatherPlanIssue>,
) {
    if resolve_controller(origin, slots, ctx).is_some() {
        return;
    }
    let before = issues.len();
    if slots.len() > 1 && schedule_slots(slots).is_none() {
        if slots.iter().any(|s| s.duration_min != slots[0].duration_min) {
            issues
                .push(issue(IssueCode::UnequalSlotDurations, Severity::Blocking).remedy(Remedy::EqualiseSlotDurations));
        }
        if slots.len() > SCHEDULE_MAX_SLOTS {
            issues.push(
                issue(IssueCode::TooManySlots, Severity::Blocking).remedy(Remedy::ReduceSlotCount {
                    max: SCHEDULE_MAX_SLOTS as u8,
                }),
            );
        }
        for (i, s) in slots.iter().enumerate() {
            if !SCHEDULE_SLOT_MINUTES.contains(&s.duration_min) {
                issues.push(issue(IssueCode::SlotDurationOutOfRange, Severity::Blocking).at(i));
            }
        }
    }
    if issues.len() == before {
        let mut blocking = issue(IssueCode::NoControllerForPlan, Severity::Blocking);
        if slots.len() > 1 && !has(ctx, KnownController::BaseSchedule) {
            blocking = blocking.remedy(Remedy::InstallController {
                id: KnownController::BaseSchedule.id().into(),
            });
        }
        issues.push(blocking);
    }
}

fn check_rain(ctx: &WeatherContext, issues: &mut Vec<WeatherPlanIssue>) {
    match ctx.track.rain_fx {
        RainFxSupport::Supported => {}
        RainFxSupport::NotSupported => issues.push(issue(IssueCode::TrackHasNoRainFx, Severity::Warning)),
        RainFxSupport::ConfigNotDownloaded => issues.push(
            issue(IssueCode::TrackConfigNotDownloaded, Severity::Warning).remedy(Remedy::ForceTrackConfigDownload {
                track_id: ctx.track.track_id.clone(),
            }),
        ),
    }
}

/// METEO§2.3: base-schedule always loops, so a plan shorter than the launch
/// starts over — a race planned under rain may end in the sun. A single slot
/// is constant weather and never "ends".
fn check_coverage(total: u32, timeline: &[SessionSpan], slots: &[WeatherSlot], issues: &mut Vec<WeatherPlanIssue>) {
    let Some(end) = timeline_end_min(timeline) else {
        return;
    };
    if slots.len() > 1 && (total as f32) < end {
        let last = slots.len() - 1;
        let to_min = (end.ceil() as u32 - (total - u32::from(slots[last].duration_min))) as u16;
        issues.push(
            issue(IssueCode::PlanShorterThanLaunch, Severity::Warning)
                .at(last)
                .remedy(Remedy::ExtendLastSlot { to_min }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compile::tests::{csp_controllers, ctx, plan, slot, with_pure};
    use crate::condition::WeatherCondition::*;
    use crate::plan::{PurePlanKind, SessionKind, WeatherIntent, WeatherRecipe};

    fn race(minutes: f32, estimated: bool) -> Vec<SessionSpan> {
        vec![SessionSpan {
            kind: SessionKind::Race,
            start_min: 0.0,
            duration_min: minutes,
            estimated,
        }]
    }

    fn codes(issues: &[WeatherPlanIssue]) -> Vec<IssueCode> {
        issues.iter().map(|i| i.code).collect()
    }

    fn generated(intent: WeatherIntent) -> WeatherPlan {
        plan(PlanContent::Generated(WeatherRecipe {
            intent,
            volatility: 0.5,
            target_duration_min: None,
        }))
    }

    /// METEO§10: a plan base-schedule plays, on a track with RainFX, raises nothing.
    #[test]
    fn a_playable_plan_raises_nothing() {
        let p = plan(PlanContent::Fixed(vec![slot(Clear, 20), slot(Rain, 20)]));
        let issues = validate_weather_plan(
            &p,
            &ctx(csp_controllers(), RainFxSupport::Supported),
            &race(40.0, false),
            PlanUsage::FreeSession,
            WeatherSeed::Fresh,
        );
        assert!(issues.is_empty(), "nothing to say: {issues:?}");
    }

    /// METEO§10.1: without CSP, the only thing worth saying is that.
    #[test]
    fn without_csp_only_csp_missing_is_raised() {
        let mut c = ctx(csp_controllers(), RainFxSupport::NotSupported);
        c.csp_version = None;
        let p = plan(PlanContent::Fixed(vec![slot(Rain, 10); 7]));
        let issues = validate_weather_plan(&p, &c, &[], PlanUsage::FreeSession, WeatherSeed::Fresh);
        assert_eq!(codes(&issues), vec![IssueCode::CspMissing]);
        assert_eq!(issues[0].severity, Severity::Blocking, "blocks the launch");
    }

    /// METEO§10.1: what base-schedule cannot play, even cut, is said slot by
    /// slot when pureCtrl cannot take it either (no stamp plan written), and
    /// each cause blocks by itself. No vaguer `NoControllerForPlan` on top.
    #[test]
    fn unplayable_slots_say_why_and_block() {
        let p = plan(PlanContent::Fixed(vec![
            slot(Clear, 10),
            slot(Clear, 45),
            slot(Clear, 10),
            slot(Clear, 10),
            slot(Clear, 10),
            slot(Clear, 10),
        ]));
        let issues = validate_weather_plan(
            &p,
            &ctx(with_pure(), RainFxSupport::Supported),
            &[],
            PlanUsage::FreeSession,
            WeatherSeed::Fresh,
        );
        assert_eq!(
            codes(&issues),
            vec![
                IssueCode::UnequalSlotDurations,
                IssueCode::TooManySlots,
                IssueCode::SlotDurationOutOfRange,
            ]
        );
        assert_eq!(issues[2].slot_index, Some(1), "the 45-minute slot is pointed at");
        assert!(
            issues.iter().all(|i| i.severity == Severity::Blocking),
            "no degraded way to play them: each cause blocks"
        );
    }

    /// METEO§10.1: unequal durations that some controller plays raise nothing —
    /// cut for base-schedule, or written for pureCtrl.
    #[test]
    fn unequal_durations_a_controller_plays_raise_nothing() {
        let validate = |slots: Vec<WeatherSlot>, c: &WeatherContext| {
            validate_weather_plan(
                &plan(PlanContent::Fixed(slots)),
                c,
                &[],
                PlanUsage::FreeSession,
                WeatherSeed::Fresh,
            )
        };
        let cut = validate(
            vec![slot(Clear, 20), slot(Clear, 10)],
            &ctx(csp_controllers(), RainFxSupport::Supported),
        );
        assert!(cut.is_empty(), "cut by ten for base-schedule: {cut:?}");
        let on_pure = WeatherContext {
            pure_plan_conditions: vec![Clear],
            ..ctx(with_pure(), RainFxSupport::Supported)
        };
        let written = validate(vec![slot(Clear, 7), slot(Clear, 45)], &on_pure);
        assert!(written.is_empty(), "played by pureCtrl: {written:?}");
        let short = validate_weather_plan(
            &plan(PlanContent::Fixed(vec![slot(Clear, 7), slot(Clear, 45)])),
            &on_pure,
            &race(120.0, false),
            PlanUsage::FreeSession,
            WeatherSeed::Fresh,
        );
        assert!(
            short.is_empty(),
            "a plan pureCtrl plays does not loop, so no PlanShorterThanLaunch: {short:?}"
        );
    }

    /// METEO§10.1: durations base-schedule would play once cut, with
    /// base-schedule missing, say the controller is missing — not that the
    /// durations are wrong.
    #[test]
    fn a_cuttable_plan_without_base_schedule_names_the_missing_controller() {
        let p = plan(PlanContent::Fixed(vec![slot(Clear, 20), slot(Rain, 10)]));
        let only_base = vec![ControllerInfo::new("base", "Default")];
        let issues = validate_weather_plan(
            &p,
            &ctx(only_base, RainFxSupport::Supported),
            &[],
            PlanUsage::FreeSession,
            WeatherSeed::Fresh,
        );
        assert_eq!(codes(&issues), vec![IssueCode::NoControllerForPlan]);
    }

    /// METEO§10.1: a playable schedule without base-schedule installed has no
    /// precise cause to show — then, and only then, `NoControllerForPlan`.
    #[test]
    fn a_schedule_without_base_schedule_has_no_controller() {
        let p = plan(PlanContent::Fixed(vec![slot(Clear, 10), slot(Rain, 10)]));
        let only_base = vec![ControllerInfo::new("base", "Default")];
        let issues = validate_weather_plan(
            &p,
            &ctx(only_base, RainFxSupport::Supported),
            &[],
            PlanUsage::FreeSession,
            WeatherSeed::Fresh,
        );
        assert_eq!(codes(&issues), vec![IssueCode::NoControllerForPlan]);
        assert_eq!(
            issues[0].remedy,
            Some(Remedy::InstallController {
                id: "base-schedule".into()
            }),
            "the fix names the controller"
        );
    }

    /// METEO§10: rain on a track without RainFX warns; a track never launched
    /// is fixable and says how. Drizzle counts, clouds don't.
    #[test]
    fn rain_on_a_track_without_rain_fx_warns() {
        let wet = plan(PlanContent::Fixed(vec![slot(LightDrizzle, 30)]));
        let dry = plan(PlanContent::Fixed(vec![slot(OvercastClouds, 30)]));
        let no_fx = ctx(csp_controllers(), RainFxSupport::NotSupported);
        let never = ctx(csp_controllers(), RainFxSupport::ConfigNotDownloaded);
        let run = |p: &WeatherPlan, c: &WeatherContext| {
            validate_weather_plan(p, c, &[], PlanUsage::FreeSession, WeatherSeed::Fresh)
        };
        assert_eq!(codes(&run(&wet, &no_fx)), vec![IssueCode::TrackHasNoRainFx]);
        assert_eq!(
            run(&wet, &never)[0].remedy,
            Some(Remedy::ForceTrackConfigDownload { track_id: "spa".into() }),
            "the fix names the track"
        );
        assert!(run(&dry, &no_fx).is_empty(), "clouds need no RainFX");
    }

    /// METEO§10: a generated plan that may rain is checked like a plan that
    /// does; a Dry one is not.
    #[test]
    fn a_generated_plan_that_may_rain_is_checked_for_rain_fx() {
        let no_fx = ctx(csp_controllers(), RainFxSupport::NotSupported);
        for (intent, warned) in [
            (WeatherIntent::Dry, false),
            (WeatherIntent::Overcast, true),
            (WeatherIntent::Wet, true),
            (WeatherIntent::Unpredictable, true),
        ] {
            let issues = validate_weather_plan(
                &generated(intent),
                &no_fx,
                &[],
                PlanUsage::FreeSession,
                WeatherSeed::Fresh,
            );
            assert_eq!(
                codes(&issues).contains(&IssueCode::TrackHasNoRainFx),
                warned,
                "{intent:?} warned: {warned}"
            );
        }
    }

    /// METEO§5.5: in a championship, a generated plan without a fixed seed
    /// would give every driver a different weather — it blocks.
    #[test]
    fn an_unseeded_generated_plan_blocks_a_championship() {
        let c = ctx(csp_controllers(), RainFxSupport::Supported);
        let p = generated(WeatherIntent::Dry);
        let champ = validate_weather_plan(&p, &c, &[], PlanUsage::Championship, WeatherSeed::Fresh);
        assert_eq!(codes(&champ), vec![IssueCode::UnseededGeneratedPlan]);
        assert_eq!(champ[0].remedy, Some(Remedy::FixSeed), "the fix is to fix the seed");
        assert!(
            validate_weather_plan(&p, &c, &[], PlanUsage::Championship, WeatherSeed::Fixed(7)).is_empty(),
            "a fixed seed is fine"
        );
        assert!(
            validate_weather_plan(&p, &c, &[], PlanUsage::FreeSession, WeatherSeed::Fresh).is_empty(),
            "a free session draws freely"
        );
    }

    /// METEO§2.3: base-schedule loops, so a plan shorter than the launch
    /// starts over; the remedy stretches the last slot to the end.
    #[test]
    fn a_plan_shorter_than_the_launch_warns() {
        let p = plan(PlanContent::Fixed(vec![slot(Clear, 15), slot(Rain, 15)]));
        let issues = validate_weather_plan(
            &p,
            &ctx(csp_controllers(), RainFxSupport::Supported),
            &race(42.5, true),
            PlanUsage::FreeSession,
            WeatherSeed::Fresh,
        );
        assert_eq!(codes(&issues), vec![IssueCode::PlanShorterThanLaunch]);
        assert_eq!(
            issues[0].remedy,
            Some(Remedy::ExtendLastSlot { to_min: 28 }),
            "15 + 28 ≥ 42.5"
        );
        let constant = plan(PlanContent::Fixed(vec![slot(Rain, 15)]));
        assert!(
            validate_weather_plan(
                &constant,
                &ctx(csp_controllers(), RainFxSupport::Supported),
                &race(42.5, true),
                PlanUsage::FreeSession,
                WeatherSeed::Fresh
            )
            .is_empty(),
            "one slot is constant weather, it never runs out"
        );
    }

    /// METEO§2.2: a race in laps without lap history is shown as undetermined.
    #[test]
    fn an_unknown_race_duration_is_reported() {
        let p = plan(PlanContent::Fixed(vec![slot(Clear, 30)]));
        let issues = validate_weather_plan(
            &p,
            &ctx(csp_controllers(), RainFxSupport::Supported),
            &race(0.0, true),
            PlanUsage::FreeSession,
            WeatherSeed::Fresh,
        );
        assert_eq!(codes(&issues), vec![IssueCode::RaceDurationUnknown]);
        assert_eq!(issues[0].severity, Severity::Info, "information only");
    }

    /// METEO§10.1, METEO§12: a Pure plan without Pure blocks and says what to install.
    #[test]
    fn a_pure_plan_without_pure_blocks() {
        let p = WeatherPlan {
            origin: PlanOrigin::Pure {
                kind: PurePlanKind::Timed,
                file_stem: "random".into(),
            },
            ..plan(PlanContent::Fixed(vec![]))
        };
        let missing = validate_weather_plan(
            &p,
            &ctx(csp_controllers(), RainFxSupport::Supported),
            &[],
            PlanUsage::FreeSession,
            WeatherSeed::Fresh,
        );
        assert_eq!(codes(&missing), vec![IssueCode::PurePlanButPureMissing]);
        let present = validate_weather_plan(
            &p,
            &ctx(with_pure(), RainFxSupport::Supported),
            &[],
            PlanUsage::FreeSession,
            WeatherSeed::Fresh,
        );
        assert_eq!(
            codes(&present),
            vec![IssueCode::ControllerOverridesWeather],
            "Pure ignores the session's weather tiles"
        );
    }
}
