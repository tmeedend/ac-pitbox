//! Championships, teams and rulesets in the base (CHAMP§3, CHAMP§12).
//!
//! A championship is read and written whole — the season row, its rounds with
//! their launches and sessions, its entries — inside one savepoint, so a save
//! never leaves half a season. Results and penalties are written apart, as
//! they come: a result per car of a session run, a penalty per decision.

use chrono::Datelike;
use pitbox_championship::model::{
    Championship, ChampionshipState, Entry, Penalty, PenaltyKind, PenaltySource, ResultLine, Round, Session, Team,
};
use pitbox_championship::ruleset::Ruleset;
use pitbox_championship::weekend::LegacyLaunch;
use pitbox_weather::archive::WeatherArchive;
use rusqlite::OptionalExtension;

use super::*;

fn json<T: Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap_or_else(|e| {
        log::warn!("championship: a value did not serialize ({e})");
        "null".into()
    })
}

/// A JSON column read back; a value an older or newer build wrote that does
/// not read falls back on the default, with a trace.
fn parse<T: serde::de::DeserializeOwned + Default>(raw: &str, what: &str) -> T {
    serde_json::from_str(raw).unwrap_or_else(|e| {
        log::warn!("championship: {what} unreadable, defaults used ({e})");
        T::default()
    })
}

fn sql_err(e: impl std::fmt::Display) -> rusqlite::Error {
    rusqlite::Error::ToSqlConversionFailure(e.to_string().into())
}

/// What the list of championships shows (CHAMP§14.1).
#[derive(Debug, Clone, Serialize)]
pub struct ChampionshipSummary {
    pub id: String,
    pub name: String,
    pub author: String,
    pub state: ChampionshipState,
    pub rounds: usize,
    pub entries: usize,
    pub has_image: bool,
    pub updated_at: String,
    /// The AI client that proposed it, when the connector did (MCP§5).
    pub proposed_by: Option<String>,
}

pub fn list_championships(conn: &Connection) -> rusqlite::Result<Vec<ChampionshipSummary>> {
    let mut stmt = conn.prepare(
        "SELECT c.id, c.name, c.author, c.state, c.image IS NOT NULL, c.updated_at, c.proposed_by,
                (SELECT COUNT(*) FROM championship_round r WHERE r.championship_id = c.id),
                (SELECT COUNT(*) FROM championship_entry e WHERE e.championship_id = c.id)
         FROM championship c ORDER BY c.updated_at DESC",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(ChampionshipSummary {
            id: r.get(0)?,
            name: r.get(1)?,
            author: r.get(2)?,
            state: ChampionshipState::parse(&r.get::<_, String>(3)?),
            has_image: r.get(4)?,
            updated_at: r.get(5)?,
            proposed_by: r.get(6)?,
            rounds: r.get::<_, i64>(7)? as usize,
            entries: r.get::<_, i64>(8)? as usize,
        })
    })?;
    rows.collect()
}

/// A draft the AI connector wrote (MCP§5): who proposed it, and the digest of
/// the season as written then.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Proposal {
    pub client: String,
    pub digest: String,
}

/// `None` for a championship the user made, or one that does not exist.
pub fn championship_proposal(conn: &Connection, id: &str) -> rusqlite::Result<Option<Proposal>> {
    conn.query_row(
        "SELECT proposed_by, proposed_digest FROM championship WHERE id = ?1",
        [id],
        |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, Option<String>>(1)?)),
    )
    .optional()
    .map(|row| match row {
        Some((Some(client), Some(digest))) => Some(Proposal { client, digest }),
        _ => None,
    })
}

/// Marks a saved championship as proposed by `client`, as it stands now.
/// `save_championship` never touches these columns: the mark survives the
/// user's edits, and only the digest tells they happened.
pub fn set_championship_proposal(conn: &Connection, id: &str, proposal: &Proposal) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE championship SET proposed_by = ?2, proposed_digest = ?3 WHERE id = ?1",
        params![id, proposal.client, proposal.digest],
    )?;
    Ok(())
}

/// Where an AI assistant said a piece of content a draft lacks can be found
/// (MCP§8). Never downloaded by itself: it goes to the list of links, where
/// the user decides (§4.8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposedSource {
    /// `car` or `track`.
    pub kind: String,
    pub id: String,
    /// What the assistant called it.
    pub name: String,
    pub url: String,
    /// The assistant that proposed it.
    pub client: String,
}

/// Empty for a championship without sources, or one that does not exist.
pub fn championship_sources(conn: &Connection, id: &str) -> rusqlite::Result<Vec<ProposedSource>> {
    let raw: Option<String> = conn
        .query_row("SELECT proposed_sources FROM championship WHERE id = ?1", [id], |r| {
            r.get(0)
        })
        .optional()?
        .flatten();
    Ok(raw.map(|r| parse(&r, "proposed sources")).unwrap_or_default())
}

/// Replaces the sources of a championship; none clears them.
pub fn set_championship_sources(conn: &Connection, id: &str, sources: &[ProposedSource]) -> rusqlite::Result<()> {
    let value = (!sources.is_empty()).then(|| json(&sources));
    conn.execute(
        "UPDATE championship SET proposed_sources = ?2 WHERE id = ?1",
        params![id, value],
    )?;
    Ok(())
}

/// The year a season is dated by when it says none (CHAMP§5.6): the most
/// recent model year of its cars in the library, else of its tracks, else
/// this year.
pub fn calendar_year(conn: &Connection, c: &Championship) -> i32 {
    let most_recent = |kind: &str, ids: Vec<&str>| -> Option<i32> {
        ids.into_iter()
            .filter_map(|id| {
                conn.query_row(
                    "SELECT year FROM mods WHERE id_interne = ?1 AND kind = ?2",
                    params![id, kind],
                    |r| r.get::<_, Option<i64>>(0),
                )
                .ok()
                .flatten()
            })
            .filter(|y| (1886..=9999).contains(y))
            .max()
            .map(|y| y as i32)
    };
    let cars = most_recent("Car", c.entries.iter().map(|e| e.car_id.as_str()).collect());
    let tracks = most_recent("Track", c.rounds.iter().map(|r| r.track_id.as_str()).collect());
    pitbox_championship::calendar::default_year(cars, tracks, chrono::Local::now().year())
}

pub fn load_championship(conn: &Connection, id: &str) -> rusqlite::Result<Option<Championship>> {
    let head = conn
        .query_row(
            "SELECT name, description, author, state, ruleset_id, team_ids, settings, generator, source, notes
             FROM championship WHERE id = ?1",
            [id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, Option<String>>(7)?,
                    r.get::<_, Option<String>>(8)?,
                    r.get::<_, String>(9)?,
                ))
            },
        )
        .optional()?;
    let Some((name, description, author, state, ruleset_id, team_ids, settings, generator, source, notes)) = head
    else {
        return Ok(None);
    };
    let mut c = Championship {
        id: id.to_string(),
        name,
        description,
        notes,
        author,
        state: ChampionshipState::parse(&state),
        ruleset_id,
        team_ids: parse(&team_ids, "team order"),
        settings: parse(&settings, "season settings"),
        generator: generator.and_then(|g| serde_json::from_str(&g).ok()),
        source: source.and_then(|s| serde_json::from_str(&s).ok()),
        rounds: load_rounds(conn, id)?,
        entries: load_entries(conn, id)?,
    };
    // A season saved by an older version, or not touched since a library
    // change: shown dated and in order (CHAMP§5.6), written at its next save.
    let year = calendar_year(conn, &c);
    pitbox_championship::calendar::settle(&mut c, year);
    Ok(Some(c))
}

