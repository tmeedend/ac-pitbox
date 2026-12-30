//! A championship launch coming back from the game (CHAMP§9.3, CHAMP§14.4): the
//! sessions the game wrote become result lines of the round, and the season
//! moves on.

use pitbox_championship::format::SessionKind;
use pitbox_championship::model::{Championship, ChampionshipState, Entry, ResultLine};
use pitbox_championship::ruleset::Ruleset;
use rusqlite::Connection;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

use super::launch::LaunchDetail;
use crate::config::AppConfig;
use crate::overlay::{self, Launch, StoredResult};
use crate::raceresult::{SessionKind as GameKind, SessionResult};

/// Which championship entry drove car `i` of the game's file. The player is
/// car 0; an opponent is found by its name, then its car and livery, then its
/// car, then the order it was sent in — the game may name a driver after its
/// livery when none was sent.
fn match_entries(champ: &Championship, detail: &LaunchDetail, result: &SessionResult) -> Vec<Option<String>> {
    let sent: Vec<&Entry> = detail.entries.iter().filter_map(|id| champ.entry(id)).collect();
    let mut taken = vec![false; sent.len()];
    let mut out = Vec::with_capacity(result.entries.len());
    for (i, car) in result.entries.iter().enumerate() {
        if i == 0 {
            out.push(sent.first().filter(|e| e.is_player).map(|e| e.id.clone()));
            if !sent.is_empty() {
                taken[0] = true;
            }
            continue;
        }
        let same_car = |e: &Entry| e.car_id.eq_ignore_ascii_case(&car.car_id);
        let same_skin = |e: &Entry| e.skin.as_deref().is_some_and(|s| s.eq_ignore_ascii_case(&car.skin));
        let named = |e: &Entry| {
            !e.driver_name.trim().is_empty() && e.driver_name.trim().eq_ignore_ascii_case(car.driver_name.trim())
        };
        let tests: [&dyn Fn(&Entry) -> bool; 3] =
            [&|e| named(e) && same_car(e), &|e| same_car(e) && same_skin(e), &|e| {
                same_car(e)
            }];
        let found = tests
            .iter()
            .find_map(|t| (1..sent.len()).find(|&j| !taken[j] && t(sent[j])))
            .or_else(|| (i < sent.len() && !taken[i]).then_some(i));
        match found {
            Some(j) => {
                taken[j] = true;
                out.push(Some(sent[j].id.clone()));
            }
            None => out.push(None),
        }
    }
    out
}

/// Entry id → the name the game gave its driver in this launch: what an
/// entry with no name of its own drove under (CHAMP§14.4).
pub fn game_names(champ: &Championship, detail: &LaunchDetail, result: &SessionResult) -> BTreeMap<String, String> {
    match_entries(champ, detail, result)
        .into_iter()
        .zip(&result.entries)
        .filter_map(|(id, car)| Some((id?, car.driver_name.trim().to_string())).filter(|(_, n)| !n.is_empty()))
        .collect()
}

fn kind_matches(game: GameKind, ours: SessionKind) -> bool {
    match game {
        GameKind::Practice => ours == SessionKind::Practice,
        GameKind::Qualifying => ours.is_qualifying(),
        GameKind::Race => ours.is_race(),
        GameKind::Hotlap | GameKind::Other => false,
    }
}

