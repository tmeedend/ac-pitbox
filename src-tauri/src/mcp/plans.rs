//! Weather plans written by the AI connector (MCP§9, lot 4): a named plan of
//! the library — fixed slots with a duration each, or a recipe drawn at
//! launch (METEO§4, §5) — created beside the user's, never over one, marked
//! as proposed, and rewritten by the connector only as long as the user has
//! not saved it since.
//!
//! The plan goes through `weather::plans`, the store the editor uses, and is
//! judged by the validation of the launch (`pitbox_weather::validate`) against
//! this install: a blocking issue refuses it, as it refuses a championship
//! draft (MCP§5). Unequal durations are accepted as the model accepts them
//! (METEO§6); validation says whether this install plays them — cut by their
//! common divisor for base-schedule, or by Pure through the session plan
//! (METEO§4.2, §11).

use pitbox_weather::compile::{draws_for_pure, resolve_controller, ControllerTarget};
use pitbox_weather::plan::{
    PlanContent, PlanOrigin, SessionKind, SessionSpan, WeatherPlan, WeatherPlanId, WeatherRecipe, WeatherSeed,
    WeatherSlot,
};
use pitbox_weather::validate::{
    validate_weather_plan, PlanUsage, RainFxSupport, Severity, WeatherContext, WeatherPlanIssue,
};
use serde::{Deserialize, Serialize};

use super::closest::closest_mods;
use super::{short, short_opt, Context, ToolError};
use crate::championship::library::AppLibrary;

/// MCP§9: a day cut into one-minute slots is not a plan anyone reads; a
/// 24-hour race in half-hour slots needs 48.
pub const MAX_SLOTS: usize = 200;
/// METEO§6: a slot, and a recipe's target, last 1 to 1440 minutes.
const MAX_MINUTES: u16 = 1440;

#[derive(Debug, Clone, Deserialize)]
pub struct PlanInput {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    /// Fixed slots, in order. Exactly one of `slots` and `recipe`.
    #[serde(default)]
    pub slots: Option<Vec<WeatherSlot>>,
    /// A recipe drawn at every launch (METEO§5).
    #[serde(default)]
    pub recipe: Option<WeatherRecipe>,
    #[serde(default)]
    pub loop_at_end: bool,
    /// Validation only, never stored: the track the plan is meant for, whose
    /// rain support is then checked (METEO§10). Without it, rain is the
    /// launch's to check, on the track it runs.
    #[serde(default)]
    pub track_id: Option<String>,
    /// Validation only, never stored: how long the launch it is meant for
    /// lasts, in minutes — a plan shorter than that is said (METEO§2.3).
    #[serde(default)]
    pub launch_minutes: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanWritten {
    /// `None` when a blocking issue refused the write: nothing was saved.
    pub id: Option<String>,
    /// The name it is saved under: the one asked, suffixed when taken.
    pub name: Option<String>,
    /// What plays it on this install: `static` (one condition),
    /// `base_schedule` or `pure`; `None` when nothing installed does.
    pub played_by: Option<&'static str>,
    pub issues: Vec<WeatherPlanIssue>,
}

/// The content asked, checked for what the model refuses (METEO§4, §5, §6)
/// before any validation against the install.
fn content(input: &PlanInput) -> Result<PlanContent, ToolError> {
    match (&input.slots, &input.recipe) {
        (Some(slots), None) => {
            if slots.is_empty() || slots.len() > MAX_SLOTS {
                return Err(ToolError::about("SlotCount", MAX_SLOTS.to_string()));
            }
            if let Some(i) = slots.iter().position(|s| !(1..=MAX_MINUTES).contains(&s.duration_min)) {
                return Err(ToolError::about("OutOfRange", format!("slots[{i}].duration_min")));
            }
            Ok(PlanContent::Fixed(slots.clone()))
        }
        (None, Some(recipe)) => {
            if !(0.0..=1.0).contains(&recipe.volatility) {
                return Err(ToolError::about("OutOfRange", "recipe.volatility"));
            }
            if recipe
                .target_duration_min
                .is_some_and(|m| !(1..=MAX_MINUTES).contains(&m))
            {
                return Err(ToolError::about("OutOfRange", "recipe.target_duration_min"));
            }
            Ok(PlanContent::Generated(*recipe))
        }
        // Neither, or both: the assistant must say which plan it means.
        _ => Err(ToolError::new("PlanContent")),
    }
}

/// What the plan is judged against: this install's CSP and controllers, the
/// track asked if any, and a launch of the length asked if any.
fn weather_context(ctx: &Context, input: &PlanInput) -> Result<(WeatherContext, Vec<SessionSpan>), ToolError> {
    let ac = ctx
        .cfg
        .ac_install_path
        .as_deref()
        .ok_or_else(|| ToolError::new("AcNotConfigured"))?;
    let track = input.track_id.as_deref().filter(|t| !t.is_empty());
    if let Some(id) = track {
        let lib = AppLibrary::new(ctx.conn, ctx.cfg);
        pitbox_championship::validate::Library::track(&lib, id)
            .ok_or_else(|| ToolError::about("TrackMissing", id).closest(closest_mods(ctx.conn, &["Track"], id)))?;
    }
    let mut weather = crate::weather::context::collect_weather_context(ac, track.unwrap_or_default());
    if track.is_none() {
        // No track: rain support is not this plan's to judge — a config
        // never downloaded for an empty id would be a warning about nothing.
        weather.track.rain_fx = RainFxSupport::Supported;
    }
    let timeline = input
        .launch_minutes
        .filter(|&m| m > 0)
        .map(|m| {
            vec![SessionSpan {
                kind: SessionKind::Race,
                start_min: 0.0,
                duration_min: m as f32,
                estimated: false,
            }]
        })
        .unwrap_or_default();
    Ok((weather, timeline))
}

fn played_by(plan: &WeatherPlan, weather: &WeatherContext) -> Option<&'static str> {
    match &plan.content {
        PlanContent::Fixed(slots) => match resolve_controller(&plan.origin, slots, weather)? {
            ControllerTarget::Static => Some("static"),
            ControllerTarget::Schedule { .. } => Some("base_schedule"),
            ControllerTarget::PitBoxPlanOnPure | ControllerTarget::PurePlan { .. } => Some("pure"),
        },
        PlanContent::Generated(recipe) => Some(if draws_for_pure(recipe.intent, weather) {
            "pure"
        } else {
            "base_schedule"
        }),
    }
}