fn load_rounds(conn: &Connection, championship: &str) -> rusqlite::Result<Vec<Round>> {
    let mut stmt = conn.prepare(
        "SELECT id, track_id, track_layout, date, name, overrides, weather_seed, format_overridden,
                real_weather, date_note, days, event, teammate_qualifying, points_factor, real_date
         FROM championship_round WHERE championship_id = ?1 ORDER BY rank",
    )?;
    let rows = stmt.query_map([championship], |r| {
        Ok(Round {
            id: r.get(0)?,
            track_id: r.get(1)?,
            track_layout: r.get(2)?,
            date: r.get(3)?,
            date_note: r.get(9)?,
            real_date: r.get(14)?,
            name: r.get(4)?,
            overrides: parse(&r.get::<_, String>(5)?, "round overrides"),
            weather_seed: r.get::<_, String>(6)?.parse().unwrap_or(0),
            format_overridden: r.get(7)?,
            real_weather: r
                .get::<_, Option<String>>(8)?
                .and_then(|raw| parse::<Option<_>>(&raw, "round real weather")),
            days: parse(&r.get::<_, String>(10)?, "round day overrides"),
            sessions: Vec::new(),
            event: r.get(11)?,
            teammate_qualifying: r
                .get::<_, Option<String>>(12)?
                .and_then(|raw| parse::<Option<_>>(&raw, "round teammate qualifying")),
            // A decimal since DISC§4.2 halves a round; the column, declared
            // INTEGER by an earlier version, keeps a REAL as written and
            // reads its whole numbers back as they were.
            points_factor: r.get::<_, Option<f64>>(13)?.map(|f| f.max(0.0)),
        })
    })?;
    let mut rounds: Vec<Round> = rows.collect::<rusqlite::Result<_>>()?;
    for round in &mut rounds {
        if has_legacy_sessions(conn, &round.id)? {
            let (sessions, days) = pitbox_championship::weekend::flatten(&load_legacy_launches(conn, &round.id)?);
            round.sessions = sessions;
            round.days = days;
        } else {
            round.sessions = load_sessions(conn, &round.id)?;
        }
    }
    Ok(rounds)
}

/// A session row: kind, length, grid, then day and start when they exist.
fn session_row(r: &rusqlite::Row) -> rusqlite::Result<Session> {
    let kind: String = r.get(0)?;
    Ok(Session {
        kind: serde_json::from_value(serde_json::Value::String(kind)).map_err(sql_err)?,
        duration: r.get::<_, Option<i64>>(1)?.map(|d| d.max(0) as u32),
        grid: r
            .get::<_, Option<String>>(2)?
            .and_then(|g| serde_json::from_str(&g).ok()),
        day: r
            .get::<_, Option<i64>>(3)?
            .map(|d| d.clamp(i64::from(i32::MIN), 0) as i32),
        start_hours: r.get::<_, Option<f64>>(4)?.map(|h| h as f32),
        groups: r.get::<_, Option<i64>>(5)?.map(|g| g.max(0) as u32),
        placed: r
            .get::<_, Option<String>>(6)?
            .and_then(|p| serde_json::from_value(serde_json::Value::String(p)).ok()),
    })
}

fn load_sessions(conn: &Connection, round: &str) -> rusqlite::Result<Vec<Session>> {
    let mut stmt = conn.prepare(
        "SELECT kind, duration, grid, day, start_hours, groups, placed FROM championship_session
         WHERE round_id = ?1 ORDER BY round_rank",
    )?;
    let rows = stmt.query_map([round], session_row)?;
    rows.collect()
}

/// Whether the round is still stored launch by launch, by an earlier version.
fn has_legacy_sessions(conn: &Connection, round: &str) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM championship_session WHERE round_id = ?1 AND round_rank IS NULL)",
        [round],
        |r| r.get(0),
    )
}

/// The launches of a round as an earlier version stored them (CHAMP§3).
fn load_legacy_launches(conn: &Connection, round: &str) -> rusqlite::Result<Vec<LegacyLaunch>> {
    let mut stmt = conn.prepare("SELECT rank, overrides FROM championship_launch WHERE round_id = ?1 ORDER BY rank")?;
    let heads: Vec<(i64, String)> = stmt
        .query_map([round], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut sessions = conn.prepare(
        "SELECT kind, duration, grid, NULL, NULL, NULL, NULL FROM championship_session
         WHERE round_id = ?1 AND launch_rank = ?2 ORDER BY rank",
    )?;
    heads
        .into_iter()
        .map(|(rank, overrides)| {
            let list = sessions
                .query_map(params![round, rank], session_row)?
                .collect::<rusqlite::Result<_>>()?;
            Ok(LegacyLaunch {
                overrides: parse(&overrides, "launch overrides"),
                sessions: list,
            })
        })
        .collect()
}

/// Results, penalties and launch journals of an earlier version named a
/// session by its launch and its place in it; they now name it by its rank in
/// the round (CHAMP§3). Converted once, while the rounds are still stored
/// launch by launch: a round is only stored otherwise once saved, which
/// cannot come before this runs at startup.
pub(super) fn migrate_session_ranks(conn: &Connection) -> rusqlite::Result<()> {
    for table in ["championship_result", "championship_penalty"] {
        conn.execute(
            &format!(
                "UPDATE {table} SET round_session = session_rank + (
                     SELECT count(*) FROM championship_session s
                     WHERE s.round_id = {table}.round_id AND s.launch_rank < {table}.launch_rank
                       AND s.round_rank IS NULL)
                 WHERE round_session IS NULL"
            ),
            [],
        )?;
    }
    let mut stmt =
        conn.prepare("SELECT id, detail FROM launch_log WHERE detail LIKE '%\"championship_id\"%' AND detail NOT LIKE '%\"in_round\"%'")?;
    let old: Vec<(i64, String)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (id, raw) in old {
        let Ok(mut detail) = serde_json::from_str::<serde_json::Value>(&raw) else {
            continue;
        };
        let round = detail["round_id"].as_str().unwrap_or_default().to_string();
        let launch = detail["launch"].as_u64().unwrap_or(0) as i64;
        let before: i64 = conn.query_row(
            "SELECT count(*) FROM championship_session WHERE round_id = ?1 AND launch_rank < ?2 AND round_rank IS NULL",
            params![round, launch],
            |r| r.get(0),
        )?;
        if let Some(list) = detail["sessions"].as_array_mut() {
            for pair in list.iter_mut() {
                if let Some(rank) = pair.get(1).and_then(serde_json::Value::as_i64) {
                    pair[1] = serde_json::json!(rank + before);
                }
            }
        }
        detail["in_round"] = serde_json::json!(true);
        conn.execute(
            "UPDATE launch_log SET detail = ?2 WHERE id = ?1",
            params![id, detail.to_string()],
        )?;
    }
    Ok(())
}

