//! Saved sessions written by the AI connector (MCP§9, lot 3): a Quick Drive
//! session — car, track, type, field, weather, time — saved beside the
//! user's, marked as proposed, and rewritten by the connector only as long
//! as the user has not saved it again.
//!
//! A saved session is a Content Manager preset of our own folder
//! (`sessionpreset.rs`, SESSION§3.6): the preset comes from the launcher's
//! builder, and our block carries a snapshot in the frontend's shape. The
//! snapshot is built here the way `sessionpreset::from_cm` builds one for a
//! preset CM wrote — the one shape the screen already reads from outside —
//! plus `proposedBy` and `proposedDigest`. Saving the session again from the
//! screen rewrites the snapshot without them: it is then the user's.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use super::closest::{closest, closest_mods};
use super::grids::{self, GridWarning, OpponentInput};
use super::{short, Context, ToolError};
use crate::championship::library::AppLibrary;
use pitbox_championship::validate::Library;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionKind {
    Practice,
    Hotlap,
    Race,
    Trackday,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SessionInput {
    pub name: String,
    pub car_id: String,
    #[serde(default)]
    pub car_skin: Option<String>,
    pub track_id: String,
    #[serde(default)]
    pub track_layout: Option<String>,
    pub session_type: SessionKind,
    /// The field, for a race or a track day.
    #[serde(default)]
    pub opponents: Vec<OpponentInput>,
    /// A saved grid whose opponents join `opponents`.
    #[serde(default)]
    pub grid: Option<String>,
    #[serde(default)]
    pub ai_level: Option<u32>,
    #[serde(default)]
    pub ai_spread: Option<u32>,
    #[serde(default)]
    pub aggression: Option<u32>,
    #[serde(default)]
    pub laps: Option<u32>,
    /// Start time, decimal hours.
    #[serde(default)]
    pub time_hours: Option<f32>,
    /// A simple weather (`list_weather`).
    #[serde(default)]
    pub weather: Option<String>,
    #[serde(default)]
    pub ambient_c: Option<i32>,
    /// Practice before the race, in minutes; none when absent.
    #[serde(default)]
    pub practice_minutes: Option<u32>,
    /// Qualifying before the race, in minutes; none when absent.
    #[serde(default)]
    pub qualify_minutes: Option<u32>,
    /// `random`, `first`, `second` or `last`.
    #[serde(default)]
    pub start_mode: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SessionWritten {
    /// The name it is saved under: the one asked, suffixed when taken.
    pub name: String,
    pub warnings: Vec<GridWarning>,
}

fn within(v: Option<u32>, max: u32, what: &str) -> Result<Option<u32>, ToolError> {
    match v {
        Some(n) if n > max => Err(ToolError::about("OutOfRange", what)),
        other => Ok(other),
    }
}

/// The player's car and the track, as the library has them: absent or in
/// showcase refuses, a missing livery is dropped with a warning. The last
/// value says whether the layout that runs is known to have no AI line.
fn car_and_track(
    ctx: &Context,
    input: &SessionInput,
    warnings: &mut Vec<GridWarning>,
) -> Result<(Option<String>, Option<String>, bool), ToolError> {
    let lib = AppLibrary::new(ctx.conn, ctx.cfg);
    let car = lib.car(&input.car_id).ok_or_else(|| {
        ToolError::about("CarMissing", input.car_id.as_str()).closest(closest_mods(ctx.conn, &["Car"], &input.car_id))
    })?;
    if car.showcase {
        return Err(ToolError::about("CarInShowcase", input.car_id.as_str()));
    }
    let skin = input.car_skin.as_deref().filter(|s| !s.is_empty()).and_then(|s| {
        let found = car.skins.iter().any(|k| k.eq_ignore_ascii_case(s));
        if !found {
            warnings.push(GridWarning {
                code: "SkinMissing",
                subject: format!("{}/{s}", input.car_id),
            });
        }
        found.then(|| s.to_string())
    });
    let track = lib.track(&input.track_id).ok_or_else(|| {
        ToolError::about("TrackMissing", input.track_id.as_str()).closest(closest_mods(
            ctx.conn,
            &["Track"],
            &input.track_id,
        ))
    })?;
    if track.showcase {
        return Err(ToolError::about("TrackInShowcase", input.track_id.as_str()));
    }
    let layout = input.track_layout.clone().filter(|l| !l.is_empty());
    if let Some(l) = &layout {
        if !track.layouts.iter().any(|x| x.eq_ignore_ascii_case(l)) {
            let near = closest(l, track.layouts.iter().map(|x| (x.as_str(), None)));
            return Err(ToolError::about("LayoutMissing", l.as_str()).closest(near));
        }
    }
    // A track with layouts and none chosen runs its first (CHAMP§13).
    let runs = layout
        .clone()
        .or_else(|| track.layouts.first().cloned())
        .map(|l| l.to_lowercase());
    let no_ai_line = track
        .without_ai_line
        .iter()
        .any(|l| l.as_ref().map(|l| l.to_lowercase()) == runs);
    Ok((skin, layout, no_ai_line))
}

fn weather(ctx: &Context, input: &SessionInput) -> Result<String, ToolError> {
    let Some(w) = input.weather.as_deref().filter(|w| !w.is_empty()) else {
        // The one weather every installation has.
        return Ok("3_clear".into());
    };
    let known = super::catalog::list_weather(ctx).simple.iter().any(|s| s.weather == w);
    if known {
        Ok(w.to_string())
    } else {
        Err(ToolError::about("WeatherMissing", w))
    }
}

/// The setup, shaped like the one `sessionpreset::from_cm` writes: every
/// field the screen reads, those the assistant did not give at the screen's
/// own defaults.
fn setup(ctx: &Context, input: &SessionInput, warnings: &mut Vec<GridWarning>) -> Result<Value, ToolError> {
    let (skin, layout, no_ai_line) = car_and_track(ctx, input, warnings)?;
    let mut field = input.opponents.clone();
    if let Some(name) = &input.grid {
        field.extend(grids::grid_opponents(ctx, name)?);
    }
    let with_ai = matches!(input.session_type, SessionKind::Race | SessionKind::Trackday);
    if !with_ai && !field.is_empty() {
        return Err(ToolError::new("OpponentsOnlyInRaceOrTrackday"));
    }
    let opponents = grids::opponents(ctx, &field, warnings)?;
    if no_ai_line && !field.is_empty() {
        warnings.push(GridWarning {
            code: "NoAiLine",
            subject: input.track_id.clone(),
        });
    }
    let time = input.time_hours.unwrap_or(13.0);
    if !(0.0..=24.0).contains(&time) {
        return Err(ToolError::about("OutOfRange", "time_hours"));
    }
    let start_mode = match input.start_mode.as_deref().unwrap_or("random") {
        m @ ("random" | "first" | "second" | "last") => m.to_string(),
        other => return Err(ToolError::about("InvalidArguments", other)),
    };
    let session_type = match input.session_type {
        SessionKind::Practice => "practice",
        SessionKind::Hotlap => "hotlap",
        SessionKind::Race => "race",
        SessionKind::Trackday => "trackday",
    };
    Ok(json!({
        "car_id": input.car_id,
        "car_skin": skin,
        "driver": Value::Null,
        "track_id": input.track_id,
        "track_layout": layout,
        "session_type": session_type,
        "opponents": opponents,
        "ai_level": within(input.ai_level, 100, "ai_level")?.unwrap_or(95),
        "ai_spread": within(input.ai_spread, 100, "ai_spread")?.unwrap_or(0),
        "aggression": within(input.aggression, 100, "aggression")?.unwrap_or(0),
        "aggression_spread": 0,
        "player_ballast": 0,
        "player_restrictor": 0,
        "start_mode": start_mode,
        "laps": within(input.laps, 500, "laps")?.unwrap_or(10),
        "weather": weather(ctx, input)?,
        "time_hours": time,
        "ambient_c": input.ambient_c,
        "road_c": Value::Null,
        "wind_speed_kmh": Value::Null,
        "wind_direction_deg": Value::Null,
        "season": Value::Null,
        "season_date": Value::Null,
        "penalties": true,
        "jump_start_penalty": 0,
        "track_state": Value::Null,
        "grip": 100,
        "practice_enabled": input.practice_minutes.is_some(),
        "practice_minutes": within(input.practice_minutes, 240, "practice_minutes")?.unwrap_or(15),
        "qualify_enabled": input.qualify_minutes.is_some(),
        "qualify_minutes": within(input.qualify_minutes, 90, "qualify_minutes")?.unwrap_or(30).max(5),
        "ghost_car": false,
        "ghost_advantage": 0.0,
        "practice_start": "pit",
        "damage": 100,
        "fuel_rate": 100,
        "tyre_wear": 100,
        "tyre_blankets": false,
        "abs": "factory",
        "traction_control": "factory",
        "ideal_line": false,
    }))
}

/// What the user would change: the setup. The name and the date are not.
fn digest(snapshot: &Value) -> String {
    let setup = snapshot.get("setup").map(Value::to_string).unwrap_or_default();
    format!("{:x}", Sha256::digest(setup.as_bytes()))
}

/// Written by the connector and not saved again by the user since.
pub fn connector_may_edit(snapshot: &Value) -> bool {
    let proposed = snapshot.get("proposedBy").and_then(Value::as_str).is_some();
    let kept = snapshot.get("proposedDigest").and_then(Value::as_str);
    proposed && kept == Some(digest(snapshot).as_str())
}

fn write(ctx: &Context, client: &str, name: &str, input: &SessionInput) -> Result<Vec<GridWarning>, ToolError> {
    let mut warnings = Vec::new();
    let setup = setup(ctx, input, &mut warnings)?;
    let race: crate::launch::RaceSetup = serde_json::from_value(setup.clone()).map_err(ToolError::internal)?;
    let mut snapshot = json!({
        "name": name,
        "savedAt": chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        "opponentCount": setup["opponents"].as_array().map_or(0, Vec::len),
        "setup": setup,
        "season": "",
        "intent": "",
        "proposedBy": short(client),
    });
    snapshot["proposedDigest"] = json!(digest(&snapshot));
    crate::sessionpreset::save_in(ctx.sessions_dir, name, &race, &snapshot).map_err(ToolError::internal)?;
    Ok(warnings)
}

/// MCP§9: saves a new session beside the user's — a name whose file is
/// taken gets a number.
pub fn create_saved_session(ctx: &Context, client: &str, input: &SessionInput) -> Result<SessionWritten, ToolError> {
    let asked = short(&input.name);
    if asked.is_empty() {
        return Err(ToolError::new("NameMissing"));
    }
    let dir = ctx.sessions_dir;
    let mut name = asked.clone();
    let mut n = 2;
    while crate::sessionpreset::preset_path(dir, &name).exists() {
        name = format!("{asked} ({n})");
        n += 1;
    }
    let warnings = write(ctx, client, &name, input)?;
    Ok(SessionWritten { name, warnings })
}

/// MCP§9: replaces a session the connector created, under its name, as long
/// as the user has not saved it again since.
pub fn update_saved_session(
    ctx: &Context,
    client: &str,
    name: &str,
    input: &SessionInput,
) -> Result<SessionWritten, ToolError> {
    let preset = crate::sessionpreset::read_preset(&crate::sessionpreset::preset_path(ctx.sessions_dir, name))
        .ok_or_else(|| ToolError::about("SessionNotFound", name))?;
    let mine = crate::sessionpreset::pitbox_block(&preset).is_some_and(connector_may_edit);
    if !mine {
        return Err(ToolError::about("NotEditableByConnector", name));
    }
    let warnings = write(ctx, client, name, input)?;
    Ok(SessionWritten {
        name: name.to_string(),
        warnings,
    })
}

#[cfg(test)]
mod tests;
