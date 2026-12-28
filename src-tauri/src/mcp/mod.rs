//! The AI connector (docs/SPEC-mcp.md, MCP§): what an assistant reads of the
//! library, and the championship drafts it may write.
//!
//! This module is the connector's **business half**: plain functions over the
//! base and the library, tested here. The protocol (MCP over a named pipe,
//! MCP§3) is a façade on top, and it adds nothing of its own — every refusal
//! the spec promises lives in these functions, not in the client's goodwill
//! (MCP§7).
//!
//! - `catalog`: the faceted reads (MCP§4).
//! - `classification`, `explain`: how the library is classified, read (MCP§9, lot 5).
//! - `descriptions`: translate the mods' descriptions (MCP§9, lot 7).
//! - `drafts`: validate, create and rewrite a draft (MCP§5).
//! - `grids`: create and rewrite a saved grid (MCP§9, lot 3).
//! - `sessions`: create and rewrite a saved session (MCP§9, lot 3).
//! - `plans`: create and rewrite a weather plan (MCP§9, lot 4).
//! - `prompts`: the request templates an assistant's application lists (MCP§5).
//! - `proposals`: the batches of classification corrections the connector files and the user answers (MCP§9, lot 5.2).
//! - `tools`: the tools as an assistant sees them, and the dispatch.
//! - `server`: the MCP server on the named pipe (MCP§3).
//! - `setup`: how each AI client is plugged in (MCP§2).
//! - `winsec`: the pipe's name and access list, shared with the bridge.
//!
//! What leaves the machine is decided here too (MCP§6): no path, no player
//! name, no user note, and no author's free text but the descriptions
//! `descriptions` hands out to be translated. Every output type is built field
//! by field for that reason, never by serialising an internal struct whole.

pub mod catalog;
pub mod classification;
pub mod closest;
pub mod defaulted;
pub mod descriptions;
pub mod drafts;
pub mod explain;
pub mod grids;
pub mod plans;
pub mod prompts;
pub mod proposals;
pub mod server;
pub mod sessions;
pub mod setup;
pub mod tools;
pub mod winsec;

use std::path::Path;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::config::AppConfig;
use crate::sessionpreset::SessionPresetEntry;

/// Everything a tool reads. The façade gathers what only the application
/// handle reaches (saved grids, Content Manager's presets) and hands it in, so
/// the tools stay free of Tauri.
pub struct Context<'a> {
    pub conn: &'a Connection,
    pub cfg: &'a AppConfig,
    /// `app_config_dir`: the weather plans live there.
    pub config_dir: &'a Path,
    /// `saved_grids.json` as read — its schema is the frontend's
    /// (`savedGrids.ts`), read here field by field.
    pub saved_grids: &'a serde_json::Value,
    pub saved_sessions: &'a [SessionPresetEntry],
    /// Pit Box's own folder of saved sessions (`sessionpreset::own_dir`):
    /// where the connector writes one (MCP§9). Passed in, so that a test
    /// never writes into the user's Content Manager folder.
    pub sessions_dir: &'a Path,
    /// The language the window is in (`descriptions::shown_language`).
    pub shown_language: &'static str,
}

/// A refusal the assistant can act on: a code and what it is about, never a
/// sentence (MCP§1). The assistant reads `code` and corrects its proposal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToolError {
    pub code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// For an id the library does not have: the ones it most likely meant
    /// (`closest.rs`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub closest: Vec<String>,
}

impl ToolError {
    pub fn new(code: &'static str) -> Self {
        Self {
            code,
            subject: None,
            closest: Vec::new(),
        }
    }

    pub fn about(code: &'static str, subject: impl Into<String>) -> Self {
        Self {
            subject: Some(subject.into()),
            ..Self::new(code)
        }
    }

    /// The same refusal, with the ids nearest to its subject.
    pub fn closest(mut self, ids: Vec<String>) -> Self {
        self.closest = ids;
        self
    }

    /// The base or a file failed: a diagnostic, kept raw (CLAUDE.md, errors).
    pub fn internal(e: impl std::fmt::Display) -> Self {
        Self::about("Internal", e.to_string())
    }
}

/// The page of a listing. A library of a thousand cars does not fit in a
/// model's context, and the assistant only needs what answers the request
/// (MCP§4).
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(default)]
pub struct PageRequest {
    pub offset: usize,
    /// `0` is the default size.
    pub limit: usize,
}

pub const DEFAULT_PAGE: usize = 50;
pub const MAX_PAGE: usize = 200;

#[derive(Debug, Clone, Serialize)]
pub struct Page<T> {
    pub total: usize,
    pub offset: usize,
    pub items: Vec<T>,
}

impl PageRequest {
    pub fn cut<T>(self, all: Vec<T>) -> Page<T> {
        let limit = match self.limit {
            0 => DEFAULT_PAGE,
            n => n.min(MAX_PAGE),
        };
        let total = all.len();
        let items = all.into_iter().skip(self.offset).take(limit).collect();
        Page {
            total,
            offset: self.offset,
            items,
        }
    }
}

/// The longest text a field carries out (MCP§7): names and liveries are
/// written by strangers, and a name long enough to hold an instruction is cut.
pub const MAX_TEXT: usize = 80;

/// `s` cut to [`MAX_TEXT`] characters.
pub fn short(s: &str) -> String {
    let s = s.trim();
    match s.char_indices().nth(MAX_TEXT) {
        Some((at, _)) => format!("{}…", &s[..at]),
        None => s.to_string(),
    }
}

pub fn short_opt(s: Option<&str>) -> Option<String> {
    s.map(short).filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// MCP§4: a page is cut to its limit, the default when none is asked, and
    /// never beyond the maximum — the total still says how many there are.
    #[test]
    fn a_page_is_cut_to_its_limit() {
        let all: Vec<u32> = (0..500).collect();
        let p = PageRequest::default().cut(all.clone());
        assert_eq!((p.total, p.items.len()), (500, DEFAULT_PAGE), "default size");
        let p = PageRequest { offset: 490, limit: 50 }.cut(all.clone());
        assert_eq!(p.items, (490..500).collect::<Vec<_>>(), "the last page is short");
        let p = PageRequest {
            offset: 0,
            limit: 10_000,
        }
        .cut(all);
        assert_eq!(p.items.len(), MAX_PAGE, "never beyond the maximum");
    }

    /// MCP§7: a text from a stranger is cut, on a character boundary.
    #[test]
    fn a_long_text_is_cut_on_a_character() {
        let long = "é".repeat(200);
        let cut = short(&long);
        assert_eq!(cut.chars().count(), MAX_TEXT + 1, "the limit, plus the ellipsis");
        assert_eq!(short("  Lanzo  "), "Lanzo", "trimmed");
    }
}