/// A name no other plan of the library carries (METEO§4: unique at
/// creation), suffixed with a number as a grid's is.
fn free_name(asked: &str, others: &[WeatherPlan]) -> String {
    let taken = |n: &str| others.iter().any(|p| p.name.eq_ignore_ascii_case(n));
    let mut name = asked.to_string();
    let mut n = 2;
    while taken(&name) {
        name = format!("{asked} ({n})");
        n += 1;
    }
    name
}

/// Builds, validates and — unless a blocking issue refuses it — stores the
/// plan under `id` (empty: a new one).
fn write(ctx: &Context, client: &str, id: WeatherPlanId, input: &PlanInput) -> Result<PlanWritten, ToolError> {
    let asked = short(&input.name);
    if asked.is_empty() {
        return Err(ToolError::new("NameMissing"));
    }
    let content = content(input)?;
    let (weather, timeline) = weather_context(ctx, input)?;
    let others: Vec<WeatherPlan> = crate::weather::plans::list(ctx.config_dir)
        .into_iter()
        .filter(|p| p.id != id)
        .collect();
    let plan = WeatherPlan {
        name: free_name(&asked, &others),
        id,
        description: short_opt(input.description.as_deref()),
        origin: PlanOrigin::PitBox,
        content,
        loop_at_end: input.loop_at_end,
        proposed_by: None,
    };
    // A free session's rules: the seed of a championship launch is the
    // championship's to fix, never the plan's (METEO§5.5).
    let issues = validate_weather_plan(&plan, &weather, &timeline, PlanUsage::FreeSession, WeatherSeed::Fresh);
    let played_by = played_by(&plan, &weather);
    if issues.iter().any(|i| i.severity == Severity::Blocking) {
        return Ok(PlanWritten {
            id: None,
            name: None,
            played_by,
            issues,
        });
    }
    let stored =
        crate::weather::plans::save_proposed(ctx.config_dir, plan, &short(client)).map_err(ToolError::internal)?;
    Ok(PlanWritten {
        id: Some(stored.id.0),
        name: Some(stored.name),
        played_by,
        issues,
    })
}

/// MCP§9: saves a new weather plan beside the user's.
pub fn create_weather_plan(ctx: &Context, client: &str, input: &PlanInput) -> Result<PlanWritten, ToolError> {
    write(ctx, client, WeatherPlanId(String::new()), input)
}

/// MCP§9: replaces a plan the connector created, under its id, as long as
/// the user has not saved it since.
pub fn update_weather_plan(ctx: &Context, client: &str, id: &str, input: &PlanInput) -> Result<PlanWritten, ToolError> {
    let current = crate::weather::plans::list(ctx.config_dir)
        .into_iter()
        .find(|p| p.id.0 == id)
        .ok_or_else(|| ToolError::about("PlanNotFound", id))?;
    if current.proposed_by.is_none() || current.origin != PlanOrigin::PitBox {
        return Err(ToolError::about("NotEditableByConnector", id));
    }
    write(ctx, client, current.id, input)
}

#[cfg(test)]
mod tests;
