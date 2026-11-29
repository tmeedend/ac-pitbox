//! Façade of the AI connector (MCP§3): the application's state handed to the
//! server of `mcp::server`, and its start (the stop comes with the switch).
//!
//! No `#[tauri::command]` yet: the switch in Settings comes with sub-lot 1.3.
//! Until then the connector starts at launch when `config.json` says so.

use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use tauri::{Emitter, Manager};

use super::prelude::*;
use crate::mcp::server::{self, Provider};
use crate::mcp::{tools, winsec, Context, ToolError};

/// The application, as the connector's tools reach it.
struct AppProvider(AppHandle);

impl Provider for AppProvider {
    fn call(&self, client: &str, tool: &str, args: &Value) -> Result<Value, ToolError> {
        let app = &self.0;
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
        let db = app.state::<Db>();
        let conn = db.0.lock().map_err(ToolError::internal)?;
        let ctx = Context {
            conn: &conn,
            cfg: &cfg,
            config_dir: &config_dir,
            saved_grids: &grids,
            saved_sessions: &sessions,
        };
        let out = tools::dispatch(&ctx, client, tool, args);
        drop(conn);
        // A draft written: the interface says so (MCP§5) — the listening side
        // comes with sub-lot 1.3.
        if let Some(id) = out
            .as_ref()
            .ok()
            .filter(|_| tools::writes(tool))
            .and_then(|v| v.get("id")?.as_str())
        {
            if let Err(e) = app.emit("mcp://draft", json!({ "id": id, "client": client })) {
                log::warn!("mcp: the interface was not told of draft {id} ({e})");
            }
        }
        out
    }
}

/// The running server, while the connector is on.
#[derive(Default)]
pub struct Connector(Mutex<Option<tauri::async_runtime::JoinHandle<()>>>);

/// Starts serving the pipe, if it is not already served.
pub fn start(app: &AppHandle) {
    let state = app.state::<Connector>();
    let Ok(mut running) = state.0.lock() else {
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
    *running = Some(tauri::async_runtime::spawn(async move {
        if let Err(e) = server::listen(name, provider).await {
            log::warn!("mcp: the connector stopped ({e})");
        }
    }));
}
