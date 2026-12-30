//! The list of championships (CHAMP§14.1): each season read once, for its
//! card and for the banner of the one in progress.

use pitbox_championship::model::{Championship, ChampionshipState, ResultLine, Round};
use pitbox_championship::standings::{standings, DriverStanding, Standings};
use pitbox_championship::validate::{validate, ChampionshipIssue, Severity};
use rusqlite::Connection;
use serde::Serialize;

use super::brief::{brief, RoundBrief};
use super::library::{AppLibrary, TrackLabel};
use super::{classes, journal, load, season_ruleset};
use crate::config::AppConfig;
use crate::overlay;

/// A season of the list (CHAMP§14.1): its progress, where the player is in
/// it, the round its picture shows, and what keeps it from running.
#[derive(Debug, Clone, Serialize)]
pub struct ListItem {
    #[serde(flatten)]
    pub summary: overlay::ChampionshipSummary,
    pub rounds_run: usize,
    /// In the table the player follows, their class's in a multiclass season.
    pub player_position: Option<u32>,
    pub player_points: f64,
    /// Points behind that table's first; none when the player is it.
    pub player_gap: Option<f64>,
    /// The blocking anomalies, none for a finished season. Without the
    /// weather: the list reads no launch context.
    pub blocking: Vec<ChampionshipIssue>,
    /// Its ruleset's discipline: the picture of a season without its own.
    pub discipline: Option<String>,
    pub player: Option<ListPlayer>,
    /// The next round, else the season's last.
    pub round: Option<ListRound>,
    /// The last race the player took part in.
    pub last_result: Option<ListResult>,
    /// When it was last launched or given a result, in milliseconds since the
    /// epoch: the season in progress is the latest (CHAMP§14.1).
    pub last_run_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ListPlayer {
    pub entry_id: String,
    pub car_id: String,
    pub skin: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ListRound {
    pub index: usize,
    pub round: Round,
    /// None when the circuit is not installed.
    pub track: Option<TrackLabel>,
    pub brief: RoundBrief,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ListResult {
    pub round: usize,
    /// The round's name, else its circuit's.
    pub name: String,
    /// In the player's class in a multiclass season, as `points`.
    pub position: u32,
    pub points: f64,
    pub dnf: bool,
    pub disqualified: bool,
    /// Scored no more rather than disqualified (DISC§6.6).
    pub not_scored: bool,
}

pub fn list(conn: &Connection, cfg: &AppConfig) -> Result<Vec<ListItem>, String> {
    let lib = AppLibrary::new(conn, cfg);
    let launched = journal::launched_at(conn)?;
    let mut out = Vec::new();
    for summary in overlay::list_championships(conn).map_err(|e| e.to_string())? {
        let champ = load(conn, &summary.id)?;
        let ruleset = season_ruleset(conn, &champ);
        let stored = overlay::list_championship_results(conn, &champ.id).map_err(|e| e.to_string())?;
        let last_run_at = stored
            .iter()
            .filter_map(|s| chrono::DateTime::parse_from_rfc3339(&s.recorded_at).ok())
            .map(|d| d.timestamp_millis())
            .chain(launched.get(&champ.id).copied())
            .max();
        let lines: Vec<ResultLine> = stored.into_iter().map(|s| s.line).collect();
        let penalties = overlay::list_championship_penalties(conn, &champ.id).map_err(|e| e.to_string())?;
        let finished = champ.state == ChampionshipState::Finished;
        let table = standings(
            &classes::with_deduced(conn, &champ, &ruleset),
            &lines,
            &penalties,
            &ruleset,
            finished,
        );
        let blocking = if finished {
            Vec::new()
        } else {
            validate(&champ, &lib, &ruleset, &lines)
                .into_iter()
                .filter(|i| i.severity == Severity::Blocking)
                .collect()
        };
        let player = champ.player();
        let me = player.and_then(|p| followed(&table, &p.id));
        let track_name = |r: &Round| {
            lib.track_label(&r.track_id)
                .map_or_else(|| r.track_id.clone(), |t| t.name)
        };
        out.push(ListItem {
            rounds_run: table.rounds_run,
            player_position: me.filter(|_| table.rounds_run > 0).map(|(d, _)| d.position),
            player_points: me.map_or(0.0, |(d, _)| d.points),
            player_gap: me
                .and_then(|(d, first)| (first > d.points).then(|| ((first - d.points) * 100.0).round() / 100.0)),
            blocking,
            discipline: ruleset.discipline.clone(),
            round: shown_round(&champ, &lines).map(|i| ListRound {
                index: i,
                round: champ.rounds[i].clone(),
                track: lib.track_label(&champ.rounds[i].track_id),
                brief: brief(&champ, &champ.rounds[i]),
            }),
            last_result: player.and_then(|p| last_result(&champ, &table, &p.id, &track_name)),
            player: player.map(|p| ListPlayer {
                entry_id: p.id.clone(),
                car_id: p.car_id.clone(),
                skin: p.skin.clone(),
            }),
            last_run_at,
            summary,
        });
    }
    Ok(out)
}

/// The player's line in the table they follow — their class's, the finest
/// (CHAMP§9.3), else the overall one — and its first's points.
fn followed<'a>(table: &'a Standings, player: &str) -> Option<(&'a DriverStanding, f64)> {
    table
        .classes
        .iter()
        .rev()
        .map(|c| &c.drivers)
        .chain([&table.drivers])
        .find_map(|drivers| Some((drivers.iter().find(|d| d.entry_id == player)?, drivers.first()?.points)))
}

/// The round a season is shown on: the first whose last start has no result,
/// as its home says (CHAMP§14.2), else its last.
fn shown_round(champ: &Championship, lines: &[ResultLine]) -> Option<usize> {
    champ
        .rounds
        .iter()
        .position(|r| {
            r.launches(&champ.settings).last().is_none_or(|l| {
                !lines
                    .iter()
                    .any(|x| x.round_id == r.id && l.position_of(x.session).is_some())
            })
        })
        .or(champ.rounds.len().checked_sub(1))
}

/// The latest race the player started: one they skipped is no result of
/// theirs.
fn last_result(
    champ: &Championship,
    table: &Standings,
    player: &str,
    track_name: &dyn Fn(&Round) -> String,
) -> Option<ListResult> {
    table
        .sessions
        .iter()
        .filter(|s| s.kind.is_race())
        .filter_map(|s| {
            let round = champ.rounds.iter().position(|r| r.id == s.round_id)?;
            let car = s.cars.iter().find(|c| c.entry_id == player && !c.absent)?;
            Some(((round, s.session), car))
        })
        .max_by_key(|(at, _)| *at)
        .map(|((round, _), car)| {
            let r = &champ.rounds[round];
            ListResult {
                round,
                name: r.name.clone().unwrap_or_else(|| track_name(r)),
                position: car.class_position.unwrap_or(car.position),
                points: if car.class_position.is_some() {
                    car.class_points
                } else {
                    car.points
                },
                dnf: car.dnf,
                disqualified: car.disqualified,
                not_scored: car.not_scored,
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlay::StoredResult;
    use pitbox_championship::format::{SessionKind, Template};
    use pitbox_championship::model::Entry;

    fn entry(id: &str) -> Entry {
        serde_json::from_value(serde_json::json!({
            "id": id, "is_player": id == "me", "driver_name": id, "car_id": "car", "ballast": 0, "restrictor": 0,
        }))
        .unwrap()
    }

    fn run(round: &str, order: &[&str], laps_of_me: u32, at: &str) -> Vec<StoredResult> {
        order
            .iter()
            .enumerate()
            .map(|(i, id)| StoredResult {
                id: super::super::new_id("res"),
                line: ResultLine {
                    round_id: round.into(),
                    session: 2,
                    kind: SessionKind::Race,
                    entry_id: (*id).into(),
                    position: i as u32 + 1,
                    laps: if *id == "me" { laps_of_me } else { 10 },
                    best_lap_ms: Some(90_000),
                    total_ms: 900_000 + i as u64 * 1000,
                    dnf: *id == "me" && laps_of_me == 0,
                    laps_led: 0,
                    lap_ends_ms: Vec::new(),
                    second_best_lap_ms: None,
                    stage_laps: Vec::new(),
                    absent: *id == "me" && laps_of_me == 0,
                },
                session_id: None,
                launch_seed: None,
                recorded_at: at.into(),
                simulated: laps_of_me == 0,
            })
            .collect()
    }

    /// CHAMP§14.1: a season is listed on its next round, with the player's
    /// place, their gap to the first and the last race they took part in — a
    /// round skipped is none of theirs — and what keeps it from running.
    #[test]
    fn a_season_is_listed_on_its_next_round_with_the_players_last_result() {
        let dir = crate::testutil::temp_dir("champ-list");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let mut champ = super::super::create(&conn, "Season").unwrap();
        champ.entries = vec![entry("me"), entry("a"), entry("b")];
        champ.rounds = ["r1", "r2", "r3"]
            .iter()
            .map(|id| {
                let round = serde_json::json!({ "id": id, "track_id": "spa", "weather_seed": "7" });
                Round {
                    format_overridden: true,
                    sessions: Template::GrandPrix.sessions(),
                    ..serde_json::from_value(round).unwrap()
                }
            })
            .collect();
        champ.rounds[0].name = Some("Opening".into());
        champ.state = ChampionshipState::Active;
        overlay::save_championship(&conn, &champ, "t").unwrap();
        let cfg = AppConfig::default();

        let fresh = &list(&conn, &cfg).unwrap()[0];
        assert_eq!(fresh.round.as_ref().map(|r| r.index), Some(0));
        assert_eq!((fresh.last_run_at, &fresh.last_result), (None, &None), "never run");
        assert!(
            fresh.blocking.iter().any(|i| i.entry_id.as_deref() == Some("me")),
            "the player's car is not installed"
        );

        let first = run("r1", &["a", "me", "b"], 10, "2026-01-01T00:00:00Z");
        overlay::replace_launch_results(&conn, &champ.id, "r1", &[2], &first).unwrap();
        let second = run("r2", &["a", "b", "me"], 0, "2026-01-02T00:00:00Z");
        overlay::replace_launch_results(&conn, &champ.id, "r2", &[2], &second).unwrap();
        let item = &list(&conn, &cfg).unwrap()[0];
        assert_eq!(item.round.as_ref().map(|r| r.index), Some(2));
        assert_eq!(item.last_run_at, Some(1_767_312_000_000));
        let last = item.last_result.as_ref().unwrap();
        assert_eq!(
            (last.name.as_str(), last.position),
            ("Opening", 2),
            "not the round skipped"
        );
        assert!(item.player_gap.is_some_and(|g| g > 0.0), "behind the first");
    }
}