/// The lines of one launch, from what the game wrote.
pub fn lines_of(champ: &Championship, detail: &LaunchDetail, result: &SessionResult) -> Vec<ResultLine> {
    let who = match_entries(champ, detail, result);
    let mut used = vec![false; detail.sessions.len()];
    let mut out = Vec::new();
    for outcome in &result.sessions {
        let Some(slot) =
            (0..detail.sessions.len()).find(|&k| !used[k] && kind_matches(outcome.kind, detail.sessions[k].0))
        else {
            continue;
        };
        used[slot] = true;
        // A session where no car began a lap is no result (RESULTAT§3.4):
        // a race left on its grid stays to be run or simulated (CHAMP§14.4ter),
        // where ten lines at no lap would read as a race everyone retired from.
        if !outcome.any_lap_begun {
            continue;
        }
        let (kind, session) = detail.sessions[slot];
        // DISC§14.4, DISC§9.4: a race, or a knockout stage (a launch with no
        // race), the player drove only because the game needs their car is no
        // result of theirs; the cars behind move up. A heat's own qualifying
        // still counts.
        let is_player = |car: usize| who.get(car).and_then(Option::as_ref) == detail.entries.first();
        let stage_only = kind.is_qualifying() && !detail.sessions.iter().any(|(k, _)| k.is_race());
        let dropped = (detail.player_not_starting && (kind.is_race() || stage_only))
            .then(|| outcome.standings.iter().find(|s| is_player(s.car)).map(|s| s.position))
            .flatten();
        for s in &outcome.standings {
            if dropped.is_some() && is_player(s.car) {
                continue;
            }
            let position = match dropped {
                Some(p) if s.position > p => s.position - 1,
                _ => s.position,
            };
            let Some(Some(entry_id)) = who.get(s.car) else {
                log::warn!("championship: car {} of the game's file matches no entry", s.car);
                continue;
            };
            out.push(ResultLine {
                round_id: detail.round_id.clone(),
                session,
                kind,
                entry_id: entry_id.clone(),
                position,
                laps: s.laps,
                best_lap_ms: s.best_lap_ms,
                total_ms: s.total_ms,
                dnf: s.dnf,
                laps_led: s.laps_led,
                lap_ends_ms: s.lap_ends_ms.clone(),
                second_best_lap_ms: s.second_best_lap_ms,
                stage_laps: Vec::new(),
                absent: false,
            });
        }
    }
    if detail.formation_laps > 0 {
        drop_formation_laps(&mut out, detail.formation_laps as usize);
    }
    out
}

/// A rolling start's formation laps are no racing laps (DISC§6.3): each race
/// line loses them, its lap ends and its race time count from the green — the
/// first car across the line after them — and the laps led are counted again
/// without them.
fn drop_formation_laps(lines: &mut [ResultLine], formation: usize) {
    let races: std::collections::BTreeSet<usize> =
        lines.iter().filter(|l| l.kind.is_race()).map(|l| l.session).collect();
    for session in races {
        let mut race: Vec<&mut ResultLine> = lines.iter_mut().filter(|l| l.session == session).collect();
        let green = race
            .iter()
            .filter_map(|l| l.lap_ends_ms.get(formation - 1))
            .min()
            .copied()
            .unwrap_or(0);
        for l in race.iter_mut() {
            l.laps = l.laps.saturating_sub(formation as u32);
            // The same moment off every car: the gaps between them stay.
            l.total_ms = l.total_ms.saturating_sub(green);
            let racing = l.lap_ends_ms.split_off(formation.min(l.lap_ends_ms.len()));
            l.lap_ends_ms = racing.into_iter().map(|t| t.saturating_sub(green)).collect();
        }
        let ends: Vec<Vec<u64>> = race.iter().map(|l| l.lap_ends_ms.clone()).collect();
        for (l, led) in race.iter_mut().zip(pitbox_championship::laps::laps_led(&ends)) {
            l.laps_led = led;
        }
    }
}

/// The grid a race started on (CHAMP§14.3): entry ids, pole first.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StartingGrid {
    pub round_id: String,
    pub session: usize,
    pub order: Vec<String>,
}

