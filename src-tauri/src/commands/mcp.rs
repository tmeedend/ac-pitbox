//! Façade of the AI connector (MCP§3): the application's state handed to the
//! server of `mcp::server`, its switch, and what the Settings tab shows —
//! the state, the clients seen, how to plug each client in.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde::Serialize;
use serde_json::{json, Value};
use tauri::{Emitter, Manager};

use super::prelude::*;
use crate::mcp::server::{self, CancellationToken, Provider};
use crate::mcp::{descriptions, setup, tools, winsec, Context, ToolError};

/// The running server and the clients seen since Pit Box started.
#[derive(Default)]
pub struct Connector {
    stop: Mutex<Option<Arc<CancellationToken>>>,
    /// Client name → time of its last call (RFC 3339).
    clients: Mutex<BTreeMap<String, String>>,
    /// Bridges seen since Pit Box started that are not the one it ships
    /// (MCP§3): Claude Desktop's copy, from a package made by an older Pit Box.
    stale_bridges: Mutex<std::collections::BTreeSet<PathBuf>>,
    /// The language the window says it is in; `None` until it has loaded.
    shown_language: Mutex<Option<String>>,
}

/// Whether two files hold the same bytes. A bridge is a few megabytes, read
/// once per connection.
fn same_bytes(a: &std::path::Path, b: &std::path::Path) -> std::io::Result<bool> {
    if std::fs::metadata(a)?.len() != std::fs::metadata(b)?.len() {
        return Ok(false);
    }
    Ok(std::fs::read(a)? == std::fs::read(b)?)
}

/// The application, as the connector's tools reach it.
struct AppProvider(AppHandle);

impl Provider for AppProvider {
    fn bridge_connected(&self, bridge: &std::path::Path) {
        let Ok((shipped, _)) = exes() else {
            return;
        };
        // No bridge shipped (a development build without it): nothing to
        // compare with.
        if !shipped.is_file() {
            return;
        }
        let stale = match same_bytes(bridge, &shipped) {
            Ok(same) => !same,
            Err(e) => {
                log::warn!("mcp: the bridge {} was not compared ({e})", bridge.display());
                return;
            }
        };
        if let Ok(mut seen) = self.0.state::<Connector>().stale_bridges.lock() {
            if stale {
                log::warn!("mcp: an older bridge connected ({})", bridge.display());
                seen.insert(bridge.to_path_buf());
            } else {
                seen.remove(bridge);
            }
        }
    }

