//! The `.pitbox` file of items (PITBOX§): open one, export a championship or
//! a ruleset into one, import one. Off the window: a file is read or written.

use std::path::Path;

use super::prelude::*;
use crate::championship::share::{self, Landed};
use crate::share::{self as container, Opened};
use tauri::Manager;

fn config_dir(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    app.path().app_config_dir().map_err(|e| e.to_string())
}

/// What a `.pitbox` holds, writing nothing: the library archive, or items
/// with the reason they would be refused.
#[tauri::command]
pub async fn share_open(app: AppHandle, path: String) -> Result<Opened, String> {
    off_window(app, move |_| container::open(Path::new(&path))).await
}

#[tauri::command]
pub async fn share_export_championship(
    app: AppHandle,
    id: String,
    with_results: bool,
    path: String,
) -> Result<(), String> {
    off_window(app, move |app| {
        let dir = config_dir(app)?;
        let items = {
            let db = app.state::<Db>();
            let conn = db.0.lock().map_err(|e| e.to_string())?;
            share::export_championship(&conn, &dir, &id, with_results)?
        };
        container::write(Path::new(&path), &app.package_info().version.to_string(), items)
    })
    .await
}

#[tauri::command]
pub async fn share_export_ruleset(app: AppHandle, id: String, path: String) -> Result<(), String> {
    off_window(app, move |app| {
        let items = {
            let db = app.state::<Db>();
            let conn = db.0.lock().map_err(|e| e.to_string())?;
            share::export_ruleset(&conn, &id)?
        };
        container::write(Path::new(&path), &app.package_info().version.to_string(), items)
    })
    .await
}

#[tauri::command]
pub async fn share_import(app: AppHandle, path: String) -> Result<Vec<Landed>, String> {
    off_window(app, move |app| {
        let dir = config_dir(app)?;
        let mut pkg = container::read(Path::new(&path))?;
        let db = app.state::<Db>();
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        share::import(&conn, &dir, &mut pkg)
    })
    .await
}