/// The grids the season's races really started on: a race without one here
/// was simulated, or its launch left no trace.
pub fn starting_grids(conn: &Connection, champ: &Championship, results: &[StoredResult]) -> Vec<StartingGrid> {
    let launches = overlay::launches_behind_results(conn, &champ.id)
        .inspect_err(|e| log::warn!("championship {}: launches unread ({e})", champ.id))
        .unwrap_or_default();
    launches
        .iter()
        .filter_map(|(session, setup, detail)| {
            let detail: LaunchDetail = serde_json::from_str(detail.as_deref()?).ok()?;
            let lines: Vec<&ResultLine> = results
                .iter()
                .filter(|r| r.session_id == Some(*session))
                .map(|r| &r.line)
                .collect();
            starting_grid(&detail, setup.as_deref()?, &lines)
        })
        .collect()
}

/// The grid of the launch's race: the one Pit Box sent, the player at the
/// place it gave them, else the one the game built from the launch's own
/// qualifying, as the game classified it.
fn starting_grid(detail: &LaunchDetail, setup: &str, lines: &[&ResultLine]) -> Option<StartingGrid> {
    #[derive(serde::Deserialize)]
    struct Sent {
        start_position: Option<usize>,
    }
    let (_, race) = detail.sessions.iter().find(|(kind, _)| kind.is_race())?;
    // Left on its grid, the race is still to run, or was simulated since: the
    // launch's qualifying alone stands behind the results.
    if !lines.iter().any(|l| l.session == *race) {
        return None;
    }
    let (player, opponents) = detail.entries.split_first()?;
    let mut order = opponents.to_vec();
    match serde_json::from_str::<Sent>(setup).ok()?.start_position {
        _ if detail.player_not_starting => {}
        Some(at) => order.insert(at.saturating_sub(1).min(order.len()), player.clone()),
        None => {
            let (_, qualifying) = detail.sessions.iter().find(|(kind, _)| kind.is_qualifying())?;
            let mut timed: Vec<&&ResultLine> = lines.iter().filter(|l| l.session == *qualifying).collect();
            timed.sort_by_key(|l| l.position);
            order = timed.iter().map(|l| l.entry_id.clone()).collect();
        }
    }
    (!order.is_empty()).then(|| StartingGrid {
        round_id: detail.round_id.clone(),
        session: *race,
        order,
    })
}

/// The player's times in the qualifying sessions an AI teammate of theirs
/// drove in simulation (DISC§11.3), session by session. `champ`: its
/// entries in their class.
fn simulate_teammates(lines: &mut [ResultLine], champ: &Championship, ruleset: &Ruleset, detail: &LaunchDetail) {
    let Some(round) = champ.rounds.iter().find(|r| r.id == detail.round_id) else {
        return;
    };
    for &(_, rank) in &detail.sessions {
        let mut session: Vec<ResultLine> = lines.iter().filter(|l| l.session == rank).cloned().collect();
        pitbox_championship::crew::simulate_teammate(&mut session, champ, ruleset, round, rank);
        for (l, s) in lines.iter_mut().filter(|l| l.session == rank).zip(session) {
            *l = s;
        }
    }
}

/// The last launch of every round has a result: the season is over. A
/// launch before it without one was passed (CHAMP§14.4bis), as the round
/// screen counts it.
pub fn season_complete(champ: &Championship, results: &[ResultLine]) -> bool {
    !champ.rounds.is_empty()
        && champ
            .rounds
            .iter()
            .all(|r| r.launches(&champ.settings).last().is_none_or(|l| l.ran(&r.id, results)))
}

/// The seed the launch's weather was drawn from, as the journal kept it
/// (CHAMP§13.1).
fn seed_of(launch: &Launch) -> Option<String> {
    let setup: serde_json::Value = serde_json::from_str(launch.setup.as_deref()?).ok()?;
    let seed = setup.get("compiled_weather")?.get("resolved_seed")?;
    seed.as_str()
        .map(str::to_string)
        .or_else(|| seed.as_u64().map(|n| n.to_string()))
}

/// What the journal kept of a championship launch.
fn detail_of(launch: &Launch) -> Result<LaunchDetail, String> {
    serde_json::from_str(launch.detail.as_deref().unwrap_or_default())
        .map_err(|e| format!("championship launch {}: detail unreadable ({e})", launch.id))
}