fn load_entries(conn: &Connection, championship: &str) -> rusqlite::Result<Vec<Entry>> {
    let mut stmt = conn.prepare(
        "SELECT id, is_player, driver_name, nationality, car_id, skin, team_id, ballast, restrictor,
                ai_level, aggression, hand_edited, car_class, category, crew, guest
         FROM championship_entry WHERE championship_id = ?1 ORDER BY rank",
    )?;
    let rows = stmt.query_map([championship], |r| {
        Ok(Entry {
            id: r.get(0)?,
            is_player: r.get(1)?,
            driver_name: r.get(2)?,
            nationality: r.get(3)?,
            car_id: r.get(4)?,
            skin: r.get(5)?,
            team_id: r.get(6)?,
            ballast: r.get::<_, i64>(7)?.max(0) as u32,
            restrictor: r.get::<_, i64>(8)?.max(0) as u32,
            ai_level: r.get::<_, Option<i64>>(9)?.map(|v| v.max(0) as u32),
            aggression: r.get::<_, Option<i64>>(10)?.map(|v| v.max(0) as u32),
            hand_edited: parse(&r.get::<_, String>(11)?, "hand-edited fields"),
            car_class: r.get(12)?,
            category: r.get(13)?,
            crew: parse(&r.get::<_, String>(14)?, "crew"),
            guest: r.get(15)?,
        })
    })?;
    rows.collect()
}

/// Runs `f` inside a savepoint: everything or nothing, whether a transaction
/// is already open (an import) or not.
pub fn in_savepoint<T>(conn: &Connection, f: impl FnOnce() -> rusqlite::Result<T>) -> rusqlite::Result<T> {
    conn.execute_batch("SAVEPOINT championship")?;
    match f() {
        Ok(v) => {
            conn.execute_batch("RELEASE championship")?;
            Ok(v)
        }
        Err(e) => {
            if let Err(rb) = conn.execute_batch("ROLLBACK TO championship; RELEASE championship") {
                log::warn!("championship: rollback failed ({rb})");
            }
            Err(e)
        }
    }
}

/// Creates or replaces a championship, whole. The image is kept. Every round
/// is dated and the rounds sorted by date first (CHAMP§5.6): whoever saves —
/// the screen, an import, the AI connector — the calendar is in order.
pub fn save_championship(conn: &Connection, c: &Championship, now: &str) -> rusqlite::Result<()> {
    let mut settled = c.clone();
    let year = calendar_year(conn, &settled);
    pitbox_championship::calendar::settle(&mut settled, year);
    let c = &settled;
    in_savepoint(conn, || {
        conn.execute(
            "INSERT INTO championship (id, name, description, author, state, ruleset_id, team_ids, settings,
                                       generator, source, created_at, updated_at, notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11, ?12)
             ON CONFLICT(id) DO UPDATE SET name = ?2, description = ?3, author = ?4, state = ?5,
                 ruleset_id = ?6, team_ids = ?7, settings = ?8, generator = ?9, source = ?10, updated_at = ?11,
                 notes = ?12",
            params![
                c.id,
                c.name,
                c.description,
                c.author,
                c.state.as_str(),
                c.ruleset_id,
                json(&c.team_ids),
                json(&c.settings),
                c.generator.as_ref().map(json),
                c.source.as_ref().map(json),
                now,
                c.notes,
            ],
        )?;
        conn.execute("DELETE FROM championship_round WHERE championship_id = ?1", [&c.id])?;
        conn.execute("DELETE FROM championship_entry WHERE championship_id = ?1", [&c.id])?;
        for (rank, r) in c.rounds.iter().enumerate() {
            save_round(conn, &c.id, rank, r)?;
        }
        for (rank, e) in c.entries.iter().enumerate() {
            conn.execute(
                "INSERT INTO championship_entry (id, championship_id, rank, is_player, driver_name, nationality,
                     car_id, skin, team_id, ballast, restrictor, ai_level, aggression, hand_edited, car_class, category, crew, guest)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
                params![
                    e.id,
                    c.id,
                    rank as i64,
                    e.is_player,
                    e.driver_name,
                    e.nationality,
                    e.car_id,
                    e.skin,
                    e.team_id,
                    e.ballast,
                    e.restrictor,
                    e.ai_level,
                    e.aggression,
                    json(&e.hand_edited),
                    e.car_class,
                    e.category,
                    json(&e.crew),
                    e.guest,
                ],
            )?;
        }
        Ok(())
    })
}

fn save_round(conn: &Connection, championship: &str, rank: usize, r: &Round) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO championship_round (id, championship_id, rank, track_id, track_layout, date, name,
             overrides, weather_seed, format_overridden, real_weather, date_note, days, event, teammate_qualifying,
             points_factor, real_date)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
        params![
            r.id,
            championship,
            rank as i64,
            r.track_id,
            r.track_layout,
            r.date,
            r.name,
            json(&r.overrides),
            r.weather_seed.to_string(),
            r.format_overridden,
            r.real_weather.as_ref().map(json),
            r.date_note,
            json(&r.days),
            r.event,
            r.teammate_qualifying.as_ref().map(json),
            r.points_factor,
            r.real_date,
        ],
    )?;
    // The weekend as sessions (CHAMP§3): `launch_rank` stays 0 and `rank` is
    // the rank in the round, the launches being deduced. What an earlier
    // version stored launch by launch goes with the round's former rows.
    conn.execute("DELETE FROM championship_launch WHERE round_id = ?1", [&r.id])?;
    conn.execute("DELETE FROM championship_session WHERE round_id = ?1", [&r.id])?;
    for (rank, s) in r.sessions.iter().enumerate() {
        let kind = serde_json::to_value(s.kind).map_err(sql_err)?;
        conn.execute(
            "INSERT INTO championship_session (round_id, launch_rank, rank, round_rank, kind, duration, grid,
                 day, start_hours, groups, placed)
             VALUES (?1, 0, ?2, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                r.id,
                rank as i64,
                kind.as_str().unwrap_or_default(),
                s.duration,
                s.grid.as_ref().map(json),
                s.day,
                s.start_hours.map(f64::from),
                s.groups,
                s.placed
                    .map(serde_json::to_value)
                    .transpose()
                    .map_err(sql_err)?
                    .as_ref()
                    .and_then(|p| p.as_str()),
            ],
        )?;
    }
    Ok(())
}

/// Keeps the real weather read for a round (CHAMP§5.5), and nothing else of
/// the season: it is read in the background, while the season may be changed
/// from elsewhere. A round gone, or moved since, is left as it is.
pub fn keep_real_weather(
    conn: &Connection,
    championship: &str,
    round: &str,
    archive: &WeatherArchive,
) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE championship_round SET real_weather = ?3
         WHERE championship_id = ?1 AND id = ?2 AND track_id = ?4
           AND COALESCE(track_layout, '') = COALESCE(?5, '') AND TRIM(date) = ?6",
        params![
            championship,
            round,
            json(archive),
            archive.track_id,
            archive.track_layout,
            archive.date
        ],
    )?;
    Ok(())
}

pub fn delete_championship(conn: &Connection, id: &str) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM championship WHERE id = ?1", [id])?;
    Ok(())
}

pub fn set_championship_state(
    conn: &Connection,
    id: &str,
    state: ChampionshipState,
    now: &str,
) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE championship SET state = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, state.as_str(), now],
    )?;
    Ok(())
}

