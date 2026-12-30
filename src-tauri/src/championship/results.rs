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
        && champ.rounds.iter().all(|r| {
            r.launches(&champ.settings).last().is_none_or(|l| {
                results
                    .iter()
                    .any(|x| x.round_id == r.id && l.position_of(x.session).is_some())
            })
        })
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
    let detail: LaunchDetail = serde_json::from_str(launch.detail.as_deref().unwrap_or_default())
        .map_err(|e| format!("championship launch {}: detail unreadable ({e})", launch.id))?;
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
            id: super::new_id("res"),
            line,
            session_id,
            launch_seed: seed.clone(),
            recorded_at: now.clone(),
            simulated: false,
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
    let detail: LaunchDetail = serde_json::from_str(launch.detail.as_deref().unwrap_or_default())
        .map_err(|e| format!("championship launch {}: detail unreadable ({e})", launch.id))?;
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
    let results: Vec<ResultLine> = all.iter().map(|s| s.line.clone()).collect();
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
        let lines: Vec<ResultLine> = mine.iter().map(|s| s.line.clone()).collect();
        stored.extend(
            simulate_one_lap(&champ, &results, &lines, round, rank, player_ms)
                .into_iter()
                .map(|line| StoredResult {
                    id: super::new_id("res"),
                    simulated: !champ.entry(&line.entry_id).is_some_and(|e| e.is_player),
                    line,
                    session_id: ran.session_id,
                    launch_seed: ran.launch_seed.clone(),
                    recorded_at: now.clone(),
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
    let detail: LaunchDetail = serde_json::from_str(launch.detail.as_deref().unwrap_or_default())
        .map_err(|e| format!("championship launch {}: detail unreadable ({e})", launch.id))?;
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
    let lines: Vec<ResultLine> = stored.iter().map(|s| s.line.clone()).collect();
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
    let results: Vec<ResultLine> = before.iter().map(|s| s.line.clone()).collect();
    let penalties = overlay::list_championship_penalties(conn, &champ.id).map_err(|e| e.to_string())?;
    let empty = empty_races(&classed, &ruleset, &results, &penalties, round);
    if !races_left(&classed, &before, &empty, round).contains(&rank) {
        return Err(crate::errors::CHAMPIONSHIP_RACE_NOT_LEFT.into());
    }
    let now = super::now();
    let stored: Vec<StoredResult> = simulate_race(&classed, &ruleset, &results, &penalties, round, rank)
        .into_iter()
        .map(|line| StoredResult {
            id: super::new_id("res"),
            line,
            session_id: None,
            launch_seed: None,
            recorded_at: now.clone(),
            simulated: true,
        })
        .collect();
    keep(conn, &champ, round_id, &[rank], &stored, &now)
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
        let lines: Vec<ResultLine> = stored.iter().map(|s| s.line.clone()).collect();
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
        let ran = stored.iter().any(mine);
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
        let results: Vec<ResultLine> = stored.iter().filter(|s| !mine(s)).map(|s| s.line.clone()).collect();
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
            .map(|line| StoredResult {
                id: super::new_id("res"),
                line,
                session_id: None,
                launch_seed: None,
                recorded_at: now.to_string(),
                simulated: true,
            })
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
mod tests {
    use super::*;
    use crate::raceresult::{Entry as GameEntry, SessionOutcome, Standing};

    /// Round "rd" of `template`, its races of 10 laps.
    fn round_of(template: pitbox_championship::format::Template) -> pitbox_championship::model::Round {
        let mut round = pitbox_championship::model::Round {
            id: "rd".into(),
            track_id: "spa".into(),
            track_layout: None,
            date: None,
            date_note: None,
            name: None,
            overrides: Default::default(),
            weather_seed: 7,
            real_weather: None,
            real_date: None,
            format_overridden: false,
            days: Default::default(),
            sessions: template.sessions(),
            event: None,
            teammate_qualifying: None,
            points_factor: None,
        };
        round.overrides.race_laps = Some(10);
        round
    }

    fn entry(id: &str, player: bool, name: &str, car: &str, skin: &str) -> Entry {
        Entry {
            id: id.into(),
            is_player: player,
            driver_name: name.into(),
            nationality: None,
            car_id: car.into(),
            skin: Some(skin.into()),
            team_id: None,
            ballast: 0,
            restrictor: 0,
            ai_level: None,
            aggression: None,
            hand_edited: Vec::new(),
            car_class: None,
            category: None,
            crew: Vec::new(),
            guest: false,
        }
    }

    fn standing(position: u32, car: usize) -> Standing {
        Standing {
            position,
            car,
            driver_name: String::new(),
            car_id: String::new(),
            skin: String::new(),
            laps: 10,
            best_lap_ms: Some(90_000),
            total_ms: 900_000 + u64::from(position),
            dnf: false,
            laps_led: 0,
            lap_ends_ms: Vec::new(),
            second_best_lap_ms: None,
        }
    }

    fn outcome(kind: GameKind, order: &[usize]) -> SessionOutcome {
        SessionOutcome {
            name: String::new(),
            kind,
            race_laps: 10,
            duration_minutes: 0,
            standings: order
                .iter()
                .enumerate()
                .map(|(i, car)| standing(i as u32 + 1, *car))
                .collect(),
            player_laps: Vec::new(),
            any_lap_begun: true,
        }
    }

    /// CHAMP§9.3: the game's cars find their entries even when the game
    /// lists them in another order, and each session its championship
    /// session.
    #[test]
    fn the_game_file_becomes_lines_of_the_round() {
        let mut champ: Championship = serde_json::from_value(serde_json::json!({
            "id": "c", "name": "c", "ruleset_id": "builtin-gp-2025",
            "rounds": [], "entries": []
        }))
        .unwrap();
        champ.entries = vec![
            entry("me", true, "", "car_a", "1"),
            entry("x", false, "", "car_b", "blue"),
            entry("y", false, "Ana", "car_b", "red"),
        ];
        let detail = LaunchDetail {
            championship_id: "c".into(),
            round_id: "r1".into(),
            entries: vec!["me".into(), "x".into(), "y".into()],
            sessions: vec![(SessionKind::Qualifying, 1), (SessionKind::Race, 2)],
            in_round: true,
            player_not_starting: false,
            formation_laps: 0,
        };
        // The game wrote Ana first among the AI, under her own name.
        let game = |name: &str, car: &str, skin: &str| GameEntry {
            driver_name: name.into(),
            car_id: car.into(),
            skin: skin.into(),
        };
        let result = SessionResult {
            track: "spa".into(),
            entries: vec![
                game("Me", "car_a", "1"),
                game("Ana", "car_b", "red"),
                game("Livery Name", "car_b", "blue"),
            ],
            sessions: vec![
                outcome(GameKind::Qualifying, &[2, 0, 1]),
                outcome(GameKind::Race, &[1, 0, 2]),
            ],
        };
        let lines = lines_of(&champ, &detail, &result);
        assert_eq!(lines.len(), 6);
        let race: Vec<&str> = lines
            .iter()
            .filter(|l| l.session == 2)
            .map(|l| l.entry_id.as_str())
            .collect();
        assert_eq!(race, ["y", "me", "x"], "Ana won, matched by her name");
        let names = game_names(&champ, &detail, &result);
        assert_eq!(names["x"], "Livery Name", "an entry without a name keeps the game's");
        assert!(lines
            .iter()
            .filter(|l| l.session == 1)
            .all(|l| l.kind == SessionKind::Qualifying));
    }

    /// CHAMP§14.3: the places gained count from the grid the race really
    /// started on; unknown, there is none.
    #[test]
    fn a_race_keeps_the_grid_it_started_on() {
        let mut detail = LaunchDetail {
            championship_id: "c".into(),
            round_id: "rd".into(),
            entries: vec!["me".into(), "a".into(), "b".into()],
            sessions: vec![(SessionKind::Qualifying, 1), (SessionKind::Race, 2)],
            in_round: true,
            player_not_starting: false,
            formation_laps: 0,
        };
        let line = |id: &str, session, position| -> ResultLine {
            serde_json::from_value(serde_json::json!({
                "round_id": "rd", "session": session, "kind": "qualifying", "entry_id": id,
                "position": position, "laps": 1, "best_lap_ms": null, "total_ms": 0, "dnf": false
            }))
            .unwrap()
        };
        let lines = [line("a", 1, 2), line("b", 1, 1), line("me", 1, 3), line("me", 2, 1)];
        let lines: Vec<&ResultLine> = lines.iter().collect();
        let order =
            |d: &LaunchDetail, setup: &str, lines: &[&ResultLine]| starting_grid(d, setup, lines).map(|g| g.order);
        let sent = r#"{"start_position": 2, "laps": 10}"#;
        assert_eq!(
            order(&detail, sent, &lines).unwrap(),
            ["a", "me", "b"],
            "the grid Pit Box sent"
        );
        let game = r#"{"start_position": null}"#;
        assert_eq!(
            order(&detail, game, &lines).unwrap(),
            ["b", "a", "me"],
            "the game's, from its qualifying"
        );
        assert!(
            order(&detail, game, &[]).is_none(),
            "a qualifying without result: unknown"
        );
        for setup in [sent, game] {
            assert!(
                order(&detail, setup, &lines[..3]).is_none(),
                "the race left on its grid, then simulated: it never started"
            );
        }
        detail.player_not_starting = true;
        assert_eq!(
            order(&detail, sent, &lines).unwrap(),
            ["a", "b"],
            "the player's car is no starter"
        );
        detail.sessions.pop();
        assert!(order(&detail, sent, &lines).is_none(), "no race in the launch");
    }

    /// CHAMP§14.4ter: a race the player leaves on its grid, after the
    /// qualifying of the same launch, gives no line — it has no result, it is
    /// not a race everyone retired from — while the qualifying counts.
    #[test]
    fn a_race_left_on_its_grid_gives_no_line() {
        let mut champ: Championship = serde_json::from_value(serde_json::json!({
            "id": "c", "name": "c", "ruleset_id": "builtin-gp-2025",
            "rounds": [], "entries": []
        }))
        .unwrap();
        champ.entries = vec![
            entry("me", true, "", "car_a", "1"),
            entry("x", false, "", "car_b", "blue"),
        ];
        let detail = LaunchDetail {
            championship_id: "c".into(),
            round_id: "r1".into(),
            entries: vec!["me".into(), "x".into()],
            sessions: vec![(SessionKind::OneLapQualifying, 2), (SessionKind::SprintRace, 3)],
            in_round: true,
            player_not_starting: false,
            formation_laps: 0,
        };
        let mut race = outcome(GameKind::Race, &[0, 1]);
        race.any_lap_begun = false;
        for s in &mut race.standings {
            (s.laps, s.best_lap_ms, s.total_ms, s.dnf) = (0, None, 0, true);
        }
        let result = SessionResult {
            track: "spa".into(),
            entries: vec![
                GameEntry {
                    driver_name: "Me".into(),
                    car_id: "car_a".into(),
                    skin: "1".into(),
                },
                GameEntry {
                    driver_name: "X".into(),
                    car_id: "car_b".into(),
                    skin: "blue".into(),
                },
            ],
            sessions: vec![outcome(GameKind::Qualifying, &[1, 0]), race],
        };
        let lines = lines_of(&champ, &detail, &result);
        assert!(
            lines.iter().all(|l| l.session == 2),
            "no line of the race left on its grid: {lines:?}"
        );
        assert_eq!(lines.len(), 2, "the qualifying keeps its two lines");
    }

    /// DISC§6.3: the formation lap of a rolling start is no racing lap: the
    /// race lines lose it, count their time from the green and their laps
    /// led again; a qualifying of the same launch is left as it was.
    #[test]
    fn a_rolling_start_result_drops_its_formation_lap() {
        let line = |session, kind, entry: &str, ends: Vec<u64>| ResultLine {
            round_id: "r1".into(),
            session,
            kind,
            entry_id: entry.into(),
            position: 1,
            laps: ends.len() as u32,
            best_lap_ms: None,
            total_ms: ends.last().copied().unwrap_or(0),
            dnf: false,
            laps_led: 0,
            lap_ends_ms: ends,
            second_best_lap_ms: None,
            stage_laps: Vec::new(),
            absent: false,
        };
        let mut lines = vec![
            line(1, SessionKind::Qualifying, "a", vec![90_000, 180_000]),
            // a crossed the line first at the end of the formation lap only.
            line(2, SessionKind::Race, "a", vec![99_000, 201_000, 301_000]),
            line(2, SessionKind::Race, "b", vec![100_000, 200_000, 300_000]),
        ];
        drop_formation_laps(&mut lines, 1);
        assert_eq!(lines[0].lap_ends_ms, [90_000, 180_000], "the qualifying untouched");
        assert_eq!(lines[1].laps, 2, "two racing laps");
        assert_eq!(lines[1].lap_ends_ms, [102_000, 202_000], "from the green");
        assert_eq!(lines[2].lap_ends_ms, [101_000, 201_000]);
        assert_eq!(lines[2].total_ms, 201_000, "the race time from the green");
        assert_eq!(lines[0].total_ms, 180_000, "the qualifying's time untouched");
        assert_eq!((lines[1].laps_led, lines[2].laps_led), (0, 2), "b led every racing lap");
    }

    /// DISC§14.4: in a heat of another group, the player's car runs because
    /// the game needs it, but their line is no result — the cars behind move
    /// up — while their qualifying of the same launch counts.
    #[test]
    fn a_heat_not_the_players_keeps_no_line_of_theirs() {
        let mut champ: Championship = serde_json::from_value(serde_json::json!({
            "id": "c", "name": "c", "ruleset_id": "builtin-gp-2025",
            "rounds": [], "entries": []
        }))
        .unwrap();
        champ.entries = vec![
            entry("me", true, "", "car_a", "1"),
            entry("x", false, "X", "car_b", "blue"),
            entry("y", false, "Y", "car_b", "red"),
        ];
        let detail = LaunchDetail {
            championship_id: "c".into(),
            round_id: "r1".into(),
            entries: vec!["me".into(), "x".into(), "y".into()],
            sessions: vec![(SessionKind::Qualifying, 1), (SessionKind::SprintRace, 3)],
            in_round: true,
            player_not_starting: true,
            formation_laps: 0,
        };
        let game = |name: &str, car: &str, skin: &str| GameEntry {
            driver_name: name.into(),
            car_id: car.into(),
            skin: skin.into(),
        };
        let result = SessionResult {
            track: "spa".into(),
            entries: vec![
                game("Me", "car_a", "1"),
                game("X", "car_b", "blue"),
                game("Y", "car_b", "red"),
            ],
            sessions: vec![
                outcome(GameKind::Qualifying, &[0, 1, 2]),
                outcome(GameKind::Race, &[1, 0, 2]),
            ],
        };
        let lines = lines_of(&champ, &detail, &result);
        let race: Vec<(&str, u32)> = lines
            .iter()
            .filter(|l| l.session == 3)
            .map(|l| (l.entry_id.as_str(), l.position))
            .collect();
        assert_eq!(race, [("x", 1), ("y", 2)], "the player left out, Y up to second");
        assert_eq!(
            lines.iter().filter(|l| l.session == 1).count(),
            3,
            "the qualifying counts"
        );

        // DISC§9.4: a knockout stage, a launch with no race of its own: the
        // player, already out, drove it for nothing.
        let stage = LaunchDetail {
            sessions: vec![(SessionKind::Qualifying, 4)],
            ..detail
        };
        let lines = lines_of(&champ, &stage, &result);
        let q: Vec<(&str, u32)> = lines.iter().map(|l| (l.entry_id.as_str(), l.position)).collect();
        assert_eq!(
            q,
            [("x", 1), ("y", 2)],
            "the player left out of the stage, the others up"
        );
    }

    /// DISC§13.2: back from a one-lap qualifying, the player's time is their
    /// one lap from the journal, the AI's are drawn and marked; without a
    /// journal the game's lines stay.
    #[test]
    fn a_one_lap_qualifying_is_completed_from_the_journal() {
        let dir = crate::testutil::temp_dir("champ-one-lap");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let mut champ = super::super::create(&conn, "Season").unwrap();
        champ.entries = vec![
            entry("me", true, "", "car", "1"),
            entry("a", false, "A", "car", "2"),
            entry("b", false, "B", "car", "3"),
        ];
        champ.rounds = vec![round_of(pitbox_championship::format::Template::GrandPrix)];
        overlay::save_championship(&conn, &champ, "t").unwrap();
        let game: Vec<StoredResult> = ["me", "a", "b"]
            .iter()
            .enumerate()
            .map(|(i, id)| StoredResult {
                id: format!("g{i}"),
                line: ResultLine {
                    round_id: "rd".into(),
                    session: 1,
                    kind: pitbox_championship::format::SessionKind::OneLapQualifying,
                    entry_id: (*id).into(),
                    position: i as u32 + 1,
                    laps: 3,
                    // The game's best: a lap after the one, then the AI's laps it made up.
                    best_lap_ms: Some(85_000 + i as u32),
                    total_ms: 0,
                    dnf: false,
                    laps_led: 0,
                    lap_ends_ms: Vec::new(),
                    second_best_lap_ms: None,
                    stage_laps: Vec::new(),
                    absent: false,
                },
                session_id: Some(7),
                launch_seed: None,
                recorded_at: "t".into(),
                simulated: false,
            })
            .collect();
        overlay::replace_launch_results(&conn, &champ.id, "rd", &[1], &game).unwrap();
        let detail = LaunchDetail {
            championship_id: champ.id.clone(),
            round_id: "rd".into(),
            entries: vec!["me".into(), "a".into(), "b".into()],
            sessions: vec![(pitbox_championship::format::SessionKind::OneLapQualifying, 1)],
            in_round: true,
            player_not_starting: false,
            formation_laps: 0,
        };
        let launch = Launch {
            id: 1,
            kind: crate::sessionlog::LaunchKind::Championship.as_str().into(),
            started_at: 0,
            ended_at: None,
            car_id: None,
            track_id: None,
            track_layout: None,
            cars: Vec::new(),
            setup: None,
            preset: None,
            detail: Some(serde_json::to_string(&detail).unwrap()),
        };
        let line_of = |id: &str| {
            overlay::list_championship_results(&conn, &champ.id)
                .unwrap()
                .into_iter()
                .find(|s| s.line.session == 1 && s.line.entry_id == id)
                .unwrap()
        };

        complete_one_lap(&conn, &dir, &launch).unwrap();
        assert_eq!(
            line_of("me").line.best_lap_ms,
            Some(85_000),
            "no journal: the game's lines stay"
        );

        let journals = dir.join("referee").join("journals").join(&champ.id);
        std::fs::create_dir_all(&journals).unwrap();
        std::fs::write(
            journals.join("rd-s1-20261210-120000.json"),
            format!(
                r#"{{"job":{{"championship_id":"{}","round_id":"rd","first":1,"entries":["me","a","b"],
                "sessions":[["one_lap_qualifying",1]],"sanctions":{{}}}},
                "events":[{{"kind":"one_lap","car":0,"session":0,"ms":90500,"valid":true}}]}}"#,
                champ.id
            ),
        )
        .unwrap();
        complete_one_lap(&conn, &dir, &launch).unwrap();
        let me = line_of("me");
        assert_eq!(
            me.line.best_lap_ms,
            Some(90_500),
            "the player's one lap, not the game's best"
        );
        assert!(!me.simulated, "the player's lap was run");
        let a = line_of("a");
        assert!(a.simulated, "an AI's time is drawn");
        assert_ne!(a.line.best_lap_ms, Some(85_001), "not the lap the game made up");
        assert_eq!(a.session_id, Some(7), "still the session the game wrote");
    }

    /// DISC§4.8: the laps the journal says the stages ended on go to the
    /// race's lines; an older result without them reads as the scheduled laps.
    #[test]
    fn the_stage_laps_come_from_the_journal_onto_the_races_lines() {
        let dir = crate::testutil::temp_dir("champ-stage-laps");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let mut champ = super::super::create(&conn, "Season").unwrap();
        champ.entries = vec![entry("me", true, "", "car", "1"), entry("a", false, "A", "car", "2")];
        champ.rounds = vec![round_of(pitbox_championship::format::Template::GrandPrix)];
        overlay::save_championship(&conn, &champ, "t").unwrap();
        let game: Vec<StoredResult> = ["me", "a"]
            .iter()
            .enumerate()
            .map(|(i, id)| StoredResult {
                id: format!("g{i}"),
                line: ResultLine {
                    round_id: "rd".into(),
                    session: 2,
                    kind: pitbox_championship::format::SessionKind::Race,
                    entry_id: (*id).into(),
                    position: i as u32 + 1,
                    laps: 12,
                    best_lap_ms: None,
                    total_ms: 1,
                    dnf: false,
                    laps_led: 0,
                    lap_ends_ms: Vec::new(),
                    second_best_lap_ms: None,
                    stage_laps: Vec::new(),
                    absent: false,
                },
                session_id: Some(7),
                launch_seed: None,
                recorded_at: "t".into(),
                simulated: false,
            })
            .collect();
        overlay::replace_launch_results(&conn, &champ.id, "rd", &[2], &game).unwrap();
        let stages = |conn: &Connection| -> Vec<Vec<u32>> {
            overlay::list_championship_results(conn, &champ.id)
                .unwrap()
                .into_iter()
                .map(|s| s.line.stage_laps)
                .collect()
        };
        assert_eq!(
            stages(&conn),
            [Vec::<u32>::new(), Vec::new()],
            "a result without them: the scheduled laps"
        );
        let detail = LaunchDetail {
            championship_id: champ.id.clone(),
            round_id: "rd".into(),
            entries: vec!["me".into(), "a".into()],
            sessions: vec![(pitbox_championship::format::SessionKind::Race, 2)],
            in_round: true,
            player_not_starting: false,
            formation_laps: 0,
        };
        let launch = Launch {
            id: 1,
            kind: crate::sessionlog::LaunchKind::Championship.as_str().into(),
            started_at: 0,
            ended_at: None,
            car_id: None,
            track_id: None,
            track_layout: None,
            cars: Vec::new(),
            setup: None,
            preset: None,
            detail: Some(serde_json::to_string(&detail).unwrap()),
        };
        complete_stages(&conn, &dir, &launch).unwrap();
        assert_eq!(
            stages(&conn),
            [Vec::<u32>::new(), Vec::new()],
            "no journal: nothing changes"
        );

        let journals = dir.join("referee").join("journals").join(&champ.id);
        std::fs::create_dir_all(&journals).unwrap();
        std::fs::write(
            journals.join("rd-s2-20261210-120000.json"),
            format!(
                r#"{{"job":{{"championship_id":"{}","round_id":"rd","first":2,"entries":["me","a"],
                "sessions":[["race",2]],"sanctions":{{}}}},
                "events":[{{"kind":"safety_car","car":0,"session":0,"lap":3,"reason":"stage","stage":1,"stage_lap":3}},
                          {{"kind":"safety_car","car":0,"session":0,"lap":5,"reason":"incident"}},
                          {{"kind":"safety_car","car":0,"session":0,"lap":8,"reason":"stage","stage":2,"stage_lap":7}}]}}"#,
                champ.id
            ),
        )
        .unwrap();
        complete_stages(&conn, &dir, &launch).unwrap();
        assert_eq!(
            stages(&conn),
            [vec![3, 7], vec![3, 7]],
            "the leader's lap each stage ended on, an ordinary caution not one of them"
        );

        // DISC§6.3: the game counts the formation lap, the lines do not: read
        // as noted, a stage was scored a lap after its end.
        let file = journals.join("rd-s2-20261210-120000.json");
        let rolling = std::fs::read_to_string(&file)
            .unwrap()
            .replace(r#""sanctions":{}"#, r#""sanctions":{"rolling_start":true}"#);
        std::fs::write(&file, rolling).unwrap();
        complete_stages(&conn, &dir, &launch).unwrap();
        assert_eq!(
            stages(&conn),
            [vec![2, 6], vec![2, 6]],
            "racing laps after a rolling start"
        );
    }

    /// CHAMP§14.4ter: a race left without a lap, simulated on the player's
    /// choice, gets every car's line marked as simulated and the season goes
    /// on; a race run to the end is not simulated over.
    #[test]
    fn a_left_race_is_simulated_once_chosen_and_a_run_one_is_not() {
        let dir = crate::testutil::temp_dir("champ-simulate");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let mut champ = super::super::create(&conn, "Season").unwrap();
        champ.entries = vec![
            entry("me", true, "", "car", "1"),
            entry("a", false, "A", "car", "2"),
            entry("b", false, "B", "car", "3"),
        ];
        // A second round: the season goes on after the first (CHAMP§14.4bis).
        let mut next = round_of(pitbox_championship::format::Template::GrandPrix);
        next.id = "rd2".into();
        champ.rounds = vec![round_of(pitbox_championship::format::Template::GrandPrix), next];
        overlay::save_championship(&conn, &champ, "t").unwrap();

        simulate(&conn, &champ.id, "rd", 2).unwrap();
        let race: Vec<StoredResult> = overlay::list_championship_results(&conn, &champ.id)
            .unwrap()
            .into_iter()
            .filter(|s| s.line.session == 2)
            .collect();
        assert_eq!(race.len(), 3, "every car classified");
        assert!(
            race.iter().all(|s| s.simulated && s.session_id.is_none()),
            "marked, never in the history"
        );
        let after = overlay::load_championship(&conn, &champ.id).unwrap().unwrap();
        assert_eq!(
            after.state,
            ChampionshipState::Active,
            "a draft becomes active, like after a race run"
        );

        assert!(
            simulate(&conn, &champ.id, "rd", 2).is_err(),
            "a complete race is not drawn again"
        );
        assert!(
            simulate(&conn, &champ.id, "rd", 1).is_err(),
            "a qualifying is never simulated"
        );
    }

    /// CHAMP§14.4bis: a round skipped has every race drawn on a grid from the
    /// standings, the player last and without points; the race already run
    /// keeps its lines, and nothing enters the history of sessions.
    #[test]
    fn a_round_skipped_draws_the_races_it_has_left() {
        use pitbox_championship::format::Template;
        let dir = crate::testutil::temp_dir("champ-skip");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig::default();
        let mut champ = super::super::create(&conn, "Season").unwrap();
        champ.entries = vec![
            entry("me", true, "", "car", "1"),
            entry("a", false, "A", "car", "2"),
            entry("b", false, "B", "car", "3"),
        ];
        let mut next = round_of(Template::GrandPrix);
        next.id = "rd2".into();
        champ.rounds = vec![round_of(Template::TouringTwoRaces), next];
        overlay::save_championship(&conn, &champ, "t").unwrap();
        assert_eq!(
            skip_round(&conn, &cfg, &champ.id, "rd"),
            Err(crate::errors::CHAMPIONSHIP_ROUND_BLOCKED.to_string()),
            "the entries' car is not installed"
        );
        overlay::upsert_mod(&conn, "car", "Car", None, None, "h", None, "t").unwrap();
        // The first race run in the game: its lines stay.
        let run: Vec<StoredResult> = ["b", "me", "a"]
            .iter()
            .enumerate()
            .map(|(i, id)| StoredResult {
                id: super::super::new_id("res"),
                line: ResultLine {
                    round_id: "rd".into(),
                    session: 2,
                    kind: SessionKind::Race,
                    entry_id: (*id).into(),
                    position: i as u32 + 1,
                    laps: 10,
                    best_lap_ms: Some(90_000),
                    total_ms: 900_000 + i as u64 * 1000,
                    dnf: false,
                    laps_led: 0,
                    lap_ends_ms: Vec::new(),
                    second_best_lap_ms: None,
                    stage_laps: Vec::new(),
                    absent: false,
                },
                session_id: None,
                launch_seed: None,
                recorded_at: "t".into(),
                simulated: false,
            })
            .collect();
        overlay::replace_launch_results(&conn, &champ.id, "rd", &[2], &run).unwrap();

        // The track "spa" is not installed: the game could not launch it.
        skip_round(&conn, &cfg, &champ.id, "rd").unwrap();
        skip_round(&conn, &cfg, &champ.id, "rd2").unwrap();
        let all = overlay::list_championship_results(&conn, &champ.id).unwrap();
        let of = |round: &str, session: usize| -> Vec<&StoredResult> {
            all.iter()
                .filter(|s| s.line.round_id == round && s.line.session == session)
                .collect()
        };
        assert!(of("rd", 2).iter().all(|s| !s.simulated), "the race run is untouched");
        for race in [of("rd", 3), of("rd2", 2)] {
            assert_eq!(race.len(), 3, "every car once");
            assert!(race.iter().all(|s| s.simulated && s.session_id.is_none()));
            let me = race.iter().find(|s| s.line.entry_id == "me").unwrap();
            assert!(me.line.dnf && me.line.laps == 0 && me.line.absent, "not at the start");
        }
        assert!(
            all.iter().all(|s| s.line.kind == SessionKind::Race),
            "no qualifying is made up"
        );
        assert_eq!(
            super::super::load(&conn, &champ.id).unwrap().state,
            ChampionshipState::Finished,
            "the last round skipped ends the season"
        );
    }

    /// A base in memory, with the car every entry drives.
    fn base_in_memory() -> Connection {
        let conn = overlay::open(Path::new(":memory:")).unwrap();
        overlay::upsert_mod(&conn, "car", "Car", None, None, "h", None, "t").unwrap();
        conn
    }

    /// A season of one round under `ruleset`, its advised weekend.
    fn advised_season(conn: &Connection, ruleset: &Ruleset) -> Championship {
        let mut champ = super::super::create(conn, "Season").unwrap();
        champ.ruleset_id = ruleset.id.clone();
        champ.settings = pitbox_championship::recommended::advised(ruleset);
        champ.rounds = vec![round_of(pitbox_championship::format::Template::GrandPrix)];
        champ.rounds[0].sessions = champ.settings.format.clone();
        champ
    }

    /// The season's round emptied, then skipped with `cars` cars, spread over
    /// the ruleset's classes, and `seed`: its results, or what went wrong.
    fn skipped(
        conn: &Connection,
        champ: &mut Championship,
        ruleset: &Ruleset,
        cars: usize,
        seed: u64,
    ) -> Result<Vec<StoredResult>, String> {
        let classes = &ruleset.car_classes;
        champ.entries = (0..cars)
            .map(|i| Entry {
                car_class: (!classes.is_empty()).then(|| classes[i % classes.len()].id.clone()),
                ..entry(&format!("e{i}"), i == 1, "", "car", &i.to_string())
            })
            .collect();
        champ.rounds[0].weather_seed = seed;
        overlay::save_championship(conn, champ, "t").unwrap();
        let every: Vec<usize> = (0..champ.rounds[0].sessions.len()).collect();
        overlay::replace_launch_results(conn, &champ.id, "rd", &every, &[]).unwrap();
        skip_round(conn, &AppConfig::default(), &champ.id, "rd")?;
        let stored = overlay::list_championship_results(conn, &champ.id).unwrap();
        let left = left_now(conn, champ);
        if !left.is_empty() || super::super::load(conn, &champ.id)?.state != ChampionshipState::Finished {
            return Err(format!("races {left:?} left"));
        }
        Ok(stored)
    }

    /// The races the round still has, as its screen reads them.
    fn left_now(conn: &Connection, champ: &Championship) -> Vec<usize> {
        let ruleset = super::super::season_ruleset(conn, champ);
        let stored = overlay::list_championship_results(conn, &champ.id).unwrap();
        let lines = super::super::result_lines(conn, &champ.id).unwrap();
        let empty = pitbox_championship::simulate::empty_races(champ, &ruleset, &lines, &[], 0);
        races_left(champ, &stored, &empty, 0)
    }

    /// CHAMP§14.4bis: whatever the ruleset and the field, a round is skipped in
    /// one go and nothing is left to run. A repechage every kart went past has
    /// nobody to draw: it stops nothing.
    #[test]
    fn a_round_is_skipped_under_every_shipped_ruleset_from_4_to_40_cars() {
        let rulesets = pitbox_championship::ruleset::builtins();
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
        let failed: Vec<String> = std::thread::scope(|s| {
            let parts: Vec<_> = (0..threads)
                .map(|part| {
                    let mine = rulesets.iter().skip(part).step_by(threads);
                    s.spawn(move || {
                        let conn = base_in_memory();
                        let mut failed = Vec::new();
                        for ruleset in mine {
                            let mut champ = advised_season(&conn, ruleset);
                            for cars in 4..=40 {
                                if let Err(e) = skipped(&conn, &mut champ, ruleset, cars, cars as u64) {
                                    failed.push(format!("{}, {cars} cars: {e}", ruleset.id));
                                }
                            }
                            // An entry's id is unique in a base.
                            overlay::delete_championship(&conn, &champ.id).unwrap();
                        }
                        failed
                    })
                })
                .collect();
            parts.into_iter().flat_map(|p| p.join().unwrap()).collect()
        });
        assert!(failed.is_empty(), "{} rounds not skipped: {failed:#?}", failed.len());
    }

    /// CHAMP§14.4ter: a race drawn is run, even when a small old field loses
    /// every car before the flag; one the player left before it is still theirs
    /// to run again or to simulate, once.
    #[test]
    fn a_race_drawn_short_of_its_distance_is_run_and_one_left_is_not() {
        for id in ["builtin-group-c-1982", "builtin-german-touring-1984"] {
            let ruleset = pitbox_championship::ruleset::builtin_by_id(id).unwrap();
            let conn = base_in_memory();
            let mut champ = advised_season(&conn, &ruleset);
            let mut short = None;
            for seed in 0..60 {
                let stored =
                    skipped(&conn, &mut champ, &ruleset, 4, seed).unwrap_or_else(|e| panic!("{id}, seed {seed}: {e}"));
                let race = stored.iter().map(|s| s.line.session).max().unwrap();
                let laps = pitbox_championship::simulate::race_laps(&champ, 0, race);
                let of: Vec<StoredResult> = stored.into_iter().filter(|s| s.line.session == race).collect();
                if of.iter().all(|s| s.line.laps < laps) && of.iter().any(|s| s.line.laps > 0) {
                    short = Some((race, of));
                    break;
                }
            }
            let (race, mut lines) = short.expect("some season loses its four cars");
            assert_eq!(
                simulate(&conn, &champ.id, "rd", race),
                Err(crate::errors::CHAMPIONSHIP_RACE_NOT_LEFT.to_string()),
                "{id}: drawn once"
            );
            for l in &mut lines {
                l.simulated = false;
            }
            overlay::replace_launch_results(&conn, &champ.id, "rd", &[race], &lines).unwrap();
            assert_eq!(
                left_now(&conn, &champ),
                [race],
                "{id}: the same lines from the game: left"
            );
            simulate(&conn, &champ.id, "rd", race).unwrap();
            assert!(left_now(&conn, &champ).is_empty(), "{id}: simulated, run");
        }
    }

    /// DISC§18.4: once the qualifying is in, the heats the player does not
    /// run are drawn, marked as simulated, up to the next one they run; a
    /// qualifying run again draws them again, and a heat drawn before that has
    /// become the player's is left for them to run.
    #[test]
    fn heats_without_the_player_are_drawn_up_to_their_next() {
        use pitbox_championship::format::Template;
        let dir = crate::testutil::temp_dir("champ-ahead");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let mut champ = super::super::create(&conn, "Season").unwrap();
        champ.ruleset_id = "builtin-karting-international_ok".into();
        champ.entries = (0..8)
            .map(|i| match i {
                0 => entry("me", true, "", "car", "0"),
                _ => entry(&format!("a{i}"), false, "", "car", &i.to_string()),
            })
            .collect();
        champ.rounds = vec![round_of(Template::KartingInternational)];
        overlay::save_championship(&conn, &champ, "t").unwrap();
        let qualify = |order: &[&str]| {
            let lines: Vec<StoredResult> = order
                .iter()
                .enumerate()
                .map(|(i, id)| StoredResult {
                    id: format!("q-{id}"),
                    line: ResultLine {
                        round_id: "rd".into(),
                        session: 1,
                        kind: SessionKind::Qualifying,
                        entry_id: (*id).into(),
                        position: i as u32 + 1,
                        laps: 5,
                        best_lap_ms: Some(50_000 + i as u32 * 100),
                        total_ms: 0,
                        dnf: false,
                        laps_led: 0,
                        lap_ends_ms: Vec::new(),
                        second_best_lap_ms: None,
                        stage_laps: Vec::new(),
                        absent: false,
                    },
                    session_id: Some(1),
                    launch_seed: None,
                    recorded_at: "t".into(),
                    simulated: false,
                })
                .collect();
            overlay::replace_launch_results(&conn, &champ.id, "rd", &[1], &lines).unwrap();
            simulate_ahead(&conn, &champ, "rd", "t").unwrap();
        };
        let drawn = || -> Vec<usize> {
            let mut ranks: Vec<usize> = overlay::list_championship_results(&conn, &champ.id)
                .unwrap()
                .into_iter()
                .filter(|s| s.simulated)
                .map(|s| s.line.session)
                .collect();
            ranks.sort();
            ranks.dedup();
            ranks
        };
        // Third: group C, which first races in the second heat (C against D).
        qualify(&["a1", "a2", "me", "a3", "a4", "a5", "a6", "a7"]);
        assert_eq!(drawn(), [2], "A against B drawn, the player's own heat next");
        let heat = overlay::list_championship_results(&conn, &champ.id).unwrap();
        let heat: Vec<&StoredResult> = heat.iter().filter(|s| s.line.session == 2).collect();
        assert_eq!(heat.len(), 4, "groups A and B, two cars each");
        assert!(heat.iter().all(|s| s.session_id.is_none() && s.line.entry_id != "me"));
        // First again: group A, whose first heat is that one.
        qualify(&["me", "a1", "a2", "a3", "a4", "a5", "a6", "a7"]);
        assert!(drawn().is_empty(), "the heat drawn before is now the player's to run");
    }
}
