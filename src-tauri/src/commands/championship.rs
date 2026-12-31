//! Façades of the championships (CHAMP§). Reads that touch the mods' folders
//! or the weather context run off the window; writes stay synchronous, so
//! two edits in a row land in the order they were made.

use super::prelude::*;
use crate::championship::{self, generator, import, launch, library::AppLibrary, ChampionshipView, ListItem};
use pitbox_championship::format::Template;
use pitbox_championship::hierarchy::{self, Gap};
use pitbox_championship::model::{Championship, ChampionshipState, Entry, Penalty, SeasonSettings, Session, Team};
use pitbox_championship::real_weekend::{round_weekends, RoundWeekend};
use pitbox_championship::recommended;
use pitbox_championship::ruleset::Ruleset;

fn data_url(bytes: &[u8]) -> String {
    // Re-encoded at import or at choice (JPEG or PNG); the browser sniffs
    // the real type, the prefix only has to be an image one.
    let mime = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        "image/png"
    } else {
        "image/jpeg"
    };
    format!("data:{mime};base64,{}", crate::enginesound::base64(bytes))
}

fn db_err(e: rusqlite::Error) -> String {
    e.to_string()
}

#[tauri::command]
pub async fn championship_list(app: AppHandle) -> Result<Vec<ListItem>, String> {
    read_off_window(app, championship::list).await
}

#[tauri::command]
pub async fn championship_view(app: AppHandle, id: String) -> Result<ChampionshipView, String> {
    off_window(app, move |app| {
        let cfg = crate::config::load(app);
        let config_dir = super::weather::config_dir(app)?;
        let db = tauri::Manager::state::<Db>(app);
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        let places = championship::Places {
            cfg: &cfg,
            config_dir: &config_dir,
        };
        championship::view(&conn, &places, &id)
    })
    .await
}

/// Where to find what a season lacks (MCP§8), as lines of the list of links.
/// The base first, lock released, then the registry — one request, the one
/// the mod updates make, and only when they are allowed (§4.7).
#[tauri::command]
pub async fn championship_sources(
    app: AppHandle,
    id: String,
) -> Result<Vec<championship::sources::SourceLink>, String> {
    off_window(app, move |app| {
        let cfg = crate::config::load(app);
        let (sources, missing, known) = {
            let db = tauri::Manager::state::<Db>(app);
            let conn = db.0.lock().map_err(|e| e.to_string())?;
            let sources = crate::overlay::championship_sources(&conn, &id).map_err(db_err)?;
            let lib = AppLibrary::new(&conn, &cfg);
            let missing: Vec<bool> = sources
                .iter()
                .map(|s| match s.kind.as_str() {
                    "car" => lib.car_label(&s.id).is_none(),
                    _ => lib.track_label(&s.id).is_none(),
                })
                .collect();
            let known = crate::linklist::known_archives(&conn).map_err(db_err)?;
            (sources, missing, known)
        };
        if !missing.contains(&true) {
            return Ok(Vec::new());
        }
        let registry = cfg
            .prefs
            .mod_updates_online
            .then(|| {
                crate::cup::fetch_registry()
                    .inspect_err(|e| log::warn!("championship sources: registry unreachable ({e})"))
                    .ok()
            })
            .flatten();
        let installed = |kind: &str, id: &str| {
            sources
                .iter()
                .zip(&missing)
                .any(|(s, m)| !m && s.kind == kind && s.id == id)
        };
        Ok(championship::sources::links(
            &sources,
            installed,
            registry.as_ref(),
            &known,
        ))
    })
    .await
}

#[tauri::command]
pub fn championship_create(db: State<Db>, name: String) -> Result<Championship, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    championship::create(&conn, &name)
}

/// A new draft from an existing season (CHAMP§3.1). The name comes from the
/// frontend, translated.
#[tauri::command]
pub fn championship_duplicate(db: State<Db>, id: String, name: String) -> Result<Championship, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    championship::duplicate(&conn, &id, &name)
}

#[tauri::command]
pub fn championship_save(db: State<Db>, championship: Championship) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    championship::save(&conn, championship)
}

#[tauri::command]
pub fn championship_delete(db: State<Db>, id: String) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::overlay::delete_championship(&conn, &id).map_err(db_err)
}