pub fn championship_image(conn: &Connection, id: &str) -> rusqlite::Result<Option<Vec<u8>>> {
    conn.query_row("SELECT image FROM championship WHERE id = ?1", [id], |r| r.get(0))
        .optional()
        .map(Option::flatten)
}

/// When a championship was created and last saved (RFC 3339), for its screen.
pub fn championship_dates(conn: &Connection, id: &str) -> rusqlite::Result<Option<(String, String)>> {
    conn.query_row(
        "SELECT created_at, updated_at FROM championship WHERE id = ?1",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()
}

pub fn set_championship_image(conn: &Connection, id: &str, image: Option<&[u8]>) -> rusqlite::Result<()> {
    conn.execute("UPDATE championship SET image = ?2 WHERE id = ?1", params![id, image])?;
    Ok(())
}

// --- Results ------------------------------------------------------------------

/// A result as stored: the line, and what ties it to this machine's history.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoredResult {
    pub id: String,
    pub line: ResultLine,
    pub session_id: Option<i64>,
    /// Decimal, like every seed that reaches the frontend (METEO§5.5).
    pub launch_seed: Option<String>,
    pub recorded_at: String,
    /// Drawn on the player's choice, not run (CHAMP§14.4ter).
    #[serde(default)]
    pub simulated: bool,
}

pub fn list_championship_results(conn: &Connection, championship: &str) -> rusqlite::Result<Vec<StoredResult>> {
    let mut stmt = conn.prepare(
        "SELECT id, round_id, round_session, kind, entry_id, position, laps, best_lap_ms,
                total_ms, dnf, session_id, launch_seed, recorded_at, laps_led, lap_ends, simulated,
                second_best_lap_ms, stage_laps, absent
         FROM championship_result WHERE championship_id = ?1
         ORDER BY round_id, round_session, position",
    )?;
    let rows = stmt.query_map([championship], |r| {
        let kind: String = r.get(3)?;
        Ok(StoredResult {
            id: r.get(0)?,
            line: ResultLine {
                round_id: r.get(1)?,
                session: r.get::<_, i64>(2)? as usize,
                kind: serde_json::from_value(serde_json::Value::String(kind)).map_err(sql_err)?,
                entry_id: r.get(4)?,
                position: r.get::<_, i64>(5)? as u32,
                laps: r.get::<_, i64>(6)? as u32,
                best_lap_ms: r.get::<_, Option<i64>>(7)?.map(|v| v as u32),
                total_ms: r.get::<_, i64>(8)?.max(0) as u64,
                dnf: r.get(9)?,
                laps_led: r.get::<_, i64>(13)?.max(0) as u32,
                lap_ends_ms: r
                    .get::<_, Option<String>>(14)?
                    .map(|raw| parse(&raw, "result lap ends"))
                    .unwrap_or_default(),
                second_best_lap_ms: r.get::<_, Option<i64>>(16)?.map(|v| v as u32),
                stage_laps: r
                    .get::<_, Option<String>>(17)?
                    .map(|raw| parse(&raw, "result stage laps"))
                    .unwrap_or_default(),
                absent: r.get(18)?,
            },
            session_id: r.get(10)?,
            launch_seed: r.get(11)?,
            recorded_at: r.get(12)?,
            simulated: r.get(15)?,
        })
    })?;
    rows.collect()
}

/// A recorded session, the setup its launch sent and the journal's detail.
pub type LaunchBehind = (i64, Option<String>, Option<String>);

/// The launches whose results the season still holds.
pub fn launches_behind_results(conn: &Connection, championship: &str) -> rusqlite::Result<Vec<LaunchBehind>> {
    conn.prepare(
        "SELECT s.id, l.setup, l.detail FROM session_results s JOIN launch_log l ON l.id = s.launch_id
         WHERE s.id IN (SELECT session_id FROM championship_result WHERE championship_id = ?1)",
    )?
    .query_map([championship], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
    .collect()
}

/// Records the sessions of one launch, replacing what a previous run of the
/// same sessions left: a launch run again is its new result, not a second one.
pub fn replace_launch_results(
    conn: &Connection,
    championship: &str,
    round_id: &str,
    sessions: &[usize],
    results: &[StoredResult],
) -> rusqlite::Result<()> {
    in_savepoint(conn, || {
        for rank in sessions {
            conn.execute(
                "DELETE FROM championship_result WHERE championship_id = ?1 AND round_id = ?2 AND round_session = ?3",
                params![championship, round_id, *rank as i64],
            )?;
        }
        for s in results {
            insert_result(conn, championship, s)?;
        }
        Ok(())
    })
}

fn insert_result(conn: &Connection, championship: &str, s: &StoredResult) -> rusqlite::Result<()> {
    let kind = serde_json::to_value(s.line.kind).map_err(sql_err)?;
    conn.execute(
        "INSERT OR REPLACE INTO championship_result (id, championship_id, round_id, launch_rank, session_rank,
             round_session, kind, entry_id, position, laps, best_lap_ms, total_ms, dnf, session_id, launch_seed,
             recorded_at, laps_led, lap_ends, simulated, second_best_lap_ms, stage_laps, absent)
         VALUES (?1, ?2, ?3, 0, ?4, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20)",
        params![
            s.id,
            championship,
            s.line.round_id,
            s.line.session as i64,
            kind.as_str().unwrap_or_default(),
            s.line.entry_id,
            s.line.position,
            s.line.laps,
            s.line.best_lap_ms,
            s.line.total_ms as i64,
            s.line.dnf,
            s.session_id,
            s.launch_seed,
            s.recorded_at,
            s.line.laps_led,
            (!s.line.lap_ends_ms.is_empty()).then(|| json(&s.line.lap_ends_ms)),
            s.simulated,
            s.line.second_best_lap_ms,
            (!s.line.stage_laps.is_empty()).then(|| json(&s.line.stage_laps)),
            s.line.absent,
        ],
    )?;
    Ok(())
}

/// The laps the stages of a race ended on (DISC§4.8), once the referee's
/// journal says them: set on every line of the session.
pub fn set_stage_laps(
    conn: &Connection,
    championship: &str,
    round_id: &str,
    session: usize,
    laps: &[u32],
) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE championship_result SET stage_laps = ?4
         WHERE championship_id = ?1 AND round_id = ?2 AND round_session = ?3",
        params![championship, round_id, session as i64, json(&laps)],
    )?;
    Ok(())
}

/// Every result of a championship at once, for an import (CHAMP§12).
pub fn insert_championship_results(
    conn: &Connection,
    championship: &str,
    results: &[StoredResult],
) -> rusqlite::Result<()> {
    for s in results {
        insert_result(conn, championship, s)?;
    }
    Ok(())
}

// --- Penalties ----------------------------------------------------------------

pub fn list_championship_penalties(conn: &Connection, championship: &str) -> rusqlite::Result<Vec<Penalty>> {
    let mut stmt = conn.prepare(
        "SELECT id, entry_id, round_id, round_session, kind, reason, source
         FROM championship_penalty WHERE championship_id = ?1 ORDER BY created_at",
    )?;
    let rows = stmt.query_map([championship], |r| {
        let kind: String = r.get(4)?;
        let source: String = r.get(6)?;
        Ok(Penalty {
            id: r.get(0)?,
            entry_id: r.get(1)?,
            round_id: r.get(2)?,
            session: r.get::<_, i64>(3)? as usize,
            kind: serde_json::from_str::<PenaltyKind>(&kind).map_err(sql_err)?,
            reason: r.get(5)?,
            source: if source == "auto" {
                PenaltySource::Auto
            } else {
                PenaltySource::Manual
            },
        })
    })?;
    rows.collect()
}