/// A line as saved, tied to no session of the history.
fn stored_line(line: ResultLine, simulated: bool, now: &str) -> StoredResult {
    StoredResult {
        id: super::new_id("res"),
        line,
        session_id: None,
        launch_seed: None,
        recorded_at: now.to_string(),
        simulated,
    }
}

/// The lines of results as saved.
pub(super) fn lines_in<'a>(stored: impl IntoIterator<Item = &'a StoredResult>) -> Vec<ResultLine> {
    stored.into_iter().map(|s| s.line.clone()).collect()
}

/// Records a championship launch the game has closed on: its lines replace
/// what an earlier run of the same launch left, and the state follows —
/// active once a launch has run, finished once every one has. Best-effort
/// for the caller: the session itself is already in the history.
pub fn record(
    conn: &Connection,
    launch: &Launch,
    session_id: Option<i64>,
    result: &SessionResult,
) -> Result<(), String> {
    let detail = detail_of(launch)?;
    let champ = overlay::load_championship(conn, &detail.championship_id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::CHAMPIONSHIP_NOT_FOUND)?;
    let now = super::now();
    let seed = seed_of(launch);
    let mut lines = lines_of(&champ, &detail, result);
    let ruleset = super::season_ruleset(conn, &champ);
    if ruleset.qualifying_by_driver || pitbox_championship::crew::imposes_qualifier(&ruleset) {
        simulate_teammates(
            &mut lines,
            &super::classes::with_deduced(conn, &champ, &ruleset),
            &ruleset,
            &detail,
        );
    }
    let stored: Vec<StoredResult> = lines
        .into_iter()
        .map(|line| StoredResult {
            session_id,
            launch_seed: seed.clone(),
            ..stored_line(line, false, &now)
        })
        .collect();
    if stored.is_empty() {
        log::warn!("championship: launch {} brought no line back", launch.id);
        return Ok(());
    }
    keep(conn, &champ, &detail.round_id, &detail.session_ranks(), &stored, &now)
}

/// DISC§13.2: the one-lap qualifying sessions of a launch, completed from the
/// referee's journal once the game's lines are saved: the player's one lap in
/// place of the game's best, the AI's drawn (marked as simulated). Without a
/// journal they stay as the game wrote them, an ordinary qualifying.
pub fn complete_one_lap(conn: &Connection, data_dir: &Path, launch: &Launch) -> Result<(), String> {
    use pitbox_championship::simulate::simulate_one_lap;
    if launch.kind != crate::sessionlog::LaunchKind::Championship.as_str() {
        return Ok(());
    }
    let detail = detail_of(launch)?;
    let first = detail.session_ranks().first().copied().unwrap_or(0);
    let laps = super::referee::one_laps(
        data_dir,
        &detail.championship_id,
        &detail.round_id,
        first,
        launch.started_at,
    )
    .unwrap_or_default();
    if laps.is_empty() {
        return Ok(());
    }
    let champ = overlay::load_championship(conn, &detail.championship_id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::CHAMPIONSHIP_NOT_FOUND)?;
    let Some(round) = champ.rounds.iter().position(|r| r.id == detail.round_id) else {
        return Ok(());
    };
    let all = overlay::list_championship_results(conn, &champ.id).map_err(|e| e.to_string())?;
    let results = lines_in(&all);
    let now = super::now();
    let mut stored = Vec::new();
    for (&rank, &player_ms) in &laps {
        let mine: Vec<&StoredResult> = all
            .iter()
            .filter(|s| s.line.round_id == detail.round_id && s.line.session == rank)
            .collect();
        let Some(ran) = mine.first() else {
            continue;
        };
        let lines = lines_in(mine.iter().copied());
        stored.extend(
            simulate_one_lap(&champ, &results, &lines, round, rank, player_ms)
                .into_iter()
                .map(|line| {
                    let simulated = !champ.entry(&line.entry_id).is_some_and(|e| e.is_player);
                    StoredResult {
                        session_id: ran.session_id,
                        launch_seed: ran.launch_seed.clone(),
                        ..stored_line(line, simulated, &now)
                    }
                }),
        );
    }
    let ranks: Vec<usize> = laps.keys().copied().collect();
    keep(conn, &champ, &detail.round_id, &ranks, &stored, &now)
}

