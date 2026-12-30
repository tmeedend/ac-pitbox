//! The `.pitbox` file (PITBOX§): open one, say what an export could carry,
//! export, import. Off the window: a file is read or written, mods included —
//! and the base is held only while it is read or written, never while a mod's
//! gigabytes are.

use std::path::Path;

use super::prelude::*;
use crate::inventory::RowKind;
use crate::overlay::ContentAbout;
use crate::share::land::{self, Context, Imported, Request};
use crate::share::mods::{Candidate, Carry};
use crate::share::pack::{self, ExportReport, Part};
use crate::share::{self, About, Kind, Opened, Original};
use crate::usermeta::EntityKind;
use tauri::Manager;

fn config_dir(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    app.path().app_config_dir().map_err(|e| e.to_string())
}

/// Runs `f` with the context of this machine, the base locked until it
/// returns.
fn with_context<T>(app: &AppHandle, f: impl FnOnce(&Context) -> Result<T, String>) -> Result<T, String> {
    let config_dir = config_dir(app)?;
    let cfg = crate::config::load(app);
    let catalog = crate::rules::default_rules();
    let db = app.state::<Db>();
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    f(&Context {
        conn: &conn,
        config_dir: &config_dir,
        cfg: &cfg,
        sessions_dir: &crate::sessionpreset::own_dir_in(&config_dir),
        catalog: &catalog,
    })
}

/// What a `.pitbox` holds, writing nothing: the library, or items with the
/// reason they would be refused.
#[tauri::command]
pub async fn share_open(app: AppHandle, path: String) -> Result<Opened, String> {
    off_window(app, move |_| share::open(Path::new(&path))).await
}

/// The mods an export of `request` needs, and whether each can travel
/// (PITBOX§5.9).
#[tauri::command]
pub async fn share_candidates(app: AppHandle, request: Request) -> Result<Vec<Candidate>, String> {
    off_window(app, move |app| {
        let located = with_context(app, |ctx| land::needs(ctx, &request))?;
        Ok(crate::share::mods::candidates(&located))
    })
    .await
}

#[tauri::command]
pub async fn share_export(app: AppHandle, request: Request, mods: Vec<String>, path: String) -> Result<(), String> {
    off_window(app, move |app| {
        let prepared = with_context(app, |ctx| land::prepare(ctx, &request, &mods))?;
        prepared.write(
            &crate::config::load(app),
            Path::new(&path),
            &app.package_info().version.to_string(),
        )
    })
    .await
}

/// Imports a `.pitbox` of items; the rules it merged are applied to the
/// library at once, as their own import does (REGLES§9). The mods the library
/// lacks are extracted after, the base let go.
#[tauri::command]
pub async fn share_import(app: AppHandle, path: String) -> Result<Imported, String> {
    off_window(app, move |app| {
        let mut pkg = share::read(Path::new(&path))?;
        let (mut imported, pending) = with_context(app, |ctx| {
            let (imported, pending) = land::import(ctx, &mut pkg)?;
            if imported.landed.iter().any(|l| l.kind == Kind::Rules) {
                let rules = crate::rules::load(app);
                let cfg = crate::config::load(app);
                crate::harmonize::harmonize_all(ctx.conn, &cfg, &rules).map_err(|e| e.to_string())?;
            }
            Ok((imported, pending))
        })?;
        land::extract_mods(&mut pkg, &pending, &config_dir(app)?, &mut imported)?;
        Ok(imported)
    })
    .await
}

/// What `id` says of itself since its import or its export (PITBOX§2.2).
#[tauri::command]
pub fn content_about(db: State<Db>, entity: EntityKind, id: String) -> Result<ContentAbout, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::overlay::content_about(&conn, entity, &id).map_err(|e| e.to_string())
}

/// A component an archive can hold, as the export dialog lists it.
#[derive(serde::Serialize)]
pub struct PartView {
    entity: EntityKind,
    id: String,
    kind: Kind,
    name: String,
    about: About,
    original: Option<Original>,
    /// Off in the library: proposed as an option (PITBOX§5.11).
    active: bool,
    carry: Carry,
    bytes: u64,
}

fn view(part: Part) -> PartView {
    let (carry, bytes) = part.check();
    PartView {
        entity: part.entity,
        id: part.id,
        kind: part.kind,
        name: part.name,
        about: part.about.about,
        original: part.about.original,
        active: part.active,
        carry,
        bytes,
    }
}

/// `id` first, then what attaches to it when it is a car or a track: its
/// layers, skins, sounds and "other" mods (PITBOX§7.1).
#[tauri::command]
pub async fn content_parts(app: AppHandle, entity: EntityKind, id: String) -> Result<Vec<PartView>, String> {
    off_window(app, move |app| {
        let cfg = crate::config::load(app);
        let db = app.state::<Db>();
        let mut wanted = vec![(entity, id.clone())];
        if entity == EntityKind::Mod {
            for row in crate::inventory::attached_to(&db, &cfg, &id)? {
                let of = match row.kind {
                    RowKind::Skin | RowKind::Sound | RowKind::TrackSkin => EntityKind::SubMod,
                    RowKind::Layer => EntityKind::Layer,
                    RowKind::Driver | RowKind::Other => EntityKind::Other,
                    // Only a notice, all of it in the resources: no file to lay.
                    RowKind::Document => continue,
                };
                if !row.showcase {
                    wanted.push((of, row.id));
                }
            }
        }
        let parts = {
            let conn = db.0.lock().map_err(|e| e.to_string())?;
            let mut parts = vec![pack::locate(&conn, &cfg, entity, &id)?];
            // What has no place in an archive is not proposed: a skin
            // delivered with its mod already travels inside it.
            parts.extend(
                wanted[1..]
                    .iter()
                    .filter_map(|(e, id)| pack::locate(&conn, &cfg, *e, id).ok()),
            );
            parts
        };
        Ok(parts.into_iter().map(view).collect())
    })
    .await
}

/// A component to export, with what the user says of it.
#[derive(serde::Deserialize)]
pub struct PartRequest {
    entity: EntityKind,
    id: String,
    about: About,
    optional: bool,
}

/// Writes `parts` into a `.zip`, the first at its place in the game
/// (PITBOX§7.1). What was said of each is kept, with the identifier it gets at
/// its first export: the next one recognises this one.
#[tauri::command]
pub async fn content_export(app: AppHandle, parts: Vec<PartRequest>, path: String) -> Result<ExportReport, String> {
    off_window(app, move |app| {
        let cfg = crate::config::load(app);
        let mut located = Vec::new();
        {
            let db = app.state::<Db>();
            let conn = db.0.lock().map_err(|e| e.to_string())?;
            for p in parts {
                let mut part = pack::locate(&conn, &cfg, p.entity, &p.id)?;
                part.identify(p.about);
                crate::overlay::set_content_about(&conn, p.entity, &p.id, &part.about).map_err(|e| e.to_string())?;
                located.push((part, p.optional));
            }
        }
        pack::write_archive(&cfg, &located, Path::new(&path))
    })
    .await
}