#[tauri::command]
pub fn championship_set_state(db: State<Db>, id: String, state: ChampionshipState) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    championship::set_state(&conn, &id, state)
}

#[tauri::command]
pub fn championship_image(db: State<Db>, id: String) -> Result<Option<String>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    Ok(crate::overlay::championship_image(&conn, &id)
        .map_err(db_err)?
        .map(|b| data_url(&b)))
}

/// An image chosen on disk, or `None` to remove it.
#[tauri::command]
pub fn championship_set_image(db: State<Db>, id: String, path: Option<std::path::PathBuf>) -> Result<(), String> {
    let bytes = path.map(|p| import::image_file(&p, 1024)).transpose()?;
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::overlay::set_championship_image(&conn, &id, bytes.as_deref()).map_err(db_err)
}

#[tauri::command]
pub async fn championship_import(app: AppHandle, path: std::path::PathBuf) -> Result<import::Imported, String> {
    read_off_window(app, move |conn, cfg| import::import_file(conn, cfg, &path)).await
}

#[tauri::command]
pub fn championship_rulesets(db: State<Db>) -> Result<Vec<Ruleset>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    championship::rulesets(&conn)
}

/// Creates or replaces one of the user's rulesets; a built-in one is never
/// stored (CHAMP§9.1).
#[tauri::command]
pub fn championship_save_ruleset(db: State<Db>, mut ruleset: Ruleset) -> Result<Ruleset, String> {
    if ruleset.id.is_empty() || ruleset.id.starts_with(pitbox_championship::ruleset::BUILTIN_PREFIX) {
        ruleset.id = championship::new_id("rs");
    }
    ruleset.builtin = false;
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::overlay::save_user_ruleset(&conn, &ruleset, &championship::now()).map_err(db_err)?;
    Ok(ruleset)
}

/// The settings a new season of the ruleset starts from (CHAMP§14.1bis).
#[tauri::command]
pub fn championship_advised_settings(db: State<Db>, ruleset_id: String) -> Result<SeasonSettings, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    Ok(recommended::advised(&championship::ruleset_of(&conn, &ruleset_id)))
}

/// The weekend of each round of the ruleset's real calendar (CHAMP§6.3).
#[tauri::command]
pub fn championship_round_weekends(db: State<Db>, ruleset_id: String) -> Result<Vec<RoundWeekend>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    Ok(round_weekends(&championship::ruleset_of(&conn, &ruleset_id)))
}

/// The season settings with a ruleset's advice copied in: all of it, or the
/// one setting the player resets (DISC§3). Nothing is saved here: the screen
/// saves the season as it saves every change.
#[tauri::command]
pub fn championship_apply_recommended(
    db: State<Db>,
    ruleset_id: String,
    mut settings: SeasonSettings,
    setting: Option<recommended::Setting>,
) -> Result<SeasonSettings, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let rules = championship::ruleset_of(&conn, &ruleset_id);
    match setting {
        Some(s) => recommended::reset(&mut settings, &rules, s),
        None => recommended::apply(&mut settings, &rules),
    }
    Ok(settings)
}

#[tauri::command]
pub fn championship_delete_ruleset(db: State<Db>, id: String) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    if crate::overlay::ruleset_users(&conn, &id).map_err(db_err)? > 0 {
        return Err(crate::errors::CHAMPIONSHIP_RULESET_IN_USE.into());
    }
    crate::overlay::delete_user_ruleset(&conn, &id).map_err(db_err)
}

#[tauri::command]
pub fn championship_teams(db: State<Db>) -> Result<Vec<Team>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::overlay::list_teams(&conn).map_err(db_err)
}

/// Team id → the seasons entering it, every championship's (CHAMP§14.1bis).
#[tauri::command]
pub fn championship_team_seasons(db: State<Db>) -> Result<std::collections::BTreeMap<String, Vec<String>>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    Ok(championship::team_origins(&conn, "")?.0)
}

