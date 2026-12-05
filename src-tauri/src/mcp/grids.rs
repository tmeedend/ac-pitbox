//! Saved grids written by the AI connector (MCP§9, lot 3): a grid of
//! opponents created beside the user's, never over one, marked as proposed,
//! and rewritten by the connector only as long as the user has not touched
//! it — the rules of a championship draft (MCP§5).
//!
//! The file is `saved_grids.json`, whose schema is the frontend's
//! (`savedGrids.ts`, `opponent.ts`): an entry is written field by field in
//! that shape, plus `proposedBy` and `proposedDigest`, which the frontend
//! ignores except to show the mark. A grid the user saves again from the
//! session screen is rebuilt by the frontend without them: it is then his.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use super::closest::closest_mods;
use super::{short, Context, ToolError};
use crate::championship::library::AppLibrary;

/// MCP§9: a grid is a field of cars, not a database.
pub const MAX_OPPONENTS: usize = 100;

#[derive(Debug, Clone, Deserialize)]
pub struct GridInput {
    pub name: String,
    pub opponents: Vec<OpponentInput>,
    /// The strength band of the field (0–100).
    #[serde(default)]
    pub ai_level_min: Option<u32>,
    #[serde(default)]
    pub ai_level_max: Option<u32>,
    #[serde(default)]
    pub aggression: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OpponentInput {
    pub car_id: String,
    #[serde(default)]
    pub skin: Option<String>,
    /// Empty: the livery's driver (CHAMP§7.2).
    #[serde(default)]
    pub driver_name: Option<String>,
    #[serde(default)]
    pub nationality: Option<String>,
    #[serde(default)]
    pub ai_level: Option<u32>,
    #[serde(default)]
    pub aggression: Option<u32>,
    #[serde(default)]
    pub ballast: u32,
    #[serde(default)]
    pub restrictor: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct GridWarning {
    pub code: &'static str,
    pub subject: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct GridWritten {
    /// The name it is saved under: the one asked, suffixed when taken.
    pub name: String,
    /// A livery the car does not have is dropped: the game picks one.
    pub warnings: Vec<GridWarning>,
}

fn percent(v: Option<u32>, what: &str) -> Result<Option<u32>, ToolError> {
    match v {
        Some(n) if n > 100 => Err(ToolError::about("OutOfRange", what)),
        other => Ok(other),
    }
}

/// The opponents as `opponent.ts` writes them, checked against the library:
/// a car missing or in showcase refuses the grid, a missing livery is
/// dropped with a warning.
///
/// Shared with the saved sessions (`sessions.rs`), whose field is the same.
pub(super) fn opponents(
    ctx: &Context,
    list: &[OpponentInput],
    warnings: &mut Vec<GridWarning>,
) -> Result<Vec<Value>, ToolError> {
    if list.len() > MAX_OPPONENTS {
        return Err(ToolError::about("OpponentCount", MAX_OPPONENTS.to_string()));
    }
    let lib = AppLibrary::new(ctx.conn, ctx.cfg);
    list.iter()
        .map(|o| {
            let car = pitbox_championship::validate::Library::car(&lib, &o.car_id).ok_or_else(|| {
                ToolError::about("CarMissing", o.car_id.as_str()).closest(closest_mods(ctx.conn, &["Car"], &o.car_id))
            })?;
            if car.showcase {
                return Err(ToolError::about("CarInShowcase", o.car_id.as_str()));
            }
            let skin = o.skin.as_deref().filter(|s| !s.is_empty()).and_then(|s| {
                let found = car.skins.iter().any(|k| k.eq_ignore_ascii_case(s));
                if !found {
                    warnings.push(GridWarning {
                        code: "SkinMissing",
                        subject: format!("{}/{s}", o.car_id),
                    });
                }
                found.then(|| s.to_string())
            });
            if o.ballast > 100 || o.restrictor > 100 {
                return Err(ToolError::about("OutOfRange", o.car_id.as_str()));
            }
            Ok(json!({
                "car_id": o.car_id,
                "ai_level": percent(o.ai_level, "ai_level")?,
                "aggression": percent(o.aggression, "aggression")?,
                "car_skin": skin,
                "driver_name": o.driver_name.as_deref().map(short).filter(|n| !n.is_empty()),
                "nationality": o.nationality.as_deref().map(short).filter(|n| !n.is_empty()),
                "ballast": o.ballast,
                "restrictor": o.restrictor,
            }))
        })
        .collect()
}

/// What the user would change: the field and its band. The name and the
/// date of the save are not the grid.
fn digest(entry: &Value) -> String {
    let content = json!([
        entry.get("opponents"),
        entry.get("aiLevelMin"),
        entry.get("aiLevelMax"),
        entry.get("aggression")
    ]);
    format!("{:x}", Sha256::digest(content.to_string().as_bytes()))
}

/// The grid named `name` was written by the connector and not touched since.
pub fn connector_may_edit(entry: &Value) -> bool {
    let proposed = entry.get("proposedBy").and_then(Value::as_str).is_some();
    let kept = entry.get("proposedDigest").and_then(Value::as_str);
    proposed && kept == Some(digest(entry).as_str())
}

fn entry(ctx: &Context, client: &str, name: &str, input: &GridInput) -> Result<(Value, Vec<GridWarning>), ToolError> {
    let mut warnings = Vec::new();
    if input.opponents.is_empty() {
        return Err(ToolError::about("OpponentCount", MAX_OPPONENTS.to_string()));
    }
    let opponents = opponents(ctx, &input.opponents, &mut warnings)?;
    let min = percent(input.ai_level_min, "ai_level_min")?.unwrap_or(90);
    let max = percent(input.ai_level_max, "ai_level_max")?.unwrap_or(100).max(min);
    let mut e = json!({
        "name": name,
        "savedAt": chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        "opponents": opponents,
        "aiLevelMin": min,
        "aiLevelMax": max,
        "aggression": percent(input.aggression, "aggression")?.unwrap_or(0),
        "proposedBy": short(client),
    });
    e["proposedDigest"] = json!(digest(&e));
    Ok((e, warnings))
}

fn load(ctx: &Context) -> (std::path::PathBuf, Map<String, Value>) {
    let path = crate::saved_grids::file_in(ctx.config_dir);
    let all = crate::saved_grids::load_from(&path)
        .as_object()
        .cloned()
        .unwrap_or_default();
    (path, all)
}

/// MCP§9: saves a new grid beside the user's — a name already taken gets a
/// number, as the import of Content Manager's grids does.
pub fn create_saved_grid(ctx: &Context, client: &str, input: &GridInput) -> Result<GridWritten, ToolError> {
    let asked = short(&input.name);
    if asked.is_empty() {
        return Err(ToolError::new("NameMissing"));
    }
    let (path, mut all) = load(ctx);
    let mut name = asked.clone();
    let mut n = 2;
    while all.contains_key(&name) {
        name = format!("{asked} ({n})");
        n += 1;
    }
    let (e, warnings) = entry(ctx, client, &name, input)?;
    all.insert(name.clone(), e);
    crate::saved_grids::save_to(&path, &Value::Object(all)).map_err(ToolError::internal)?;
    Ok(GridWritten { name, warnings })
}

/// MCP§9: replaces a grid the connector created, under its name, as long as
/// the user has not touched it since.
pub fn update_saved_grid(ctx: &Context, client: &str, name: &str, input: &GridInput) -> Result<GridWritten, ToolError> {
    let (path, mut all) = load(ctx);
    let current = all.get(name).ok_or_else(|| ToolError::about("GridNotFound", name))?;
    if !connector_may_edit(current) {
        return Err(ToolError::about("NotEditableByConnector", name));
    }
    let (e, warnings) = entry(ctx, client, name, input)?;
    all.insert(name.to_string(), e);
    crate::saved_grids::save_to(&path, &Value::Object(all)).map_err(ToolError::internal)?;
    Ok(GridWritten {
        name: name.to_string(),
        warnings,
    })
}

/// The opponents of a saved grid, as championship entries take them
/// (MCP§9: a grid built once serves the season too).
pub fn grid_opponents(ctx: &Context, name: &str) -> Result<Vec<OpponentInput>, ToolError> {
    let grid = ctx
        .saved_grids
        .get(name)
        .ok_or_else(|| ToolError::about("GridNotFound", name))?;
    let list = grid
        .get("opponents")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let text = |o: &Value, k: &str| o.get(k).and_then(Value::as_str).map(str::to_string);
    let num = |o: &Value, k: &str| o.get(k).and_then(Value::as_u64).map(|n| n.min(100) as u32);
    Ok(list
        .iter()
        .filter_map(|o| {
            Some(OpponentInput {
                car_id: text(o, "car_id")?,
                skin: text(o, "car_skin"),
                driver_name: text(o, "driver_name"),
                nationality: text(o, "nationality"),
                ai_level: num(o, "ai_level"),
                aggression: num(o, "aggression"),
                ballast: num(o, "ballast").unwrap_or(0),
                restrictor: num(o, "restrictor").unwrap_or(0),
            })
        })
        .collect())
}

#[cfg(test)]
mod tests;
