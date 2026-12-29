//! Where a championship's last launch stands, read from the launch journal
//! (RESULTAT§2): still in the game, back with its result, or interrupted —
//! what the round's action bar and the rail's mark show (CHAMP§14.4).

use std::collections::HashMap;

use rusqlite::Connection;
use serde::Serialize;

use super::launch::LaunchDetail;
use crate::overlay;
use crate::sessionlog::LaunchKind;

/// How many championship launches back a season's last one is looked for.
const LOOK_BACK: usize = 200;

/// A championship launch as the journal knows it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LaunchState {
    pub championship_id: String,
    pub round_id: String,
    /// The ranks, in the round, of the sessions it ran.
    pub sessions: Vec<usize>,
    /// Milliseconds since the epoch.
    pub started_at: i64,
    /// `None` while the game has not been seen closing.
    pub ended_at: Option<i64>,
    /// The game wrote a session back for it.
    pub recorded: bool,
    /// One of its sessions has a result in its round.
    pub resulted: bool,
}

fn detail_of(launch: &overlay::Launch) -> Option<LaunchDetail> {
    serde_json::from_str(launch.detail.as_deref()?).ok()
}

fn state(conn: &Connection, launch: &overlay::Launch) -> Option<LaunchState> {
    let detail = detail_of(launch)?;
    let sessions = detail.session_ranks();
    let resulted = super::result_lines(conn, &detail.championship_id)
        .ok()?
        .iter()
        .any(|l| l.round_id == detail.round_id && sessions.contains(&l.session));
    Some(LaunchState {
        recorded: overlay::session_of_launch(conn, launch.id).ok().flatten().is_some(),
        resulted,
        sessions,
        championship_id: detail.championship_id,
        round_id: detail.round_id,
        started_at: launch.started_at,
        ended_at: launch.ended_at,
    })
}

/// The last launch of championship `id`, if it was ever launched.
pub fn last_launch(conn: &Connection, id: &str) -> Result<Option<LaunchState>, String> {
    let recent =
        overlay::recent_launches(conn, LaunchKind::Championship.as_str(), LOOK_BACK).map_err(|e| e.to_string())?;
    // The season's own launch found first: only it has its results read.
    Ok(recent
        .iter()
        .find(|l| detail_of(l).is_some_and(|d| d.championship_id == id))
        .and_then(|l| state(conn, l)))
}

/// When each championship was last launched, in milliseconds since the epoch.
pub fn launched_at(conn: &Connection) -> Result<HashMap<String, i64>, String> {
    let recent =
        overlay::recent_launches(conn, LaunchKind::Championship.as_str(), LOOK_BACK).map_err(|e| e.to_string())?;
    let mut out = HashMap::new();
    // The latest first: a season's first one found is its last.
    for l in &recent {
        if let Some(d) = detail_of(l) {
            out.entry(d.championship_id).or_insert(l.started_at);
        }
    }
    Ok(out)
}

/// The championship launch whose game has not been seen closing, if the
/// launch still open is one.
pub fn open_launch(conn: &Connection) -> Result<Option<LaunchState>, String> {
    let open = overlay::open_launch(conn).map_err(|e| e.to_string())?;
    Ok(open
        .filter(|l| l.kind == LaunchKind::Championship.as_str())
        .and_then(|l| state(conn, &l)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitbox_championship::format::SessionKind;

    fn note(conn: &Connection, champ: &str, at: i64, kind: LaunchKind) -> i64 {
        let detail = LaunchDetail {
            championship_id: champ.into(),
            round_id: "r1".into(),
            entries: vec!["me".into()],
            sessions: vec![(SessionKind::Race, 2)],
            in_round: true,
            player_not_starting: false,
            formation_laps: 0,
        };
        overlay::insert_launch(
            conn,
            &overlay::Launch {
                kind: kind.as_str().into(),
                started_at: at,
                detail: Some(serde_json::to_string(&detail).unwrap()),
                ..Default::default()
            },
        )
        .unwrap()
    }

    /// CHAMP§14.4: a season's last launch is its own latest, open until its
    /// game closes; another season's or a plain session's launch is not it.
    #[test]
    fn the_last_launch_is_the_seasons_own_latest() {
        let dir = crate::testutil::temp_dir("champ-journal");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        assert_eq!(last_launch(&conn, "a").unwrap(), None, "never launched");
        note(&conn, "a", 10, LaunchKind::Championship);
        note(&conn, "b", 20, LaunchKind::Championship);
        note(&conn, "a", 30, LaunchKind::Session);
        let last = last_launch(&conn, "a").unwrap().expect("a's launch");
        assert_eq!((last.started_at, last.ended_at), (10, None));
        assert!(!last.recorded && !last.resulted, "nothing came back yet");
        assert_eq!(
            open_launch(&conn).unwrap(),
            None,
            "the launch open is a plain session's"
        );
        overlay::end_open_launches(&conn, 40).unwrap();
        note(&conn, "b", 50, LaunchKind::Championship);
        assert_eq!(open_launch(&conn).unwrap().map(|s| s.championship_id), Some("b".into()));
        assert_eq!(last_launch(&conn, "a").unwrap().and_then(|s| s.ended_at), Some(40));
    }
}
