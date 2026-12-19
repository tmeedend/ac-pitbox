//! A championship launch coming back from the game (CHAMP§9.3, CHAMP§14.4): the
//! sessions the game wrote become result lines of the round, and the season
//! moves on.

use pitbox_championship::format::SessionKind;
use pitbox_championship::model::{Championship, ChampionshipState, Entry, ResultLine};
use pitbox_championship::ruleset::Ruleset;
use rusqlite::Connection;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::launch::LaunchDetail;
use crate::overlay::{self, Launch, StoredResult};
use crate::raceresult::{PlayerLap, SessionKind as GameKind, SessionResult};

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
        for (l, led) in race.iter_mut().zip(crate::raceresult::laps_led(&ends)) {
            l.laps_led = led;
        }
    }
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

/// DISC§6.6: the qualifying laps the referee lost the player (four wheels out
/// before 2016, where the game counted no cut), struck from the lines the
/// game's file gave once they are saved: the player's best and second best
/// from the laps left, the session ordered again. The game's own
/// classification is not touched. Nothing without a journal or a lap lost.
pub fn strike_lost_laps(conn: &Connection, data_dir: &Path, launch: &Launch) -> Result<(), String> {
    if launch.kind != crate::sessionlog::LaunchKind::Championship.as_str() {
        return Ok(());
    }
    let detail: LaunchDetail = serde_json::from_str(launch.detail.as_deref().unwrap_or_default())
        .map_err(|e| format!("championship launch {}: detail unreadable ({e})", launch.id))?;
    let first = detail.session_ranks().first().copied().unwrap_or(0);
    let lost = super::referee::lost_laps(
        data_dir,
        &detail.championship_id,
        &detail.round_id,
        first,
        launch.started_at,
    );
    if lost.is_empty() {
        return Ok(());
    }
    let Some(game) = overlay::session_of_launch(conn, launch.id)
        .map_err(|e| e.to_string())?
        .and_then(|r| serde_json::from_str::<SessionResult>(&r.result).ok())
    else {
        return Ok(());
    };
    let champ = overlay::load_championship(conn, &detail.championship_id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::CHAMPIONSHIP_NOT_FOUND)?;
    let Some(player) = detail
        .entries
        .first()
        .filter(|id| champ.entry(id).is_some_and(|e| e.is_player))
    else {
        return Ok(());
    };
    let all = overlay::list_championship_results(conn, &champ.id).map_err(|e| e.to_string())?;
    let (mut stored, mut ranks) = (Vec::new(), Vec::new());
    for (index, laps) in &lost {
        // shortcut: the journal's session index is taken as the game file's,
        // every session of the launch written in order; upgrade if a file
        // ever leaves one out.
        let (Some(&(kind, rank)), Some(outcome)) = (detail.sessions.get(*index), game.sessions.get(*index)) else {
            continue;
        };
        if !kind.is_qualifying() || kind == SessionKind::OneLapQualifying {
            continue;
        }
        let mut mine: Vec<StoredResult> = all
            .iter()
            .filter(|s| s.line.round_id == detail.round_id && s.line.session == rank)
            .cloned()
            .collect();
        let mut lines: Vec<ResultLine> = mine.iter().map(|s| s.line.clone()).collect();
        strike(&mut lines, player, bests_without(&outcome.player_laps, laps));
        for (s, line) in mine.iter_mut().zip(lines) {
            s.line = line;
        }
        stored.extend(mine);
        ranks.push(rank);
    }
    if ranks.is_empty() {
        return Ok(());
    }
    keep(conn, &champ, &detail.round_id, &ranks, &stored, &super::now())
}

/// The best and second best of the player's laps, a cut one (as the game's
/// `bestLaps`) and the `lost` ones left out, counted from 0 in the order
/// driven.
fn bests_without(laps: &[PlayerLap], lost: &BTreeSet<u32>) -> (Option<u32>, Option<u32>) {
    let mut times: Vec<u32> = laps
        .iter()
        .enumerate()
        .filter(|(i, l)| l.cuts == 0 && !lost.contains(&(*i as u32)))
        .filter_map(|(_, l)| l.time_ms)
        .collect();
    times.sort_unstable();
    (times.first().copied(), times.get(1).copied())
}

