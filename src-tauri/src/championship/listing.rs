//! The list of championships (CHAMP§14.1): each season read once, for its
//! card and for the banner of the one in progress.

use pitbox_championship::model::ChampionshipState;
use pitbox_championship::standings::standings;
use pitbox_championship::validate::{validate, Severity};
use rusqlite::Connection;
use serde::Serialize;

use super::library::AppLibrary;
use super::{classes, load, result_lines, season_ruleset};
use crate::config::AppConfig;
use crate::overlay;

/// A card of the championships list (CHAMP§14.1), with its progress and the
/// mark of its first blocked round.
#[derive(Debug, Clone, Serialize)]
pub struct ListItem {
    #[serde(flatten)]
    pub summary: overlay::ChampionshipSummary,
    pub rounds_run: usize,
    pub player_position: Option<u32>,
    pub player_points: f64,
    pub blocked: bool,
    /// Its ruleset's discipline: the picture of a season without its own.
    pub discipline: Option<String>,
}

pub fn list(conn: &Connection, cfg: &AppConfig) -> Result<Vec<ListItem>, String> {
    let lib = AppLibrary::new(conn, cfg);
    let mut out = Vec::new();
    for summary in overlay::list_championships(conn).map_err(|e| e.to_string())? {
        let champ = load(conn, &summary.id)?;
        let ruleset = season_ruleset(conn, &champ);
        let lines = result_lines(conn, &champ.id)?;
        let penalties = overlay::list_championship_penalties(conn, &champ.id).map_err(|e| e.to_string())?;
        let table = standings(
            &classes::with_deduced(conn, &champ, &ruleset),
            &lines,
            &penalties,
            &ruleset,
            champ.state == ChampionshipState::Finished,
        );
        let me = champ
            .player()
            .and_then(|p| table.drivers.iter().find(|d| d.entry_id == p.id));
        // Without the weather: the list reads no launch context; the season
        // screen shows those.
        let blocked = validate(&champ, &lib, &ruleset, &lines)
            .iter()
            .any(|i| i.severity == Severity::Blocking);
        out.push(ListItem {
            rounds_run: table.rounds_run,
            player_position: me.filter(|_| table.rounds_run > 0).map(|d| d.position),
            player_points: me.map_or(0.0, |d| d.points),
            blocked: blocked && champ.state != ChampionshipState::Finished,
            discipline: ruleset.discipline.clone(),
            summary,
        });
    }
    Ok(out)
}
