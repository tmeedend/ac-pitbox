//! Championships (docs/SPEC-championnats.md, CHAMP§).
//!
//! The pure part — the model, standings, grids, validation, the `.champ`
//! reader — is the `pitbox-championship` crate. This module is what touches
//! the application: the base (`overlay::championships`), the library and the
//! mods' folders, the launch and the result the game writes back.
//!
//! - `library`: the library as validation and import see it.
//! - `launch`: one launch of a round as a Quick Drive setup.
//! - `results`: what the game wrote, as result lines of the round.
//! - `season_view`: what the season screen shows, its issues included (CHAMP§14.2).
//! - `returning`: what the result screen adds for a launch (CHAMP§14.4).
//! - `brief`: a round in a few words, for the banners (CHAMP§14.1).
//! - `listing`: the list of championships (CHAMP§14.1).
//! - `names`: the one name of each driver (CHAMP§9.3).
//! - `import`: a Content Manager `.champ` read into a draft.
//! - `generator`: an entry list drawn from the library (CHAMP§7.1).
//! - `transfer`: the Championships part of a `.pitbox` archive (CHAMP§12).
//! - `share`: a championship and a ruleset as items of a `.pitbox` (PITBOX§5).
//! - `sources`: where to find what a season lacks, as proposed (MCP§8).
//! - `referee`: the Pit Box app in the game, and its journal (DISC§6).

pub mod brief;
pub mod classes;
mod fuel;
pub mod generator;
pub mod import;
pub mod journal;
pub mod launch;
pub mod library;
mod listing;
mod names;
pub mod referee;
pub mod results;
mod returning;
mod season_view;
pub mod share;
pub mod sources;
pub mod summary;
pub mod transfer;

use std::collections::BTreeMap;

use pitbox_championship::lock;
use pitbox_championship::model::{Championship, ChampionshipState, ResultLine};
use pitbox_championship::recommended;
use pitbox_championship::ruleset::{self, Ruleset};
use rusqlite::Connection;

use crate::overlay;
pub use fuel::fit_fuel_to_tank;
pub use listing::{list, ListItem};
pub use returning::{return_view, ReturnView};
pub use season_view::{draft_issues, view, ChampionshipView, Places};

/// Whether this build shows the championships: the twin, on this side, of
/// `FEATURE_CHAMPIONSHIPS` (`src/lib/features.ts`), to be turned on with it.
/// Only the AI connector reads it: without a screen to open them, an
/// assistant must not be offered championships (MCP§3).
pub const OFFERED: bool = cfg!(debug_assertions);

/// A fresh id: random, so an imported season never collides with one here.
pub fn new_id(prefix: &str) -> String {
    format!("{prefix}-{}", uuid::Uuid::new_v4().simple())
}

pub fn new_seed() -> u64 {
    fastrand::u64(..)
}

pub fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// A ruleset by id: a built-in one, or one of the user's. A ruleset that has
/// disappeared falls back on the default, with a trace — the standings still
/// show, rather than nothing.
pub fn ruleset_of(conn: &Connection, id: &str) -> Ruleset {
    if let Some(r) = ruleset::builtin_by_id(id) {
        return r;
    }
    match overlay::list_user_rulesets(conn) {
        Ok(list) => {
            if let Some(r) = list.into_iter().find(|r| r.id == id) {
                return r;
            }
            log::warn!("championship: ruleset {id} missing, the default stands in");
        }
        Err(e) => log::warn!("championship: rulesets unreadable ({e})"),
    }
    ruleset::builtin_by_id(&ruleset::default_id()).expect("the default ruleset is built in")
}

/// The ruleset a season runs under: its own, the driver categories' bands
/// moved by the season's `category_shift` (CHAMP§14.1bis). Every reading of a
/// season goes through it, so the Entries tab, the categories deduced for a
/// crew and the launch all see the same bands.
pub fn season_ruleset(conn: &Connection, champ: &Championship) -> Ruleset {
    let mut r = ruleset_of(conn, &champ.ruleset_id);
    pitbox_championship::classes::shift_categories(&mut r.categories, champ.settings.category_shift);
    r
}

