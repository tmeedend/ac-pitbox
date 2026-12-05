//! The Pit Box app in the game (DISC§6): linked for a championship launch
//! whose ruleset judges something, it keeps a journal of the session that
//! Pit Box files away when the game closes. Never a prerequisite: a launch
//! goes ahead without it, and every failure here is logged, not raised.
//!
//! The journal is kept as the app wrote it, under
//! `<data>/referee/journals/<championship>/`: what it holds is read by the
//! judging on the way back (DISC§7.3), not yet written.

use std::path::{Path, PathBuf};

use pitbox_championship::ruleset::Judged;
use pitbox_championship::validate::{ChampionshipIssue, IssueCode, Severity};
use serde::Serialize;

use crate::luaapp::LuaApp;

const APP: LuaApp = LuaApp {
    id: "pitbox_referee",
    source_parent: "referee",
    files: &[
        (
            "manifest.ini",
            include_str!("../../resources/csp/pitbox_referee/manifest.ini"),
        ),
        (
            "pitbox_referee.lua",
            include_str!("../../resources/csp/pitbox_referee/pitbox_referee.lua"),
        ),
    ],
    // Logged only: the launch goes ahead without the app.
    taken: "apps/lua/pitbox_referee is not Pit Box's",
};

/// What the app is told of the session it watches.
#[derive(Debug, Clone, Serialize)]
pub struct Job {
    pub championship_id: String,
    pub round_id: String,
    pub launch: usize,
    pub judged: Judged,
}

/// Whether a ruleset gives the app anything to watch.
pub fn needed(judged: &Judged) -> bool {
    judged != &Judged::default()
}

/// The warning of a season whose ruleset the app should judge, on a game
/// without Custom Shaders Patch to run it.
pub fn csp_issue(ac: &Path, judged: &Judged) -> Option<ChampionshipIssue> {
    (needed(judged) && crate::online::readiness::csp_build(ac).is_none())
        .then(|| ChampionshipIssue::new(IssueCode::RefereeWithoutCsp, Severity::Warning))
}

/// Links the app and writes its job, after setting aside what a previous
/// session left behind.
pub fn prepare(ac: &Path, ac_documents: &Path, data_dir: &Path, job: &Job) -> Result<(), String> {
    file_journal(ac_documents, data_dir);
    APP.install(ac, &data_dir.join(APP.source_parent).join(APP.id))?;
    let work = APP.work(ac_documents);
    std::fs::create_dir_all(&work).map_err(|e| format!("{} : {e}", work.display()))?;
    let text = serde_json::to_string(job).map_err(|e| e.to_string())?;
    std::fs::write(work.join("job.json"), text).map_err(|e| format!("{} : {e}", work.display()))
}

/// Before a round's launch: the app linked when its ruleset judges something.
/// Best-effort, logged: the race runs without it.
pub fn before_launch(conn: &rusqlite::Connection, ac: &Path, data_dir: &Path, detail: &super::launch::LaunchDetail) {
    let Ok(champ) = super::load(conn, &detail.championship_id) else {
        return;
    };
    let judged = super::ruleset_of(conn, &champ.ruleset_id).judged;
    if !needed(&judged) {
        return;
    }
    let Some(docs) = crate::media::documents_ac_dir() else {
        log::warn!("referee: no Documents\\Assetto Corsa folder, the app is not linked");
        return;
    };
    let job = Job {
        championship_id: detail.championship_id.clone(),
        round_id: detail.round_id.clone(),
        launch: detail.launch,
        judged,
    };
    if let Err(e) = prepare(ac, &docs, data_dir, &job) {
        log::warn!("referee: app not linked ({e})");
    }
}

/// The game has closed (or Pit Box starts): the journal is filed away and the
/// app unlinked, so a game started by hand afterwards does not carry it.
pub fn finish(ac: &Path, ac_documents: &Path, data_dir: &Path) {
    file_journal(ac_documents, data_dir);
    APP.uninstall(ac, ac_documents);
}

