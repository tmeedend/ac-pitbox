//! Façade of the classification proposals the AI connector files (MCP§9,
//! lot 5.2): the pending batches the Classification screen shows, and the
//! user's answers. The logic is `mcp::proposals`.
//!
//! Synchronous on purpose, like the other writes of the taxonomy: two answers
//! in a row run in the order they were given.

use std::collections::BTreeMap;

use serde::Serialize;

use super::prelude::*;
use crate::mcp::proposals::{self, apply, Batch};

/// What the banner shows: the batches, and the name of every mod a line
/// names (the stored line holds ids).
#[derive(Serialize)]
pub struct ProposalsView {
    batches: Vec<Batch>,
    names: BTreeMap<String, String>,
}

fn view(app: &AppHandle, db: &Db) -> Result<ProposalsView, String> {
    let dir = crate::rules::config_dir(app)?;
    let batches = proposals::load(&dir).batches;
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let mut names = BTreeMap::new();
    for line in batches.iter().flat_map(|b| &b.lines) {
        let proposals::LineKind::ModFix(f) = &line.kind else {
            continue;
        };
        if let Ok(Some(m)) = crate::overlay::get_mod(&conn, &f.mod_id) {
            names.insert(f.mod_id.clone(), m.display_name.unwrap_or_else(|| f.mod_id.clone()));
        }
    }
    Ok(ProposalsView { batches, names })
}

#[tauri::command]
pub fn get_classification_proposals(app: AppHandle, db: State<Db>) -> Result<ProposalsView, String> {
    view(&app, &db)
}

/// Accepts lines `ids` of a batch, all its pending ones when `ids` is null.
#[tauri::command]
pub fn accept_classification_proposal(
    app: AppHandle,
    db: State<Db>,
    batch: String,
    ids: Option<Vec<u32>>,
) -> Result<ProposalsView, String> {
    let dir = crate::rules::config_dir(&app)?;
    let cfg = crate::config::load(&app);
    {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        apply::accept(&dir, &conn, &cfg, &batch, ids.as_deref())?;
    }
    view(&app, &db)
}

#[tauri::command]
pub fn ignore_classification_proposal(
    app: AppHandle,
    db: State<Db>,
    batch: String,
    ids: Vec<u32>,
) -> Result<ProposalsView, String> {
    apply::ignore(&crate::rules::config_dir(&app)?, &batch, &ids)?;
    view(&app, &db)
}

/// Undoes what the batch changed and removes it.
#[tauri::command]
pub fn cancel_classification_proposal(app: AppHandle, db: State<Db>, batch: String) -> Result<ProposalsView, String> {
    let dir = crate::rules::config_dir(&app)?;
    let cfg = crate::config::load(&app);
    {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        apply::cancel(&dir, &conn, &cfg, &batch)?;
    }
    view(&app, &db)
}

/// Removes a batch from the screen; what it changed stays.
#[tauri::command]
pub fn close_classification_proposal(app: AppHandle, db: State<Db>, batch: String) -> Result<ProposalsView, String> {
    apply::close(&crate::rules::config_dir(&app)?, &batch)?;
    view(&app, &db)
}