/// Every ruleset, the built-in ones first.
pub fn rulesets(conn: &Connection) -> Result<Vec<Ruleset>, String> {
    let mut out = ruleset::builtins();
    out.extend(overlay::list_user_rulesets(conn).map_err(|e| e.to_string())?);
    Ok(out)
}

pub fn load(conn: &Connection, id: &str) -> Result<Championship, String> {
    overlay::load_championship(conn, id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| crate::errors::CHAMPIONSHIP_NOT_FOUND.to_string())
}

/// The season's result lines, simulated ones included (CHAMP§14.4ter).
pub fn result_lines(conn: &Connection, id: &str) -> Result<Vec<ResultLine>, String> {
    Ok(overlay::list_championship_results(conn, id)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|s| s.line)
        .collect())
}

/// The error key a refusal of the season's time is said with (CHAMP§3.2).
fn refusal_key(r: lock::Refusal) -> String {
    use crate::errors::*;
    match r {
        lock::Refusal::Ruleset => CHAMPIONSHIP_FROZEN_RULESET,
        lock::Refusal::SeasonFormat => CHAMPIONSHIP_FROZEN_FORMAT,
        lock::Refusal::RoundShape { .. } => CHAMPIONSHIP_FROZEN_ROUND_SHAPE,
        lock::Refusal::RoundRemoved { .. } => CHAMPIONSHIP_FROZEN_ROUND,
        lock::Refusal::EntryRemoved { .. } => CHAMPIONSHIP_FROZEN_ENTRY,
        lock::Refusal::HasResults => CHAMPIONSHIP_HAS_RESULTS,
        lock::Refusal::RoundPlace { .. } => CHAMPIONSHIP_FROZEN_ROUND_PLACE,
        lock::Refusal::RunSession { .. } => CHAMPIONSHIP_FROZEN_SESSION,
        lock::Refusal::Finished => CHAMPIONSHIP_FROZEN_FINISHED,
    }
    .to_string()
}

/// Saves a season changed on screen, as long as what its time fixes stays
/// (CHAMP§3.2). The stored state stays: a copy read before a launch made the
/// season active would put it back to a draft; a state changes by `set_state`.
/// A length changed above a session run leaves it the length it ran with.
pub fn save(conn: &Connection, mut c: Championship) -> Result<(), String> {
    let before = load(conn, &c.id)?;
    let results = result_lines(conn, &c.id)?;
    lock::keep_run_lengths(&before, &mut c, &results);
    lock::check_edit(&before, &c, &results).map_err(refusal_key)?;
    c.state = before.state;
    overlay::save_championship(conn, &c, &now()).map_err(|e| e.to_string())
}

/// Saves a season whose started round takes another weekend (CHAMP§3.2):
/// the round's results and penalties go first — its shape is free again —,
/// in the same savepoint as the save, so a refused save leaves them as they
/// were.
pub fn reformat(conn: &Connection, c: Championship, round_id: &str) -> Result<(), String> {
    conn.execute_batch("SAVEPOINT reformat").map_err(|e| e.to_string())?;
    let done = overlay::clear_round_sessions(conn, &c.id, round_id, None)
        .map_err(|e| e.to_string())
        .and_then(|()| save(conn, c));
    let end = if done.is_ok() {
        "RELEASE reformat"
    } else {
        "ROLLBACK TO reformat; RELEASE reformat"
    };
    conn.execute_batch(end).map_err(|e| e.to_string())?;
    done
}

/// Clears the launch of a round that `first` opens — its sessions' results
/// and penalties —, for it to be run again (CHAMP§14.4): what came from it,
/// the grids it gave, is computed again from what is left.
pub fn clear_launch(conn: &Connection, id: &str, round_id: &str, first: usize) -> Result<(), String> {
    let champ = load(conn, id)?;
    // A finished season changes only what tells it (CHAMP§3.2).
    if champ.state == ChampionshipState::Finished {
        return Err(refusal_key(lock::Refusal::Finished));
    }
    let round = champ.round(round_id).ok_or(crate::errors::CHAMPIONSHIP_ROUND_MISSING)?;
    let (_, launch) = round
        .launch_of(&champ.settings, first)
        .ok_or(crate::errors::CHAMPIONSHIP_ROUND_MISSING)?;
    overlay::clear_round_sessions(conn, id, round_id, Some(&launch.sessions)).map_err(|e| e.to_string())
}