pub fn insert_championship_penalty(
    conn: &Connection,
    championship: &str,
    p: &Penalty,
    now: &str,
) -> rusqlite::Result<()> {
    let source = match p.source {
        PenaltySource::Manual => "manual",
        PenaltySource::Auto => "auto",
    };
    conn.execute(
        "INSERT OR REPLACE INTO championship_penalty (id, championship_id, entry_id, round_id, launch_rank,
             session_rank, round_session, kind, reason, source, created_at)
         VALUES (?1, ?2, ?3, ?4, 0, ?5, ?5, ?6, ?7, ?8, ?9)",
        params![
            p.id,
            championship,
            p.entry_id,
            p.round_id,
            p.session as i64,
            json(&p.kind),
            p.reason,
            source,
            now,
        ],
    )?;
    Ok(())
}

/// Forgets what the sessions of a round left: their results and their
/// penalties, automatic or not (CHAMP§14.4). `None`: every session of it.
pub fn clear_round_sessions(
    conn: &Connection,
    championship: &str,
    round_id: &str,
    sessions: Option<&[usize]>,
) -> rusqlite::Result<()> {
    in_savepoint(conn, || {
        for table in ["championship_result", "championship_penalty"] {
            match sessions {
                None => {
                    conn.execute(
                        &format!("DELETE FROM {table} WHERE championship_id = ?1 AND round_id = ?2"),
                        params![championship, round_id],
                    )?;
                }
                Some(ranks) => {
                    for rank in ranks {
                        conn.execute(
                            &format!(
                                "DELETE FROM {table} WHERE championship_id = ?1 AND round_id = ?2 AND round_session = ?3"
                            ),
                            params![championship, round_id, *rank as i64],
                        )?;
                    }
                }
            }
        }
        Ok(())
    })
}

pub fn delete_championship_penalty(conn: &Connection, id: &str) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM championship_penalty WHERE id = ?1", [id])?;
    Ok(())
}

// --- Teams --------------------------------------------------------------------

pub fn list_teams(conn: &Connection) -> rusqlite::Result<Vec<Team>> {
    let mut stmt = conn.prepare("SELECT id, name, color, logo IS NOT NULL FROM team ORDER BY name COLLATE NOCASE")?;
    let rows = stmt.query_map([], |r| {
        Ok(Team {
            id: r.get(0)?,
            name: r.get(1)?,
            color: r.get(2)?,
            has_logo: r.get(3)?,
        })
    })?;
    rows.collect()
}

/// Creates or renames/recolours a team; its logo is kept.
pub fn save_team(conn: &Connection, t: &Team, now: &str) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO team (id, name, color, created_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(id) DO UPDATE SET name = ?2, color = ?3",
        params![t.id, t.name, t.color, now],
    )?;
    Ok(())
}

pub fn delete_team(conn: &Connection, id: &str) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM team WHERE id = ?1", [id])?;
    Ok(())
}

pub fn team_logo(conn: &Connection, id: &str) -> rusqlite::Result<Option<Vec<u8>>> {
    conn.query_row("SELECT logo FROM team WHERE id = ?1", [id], |r| r.get(0))
        .optional()
        .map(Option::flatten)
}

pub fn set_team_logo(conn: &Connection, id: &str, logo: Option<&[u8]>) -> rusqlite::Result<()> {
    conn.execute("UPDATE team SET logo = ?2 WHERE id = ?1", params![id, logo])?;
    Ok(())
}

// --- Rulesets -----------------------------------------------------------------

pub fn list_user_rulesets(conn: &Connection) -> rusqlite::Result<Vec<Ruleset>> {
    let mut stmt = conn.prepare("SELECT id, name, body FROM championship_ruleset ORDER BY name COLLATE NOCASE")?;
    let rows = stmt.query_map([], |r| {
        let (id, name, body): (String, String, String) = (r.get(0)?, r.get(1)?, r.get(2)?);
        Ok((id, name, body))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (id, name, body) = row?;
        match serde_json::from_str::<Ruleset>(&body) {
            Ok(mut r) => {
                r.id = id;
                r.name = name;
                r.builtin = false;
                out.push(r);
            }
            Err(e) => log::warn!("championship: ruleset {id} unreadable, left out ({e})"),
        }
    }
    Ok(out)
}

pub fn save_user_ruleset(conn: &Connection, r: &Ruleset, now: &str) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO championship_ruleset (id, name, body, created_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(id) DO UPDATE SET name = ?2, body = ?3",
        params![r.id, r.name, json(r), now],
    )?;
    Ok(())
}

pub fn delete_user_ruleset(conn: &Connection, id: &str) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM championship_ruleset WHERE id = ?1", [id])?;
    Ok(())
}

