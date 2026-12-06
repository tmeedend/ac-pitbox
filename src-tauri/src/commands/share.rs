//! The `.pitbox` file (PITBOX§): open one, say what an export could carry,
//! export, import. Off the window: a file is read or written, mods included —
//! and the base is held only while it is read or written, never while a mod's
//! gigabytes are.

use std::path::Path;

use super::prelude::*;
use crate::share::land::{self, Context, Imported, Request};
use crate::share::mods::Candidate;
use crate::share::{self, Kind, Opened};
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
        library: cfg.library_path.as_deref(),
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
        prepared.write(Path::new(&path), &app.package_info().version.to_string())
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
