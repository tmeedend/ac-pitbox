//! Lists of links (§4.8): reading a `.txt`, downloading one of its addresses,
//! and the watch of the Downloads folder while the browser fetches the rest.

use std::sync::Mutex;

use super::prelude::*;
use crate::downloads_watch::{Arrived, Watch};
use crate::linklist::Link;
use tauri::Manager;

/// The watch of the Downloads folder, when one is on (§4.8).
#[derive(Default)]
pub struct DownloadsWatch(pub Mutex<Option<Watch>>);

/// Reads a list: its addresses with their states, and what the library
/// already imported. The file first, then the base: a list is never more
/// than a megabyte, but the disk it sits on may be slow.
#[tauri::command]
pub async fn read_link_list(app: AppHandle, path: String) -> Result<Vec<Link>, String> {
    off_window(app, move |app| {
        let raw = crate::linklist::read_file(std::path::Path::new(&path))?;
        let known = {
            let db = app.state::<Db>();
            let conn = db.0.lock().map_err(|e| e.to_string())?;
            crate::linklist::known_archives(&conn).map_err(|e| e.to_string())?
        };
        Ok(crate::linklist::analyse(raw, &known))
    })
    .await
}

/// Downloads one address of a list to the temp folder, with the progress and
/// the cancel of a mod update; the import that follows is the ordinary one,
/// and the archive is discarded by `discard_mod_update_download` after it.
#[tauri::command]
pub async fn download_link(app: AppHandle, url: String, id: String) -> Result<crate::cup::DownloadOutcome, String> {
    tauri::async_runtime::spawn_blocking(move || {
        super::updates::download_reporting(&app, &id, |on_progress| {
            crate::linklist::download(&url, &id, &std::env::temp_dir(), on_progress)
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Starts watching the Downloads folder — or keeps the watch already on.
/// Returns the folder watched.
#[tauri::command]
pub async fn watch_downloads_start(app: AppHandle) -> Result<String, String> {
    off_window(app, |app| {
        let watch = app.state::<DownloadsWatch>();
        let mut watch = watch.0.lock().map_err(|e| e.to_string())?;
        if watch.is_none() {
            let dir = crate::downloads_watch::downloads_dir().ok_or(crate::errors::DOWNLOADS_FOLDER_NOT_FOUND)?;
            *watch = Some(Watch::start(dir));
        }
        Ok(watch
            .as_ref()
            .map(|w| w.dir().to_string_lossy().into_owned())
            .unwrap_or_default())
    })
    .await
}

/// One look at the Downloads folder: the archives that arrived since the
/// last one. Empty when no watch is on.
#[tauri::command]
pub async fn watch_downloads_poll(app: AppHandle) -> Result<Vec<Arrived>, String> {
    off_window(app, |app| {
        let watch = app.state::<DownloadsWatch>();
        let mut watch = watch.0.lock().map_err(|e| e.to_string())?;
        Ok(watch.as_mut().map(Watch::poll).unwrap_or_default())
    })
    .await
}

#[tauri::command]
pub fn watch_downloads_stop(watch: State<DownloadsWatch>) -> Result<(), String> {
    *watch.0.lock().map_err(|e| e.to_string())? = None;
    Ok(())
}