/// Team id → the disciplines of the seasons entering it (CHAMP§14.1bis).
#[tauri::command]
pub fn championship_team_disciplines(db: State<Db>) -> Result<std::collections::BTreeMap<String, Vec<String>>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    Ok(championship::team_origins(&conn, "")?.1)
}
#[tauri::command]
pub fn championship_save_team(db: State<Db>, mut team: Team) -> Result<Team, String> {
    if team.id.is_empty() {
        team.id = championship::new_id("team");
    }
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::overlay::save_team(&conn, &team, &championship::now()).map_err(db_err)?;
    Ok(team)
}

#[tauri::command]
pub fn championship_delete_team(db: State<Db>, id: String) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::overlay::delete_team(&conn, &id).map_err(db_err)
}

#[tauri::command]
pub fn championship_team_logo(db: State<Db>, id: String) -> Result<Option<String>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    Ok(crate::overlay::team_logo(&conn, &id)
        .map_err(db_err)?
        .map(|b| data_url(&b)))
}

#[tauri::command]
pub fn championship_set_team_logo(db: State<Db>, id: String, path: Option<std::path::PathBuf>) -> Result<(), String> {
    let bytes = path.map(|p| import::image_file(&p, 256)).transpose()?;
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::overlay::set_team_logo(&conn, &id, bytes.as_deref()).map_err(db_err)
}

#[tauri::command]
pub fn championship_add_penalty(db: State<Db>, championship_id: String, mut penalty: Penalty) -> Result<(), String> {
    if penalty.id.is_empty() {
        penalty.id = championship::new_id("pen");
    }
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::overlay::insert_championship_penalty(&conn, &championship_id, &penalty, &championship::now()).map_err(db_err)
}

/// Completes a race the player left by a draw, on their choice (CHAMP§14.4ter).
#[tauri::command]
pub fn championship_simulate_race(
    db: State<Db>,
    championship_id: String,
    round_id: String,
    rank: usize,
) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    championship::results::simulate(&conn, &championship_id, &round_id, rank)
}

/// Passes a qualifying: the player last on it, without a time (CHAMP§14.4bis).
#[tauri::command]
pub fn championship_pass_qualifying(
    db: State<Db>,
    championship_id: String,
    round_id: String,
    rank: usize,
) -> Result<(), String> {
    // A session under way still has its result to write.
    if super::session::is_game_running() {
        return Err(crate::errors::CHAMPIONSHIP_GAME_RUNNING.into());
    }
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    championship::results::pass_qualifying(&conn, &championship_id, &round_id, rank)
}

/// Draws every race a round has left, without the player (CHAMP§14.4bis).
#[tauri::command]
pub fn championship_skip_round(
    app: AppHandle,
    db: State<Db>,
    championship_id: String,
    round_id: String,
) -> Result<(), String> {
    // A session under way still has its result to write.
    if super::session::is_game_running() {
        return Err(crate::errors::CHAMPIONSHIP_GAME_RUNNING.into());
    }
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    championship::results::skip_round(&conn, &cfg, &championship_id, &round_id)
}

/// Clears the launch of a round that `first` opens, for it to be run again
/// (CHAMP§14.4).
#[tauri::command]
pub fn championship_clear_launch(
    db: State<Db>,
    championship_id: String,
    round_id: String,
    first: usize,
) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    championship::clear_launch(&conn, &championship_id, &round_id, first)
}

/// Saves a season whose started round takes another weekend, clearing that
/// round's results (CHAMP§3.2).
#[tauri::command]
pub fn championship_reformat_round(db: State<Db>, championship: Championship, round_id: String) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    championship::reformat(&conn, championship, &round_id)
}

/// The last launch of a season, from the launch journal (CHAMP§14.4).
#[tauri::command]
pub fn championship_last_launch(
    db: State<Db>,
    id: String,
) -> Result<Option<championship::journal::LaunchState>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    championship::journal::last_launch(&conn, &id)
}

/// The championship launch still in the game, if any.
#[tauri::command]
pub fn championship_open_launch(db: State<Db>) -> Result<Option<championship::journal::LaunchState>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    championship::journal::open_launch(&conn)
}

#[tauri::command]
pub fn championship_delete_penalty(db: State<Db>, id: String) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::overlay::delete_championship_penalty(&conn, &id).map_err(db_err)
}

