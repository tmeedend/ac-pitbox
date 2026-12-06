//! Each item to and from its domain: what an export request puts in a file
//! (PITBOX§7), and where each item of a file lands (PITBOX§6), every body
//! read and checked before anything is written.

use std::path::Path;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{mods, Kind, Landed, Outgoing, Package};

/// Where the items come from and land.
pub struct Context<'a> {
    pub conn: &'a Connection,
    pub config_dir: &'a Path,
    pub library: Option<&'a Path>,
    /// Our folder of saved sessions, beside Content Manager's presets.
    pub sessions_dir: &'a Path,
    pub catalog: &'a crate::rules::Rules,
}

/// What the user asked to export, from the screen where it lives.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Request {
    Championship {
        id: String,
        with_results: bool,
    },
    Ruleset {
        id: String,
    },
    WeatherPlan {
        id: String,
    },
    Grid {
        name: String,
    },
    /// One of our session presets, by its path.
    Session {
        path: String,
    },
    Profile {
        id: String,
    },
    ThumbPreset {
        id: String,
    },
}

/// The items of `req`, without the mods.
fn items_of(ctx: &Context, req: &Request) -> Result<Vec<Outgoing>, String> {
    let dir = ctx.config_dir;
    Ok(match req {
        Request::Championship { id, with_results } => {
            crate::championship::share::export_championship(ctx.conn, dir, id, *with_results)?
        }
        Request::Ruleset { id } => crate::championship::share::export_ruleset(ctx.conn, id)?,
        Request::WeatherPlan { id } => crate::championship::share::export_weather_plan(dir, id)?,
        Request::Grid { name } => vec![crate::saved_grids::export_item(dir, name)?],
        Request::Session { path } => vec![crate::sessionpreset::export_item(Path::new(path))?],
        Request::Profile { id } => vec![crate::profiles::export_item(ctx.conn, id)?],
        Request::ThumbPreset { id } => vec![crate::thumb_presets::export_item(dir, id)?],
    })
}

/// The mods the items of `req` need: what the export dialog offers to carry
/// (PITBOX§5.9), each with whether it can.
pub fn candidates(ctx: &Context, req: &Request) -> Result<Vec<mods::Candidate>, String> {
    let mut ids: Vec<String> = Vec::new();
    for o in items_of(ctx, req)? {
        let r = &o.item.requires;
        ids.extend(
            r.cars
                .iter()
                .map(|c| c.id.clone())
                .chain(r.tracks.iter().map(|t| t.id.clone())),
        );
    }
    let mut seen = std::collections::HashSet::new();
    ids.retain(|id| seen.insert(id.clone()));
    mods::candidates(ctx.conn, ctx.library, &ids)
}

/// Writes `req` and the mods `carried` into a new `.pitbox` at `path`.
pub fn export(ctx: &Context, req: &Request, carried: &[String], path: &Path, app_version: &str) -> Result<(), String> {
    let mut items = items_of(ctx, req)?;
    items.extend(mods::export_items(ctx.conn, ctx.library, carried)?);
    super::write(path, app_version, items)
}

/// What an import did, and what is left to the frontend.
#[derive(Debug, Serialize)]
pub struct Imported {
    pub landed: Vec<Landed>,
    /// The mods to import from their waiting folder (PITBOX§5.9).
    pub mod_folders: Vec<String>,
    /// The thumbnail presets to add to the user's (PITBOX§5.8).
    pub thumb_presets: Vec<Value>,
}

/// Brings in every item of `pkg`. A library or an unknown kind has no
/// business here: `open` sends the first to its own dialog, `read` refuses
/// the second.
pub fn import(ctx: &Context, pkg: &mut Package) -> Result<Imported, String> {
    let items = pkg.manifest.items.clone();
    let of =
        |kinds: &[Kind]| -> Vec<super::Item> { items.iter().filter(|i| kinds.contains(&i.kind)).cloned().collect() };
    if !of(&[Kind::Library, Kind::Unknown]).is_empty() {
        return Err(crate::errors::SHARE_NOT_A_PITBOX.into());
    }
    let mut grids = Vec::new();
    for i in of(&[Kind::Grid]) {
        grids.push(pkg.body::<Value>(&i)?);
    }
    let mut sessions = Vec::new();
    for i in of(&[Kind::Session]) {
        sessions.push(pkg.body::<crate::sessionpreset::SessionItem>(&i)?);
    }
    let mut profiles = Vec::new();
    for i in of(&[Kind::Profile]) {
        profiles.push((i.id.clone(), i.name.clone(), pkg.body(&i)?));
    }
    let mut thumbs = Vec::new();
    for i in of(&[Kind::ThumbPreset]) {
        thumbs.push(pkg.body::<Value>(&i)?);
    }
    let mut rules = Vec::new();
    for i in of(&[Kind::Rules]) {
        rules.push(pkg.body::<crate::rules_share::RulesExport>(&i)?);
    }

    // The mods first: extracted aside, they change nothing here yet.
    let waiting = ctx.config_dir.join(mods::WAITING_DIR);
    let (mut landed, folders) = mods::land(ctx.conn, pkg, &of(&[Kind::Car, Kind::Track]), &waiting)?;
    landed.extend(crate::championship::share::import(ctx.conn, ctx.config_dir, pkg)?);
    for r in rules {
        crate::rules_share::merge(ctx.config_dir, ctx.catalog, r)?;
        landed.push(Landed {
            kind: Kind::Rules,
            id: crate::rules_share::ITEM_ID.into(),
            name: String::new(),
            outcome: super::Outcome::Merged,
        });
    }
    landed.extend(crate::saved_grids::land(ctx.config_dir, grids)?);
    landed.extend(crate::sessionpreset::land(ctx.sessions_dir, sessions)?);
    landed.extend(crate::profiles::land(ctx.conn, profiles)?);
    let (thumb_landed, thumb_presets) = crate::thumb_presets::land(ctx.config_dir, thumbs);
    landed.extend(thumb_landed);
    Ok(Imported {
        landed,
        mod_folders: folders.iter().map(|f| f.to_string_lossy().into_owned()).collect(),
        thumb_presets,
    })
}