    fn call(&self, client: &str, tool: &str, args: &Value) -> Result<Value, ToolError> {
        let app = &self.0;
        if let Ok(mut seen) = app.state::<Connector>().clients.lock() {
            seen.insert(client.to_string(), crate::championship::now());
        }
        let cfg = crate::config::load(app);
        let config_dir = super::weather::config_dir(app).map_err(ToolError::internal)?;
        let grids = crate::saved_grids::load(app);
        // Content Manager's presets are read only for the tool that lists
        // them: a folder walk every call would be a cost for nothing.
        let sessions = match tool {
            "list_saved_sessions" => crate::sessionpreset::list(app),
            _ => Vec::new(),
        };
        // The lock is held for the whole call, folder reads included
        // (liveries, layouts): CLAUDE.md asks for base first, files after,
        // lock released. Accepted here: calls are rare, run off the window
        // (`spawn_blocking`), and splitting every tool in two passes would
        // weigh more than the wait. To revisit if a call is ever felt.
        let sessions_dir =
            crate::sessionpreset::own_dir(app).ok_or_else(|| ToolError::about("Internal", "no preset folder"))?;
        let reported = app
            .state::<Connector>()
            .shown_language
            .lock()
            .ok()
            .and_then(|l| l.clone());
        let db = app.state::<Db>();
        let conn = db.0.lock().map_err(ToolError::internal)?;
        let ctx = Context {
            conn: &conn,
            cfg: &cfg,
            config_dir: &config_dir,
            saved_grids: &grids,
            saved_sessions: &sessions,
            sessions_dir: &sessions_dir,
            shown_language: descriptions::shown_language(reported.as_deref(), cfg.prefs.language.as_deref()),
        };
        let out = tools::dispatch(&ctx, client, tool, args);
        drop(conn);
        // A grid, a session, a weather plan or a classification batch written (its
        // id stands for a name): the notification
        // stack says so too (MCP§9). A plan refused has no name: nothing said.
        let what = match tool {
            "create_saved_grid" | "update_saved_grid" => Some("grid"),
            "create_saved_session" | "update_saved_session" => Some("session"),
            "create_weather_plan" | "update_weather_plan" => Some("plan"),
            "propose_classification" | "update_classification_proposal" => Some("classification"),
            _ => None,
        };
        if let (Some(what), Some(name)) = (
            what,
            out.as_ref()
                .ok()
                .and_then(|v| v.get("name").or_else(|| v.get("id"))?.as_str()),
        ) {
            if let Err(e) = app.emit("mcp://saved", json!({ "what": what, "name": name, "client": client })) {
                log::warn!("mcp: the interface was not told of {what} {name} ({e})");
            }
        }
        // Descriptions translated: the library on screen reads them again.
        let translated = out
            .as_ref()
            .ok()
            .filter(|_| tool == "save_description_translations")
            .and_then(|v| v.get("translated")?.as_u64())
            .unwrap_or(0);
        if translated > 0 {
            if let Err(e) = app.emit("mcp://translated", json!({ "count": translated })) {
                log::warn!("mcp: the interface was not told of {translated} translations ({e})");
            }
        }
        // A draft written: the notification stack says so (MCP§5).
        if let Some(id) = out
            .as_ref()
            .ok()
            // A weather plan carries an id too: only a draft is a draft.
            .filter(|_| matches!(tool, "create_championship_draft" | "update_championship_draft"))
            .and_then(|v| v.get("id")?.as_str())
        {
            if let Err(e) = app.emit("mcp://draft", json!({ "id": id, "client": client })) {
                log::warn!("mcp: the interface was not told of draft {id} ({e})");
            }
        }
        out
    }
}

/// Starts serving the pipe, if it is not already served.
pub fn start(app: &AppHandle) {
    let state = app.state::<Connector>();
    let Ok(mut running) = state.stop.lock() else {
        log::warn!("mcp: connector state poisoned, not started");
        return;
    };
    if running.is_some() {
        return;
    }
    let name = match winsec::pipe_name() {
        Ok(n) => n,
        Err(e) => {
            log::warn!("mcp: no pipe name, connector not started ({e})");
            return;
        }
    };
    let provider: Arc<dyn Provider> = Arc::new(AppProvider(app.clone()));
    let stop = Arc::new(CancellationToken::new());
    *running = Some(stop.clone());
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut tries = 0;
        let ended = loop {
            match server::listen(name.clone(), provider.clone(), (*stop).clone()).await {
                // Switched off and on again quickly: the pipe of the previous
                // run may not be gone yet, and the first instance is refused
                // while it lives. A few short retries cover it.
                Err(e) if tries < RETRIES && !stop.is_cancelled() => {
                    tries += 1;
                    log::warn!("mcp: the pipe could not be created, retrying ({e})");
                    tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                }
                other => break other,
            }
        };
        if let Err(e) = ended {
            log::warn!("mcp: the connector stopped ({e})");
            // Not serving any more: the state must not say it is on.
            if let Ok(mut running) = app.state::<Connector>().stop.lock() {
                if running.as_ref().is_some_and(|r| Arc::ptr_eq(r, &stop)) {
                    *running = None;
                }
            }
        }
    });
}

/// How many times a pipe refused at start is created again (200 ms apart).
const RETRIES: u32 = 5;

/// Stops serving: the pipe disappears, and the sessions in progress end with
/// it (MCP§3).
pub fn stop(app: &AppHandle) {
    if let Some(stop) = app.state::<Connector>().stop.lock().ok().and_then(|mut r| r.take()) {
        stop.cancel();
    }
}