#[derive(serde::Serialize)]
pub struct LaunchSetup {
    setup: serde_json::Value,
    detail: launch::LaunchDetail,
}

/// The real weather of a past day at a round's track (CHAMP§5.5), and of the
/// `days_before` days of the launches before its race, read from Open-Meteo's
/// archive for the round to keep. Off the window thread: it
/// asks a web service.
#[tauri::command]
pub async fn championship_real_weather(
    app: AppHandle,
    track_id: String,
    layout: Option<String>,
    date: String,
    days_before: u32,
) -> Result<pitbox_weather::archive::WeatherArchive, String> {
    off_window(app, move |app| {
        let ac = crate::config::load(app)
            .ac_install_path
            .ok_or(crate::errors::AC_NOT_CONFIGURED)?;
        let today = chrono::Utc::now().date_naive();
        crate::weather::archive::read(&ac, &track_id, layout.as_deref(), &date, days_before, today)
    })
    .await
}

/// Keeps a round's real weather once read (`championship_real_weather`).
#[tauri::command]
pub fn championship_keep_real_weather(
    db: State<Db>,
    id: String,
    round_id: String,
    archive: pitbox_weather::archive::WeatherArchive,
) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::overlay::keep_real_weather(&conn, &id, &round_id, &archive).map_err(db_err)
}

/// The fuel warnings of a season the wizard is about to create
/// (CHAMP§14.1bis). Nothing is saved.
#[tauri::command]
pub async fn championship_fuel_issues(
    app: AppHandle,
    championship: Championship,
) -> Result<Vec<pitbox_championship::validate::ChampionshipIssue>, String> {
    let config_dir = super::weather::config_dir(&app)?;
    read_off_window(app, move |conn, cfg| {
        let places = championship::Places {
            cfg,
            config_dir: &config_dir,
        };
        Ok(championship::fuel_issues(conn, &places, &championship))
    })
    .await
}

/// The session one launch of a round sends to the game, laid on the session
/// screen's own settings (`base`). The launch is named by its first session,
/// its rank in the round (CHAMP§6). Refused while validation blocks the round.
#[tauri::command]
pub async fn championship_launch_setup(
    app: AppHandle,
    championship_id: String,
    round_id: String,
    first: usize,
    base: serde_json::Value,
) -> Result<LaunchSetup, String> {
    let config_dir = super::weather::config_dir(&app)?;
    read_off_window(app, move |conn, cfg| {
        let champ = championship::load(conn, &championship_id)?;
        let ruleset = championship::season_ruleset(conn, &champ);
        let results = championship::result_lines(conn, &champ.id)?;
        let penalties = crate::overlay::list_championship_penalties(conn, &champ.id).map_err(db_err)?;
        // Each entry in its class: the grid by class groups deduced ones too,
        // and the check reads the season as the championship screen does.
        let classed = championship::classes::with_deduced(conn, &champ, &ruleset);
        let issues = pitbox_championship::validate::validate(&classed, &AppLibrary::new(conn, cfg), &ruleset, &results);
        if pitbox_championship::validate::blocks_round(&issues, &round_id) {
            return Err(crate::errors::CHAMPIONSHIP_ROUND_BLOCKED.into());
        }
        let round = champ
            .rounds
            .iter()
            .position(|r| r.id == round_id)
            .ok_or(crate::errors::CHAMPIONSHIP_ROUND_MISSING)?;
        let (setup, detail) =
            launch::build_setup(&classed, &results, &penalties, &ruleset, round, first, base, &|id| {
                let ac = cfg.ac_install_path.as_deref()?;
                crate::weather::plans::find_plan(&config_dir, ac, id)
            })?;
        if champ.state == ChampionshipState::Draft {
            crate::overlay::set_championship_state(conn, &champ.id, ChampionshipState::Active, &championship::now())
                .map_err(db_err)?;
        }
        Ok(LaunchSetup { setup, detail })
    })
    .await
}

/// What the result screen adds when the session was a championship's
/// (CHAMP§14.4); `None` otherwise.
#[tauri::command]
pub fn championship_return(
    app: AppHandle,
    db: State<Db>,
    launch_id: i64,
) -> Result<Option<championship::ReturnView>, String> {
    let dir = crate::rules::config_dir(&app)?;
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    championship::return_view(&conn, &cfg, &dir, launch_id)
}