/// DISC§4.8: the laps the stages of a launch's races ended on, from the
/// referee's journal once the game's lines are saved: a caution within the
/// last laps of a stage ends it early, and its points go by that lap. Without a
/// journal the stages stay on their scheduled laps.
pub fn complete_stages(conn: &Connection, data_dir: &Path, launch: &Launch) -> Result<(), String> {
    if launch.kind != crate::sessionlog::LaunchKind::Championship.as_str() {
        return Ok(());
    }
    let detail = detail_of(launch)?;
    let first = detail.session_ranks().first().copied().unwrap_or(0);
    let laps = super::referee::stage_laps(
        data_dir,
        &detail.championship_id,
        &detail.round_id,
        first,
        launch.started_at,
    )
    .unwrap_or_default();
    for (rank, laps) in laps {
        overlay::set_stage_laps(conn, &detail.championship_id, &detail.round_id, rank, &laps)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Saves `stored` in place of the round's `sessions`, then the season follows:
/// the races without the player drawn again, the state moved on.
fn keep(
    conn: &Connection,
    champ: &Championship,
    round_id: &str,
    sessions: &[usize],
    stored: &[StoredResult],
    now: &str,
) -> Result<(), String> {
    overlay::replace_launch_results(conn, &champ.id, round_id, sessions, stored).map_err(|e| e.to_string())?;
    // The lines are saved already: a failed draw must not report them lost.
    if let Err(e) = simulate_ahead(conn, champ, round_id, now) {
        log::warn!("championship: drawing the races without the player failed: {e}");
    }
    follow_state(conn, champ, now)
}

/// Whether the race at (`round_id`, `rank`) was drawn: run, even when no car
/// covered its distance (CHAMP§14.4ter).
pub(super) fn drawn(stored: &[StoredResult], round_id: &str, rank: usize) -> bool {
    stored
        .iter()
        .any(|s| s.simulated && s.line.round_id == round_id && s.line.session == rank)
}

/// The races of round `round` still to run or to simulate (CHAMP§14.4ter), by
/// rank: neither run to the end, nor drawn, nor without a starter (`empty`,
/// from `simulate::empty_races`).
pub(super) fn races_left(champ: &Championship, stored: &[StoredResult], empty: &[usize], round: usize) -> Vec<usize> {
    let lines = lines_in(stored);
    pitbox_championship::simulate::left_races(champ, &lines, round)
        .into_iter()
        .filter(|k| !empty.contains(k) && !drawn(stored, &champ.rounds[round].id, *k))
        .collect()
}

/// Completes the race at (`round_id`, `rank`) by a draw, on the player's
/// choice (CHAMP§14.4ter): its lines replace what the race left, marked as
/// simulated, and the season follows. Refused for a race not left to run.
pub fn simulate(conn: &Connection, championship_id: &str, round_id: &str, rank: usize) -> Result<(), String> {
    use pitbox_championship::simulate::{empty_races, simulate_race};
    let champ = overlay::load_championship(conn, championship_id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::CHAMPIONSHIP_NOT_FOUND)?;
    let round = champ
        .rounds
        .iter()
        .position(|r| r.id == round_id)
        .ok_or(crate::errors::CHAMPIONSHIP_ROUND_MISSING)?;
    let ruleset = super::season_ruleset(conn, &champ);
    let classed = super::classes::with_deduced(conn, &champ, &ruleset);
    let before = overlay::list_championship_results(conn, &champ.id).map_err(|e| e.to_string())?;
    let results = lines_in(&before);
    let penalties = overlay::list_championship_penalties(conn, &champ.id).map_err(|e| e.to_string())?;
    let empty = empty_races(&classed, &ruleset, &results, &penalties, round);
    if !races_left(&classed, &before, &empty, round).contains(&rank) {
        return Err(crate::errors::CHAMPIONSHIP_RACE_NOT_LEFT.into());
    }
    let now = super::now();
    let stored: Vec<StoredResult> = simulate_race(&classed, &ruleset, &results, &penalties, round, rank)
        .into_iter()
        .map(|line| stored_line(line, true, &now))
        .collect();
    keep(conn, &champ, round_id, &[rank], &stored, &now)
}

/// Passes the qualifying at (`round_id`, `rank`) (CHAMP§14.4bis), as if the
/// player had left it without a time: the AI are placed by a draw, the player
/// last, and the race behind it stays to run. Refused once it, or a later
/// session of the round, has a result.
pub fn pass_qualifying(conn: &Connection, championship_id: &str, round_id: &str, rank: usize) -> Result<(), String> {
    let champ = super::load(conn, championship_id)?;
    let round = champ
        .rounds
        .iter()
        .position(|r| r.id == round_id)
        .ok_or(crate::errors::CHAMPIONSHIP_ROUND_MISSING)?;
    let results = super::result_lines(conn, championship_id)?;
    let qualifying = champ.rounds[round]
        .sessions
        .get(rank)
        .is_some_and(|s| s.kind.is_qualifying());
    if !qualifying || results.iter().any(|l| l.round_id == round_id && l.session >= rank) {
        return Err(crate::errors::CHAMPIONSHIP_QUALIFYING_NOT_LEFT.into());
    }
    let ruleset = super::season_ruleset(conn, &champ);
    let classed = super::classes::with_deduced(conn, &champ, &ruleset);
    let penalties = overlay::list_championship_penalties(conn, championship_id).map_err(|e| e.to_string())?;
    let now = super::now();
    let stored: Vec<StoredResult> =
        pitbox_championship::simulate::pass_qualifying(&classed, &ruleset, &results, &penalties, round, rank)
            .into_iter()
            .map(|line| stored_line(line, true, &now))
            .collect();
    let mut sessions: Vec<usize> = stored.iter().map(|s| s.line.session).collect();
    sessions.dedup();
    keep(conn, &champ, round_id, &sessions, &stored, &now)
}

/// Skips a round (CHAMP§14.4bis): every race it still has is drawn, in order,
/// each on the grid the ones before it give; a qualifying left unrun leaves
/// the race to start from the standings, and what was run stays. All of them
/// or none. A round the game can't launch — a track too small, gone — is
/// skipped like another: only entries at fault refuse it, the draw places them.
pub fn skip_round(conn: &Connection, cfg: &AppConfig, championship_id: &str, round_id: &str) -> Result<(), String> {
    use pitbox_championship::simulate::empty_races;
    use pitbox_championship::validate::{season_blocked, validate};
    let champ = super::load(conn, championship_id)?;
    let round = champ
        .rounds
        .iter()
        .position(|r| r.id == round_id)
        .ok_or(crate::errors::CHAMPIONSHIP_ROUND_MISSING)?;
    let ruleset = super::season_ruleset(conn, &champ);
    let classed = super::classes::with_deduced(conn, &champ, &ruleset);
    let lib = super::library::AppLibrary::new(conn, cfg);
    if season_blocked(&validate(&classed, &lib, &ruleset, &[])) {
        return Err(crate::errors::CHAMPIONSHIP_ROUND_BLOCKED.into());
    }
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let penalties = overlay::list_championship_penalties(conn, championship_id).map_err(|e| e.to_string())?;
    // Read again after each: a race drawn may have drawn those the player
    // does not start (DISC§18.4). Each draw leaves one race less: one with a
    // starter has lines from then on.
    loop {
        let stored = overlay::list_championship_results(conn, championship_id).map_err(|e| e.to_string())?;
        let lines = lines_in(&stored);
        let empty = empty_races(&classed, &ruleset, &lines, &penalties, round);
        let Some(&rank) = races_left(&classed, &stored, &empty, round).first() else {
            break;
        };
        simulate(conn, championship_id, round_id, rank)?;
    }
    tx.commit().map_err(|e| e.to_string())
}

/// DISC§18.4: the races of a round the player does not start — a heat of
/// other groups, a final they did not reach — are drawn as soon as their
/// grid is known, launch after launch, up to the next one the player runs.
/// A race drawn before is drawn again, its grid may have changed since
/// (a qualifying run again); a race run in the game is never touched.
fn simulate_ahead(conn: &Connection, champ: &Championship, round_id: &str, now: &str) -> Result<(), String> {
    use pitbox_championship::grid::starters;
    use pitbox_championship::simulate::simulate_race;
    let (Some(round), Some(player)) = (champ.rounds.iter().position(|r| r.id == round_id), champ.player()) else {
        return Ok(());
    };
    let ruleset = super::season_ruleset(conn, champ);
    let classed = super::classes::with_deduced(conn, champ, &ruleset);
    let penalties = overlay::list_championship_penalties(conn, &champ.id).map_err(|e| e.to_string())?;
    let mut stored = overlay::list_championship_results(conn, &champ.id).map_err(|e| e.to_string())?;
    let weekend = champ.rounds[round].weekend(&champ.settings);
    for launch in champ.rounds[round].launches(&champ.settings) {
        let mine = |s: &StoredResult| s.line.round_id == round_id && launch.position_of(s.line.session).is_some();
        let ran = launch.ran(round_id, &lines_in(&stored));
        // A practice left unrun decides nothing; anything else unrun stops
        // the draw, the grids after it depend on it.
        let practice = launch
            .sessions
            .iter()
            .all(|r| weekend[*r].kind == SessionKind::Practice);
        if practice && !ran {
            continue;
        }
        // Drawn here before: simulated, and without the player — a race the
        // player forfeited (CHAMP§14.4ter) has their line, and stays theirs.
        let drawn_here = ran
            && stored
                .iter()
                .filter(|s| mine(s))
                .all(|s| s.simulated && s.line.entry_id != player.id);
        let rank = launch.first();
        let results = lines_in(stored.iter().filter(|s| !mine(s)));
        let not_theirs = launch.sessions.len() == 1
            && weekend[rank].kind.is_race()
            && starters(&classed, &results, &penalties, &ruleset, (round, rank))
                .is_some_and(|cars| !cars.contains(&player.id));
        match (not_theirs, ran, drawn_here) {
            (true, false, _) | (true, true, true) => {}
            (_, true, false) => continue,
            // Drawn before, and now theirs: theirs to run.
            (false, true, true) => {
                overlay::replace_launch_results(conn, &champ.id, round_id, &[rank], &[]).map_err(|e| e.to_string())?;
                break;
            }
            (false, false, _) => break,
        }
        let drawn: Vec<StoredResult> = simulate_race(&classed, &ruleset, &results, &penalties, round, rank)
            .into_iter()
            .map(|line| stored_line(line, true, now))
            .collect();
        overlay::replace_launch_results(conn, &champ.id, round_id, &[rank], &drawn).map_err(|e| e.to_string())?;
        stored.retain(|s| !mine(s));
        stored.extend(drawn);
    }
    Ok(())
}

/// The season's state after new results: active once a launch has run,
/// finished once every one has.
fn follow_state(conn: &Connection, champ: &Championship, now: &str) -> Result<(), String> {
    let all = super::result_lines(conn, &champ.id)?;
    let state = if season_complete(champ, &all) {
        ChampionshipState::Finished
    } else {
        ChampionshipState::Active
    };
    if state != champ.state {
        overlay::set_championship_state(conn, &champ.id, state, now).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