/// Moves the season to `state`: back to a draft only while no session has a
/// result, a simulated one included (CHAMP§3.2).
pub fn set_state(conn: &Connection, id: &str, state: ChampionshipState) -> Result<(), String> {
    let before = load(conn, id)?;
    lock::check_state(before.state, state, &result_lines(conn, id)?).map_err(refusal_key)?;
    overlay::set_championship_state(conn, id, state, &now()).map_err(|e| e.to_string())
}

/// A new, empty draft under the default ruleset, its advice applied (DISC§3).
pub fn create(conn: &Connection, name: &str) -> Result<Championship, String> {
    let mut c = Championship {
        id: new_id("ch"),
        name: name.trim().to_string(),
        description: String::new(),
        notes: String::new(),
        author: String::new(),
        state: ChampionshipState::Draft,
        ruleset_id: ruleset::default_id(),
        team_ids: Vec::new(),
        settings: Default::default(),
        generator: None,
        source: None,
        rounds: Vec::new(),
        entries: Vec::new(),
    };
    c.settings.conditions = c.settings.conditions.for_new_season();
    recommended::apply(&mut c.settings, &ruleset_of(conn, &c.ruleset_id));
    overlay::save_championship(conn, &c, &now()).map_err(|e| e.to_string())?;
    Ok(c)
}

/// A new draft from an existing season (CHAMP§3.1): its definition, its
/// picture and the sources proposed for its content (MCP§8), none of its
/// results or penalties. Not the connector's mark: the copy is the user's.
pub fn duplicate(conn: &Connection, id: &str, name: &str) -> Result<Championship, String> {
    let source = load(conn, id)?;
    let copy = pitbox_championship::copy::duplicate(&source, name, &mut new_id, &mut new_seed);
    let image = overlay::championship_image(conn, id).map_err(|e| e.to_string())?;
    let sources = overlay::championship_sources(conn, id).map_err(|e| e.to_string())?;
    overlay::in_savepoint(conn, || {
        overlay::save_championship(conn, &copy, &now())?;
        if let Some(img) = image.as_deref() {
            overlay::set_championship_image(conn, &copy.id, Some(img))?;
        }
        overlay::set_championship_sources(conn, &copy.id, &sources)
    })
    .map_err(|e| e.to_string())?;
    Ok(copy)
}

/// Where the saved teams come from, `except` left out (an empty `except`:
/// none, for the creation wizard, CHAMP§14.1bis): team id → the names of the
/// seasons entering it (CHAMP§4), and team id → their disciplines, each once,
/// a season whose ruleset has no discipline adding none. One pass: every
/// season is loaded once.
pub type TeamOrigins = (BTreeMap<String, Vec<String>>, BTreeMap<String, Vec<String>>);

pub fn team_origins(conn: &Connection, except: &str) -> Result<TeamOrigins, String> {
    let (mut seasons, mut disciplines) = TeamOrigins::default();
    for summary in overlay::list_championships(conn).map_err(|e| e.to_string())? {
        if summary.id == except {
            continue;
        }
        let champ = load(conn, &summary.id)?;
        let discipline = ruleset_of(conn, &champ.ruleset_id).discipline;
        for team in champ.team_ids {
            if let Some(d) = &discipline {
                let of: &mut Vec<String> = disciplines.entry(team.clone()).or_default();
                if !of.contains(d) {
                    of.push(d.clone());
                }
            }
            seasons.entry(team).or_default().push(summary.name.clone());
        }
    }
    Ok((seasons, disciplines))
}

fn car_name(conn: &Connection, car_id: &str) -> String {
    overlay::mod_name(conn, car_id)
        .ok()
        .flatten()
        .unwrap_or_else(|| car_id.to_string())
}

#[cfg(test)]
mod tests;