/// Moves the app's journal, if any, to Pit Box's data, named after its
/// championship, round and launch.
fn file_journal(ac_documents: &Path, data_dir: &Path) -> Option<PathBuf> {
    let from = APP.work(ac_documents).join("journal.json");
    let text = std::fs::read_to_string(&from).ok()?;
    let head: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    let field = |k: &str| match &head[k] {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        _ => "unknown".into(),
    };
    let dir = data_dir.join("referee").join("journals").join(field("championship_id"));
    let to = dir.join(format!(
        "{}-{}-{}.json",
        field("round_id"),
        field("launch"),
        chrono::Local::now().format("%Y%m%d-%H%M%S")
    ));
    let moved = std::fs::create_dir_all(&dir)
        .and_then(|_| std::fs::write(&to, &text))
        .and_then(|_| std::fs::remove_file(&from));
    match moved {
        Ok(()) => Some(to),
        Err(e) => {
            log::warn!("referee: journal {} not filed ({e})", from.display());
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job() -> Job {
        Job {
            championship_id: "ch1".into(),
            round_id: "r1".into(),
            launch: 0,
            judged: Judged {
                drs_one_second: true,
                ..Judged::default()
            },
        }
    }

    /// DISC§6: the app is linked for the session only, with its job; when the
    /// game closes, the journal goes to Pit Box's data and nothing stays in
    /// the game's folder.
    #[test]
    fn the_app_is_linked_for_the_session_and_its_journal_filed_after() {
        let base = crate::testutil::temp_dir("referee");
        let (ac, docs, data) = (base.join("ac"), base.join("docs"), base.join("data"));
        std::fs::create_dir_all(ac.join("apps").join("lua")).unwrap();
        prepare(&ac, &docs, &data, &job()).unwrap();
        let link = APP.link(&ac);
        assert!(crate::activation::is_junction(&link), "linked for the session");
        assert!(
            link.join("pitbox_referee.lua").is_file(),
            "the script reachable through it"
        );
        let job_text = std::fs::read_to_string(docs.join("pitbox_referee").join("job.json")).unwrap();
        assert!(
            job_text.contains("\"drs_one_second\":true"),
            "the rules judged: {job_text}"
        );

        std::fs::write(
            docs.join("pitbox_referee").join("journal.json"),
            r#"{"championship_id":"ch1","round_id":"r1","launch":0,"events":[]}"#,
        )
        .unwrap();
        finish(&ac, &docs, &data);
        assert!(!link.exists(), "unlinked after the game");
        assert!(!docs.join("pitbox_referee").join("job.json").exists(), "the job gone");
        let filed: Vec<_> = std::fs::read_dir(data.join("referee").join("journals").join("ch1"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(filed.len(), 1, "one journal filed: {filed:?}");
        assert!(filed[0].starts_with("r1-0-"), "named after round and launch: {filed:?}");
    }

    /// A ruleset that judges nothing does not need the app.
    #[test]
    fn nothing_judged_needs_no_app() {
        assert!(!needed(&Judged::default()));
        assert!(needed(&job().judged));
    }

    /// DISC§6: a judged ruleset on a game without CSP is a warning; with CSP,
    /// or with nothing judged, nothing is said.
    #[test]
    fn a_game_without_csp_is_warned_of_only_when_something_is_judged() {
        let ac = crate::testutil::temp_dir("referee-csp");
        let judged = job().judged;
        assert!(csp_issue(&ac, &judged).is_some(), "judged, no CSP");
        assert!(csp_issue(&ac, &Judged::default()).is_none(), "nothing judged");
        let config = ac.join("extension").join("config");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(
            config.join("data_manifest.ini"),
            "[VERSION]\nSHADERS_PATCH_BUILD=3000\n",
        )
        .unwrap();
        assert!(csp_issue(&ac, &judged).is_none(), "CSP installed");
    }
}
