//! What the result screen adds for a championship launch (CHAMP§14.4).

use std::collections::BTreeMap;
use std::path::Path;

use pitbox_championship::format::SessionKind;
use pitbox_championship::model::{Championship, ChampionshipState, Penalty, ResultLine};
use pitbox_championship::ruleset::Ruleset;
use pitbox_championship::standings::{standings, Standings};
use rusqlite::Connection;
use serde::Serialize;

use super::{classes, launch, load, names, referee, results, season_ruleset};
use crate::config::AppConfig;
use crate::overlay;

/// What the result screen adds for a championship launch (CHAMP§14.4): the
/// points this launch gave, and the standings before and after it.
#[derive(Debug, Clone, Serialize)]
pub struct ReturnView {
    pub championship_id: String,
    pub name: String,
    pub round_id: String,
    pub round_index: usize,
    /// The sessions of the launch, by rank in the round (CHAMP§6).
    pub sessions: Vec<usize>,
    pub before: Standings,
    pub after: Standings,
    /// Entry id → driver, as this launch named them (`names::on_screen`).
    pub drivers: BTreeMap<String, String>,
    pub player_id: Option<String>,
    /// The season is over with this launch: the Title music plays (CHAMP§14.6).
    pub finished: bool,
    /// The season's music, for the result screen to play (CHAMP§14.6).
    pub music: Option<serde_json::Value>,
    /// The contacts the Pit Box app noted, for the player to judge (DISC§7.3).
    pub incidents: Vec<referee::Incident>,
    /// The penalties of this launch, automatic or not.
    pub penalties: Vec<Penalty>,
    /// The season's ruleset: its classes name the class tables (CHAMP§7.3).
    pub ruleset: Ruleset,
    /// The kinds of the round's sessions, by rank: what names a session of
    /// the launch (CHAMP§14.4).
    pub round_sessions: Vec<SessionKind>,
    /// The grid the launch's qualifying gives the round's next race, when
    /// Pit Box builds it (CHAMP§14.4).
    pub next_grid: Option<NextGrid>,
}

/// A race's grid as the result screen shows it (CHAMP§14.4): entry ids, pole
/// first, and the cars the ruleset leaves out of it.
#[derive(Debug, Clone, Serialize)]
pub struct NextGrid {
    /// The race's rank in the round.
    pub race: usize,
    pub order: Vec<String>,
    /// Beyond 107 % of the best qualifying time (DISC§9.3).
    pub not_qualified: Vec<String>,
    /// Placed already, they sit the race out (DISC§13.3).
    pub sits_out: Vec<String>,
}

/// The grid of the round's first race after the launch's last qualifying
/// run, while that race is not run to the end. `None` when the game builds it
/// from the qualifying of its own launch: there is nothing to show before it.
pub(super) fn next_grid(
    champ: &Championship,
    lines: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
    round: usize,
    ran: &[usize],
) -> Option<NextGrid> {
    use pitbox_championship::grid::{race_grid, RaceGrid};
    use pitbox_championship::simulate::{race_run, RaceRun};
    let r = &champ.rounds[round];
    let weekend = r.weekend(&champ.settings);
    let qualifying = ran
        .iter()
        .copied()
        .filter(|&k| weekend.get(k).is_some_and(|s| s.kind.is_qualifying()))
        .filter(|&k| lines.iter().any(|l| l.round_id == r.id && l.session == k))
        .max()?;
    let race = (qualifying + 1..weekend.len()).find(|&k| weekend[k].kind.is_race())?;
    if race_run(champ, lines, round, race) == RaceRun::Complete {
        return None;
    }
    match race_grid(champ, lines, penalties, ruleset, (round, race)) {
        RaceGrid::Ordered {
            order,
            not_qualified,
            sits_out,
            ..
        } => Some(NextGrid {
            race,
            order,
            not_qualified,
            sits_out,
        }),
        RaceGrid::FromQualifying => None,
    }
}

pub fn return_view(
    conn: &Connection,
    cfg: &AppConfig,
    data_dir: &Path,
    launch_id: i64,
) -> Result<Option<ReturnView>, String> {
    let Some(launch) = overlay::get_launch(conn, launch_id).map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    if launch.kind != crate::sessionlog::LaunchKind::Championship.as_str() {
        return Ok(None);
    }
    let Some(detail) = launch
        .detail
        .as_deref()
        .and_then(|d| serde_json::from_str::<launch::LaunchDetail>(d).ok())
    else {
        return Ok(None);
    };
    let Ok(champ) = load(conn, &detail.championship_id) else {
        return Ok(None);
    };
    let ruleset = season_ruleset(conn, &champ);
    let classed = classes::with_deduced(conn, &champ, &ruleset);
    let stored = overlay::list_championship_results(conn, &champ.id).map_err(|e| e.to_string())?;
    let lines = results::lines_in(&stored);
    let penalties = overlay::list_championship_penalties(conn, &champ.id).map_err(|e| e.to_string())?;
    let ran = detail.session_ranks();
    let earlier: Vec<ResultLine> = lines
        .iter()
        .filter(|l| !(l.round_id == detail.round_id && ran.contains(&l.session)))
        .cloned()
        .collect();
    let over = champ.state == ChampionshipState::Finished;
    let round_index = champ.rounds.iter().position(|r| r.id == detail.round_id);

    let round_sessions = round_index
        .map(|i| {
            champ.rounds[i]
                .weekend(&champ.settings)
                .iter()
                .map(|s| s.kind)
                .collect()
        })
        .unwrap_or_default();
    let next_grid = round_index
        .and_then(|i| next_grid(&classed, &lines, &penalties, &ruleset, i, &ran))
        .filter(|g| !results::drawn(&stored, &detail.round_id, g.race));
    let game = overlay::session_of_launch(conn, launch_id)
        .ok()
        .flatten()
        .map(|r| names::of_session(conn, &champ, r.id))
        .unwrap_or_default();
    let drivers = names::on_screen(&champ, names::driver_names(conn, cfg, &champ, &game));
    Ok(Some(ReturnView {
        championship_id: champ.id.clone(),
        name: champ.name.clone(),
        round_index: round_index.unwrap_or(0),
        round_id: detail.round_id.clone(),
        sessions: ran.clone(),
        before: standings(&classed, &earlier, &penalties, &ruleset, false),
        after: standings(&classed, &lines, &penalties, &ruleset, over),
        drivers,
        player_id: champ.player().map(|p| p.id.clone()),
        finished: over,
        music: champ.settings.music.clone(),
        incidents: referee::incidents(
            data_dir,
            &champ.id,
            &detail.round_id,
            ran.first().copied().unwrap_or(0),
            launch.started_at,
        ),
        penalties: penalties
            .into_iter()
            .filter(|p| p.round_id == detail.round_id && ran.contains(&p.session))
            .collect(),
        round_sessions,
        next_grid,
        ruleset,
    }))
}