/// How many championships use a ruleset: one in use is not deleted.
pub fn ruleset_users(conn: &Connection, id: &str) -> rusqlite::Result<usize> {
    conn.query_row("SELECT COUNT(*) FROM championship WHERE ruleset_id = ?1", [id], |r| {
        r.get::<_, i64>(0)
    })
    .map(|n| n as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitbox_championship::conditions::{ConditionOverrides, WeatherChoice};
    use pitbox_championship::crew::TeammateQualifying;
    use pitbox_championship::format::{SessionKind, Template};
    use pitbox_championship::grid::GridRule;
    use pitbox_championship::model::{CrewMember, HandField};

    fn season() -> Championship {
        let mut sessions = Template::Sprint.sessions();
        sessions[3].grid = Some(GridRule::ReverseTopOfPreviousRace { n: 8 });
        let rain = ConditionOverrides {
            weather: Some(WeatherChoice::Plan {
                id: "wp-1".into(),
                name: "Rain".into(),
            }),
            ..Default::default()
        };
        Championship {
            id: "c1".into(),
            name: "Season".into(),
            description: "d".into(),
            notes: "n".into(),
            author: "a".into(),
            state: ChampionshipState::Active,
            ruleset_id: "builtin-gp-1988".into(),
            team_ids: vec!["t1".into()],
            settings: Default::default(),
            generator: Some(serde_json::json!({"ModeId": "manual"})),
            source: None,
            rounds: vec![Round {
                id: "r1".into(),
                track_id: "spa".into(),
                track_layout: Some("gp".into()),
                date: Some("2026-05-01".into()),
                date_note: None,
                name: Some("Belgian GP".into()),
                overrides: ConditionOverrides {
                    race_laps: Some(12),
                    ..Default::default()
                },
                weather_seed: u64::MAX - 3,
                real_weather: None,
                real_date: None,
                format_overridden: true,
                days: [(0, rain)].into(),
                sessions,
                event: Some("24h".into()),
                teammate_qualifying: Some(TeammateQualifying::Driven),
                points_factor: None,
            }],
            entries: vec![Entry {
                id: "e1".into(),
                is_player: true,
                driver_name: String::new(),
                nationality: Some("NZ".into()),
                car_id: "car".into(),
                skin: Some("red".into()),
                team_id: Some("t1".into()),
                ballast: 12,
                restrictor: 2,
                ai_level: Some(90),
                aggression: None,
                hand_edited: vec![HandField::Ballast],
                car_class: Some("gt3".into()),
                category: Some("bronze".into()),
                crew: vec![CrewMember {
                    name: "A Teammate".into(),
                    ai_level: Some(84),
                    human: false,
                }],
                guest: true,
            }],
        }
    }

    /// CHAMP§3: a season saved whole reads back whole, seed above 2^53
    /// included; saved again, its children are replaced, not added.
    #[test]
    fn a_championship_round_trips_through_the_base() {
        let base = crate::testutil::temp_dir("champ-store");
        let conn = open(&base.join("overlay.sqlite")).unwrap();
        let c = season();
        save_championship(&conn, &c, "t1").unwrap();
        assert_eq!(
            load_championship(&conn, "c1").unwrap().as_ref(),
            Some(&c),
            "read back whole"
        );
        save_championship(&conn, &c, "t2").unwrap();
        let back = load_championship(&conn, "c1").unwrap().unwrap();
        assert_eq!(back.rounds.len(), 1, "replaced, not added");
        assert_eq!(back.rounds[0].sessions.len(), 4);
        let list = list_championships(&conn).unwrap();
        assert_eq!((list[0].rounds, list[0].entries), (1, 1));
        delete_championship(&conn, "c1").unwrap();
        assert!(load_championship(&conn, "c1").unwrap().is_none());
        let rounds: i64 = conn
            .query_row("SELECT COUNT(*) FROM championship_session", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rounds, 0, "the children go with it");
    }

    /// DISC§4.7: an entry saved before the guests reads as classified.
    #[test]
    fn an_older_entry_reads_as_classified() {
        let base = crate::testutil::temp_dir("champ-guest");
        let path = base.join("overlay.sqlite");
        let conn = open(&path).unwrap();
        save_championship(&conn, &season(), "t1").unwrap();
        conn.execute("ALTER TABLE championship_entry DROP COLUMN guest", [])
            .unwrap();
        drop(conn);
        let conn = open(&path).unwrap();
        let back = load_championship(&conn, "c1").unwrap().unwrap();
        assert!(!back.entries[0].guest, "nobody was a guest");
    }

    /// CHAMP§5.6: a season saved by an older version — rounds in a rank
    /// order its dates contradict, one without a date, one dated as free
    /// text, no `date_note` written — reads back sorted by date and dated,
    /// the text kept as a note; and saved, it stays so.
    #[test]
    fn an_older_season_reads_back_dated_and_in_order() {
        let base = crate::testutil::temp_dir("champ-calendar");
        let conn = open(&base.join("overlay.sqlite")).unwrap();
        let mut c = season();
        let mut gb = c.rounds[0].clone();
        gb.id = "gb".into();
        gb.date = Some("1991-07-14".into());
        let mut sm = c.rounds[0].clone();
        sm.id = "sm".into();
        sm.date = Some("1991-04-28".into());
        c.rounds = vec![gb, sm];
        save_championship(&conn, &c, "t1").unwrap();
        // As an older version wrote it: GB first, San Marino second, then a
        // round of free text, none of them with a note.
        conn.execute("UPDATE championship_round SET rank = 0 WHERE id = 'gb'", [])
            .unwrap();
        conn.execute("UPDATE championship_round SET rank = 1 WHERE id = 'sm'", [])
            .unwrap();
        conn.execute(
            "INSERT INTO championship_round (id, championship_id, rank, track_id, date, overrides, weather_seed)
             VALUES ('hu', 'c1', 2, 'hungaroring', 'Août 1991', '{}', '0')",
            [],
        )
        .unwrap();
        let back = load_championship(&conn, "c1").unwrap().unwrap();
        let order: Vec<(&str, Option<&str>)> = back.rounds.iter().map(|r| (r.id.as_str(), r.date.as_deref())).collect();
        assert_eq!(
            order,
            vec![
                ("sm", Some("1991-04-28")),
                ("gb", Some("1991-07-14")),
                ("hu", Some("1991-07-28"))
            ],
            "sorted by date, the undated one a cadence after the round before it"
        );
        assert_eq!(back.rounds[2].date_note.as_deref(), Some("Août 1991"), "the text kept");
        save_championship(&conn, &back, "t2").unwrap();
        assert_eq!(load_championship(&conn, "c1").unwrap().unwrap(), back, "saved as read");
    }

    /// CHAMP§5.6: the real date is kept, and a round saved before it (NULL)
    /// has none.
    #[test]
    fn a_round_keeps_its_real_date_and_an_older_one_has_none() {
        let base = crate::testutil::temp_dir("champ-real-date");
        let conn = open(&base.join("overlay.sqlite")).unwrap();
        let mut c = season();
        c.rounds[0].real_date = Some("1991-03-10".into());
        save_championship(&conn, &c, "t1").unwrap();
        let back = load_championship(&conn, "c1").unwrap().unwrap();
        assert_eq!(back.rounds[0].real_date.as_deref(), Some("1991-03-10"), "kept");
        conn.execute("UPDATE championship_round SET real_date = NULL", [])
            .unwrap();
        let back = load_championship(&conn, "c1").unwrap().unwrap();
        assert_eq!(back.rounds[0].real_date, None, "an older round has none");
    }

    /// CHAMP§7.3: an entry saved before classes existed (NULL in both
    /// columns) reads with no class and no category.
    #[test]
    fn an_older_entry_has_no_class() {
        let base = crate::testutil::temp_dir("champ-classes");
        let conn = open(&base.join("overlay.sqlite")).unwrap();
        save_championship(&conn, &season(), "t1").unwrap();
        conn.execute("UPDATE championship_entry SET car_class = NULL, category = NULL", [])
            .unwrap();
        let e = &load_championship(&conn, "c1").unwrap().unwrap().entries[0];
        assert_eq!((&e.car_class, &e.category), (&None, &None), "nothing invented");
    }

    /// DISC§11.3: a round written before the column follows the season.
    #[test]
    fn an_older_round_follows_the_seasons_teammate_qualifying() {
        let base = crate::testutil::temp_dir("champ-teammate");
        let conn = open(&base.join("overlay.sqlite")).unwrap();
        save_championship(&conn, &season(), "t1").unwrap();
        conn.execute("UPDATE championship_round SET teammate_qualifying = NULL", [])
            .unwrap();
        let r = &load_championship(&conn, "c1").unwrap().unwrap().rounds[0];
        assert_eq!(r.teammate_qualifying, None, "the season's");
    }

    /// CHAMP§7.4: an entry written before crews existed is a driver alone.
    #[test]
    fn an_older_entry_has_no_crew() {
        let base = crate::testutil::temp_dir("champ-crew");
        let conn = open(&base.join("overlay.sqlite")).unwrap();
        save_championship(&conn, &season(), "t1").unwrap();
        // What the column's default gives a row written before it.
        conn.execute("UPDATE championship_entry SET crew = '[]'", []).unwrap();
        let e = &load_championship(&conn, "c1").unwrap().unwrap().entries[0];
        assert!(e.crew.is_empty(), "no teammate invented");
    }

    /// CHAMP§14.4ter: a result written before simulation existed was run.
    #[test]
    fn an_older_result_reads_as_run() {
        let base = crate::testutil::temp_dir("champ-simulated");
        let conn = open(&base.join("overlay.sqlite")).unwrap();
        save_championship(&conn, &season(), "t1").unwrap();
        // A row as an earlier version wrote it: no `simulated` given.
        conn.execute(
            "INSERT INTO championship_result (id, championship_id, round_id, launch_rank, session_rank,
               round_session, kind, entry_id, position, recorded_at)
             VALUES ('res1', 'c1', 'r1', 0, 2, 2, 'race', 'e1', 1, 't')",
            [],
        )
        .unwrap();
        let got = list_championship_results(&conn, "c1").unwrap();
        assert!(!got[0].simulated, "an older result is a race run");
    }

    /// DISC§14: rows written before the Formula additions read as before —
    /// a qualifying in one group, a round at its usual factor, a result
    /// without a second best lap — and the new values read back as written.
    #[test]
    fn an_older_base_reads_without_the_formula_additions() {
        let base = crate::testutil::temp_dir("champ-formula");
        let conn = open(&base.join("overlay.sqlite")).unwrap();
        let mut c = season();
        c.rounds[0].points_factor = Some(0.5);
        c.rounds[0].sessions[1].groups = Some(2);
        save_championship(&conn, &c, "t").unwrap();
        let back = load_championship(&conn, "c1").unwrap().unwrap();
        assert_eq!(back.rounds[0].points_factor, Some(0.5), "a half kept as written");
        assert_eq!(back.rounds[0].sessions[1].groups, Some(2), "kept as written");
        // DISC§4.2: the whole number an earlier version wrote reads as is.
        conn.execute("UPDATE championship_round SET points_factor = 2", [])
            .unwrap();
        let whole = load_championship(&conn, "c1").unwrap().unwrap();
        assert_eq!(whole.rounds[0].points_factor, Some(2.0), "an earlier whole factor");
        // What an earlier version left: the columns added, never written.
        conn.execute("UPDATE championship_round SET points_factor = NULL", [])
            .unwrap();
        conn.execute("UPDATE championship_session SET groups = NULL", [])
            .unwrap();
        let older = load_championship(&conn, "c1").unwrap().unwrap();
        assert_eq!(older.rounds[0].points_factor, None, "the ruleset's factor");
        assert!(older.rounds[0].sessions.iter().all(|s| s.groups.is_none()), "one group");
        conn.execute(
            "INSERT INTO championship_result (id, championship_id, round_id, launch_rank, session_rank,
               round_session, kind, entry_id, position, recorded_at)
             VALUES ('res1', 'c1', 'r1', 0, 2, 2, 'race', 'e1', 1, 't')",
            [],
        )
        .unwrap();
        let got = list_championship_results(&conn, "c1").unwrap();
        assert_eq!(got[0].line.second_best_lap_ms, None, "no lap invented");
        assert!(!got[0].line.absent, "a result of before was a start");
    }

    /// CHAMP§6.3: where a session's hour comes from survives saving; a base
    /// without the column reads as hours typed by hand, which they were.
    #[test]
    fn an_hour_keeps_its_origin_and_an_older_base_has_none() {
        use pitbox_championship::model::Placed;
        let path = crate::testutil::temp_dir("champ-placed").join("overlay.sqlite");
        let conn = open(&path).unwrap();
        let mut c = season();
        c.settings.spread = true;
        let kept = [
            Some(Placed::Sourced),
            Some(Placed::Typical),
            Some(Placed::Unconfirmed),
            None,
        ];
        for (s, p) in c.rounds[0].sessions.iter_mut().zip(kept) {
            (s.day, s.start_hours, s.placed) = (Some(-1), Some(11.0), p);
        }
        save_championship(&conn, &c, "t").unwrap();
        let read = |conn: &Connection| {
            load_championship(conn, "c1")
                .unwrap()
                .unwrap()
                .rounds
                .remove(0)
                .sessions
        };
        assert_eq!(read(&conn), c.rounds[0].sessions, "as written");
        conn.execute("ALTER TABLE championship_session DROP COLUMN placed", [])
            .unwrap();
        drop(conn);
        let older = read(&open(&path).unwrap());
        assert!(older.iter().all(|s| s.placed.is_none()), "typed");
        assert!(
            older.iter().all(|s| s.day == Some(-1) && s.start_hours == Some(11.0)),
            "kept"
        );
    }

    /// CHAMP§5.5: the real weather read for a round is kept with it, and a
    /// round saved before the column existed (NULL) reads without one.
    #[test]
    fn a_round_keeps_its_real_weather_and_an_older_one_has_none() {
        use pitbox_weather::archive::{ArchiveHour, WeatherArchive};
        let base = crate::testutil::temp_dir("champ-real-weather");
        let conn = open(&base.join("overlay.sqlite")).unwrap();
        let mut c = season();
        c.rounds[0].real_weather = Some(WeatherArchive {
            track_id: "spa".into(),
            track_layout: Some("gp".into()),
            date: "2026-05-01".into(),
            days_before: 0,
            hours: vec![ArchiveHour {
                code: Some(61),
                temperature_c: 14.5,
                wind_kmh: 18.0,
                wind_direction_deg: 230.0,
            }],
        });
        save_championship(&conn, &c, "t").unwrap();
        let back = load_championship(&conn, "c1").unwrap().unwrap();
        assert_eq!(back.rounds[0].real_weather, c.rounds[0].real_weather, "kept as read");
        conn.execute("UPDATE championship_round SET real_weather = NULL", [])
            .unwrap();
        let older = load_championship(&conn, "c1").unwrap().unwrap();
        assert_eq!(older.rounds[0].real_weather, None, "an older row reads without one");
    }

    /// CHAMP§5.5: a reading lands on its round alone — a season rewritten
    /// meanwhile (the AI connector) keeps its new content —, and a round moved
    /// since does not take it.
    #[test]
    fn a_background_reading_changes_only_its_round() {
        let base = crate::testutil::temp_dir("champ-keep-weather");
        let conn = open(&base.join("overlay.sqlite")).unwrap();
        save_championship(&conn, &season(), "t").unwrap();
        let mut c = load_championship(&conn, "c1").unwrap().unwrap();
        let r = &c.rounds[0];
        let archive = WeatherArchive {
            track_id: r.track_id.clone(),
            track_layout: r.track_layout.clone(),
            date: r.date.clone().unwrap(),
            days_before: 0,
            hours: Vec::new(),
        };
        c.name = "Rewritten".into();
        save_championship(&conn, &c, "t").unwrap();
        keep_real_weather(&conn, "c1", &c.rounds[0].id, &archive).unwrap();
        c.rounds[0].real_weather = Some(archive.clone());
        assert_eq!(
            load_championship(&conn, "c1").unwrap().unwrap(),
            c,
            "the reading, nothing else"
        );

        c.rounds[0].real_weather = None;
        c.rounds[0].track_id = "elsewhere".into();
        save_championship(&conn, &c, "t").unwrap();
        keep_real_weather(&conn, "c1", &c.rounds[0].id, &archive).unwrap();
        let moved = load_championship(&conn, "c1").unwrap().unwrap();
        assert_eq!(moved.rounds[0].real_weather, None, "not its track any more");
    }

    /// A launch run again replaces its lines; penalties keep their kind.
    #[test]
    fn a_launch_run_again_replaces_its_results() {
        let base = crate::testutil::temp_dir("champ-results");
        let conn = open(&base.join("overlay.sqlite")).unwrap();
        save_championship(&conn, &season(), "t").unwrap();
        let line = |pos: u32| StoredResult {
            id: format!("res{pos}"),
            line: ResultLine {
                round_id: "r1".into(),
                session: 2,
                kind: SessionKind::SprintRace,
                entry_id: "e1".into(),
                position: pos,
                laps: 3,
                best_lap_ms: Some(80_000),
                total_ms: 300_000,
                dnf: false,
                // Read back as written (DISC§10.2, DISC§4.5).
                laps_led: pos + 3,
                lap_ends_ms: vec![100_000, 200_000, 300_000],
                second_best_lap_ms: Some(80_500),
                stage_laps: Vec::new(),
                absent: false,
            },
            session_id: Some(4),
            launch_seed: Some("18446744073709551000".into()),
            recorded_at: "t".into(),
            // Read back as written (CHAMP§14.4ter).
            simulated: true,
        };
        replace_launch_results(&conn, "c1", "r1", &[0, 1, 2], &[line(2)]).unwrap();
        replace_launch_results(&conn, "c1", "r1", &[0, 1, 2], &[line(1)]).unwrap();
        let got = list_championship_results(&conn, "c1").unwrap();
        assert_eq!(got.len(), 1, "the second run replaced the first");
        assert_eq!(got[0], line(1));
        let p = Penalty {
            id: "p1".into(),
            entry_id: "e1".into(),
            round_id: "r1".into(),
            session: 2,
            kind: PenaltyKind::TimeAdded { seconds: 5 },
            reason: "track limits".into(),
            source: PenaltySource::Manual,
        };
        insert_championship_penalty(&conn, "c1", &p, "t").unwrap();
        assert_eq!(list_championship_penalties(&conn, "c1").unwrap(), vec![p]);
    }
    /// CHAMP§3: a base an earlier version wrote — rounds stored launch by
    /// launch, results, penalties and launch journals naming a session by its
    /// launch and its place in it — reads as sessions that deduce the same
    /// launches, on the same days and at the same hours, with the day's
    /// weather where the launch had its own, every result, penalty and
    /// journal on the same session; opened again, nothing moves twice.
    #[test]
    fn an_older_base_reads_as_the_same_weekend() {
        let base = crate::testutil::temp_dir("champ-legacy");
        let path = base.join("overlay.sqlite");
        let conn = open(&path).unwrap();
        let mut c = season();
        c.rounds[0].sessions = Template::Sprint.chained();
        c.rounds[0].days.clear();
        save_championship(&conn, &c, "t").unwrap();
        // As an earlier version stored it: a Sprint weekend in two launches,
        // the race's with its own start and weather; a result, a penalty and
        // a journal on the race, session 0 of launch 1.
        conn.execute_batch(
            r#"DELETE FROM championship_session;
               INSERT INTO championship_launch (round_id, rank, overrides) VALUES
                 ('r1', 0, '{}'),
                 ('r1', 1, '{"time_hours":15.5,"weather":{"type":"plan","id":"wp-1","name":"Rain"}}');
               INSERT INTO championship_session (round_id, launch_rank, rank, kind, duration, grid) VALUES
                 ('r1', 0, 0, 'practice', NULL, NULL),
                 ('r1', 0, 1, 'qualifying', NULL, NULL),
                 ('r1', 0, 2, 'sprint_race', 8, NULL),
                 ('r1', 1, 0, 'race', NULL, '{"type":"reverse_standings"}');
               INSERT INTO championship_result (id, championship_id, round_id, launch_rank, session_rank, kind,
                 entry_id, position, recorded_at)
                 VALUES ('res1', 'c1', 'r1', 1, 0, 'race', 'e1', 1, 't');
               INSERT INTO championship_penalty (id, championship_id, entry_id, round_id, launch_rank, session_rank,
                 kind, created_at)
                 VALUES ('pen1', 'c1', 'e1', 'r1', 1, 0, '{"type":"disqualified"}', 't');
               INSERT INTO launch_log (kind, started_at, detail) VALUES ('championship', 1,
                 '{"championship_id":"c1","round_id":"r1","launch":1,"entries":["e1"],"sessions":[["race",0]]}');
               UPDATE championship_result SET round_session = NULL;
               UPDATE championship_penalty SET round_session = NULL;"#,
        )
        .unwrap();
        drop(conn);
        for pass in ["first opening", "second opening"] {
            let conn = open(&path).unwrap();
            let back = load_championship(&conn, "c1").unwrap().unwrap();
            let round = &back.rounds[0];
            let launches = round.launches(&back.settings);
            let shape: Vec<(Vec<usize>, i32, Option<f32>)> = launches
                .iter()
                .map(|l| (l.sessions.clone(), l.day, l.start_hours))
                .collect();
            assert_eq!(
                shape,
                vec![(vec![0, 1, 2], -1, None), (vec![3], 0, Some(15.5))],
                "{pass}: the same two launches, a day apart, the race at its own hour"
            );
            assert_eq!(
                round.conditions_of(&back.settings, &launches[1]).weather.value,
                WeatherChoice::Plan {
                    id: "wp-1".into(),
                    name: "Rain".into()
                },
                "{pass}: the launch's weather is its day's"
            );
            assert_eq!(
                round.conditions_of(&back.settings, &launches[0]).time_hours.value,
                back.settings.conditions.time_hours,
                "{pass}: the first launch at the season's hour, as before"
            );
            assert_eq!(round.sessions[2].duration, Some(8), "{pass}: lengths kept");
            assert_eq!(
                round.sessions[3].grid,
                Some(GridRule::ReverseStandings),
                "{pass}: grids kept"
            );
            let results = list_championship_results(&conn, "c1").unwrap();
            assert_eq!(results[0].line.session, 3, "{pass}: the result on the race");
            let penalties = list_championship_penalties(&conn, "c1").unwrap();
            assert_eq!(penalties[0].session, 3, "{pass}: the penalty on the race");
            let detail: String = conn
                .query_row("SELECT detail FROM launch_log", [], |r| r.get(0))
                .unwrap();
            let detail: crate::championship::launch::LaunchDetail = serde_json::from_str(&detail).unwrap();
            assert_eq!(
                (detail.sessions, detail.in_round),
                (vec![(SessionKind::Race, 3)], true),
                "{pass}: the journal names the race by its rank in the round"
            );
        }
        // Saved, the round is stored as sessions and reads the same.
        let conn = open(&path).unwrap();
        let back = load_championship(&conn, "c1").unwrap().unwrap();
        save_championship(&conn, &back, "t2").unwrap();
        assert_eq!(load_championship(&conn, "c1").unwrap().unwrap(), back, "saved as read");
        let legacy: i64 = conn
            .query_row("SELECT COUNT(*) FROM championship_launch", [], |r| r.get(0))
            .unwrap();
        assert_eq!(legacy, 0, "the former launch rows go with the round's next save");
    }
}