/// The cars a generator would draw from, by id: the wizard shows the pool
/// before it creates the field (CHAMP§14.1bis).
#[tauri::command]
pub async fn championship_generator_pool(
    app: AppHandle,
    generator: generator::Generator,
) -> Result<Vec<String>, String> {
    read_off_window(app, move |conn, cfg| {
        let cars = AppLibrary::new(conn, cfg).cars();
        Ok(generator::pool_ids(&generator, &cars))
    })
    .await
}

/// Each installed car's liveries, in folder order: a pool fills the field with
/// its cars and their liveries (CHAMP§14.1bis).
#[tauri::command]
pub async fn championship_liveries(app: AppHandle) -> Result<std::collections::BTreeMap<String, Vec<String>>, String> {
    read_off_window(app, |conn, cfg| {
        let cars = AppLibrary::new(conn, cfg).cars();
        Ok(cars.into_iter().map(|(id, c)| (id, c.skins)).collect())
    })
    .await
}

/// Each installed track's layouts, by their names and lengths: what the wizard
/// picks a round's layout from (CHAMP§14.1bis).
#[tauri::command]
pub async fn championship_track_layouts(
    app: AppHandle,
) -> Result<std::collections::BTreeMap<String, Vec<crate::track_level::LayoutFacts>>, String> {
    read_off_window(app, |conn, cfg| {
        crate::library::track_layout_facts(conn, cfg).map_err(|e| e.to_string())
    })
    .await
}

/// The car class each car falls in, for a season drawn class by class
/// (CHAMP§14.1bis).
#[tauri::command]
pub async fn championship_car_classes(
    app: AppHandle,
    car_ids: Vec<String>,
    classes: Vec<pitbox_championship::classes::CarClass>,
) -> Result<std::collections::BTreeMap<String, String>, String> {
    read_off_window(app, move |conn, _| {
        Ok(championship::classes::of_cars(conn, &car_ids, &classes))
    })
    .await
}

/// What goes with each discipline (CHAMP§14.1bis), shipped data.
#[tauri::command]
pub fn championship_fits() -> pitbox_championship::fits::Fits {
    pitbox_championship::fits::fits()
}

/// The other names of each real circuit (CHAMP§14.1bis), shipped data.
#[tauri::command]
pub fn championship_track_aliases() -> std::collections::BTreeMap<String, Vec<String>> {
    pitbox_championship::track_aliases::track_aliases()
}

#[derive(serde::Serialize)]
pub struct Spread {
    entries: Vec<Entry>,
    /// Entries whose hand-typed values the spread replaced (CHAMP§4.2).
    overwritten: Vec<String>,
}

/// Ballast and restrictor spread along the team order (CHAMP§4.2). Pure: the
/// screen saves the result once confirmed.
#[tauri::command]
pub fn championship_spread(championship: Championship, gap: Gap) -> Spread {
    let overwritten = hierarchy::hand_edited_in_the_way(&championship);
    let mut entries = championship.entries;
    hierarchy::spread(&mut entries, &championship.team_ids, gap);
    Spread { entries, overwritten }
}

/// The sessions of a shipped weekend model (CHAMP§6.1): with its days and
/// times when the season spreads its weekend, all chained on race day when
/// it does not (CHAMP§6.3).
#[tauri::command]
pub fn championship_template(template: Template, spread: bool) -> Vec<Session> {
    if spread {
        template.sessions()
    } else {
        template.chained()
    }
}

/// The game has closed, or Pit Box starts: the referee's journal is filed
/// away and judged, and its app unlinked (DISC§6). Called by the end of a
/// session (`sessionlog`) before the window hears of it, so the result
/// screen finds the penalties.
pub(crate) fn settle_referee(app: &AppHandle, conn: &rusqlite::Connection) {
    let ac = crate::config::load(app).ac_install_path;
    let (Some(ac), Some(docs), Ok(dir)) = (ac, crate::media::documents_ac_dir(), crate::rules::config_dir(app)) else {
        return;
    };
    championship::referee::finish(conn, &ac, &docs, &dir);
}