/// One qualifying's lines with the player's times replaced, in order again:
/// the fastest first, the cars without a time after, in the game's order.
fn strike(lines: &mut [ResultLine], player: &str, (best, second): (Option<u32>, Option<u32>)) {
    for l in lines.iter_mut().filter(|l| l.entry_id == player) {
        (l.best_lap_ms, l.second_best_lap_ms) = (best, second);
    }
    let mut order: Vec<(Option<u32>, u32, usize)> = lines
        .iter()
        .enumerate()
        .map(|(i, l)| (l.best_lap_ms, l.position, i))
        .collect();
    order.sort_by_key(|&(best, position, _)| (best.is_none(), best, position));
    for (place, (_, _, i)) in order.into_iter().enumerate() {
        lines[i].position = place as u32 + 1;
    }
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

/// Completes the race at (`round_id`, `rank`) by a draw, on the player's
/// choice (CHAMP§14.4ter): its lines replace what the race left, marked as
/// simulated, and the season follows. Refused for a race run to the end.
pub fn simulate(conn: &Connection, championship_id: &str, round_id: &str, rank: usize) -> Result<(), String> {
    use pitbox_championship::simulate::{race_run, simulate_race, RaceRun};
    let champ = overlay::load_championship(conn, championship_id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::CHAMPIONSHIP_NOT_FOUND)?;
    let round = champ
        .rounds
        .iter()
        .position(|r| r.id == round_id)
        .ok_or_else(|| format!("championship {championship_id}: no round {round_id}"))?;
    let is_race = champ.rounds[round]
        .weekend(&champ.settings)
        .get(rank)
        .is_some_and(|s| s.kind.is_race());
    if !is_race {
        return Err(format!("round {round_id}: session {rank} is not a race"));
    }
    let ruleset = super::season_ruleset(conn, &champ);
    let classed = super::classes::with_deduced(conn, &champ, &ruleset);
    let results = super::result_lines(conn, &champ.id)?;
    if race_run(&classed, &results, round, rank) == RaceRun::Complete {
        return Err(format!("round {round_id}: race {rank} already run to the end"));
    }
    let penalties = overlay::list_championship_penalties(conn, &champ.id).map_err(|e| e.to_string())?;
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
    /// DISC§6.6: a qualifying lap the referee lost is struck from the
    /// player's times, a cut one too, and the session ordered again; the
    /// cars without a time stay last in the game's order.
    #[test]
    fn a_lost_qualifying_lap_is_struck_and_the_session_reordered() {
        let lap = |ms, cuts| PlayerLap {
            time_ms: Some(ms),
            cuts,
        };
        let laps = [
            lap(95_000, 0),
            lap(88_000, 0),
            lap(87_000, 1),
            lap(90_000, 0),
            lap(91_000, 0),
        ];
        assert_eq!(
            bests_without(&laps, &BTreeSet::from([1])),
            (Some(90_000), Some(91_000)),
            "the lost lap and the cut one left out"
        );
        let line = |entry: &str, position, best| ResultLine {
            round_id: "r1".into(),
            session: 1,
            kind: SessionKind::Qualifying,
            entry_id: entry.into(),
            position,
            laps: 5,
            best_lap_ms: best,
            total_ms: 0,
            dnf: false,
            laps_led: 0,
            lap_ends_ms: Vec::new(),
            second_best_lap_ms: None,
        };
        let mut lines = vec![
            line("me", 1, Some(88_000)),
            line("a", 2, Some(89_000)),
            line("none", 3, None),
            line("b", 4, Some(92_000)),
        ];
        strike(&mut lines, "me", (Some(90_000), Some(91_000)));
        let order: Vec<(&str, u32)> = lines.iter().map(|l| (l.entry_id.as_str(), l.position)).collect();
        assert_eq!(
            order,
            vec![("me", 2), ("a", 1), ("none", 4), ("b", 3)],
            "ordered by best lap again"
        );
        assert_eq!(
            lines[0].second_best_lap_ms,
            Some(91_000),
            "the second best from the laps left"
        );
    }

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