/// The switch (MCP§3): written to `config.json` and applied at once — a
/// box ticked in Settings that waited for "Save" read as a connector that
/// does not work (reported on first use, 2026-11-29).
#[tauri::command]
pub fn mcp_set_enabled(app: AppHandle, enabled: bool) -> Result<(), String> {
    let mut cfg = crate::config::load(&app);
    cfg.prefs.mcp_connector = enabled;
    crate::config::save(&app, &cfg)?;
    if enabled {
        start(&app);
    } else {
        stop(&app);
    }
    Ok(())
}

/// The window says which language it is in, at start and at each change: when
/// Pit Box follows Windows, only the webview knows (MCP§9, lot 7).
#[tauri::command]
pub fn mcp_report_language(app: AppHandle, lang: String) -> Result<(), String> {
    *app.state::<Connector>()
        .shown_language
        .lock()
        .map_err(|e| e.to_string())? = Some(lang);
    Ok(())
}

/// How many mods show a translated description.
#[tauri::command]
pub fn count_description_translations(db: State<Db>) -> Result<usize, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::overlay::count_translated_mods(&conn).map_err(|e| e.to_string())
}

/// Deletes every translation: the mods' own texts come back (§5bis.3).
#[tauri::command]
pub fn clear_description_translations(db: State<Db>) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::overlay::clear_description_translations(&conn)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// The bridge and the Pit Box it is to trust: both beside the running app.
fn exes() -> Result<(PathBuf, PathBuf), String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok((me.with_file_name(setup::BRIDGE_EXE), me))
}

#[derive(Debug, Clone, Serialize)]
pub struct ClientSeen {
    pub name: String,
    pub last_call: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct McpStatus {
    /// The switch, as `config.json` holds it.
    pub enabled: bool,
    /// Serving the pipe. Switched on but not running: it could not start.
    pub running: bool,
    /// Since Pit Box started, the most recent first.
    pub clients: Vec<ClientSeen>,
    /// `false` when the bridge is not beside Pit Box: no client can connect.
    pub bridge_found: bool,
    /// Bridges seen that are not the one Pit Box ships (MCP§3).
    pub stale_bridges: Vec<String>,
    pub chatgpt_toml: String,
    pub gemini_json: String,
}

#[tauri::command]
pub fn mcp_status(app: AppHandle) -> Result<McpStatus, String> {
    let state = app.state::<Connector>();
    let running = state.stop.lock().map(|s| s.is_some()).unwrap_or(false);
    let mut clients: Vec<ClientSeen> = state
        .clients
        .lock()
        .map(|c| {
            c.iter()
                .map(|(name, last)| ClientSeen {
                    name: name.clone(),
                    last_call: last.clone(),
                })
                .collect()
        })
        .unwrap_or_default();
    clients.sort_by(|a, b| b.last_call.cmp(&a.last_call));
    let stale_bridges = state
        .stale_bridges
        .lock()
        .map(|s| s.iter().map(|p| p.display().to_string()).collect())
        .unwrap_or_default();
    let (bridge, pitbox) = exes()?;
    Ok(McpStatus {
        enabled: crate::config::load(&app).prefs.mcp_connector,
        running,
        clients,
        bridge_found: bridge.is_file(),
        stale_bridges,
        chatgpt_toml: setup::chatgpt_toml(&bridge, &pitbox),
        gemini_json: setup::gemini_json(&bridge, &pitbox),
    })
}

/// Writes the `.mcpb` package and shows it in the Explorer, for the user to
/// drag into Claude Desktop (MCP§3). Not opened: the Microsoft Store version
/// of Claude Desktop registers no `.mcpb` association, and Windows then asks
/// which program to use — with Claude's executable out of reach in a
/// protected folder (seen on the user's machine, 2026-11-29).
#[tauri::command]
pub fn mcp_install_claude(app: AppHandle) -> Result<(), String> {
    let (bridge, pitbox) = exes()?;
    if !bridge.is_file() {
        return Err(crate::errors::MCP_BRIDGE_MISSING.into());
    }
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?.join("mcp");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let dest = dir.join("pitbox.mcpb");
    setup::write_mcpb(&dest, &bridge, &pitbox, env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?;
    app.opener().reveal_item_in_dir(&dest).map_err(|e| e.to_string())
}
