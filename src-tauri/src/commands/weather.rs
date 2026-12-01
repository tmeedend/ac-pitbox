//! Weather plans (docs/SPEC-meteo.md): the library of plans, and what a plan
//! is validated against on a track. The simple weather of the session screen
//! keeps its commands in `session.rs`.

use std::path::PathBuf;

use pitbox_weather::plan::WeatherPlan;
use pitbox_weather::validate::WeatherContext;
use tauri::Manager;

use super::prelude::*;

/// Where `weather_plans.json` lives.
pub(super) fn config_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_config_dir().map_err(|e| e.to_string())
}

/// What a weather plan is validated against on this track (METEO§10): CSP
/// build, installed controllers, RainFX. Off the window thread: it lists a
/// folder and reads a few files.
#[tauri::command]
pub async fn weather_context(app: AppHandle, track_id: String) -> Result<WeatherContext, String> {
    off_window(app, move |app| {
        let ac = crate::config::load(app)
            .ac_install_path
            .ok_or(crate::errors::AC_NOT_CONFIGURED)?;
        Ok(crate::weather::context::collect_weather_context(&ac, &track_id))
    })
    .await
}

/// The real weather at the track right now, from Open-Meteo (METEO§9.1), for
/// the Live mode: an error key without a known position, `None` without an
/// answer. Off the window thread: it asks a web service.
#[tauri::command]
pub async fn weather_now(
    app: AppHandle,
    track_id: String,
    layout: Option<String>,
) -> Result<Option<crate::weather::now::WeatherNow>, String> {
    off_window(app, move |app| {
        let ac = crate::config::load(app)
            .ac_install_path
            .ok_or(crate::errors::AC_NOT_CONFIGURED)?;
        crate::weather::now::weather_now(&ac, &track_id, layout.as_deref()).map_err(String::from)
    })
    .await
}

/// The town and country a track names, shown under a reading of a past day
/// (METEO§14) — a reading now carries its own (`weather_now`). Off the window
/// thread: it reads the track's files.
#[tauri::command]
pub async fn weather_track_place(
    app: AppHandle,
    track_id: String,
    layout: Option<String>,
) -> Result<Option<String>, String> {
    off_window(app, move |app| {
        let ac = crate::config::load(app)
            .ac_install_path
            .ok_or(crate::errors::AC_NOT_CONFIGURED)?;
        Ok(crate::weather::now::track_place(&ac, &track_id, layout.as_deref()))
    })
    .await
}

/// The weather a track really had on a past day (METEO§14), for a free
/// session's Live mode — the same reading as a championship round's
/// (`championship_real_weather`). Off the window thread: it asks a web
/// service.
#[tauri::command]
pub async fn weather_past_day(
    app: AppHandle,
    track_id: String,
    layout: Option<String>,
    date: String,
) -> Result<pitbox_weather::archive::WeatherArchive, String> {
    off_window(app, move |app| {
        let ac = crate::config::load(app)
            .ac_install_path
            .ok_or(crate::errors::AC_NOT_CONFIGURED)?;
        let today = chrono::Utc::now().date_naive();
        crate::weather::archive::read(&ac, &track_id, layout.as_deref(), &date, today)
    })
    .await
}

/// The plans of the library (METEO§4).
#[tauri::command]
pub fn list_weather_plans(app: AppHandle) -> Result<Vec<WeatherPlan>, String> {
    Ok(crate::weather::plans::list(&config_dir(&app)?))
}

/// The plans of Pure, read in place and never written (METEO§4.1). Off the
/// window thread: it lists folders and reads every plan file.
#[tauri::command]
pub async fn list_pure_plans(app: AppHandle) -> Result<Vec<crate::weather::pure::PurePlanSummary>, String> {
    off_window(app, |app| {
        let ac = crate::config::load(app)
            .ac_install_path
            .ok_or(crate::errors::AC_NOT_CONFIGURED)?;
        Ok(crate::weather::pure::list(&ac))
    })
    .await
}

/// Creates (empty id) or replaces a plan; returns it as stored, id included.
#[tauri::command]
pub fn save_weather_plan(app: AppHandle, plan: WeatherPlan) -> Result<WeatherPlan, String> {
    crate::weather::plans::save(&config_dir(&app)?, plan)
}

/// The sessions band and the issues of the setup's plan, for the session
/// screen (METEO§2.2, §10). Off the window thread: it reads the install and the
/// lap history.
#[tauri::command]
pub async fn weather_preview(
    app: AppHandle,
    setup: crate::launch::RaceSetup,
) -> Result<crate::weather::plans::WeatherPreview, String> {
    off_window(app, move |app| {
        let cfg = crate::config::load(app);
        let ac = cfg.ac_install_path.ok_or(crate::errors::AC_NOT_CONFIGURED)?;
        let dir = config_dir(app)?;
        let db = app.state::<Db>();
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        Ok(crate::weather::plans::preview(&conn, &ac, &dir, &setup))
    })
    .await
}

#[tauri::command]
pub fn delete_weather_plan(app: AppHandle, id: String) -> Result<(), String> {
    crate::weather::plans::delete(&config_dir(&app)?, &id)
}
