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
pub mod share;
pub mod sources;
pub mod summary;
pub mod transfer;

use std::collections::BTreeMap;
use std::path::Path;

use pitbox_championship::conditions::WeatherChoice;
use pitbox_championship::format::SessionKind;
use pitbox_championship::grid::{race_rules, RaceRule};
use pitbox_championship::knockout::{knockouts, Stage};
use pitbox_championship::lock::{self, Locks};
use pitbox_championship::model::{Championship, ChampionshipState, Penalty, ResultLine, Round, Team};
use pitbox_championship::recommended;
use pitbox_championship::ruleset::{self, RetainedRounds, Ruleset};
use pitbox_championship::session_rules::{session_rules, SessionRules};
use pitbox_championship::standings::{before_last_round, standings, Standings};
use pitbox_championship::validate::{validate, ChampionshipIssue, IssueCode, Severity};
use pitbox_weather::plan::{SessionSpan, WeatherSlot};
use pitbox_weather::validate::PlanUsage;
use rusqlite::Connection;
use serde::Serialize;

use crate::config::AppConfig;
use crate::overlay::{self, StoredResult};
use library::{AppLibrary, CarLabel, TrackLabel};
pub use listing::{list, ListItem};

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

/// What the season screen paints a round with (CHAMP§5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RoundState {
    Run,
    Next,
    Upcoming,
    Blocked,
}

#[derive(Debug, Clone, Serialize)]
pub struct LaunchView {
    /// The launch's sessions, by rank in the round: the first names it (CHAMP§6).
    pub sessions: Vec<usize>,
    /// Its day, an offset from the round's date (CHAMP§6.3).
    pub day: i32,
    /// The game clock at its start, in hours, and how fast the clock runs:
    /// with the timeline, the hour of each session (CHAMP§6).
    pub start_hours: f32,
    /// Where that start comes from when nobody typed it (CHAMP§6.3).
    pub placed: Option<pitbox_championship::model::Placed>,
    pub time_multiplier: u32,
    /// Practice, qualifying and race on the minutes axis (METEO§2.2).
    pub timeline: Vec<SessionSpan>,
    /// The plan the launch names is in the library.
    pub weather_found: bool,
    /// The slots made from the round's real weather (CHAMP§5.5), which no plan
    /// of the library holds for the band to draw.
    pub weather_slots: Option<Vec<WeatherSlot>>,
    /// The launch's race has no known length of its own (METEO§2.2): the
    /// round asks how long its weather runs.
    pub open_length: bool,
    pub run: bool,
    /// Not run, and a later launch of the round has: the player went past it
    /// — a practice skipped, a qualifying left for the standings' grid
    /// (CHAMP§14.4bis). The round counts as run without it.
    pub passed: bool,
    /// The races whose grid the game builds from the qualifying before them
    /// (CHAMP§8.3): given a start of their own, Pit Box builds it instead.
    pub game_grids: Vec<usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RoundView {
    pub round_id: String,
    pub state: RoundState,
    pub launches: Vec<LaunchView>,
    /// The player's best finish and points in the round, once run.
    pub player_position: Option<u32>,
    pub player_points: f64,
    /// The races whose grid reverses a number drawn (DISC§10.2): their rank
    /// and the number, said before the start.
    pub drawn_reversals: Vec<(usize, u32)>,
    /// Its races not run to the end, by rank: to run again or to simulate
    /// (CHAMP§14.4ter).
    pub left_races: Vec<usize>,
    /// What each session's rules say, by rank (DISC§7.5).
    pub session_rules: Vec<SessionRules>,
    /// Its knockout qualifyings, each its stages and the cars they run (DISC§9.4).
    pub knockouts: Vec<Vec<Stage>>,
    /// The grid each race will really start on, by session rank (CHAMP§8.1).
    pub grids: Vec<Option<RaceRule>>,
    /// Its days' skies and its races' starts (CHAMP§14.2).
    pub brief: brief::RoundBrief,
}

/// Everything the championship screen shows (CHAMP§14.2).
#[derive(Debug, Clone, Serialize)]
pub struct ChampionshipView {
    pub championship: Championship,
    pub ruleset: Ruleset,
    pub standings: Standings,
    /// The standings before the last round run (CHAMP§14.2).
    pub previous: Option<Standings>,
    /// The car class of each entry that does not set one, deduced from its
    /// car (CHAMP§7.3).
    pub deduced_classes: BTreeMap<String, String>,
    pub results: Vec<StoredResult>,
    pub penalties: Vec<Penalty>,
    pub issues: Vec<ChampionshipIssue>,
    pub rounds: Vec<RoundView>,
    pub tracks: BTreeMap<String, TrackLabel>,
    pub cars: BTreeMap<String, CarLabel>,
    pub teams: Vec<Team>,
    /// Team id → the other seasons entering it, by name: where a saved team
    /// comes from, on the field's screen (CHAMP§4).
    pub team_seasons: BTreeMap<String, Vec<String>>,
    /// Team id → the disciplines of the other seasons entering it: saved
    /// teams are offered by discipline first (CHAMP§14.1bis).
    pub team_disciplines: BTreeMap<String, Vec<String>>,
    pub has_image: bool,
    /// The retained results on this calendar (DISC§4.1), transposed when it
    /// is not the real season's length.
    pub retained: RetainedRounds,
    /// The success ballast of each car for the next round to run (DISC§4.6).
    pub success_ballast: BTreeMap<String, u32>,
    /// The season settings away from the ruleset's advice (DISC§3).
    pub drift: Vec<recommended::Setting>,
    /// Where the first round falls (CHAMP§5.6): the season's date, else the
    /// second Sunday of March of the year its library dates it by — what
    /// « Regenerate the dates » starts from.
    pub calendar_start: String,
    /// What the season's time fixes, shown read-only (CHAMP§3.2).
    pub locks: Locks,
    /// When the season was created and last saved (RFC 3339).
    pub created_at: String,
    pub updated_at: String,
    /// Entry id → driver, as the latest launch named them (`names::on_screen`).
    pub drivers: BTreeMap<String, String>,
    /// The grids its races really started on (CHAMP§14.3).
    pub starts: Vec<results::StartingGrid>,
}

/// Where the screen's reads take place: the base, and the paths that a launch
/// would use.
pub struct Places<'a> {
    pub cfg: &'a AppConfig,
    pub config_dir: &'a Path,
}

/// A launch's timeline, and whether the plan it names is in the library.
struct LaunchWeather {
    launch: pitbox_championship::weekend::Launch,
    start_hours: f32,
    time_multiplier: u32,
    timeline: Vec<SessionSpan>,
    found: bool,
    slots: Option<Vec<WeatherSlot>>,
    open_length: bool,
}

/// What only the disk tells of every launch (CHAMP§13): its weather, a plan
/// set on the season checked against each round's track and length, and the
/// cars short of fuel (DISC§12.3). `champ`: its entries in their class.
fn launch_issues(
    conn: &Connection,
    places: &Places,
    champ: &Championship,
    lines: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
) -> (Vec<ChampionshipIssue>, Vec<Vec<LaunchWeather>>) {
    let mut issues = Vec::new();
    let mut timelines = Vec::new();
    let thirsts = fuel::Thirsts::new(conn, places.cfg);
    let plan_of = |id: &pitbox_weather::plan::WeatherPlanId| {
        let ac = places.cfg.ac_install_path.as_deref()?;
        crate::weather::plans::find_plan(places.config_dir, ac, id)
    };
    for (ri, round) in champ.rounds.iter().enumerate() {
        let mut per_launch: Vec<LaunchWeather> = Vec::new();
        for l in round.launches(&champ.settings) {
            let cond = round.conditions_of(&champ.settings, &l);
            let (start_hours, time_multiplier) = (cond.time_hours.value, cond.time_multiplier.value.unwrap_or(1));
            let setup = launch::build_setup(
                champ,
                lines,
                penalties,
                ruleset,
                ri,
                l.first(),
                serde_json::json!({}),
                &plan_of,
            )
            .ok()
            .and_then(|(v, d)| Some((serde_json::from_value::<crate::launch::RaceSetup>(v).ok()?, d)));
            let (Some((setup, detail)), Some(ac)) = (setup, places.cfg.ac_install_path.as_deref()) else {
                per_launch.push(LaunchWeather {
                    launch: l,
                    start_hours,
                    time_multiplier,
                    timeline: Vec::new(),
                    found: true,
                    slots: None,
                    open_length: false,
                });
                continue;
            };
            let preview =
                crate::weather::plans::preview_for(conn, ac, places.config_dir, &setup, PlanUsage::Championship);
            let is_plan = matches!(cond.weather.value, WeatherChoice::Plan { .. });
            issues.extend(
                preview
                    .issues
                    .into_iter()
                    .map(|i| ChampionshipIssue::weather(&round.id, l.first(), i)),
            );
            // A race already run is past warning.
            let run = |rank: usize| lines.iter().any(|r| r.round_id == round.id && r.session == rank);
            if !detail.sessions.iter().any(|&(k, rank)| k.is_race() && run(rank)) {
                let minutes = estimated_race(&preview.timeline, preview.open_length);
                issues.extend(thirsts.short(champ, ruleset, round, &detail, &setup, minutes));
            }
            // CHAMP§6: a start typed before the previous launch of the day is
            // over is said, not refused — the game simply restarts. A real or
            // typical hour is a sky, not a promise: time running faster than
            // the day overruns it on every round.
            if let Some(prev) = per_launch.last().filter(|p| p.launch.day == l.day) {
                if l.start_hours.is_some() && l.placed.is_none() && start_hours < launch_end(prev) {
                    issues.push(
                        ChampionshipIssue::new(IssueCode::StartBeforePreviousEnds, Severity::Info)
                            .round(&round.id)
                            .at_session(l.first()),
                    );
                }
            }
            per_launch.push(LaunchWeather {
                launch: l,
                start_hours,
                time_multiplier,
                timeline: preview.timeline,
                found: preview.found || !is_plan,
                slots: preview.slots,
                open_length: preview.open_length,
            });
        }
        timelines.push(per_launch);
    }
    (issues, timelines)
}

/// The game clock, in hours, at which a launch ends; never past what is
/// known — an unknown length counts as none.
fn launch_end(l: &LaunchWeather) -> f32 {
    let minutes = l.timeline.iter().map(SessionSpan::end_min).fold(0.0, f32::max);
    l.start_hours + minutes * l.time_multiplier as f32 / 60.0
}

/// The races of a round nobody can start, and those still to run or to
/// simulate, by rank (CHAMP§14.4ter).
struct RoundRaces {
    empty: Vec<usize>,
    left: Vec<usize>,
}

fn round_views(
    champ: &Championship,
    ruleset: &Ruleset,
    lines: &[ResultLine],
    issues: &[ChampionshipIssue],
    standings: &Standings,
    timelines: Vec<Vec<LaunchWeather>>,
    races: Vec<RoundRaces>,
) -> Vec<RoundView> {
    let player = champ.player().map(|p| p.id.clone());
    let me = player
        .as_ref()
        .and_then(|p| standings.drivers.iter().find(|d| &d.entry_id == p));
    let mut next_given = false;
    champ
        .rounds
        .iter()
        .zip(timelines)
        .zip(races)
        .map(|((r, timelines), races)| {
            let mut launches: Vec<LaunchView> = timelines
                .into_iter()
                .map(|w| LaunchView {
                    game_grids: w
                        .launch
                        .sessions
                        .iter()
                        .copied()
                        .filter(|&rank| {
                            r.sessions.get(rank).is_some_and(|s| s.kind.is_race())
                                && pitbox_championship::grid::game_builds(&champ.settings, r, rank)
                        })
                        .collect(),
                    run: lines
                        .iter()
                        .any(|x| x.round_id == r.id && w.launch.position_of(x.session).is_some()),
                    passed: false,
                    sessions: w.launch.sessions,
                    day: w.launch.day,
                    start_hours: w.start_hours,
                    placed: w.launch.placed,
                    time_multiplier: w.time_multiplier,
                    timeline: w.timeline,
                    weather_found: w.found,
                    weather_slots: w.slots,
                    open_length: w.open_length,
                })
                .collect();
            let gone = passed(&launches.iter().map(|l| l.run).collect::<Vec<_>>());
            for (l, gone) in launches.iter_mut().zip(gone) {
                l.passed = gone || l.sessions.iter().all(|k| races.empty.contains(k));
            }
            let run = !launches.is_empty() && launches.iter().all(|l| l.run || l.passed);
            let blocked = pitbox_championship::validate::blocks_round(issues, &r.id);
            let state = if run {
                RoundState::Run
            } else if blocked {
                RoundState::Blocked
            } else if !next_given {
                next_given = true;
                RoundState::Next
            } else {
                RoundState::Upcoming
            };
            let score = me.and_then(|d| d.rounds.iter().find(|s| s.round_id == r.id));
            let session_rules = round_session_rules(ruleset, champ, r, &launches);
            RoundView {
                round_id: r.id.clone(),
                state,
                launches,
                player_position: score.and_then(|s| s.best_position),
                player_points: score.map_or(0.0, |s| s.points),
                drawn_reversals: drawn_reversals(champ, r),
                left_races: races.left,
                session_rules,
                knockouts: knockouts(champ, r),
                grids: race_rules(&champ.settings, r),
                brief: brief::brief(champ, r),
            }
        })
        .collect()
}

/// The rules of each session of round `r`, its minutes at the length of the
/// launch that runs it (DISC§7.5).
fn round_session_rules(
    ruleset: &Ruleset,
    champ: &Championship,
    r: &Round,
    launches: &[LaunchView],
) -> Vec<SessionRules> {
    (0..r.sessions.len())
        .map(|rank| {
            session_rules(
                ruleset,
                r,
                rank,
                champ.entries.len() as u32,
                race_minutes_of(launches, rank),
            )
        })
        .collect()
}

/// The race of the launch that runs session `rank`, in minutes, as the
/// launch estimates it (`weather::plans::race_minutes`): the round page says
/// the regulation's minutes at the length the launch will bring them to.
fn race_minutes_of(launches: &[LaunchView], rank: usize) -> Option<f32> {
    let launch = launches.iter().find(|l| l.sessions.contains(&rank))?;
    estimated_race(&launch.timeline, launch.open_length)
}

fn estimated_race(timeline: &[SessionSpan], open_length: bool) -> Option<f32> {
    // A length the driver typed is the weather's, not an estimate the launch reads.
    if open_length {
        return None;
    }
    timeline
        .iter()
        .rfind(|s| s.kind == pitbox_weather::plan::SessionKind::Race)
        .map(|s| s.duration_min)
        .filter(|m| *m > 0.0)
}

/// Which launches of a round, by whether each has run, the player went past:
/// not run, a later one run (CHAMP§14.4bis).
fn passed(run: &[bool]) -> Vec<bool> {
    (0..run.len())
        .map(|i| !run[i] && run[i + 1..].contains(&true))
        .collect()
}

fn drawn_reversals(champ: &Championship, r: &Round) -> Vec<(usize, u32)> {
    use pitbox_championship::grid::{drawn_reversed, effective_rule, GridRule};
    (0..r.sessions.len())
        .filter(|&rank| r.sessions[rank].kind.is_race())
        .filter_map(|rank| match effective_rule(&champ.settings, r, rank) {
            GridRule::ReverseDrawnTopOfPreviousRace { min, max } => Some((rank, drawn_reversed(r, rank, min, max))),
            _ => None,
        })
        .collect()
}

/// Every issue of a season not run yet, the weather's included (CHAMP§13):
/// what the AI connector checks a proposal against before writing it (MCP§5).
/// The ruleset is passed in, since a proposal may bring one not saved yet.
/// With the issues, each launch's timeline, round by round: the summary
/// (`summary.rs`) reads the length of a launch there rather than estimate it
/// a second time.
pub fn draft_issues(
    conn: &Connection,
    places: &Places,
    champ: &Championship,
    ruleset: &Ruleset,
) -> (Vec<ChampionshipIssue>, Vec<Vec<Vec<SessionSpan>>>) {
    let lib = AppLibrary::new(conn, places.cfg);
    let mut issues = validate(champ, &lib, ruleset, &[]);
    let classed = classes::with_deduced(conn, champ, ruleset);
    let (of_launches, launches) = launch_issues(conn, places, &classed, &[], &[], ruleset);
    issues.extend(of_launches);
    let timelines = launches
        .into_iter()
        .map(|round| round.into_iter().map(|l| l.timeline).collect())
        .collect();
    (issues, timelines)
}

/// The championship screen's view, read off the window: it reads the mods'
/// folders and every launch's weather context.
pub fn view(conn: &Connection, places: &Places, id: &str) -> Result<ChampionshipView, String> {
    let champ = load(conn, id)?;
    let ruleset = season_ruleset(conn, &champ);
    let results = overlay::list_championship_results(conn, id).map_err(|e| e.to_string())?;
    let penalties = overlay::list_championship_penalties(conn, id).map_err(|e| e.to_string())?;
    let lines = results::lines_in(&results);
    let lib = AppLibrary::new(conn, places.cfg);
    // Each entry in its class: a class's requirements hold for a deduced one.
    let deduced_classes = classes::deduced(conn, &champ, &ruleset);
    let classed = classes::classed(&champ, &deduced_classes);
    let mut issues = validate(&classed, &lib, &ruleset, &lines);
    let (of_launches, timelines) = launch_issues(conn, places, &classed, &lines, &penalties, &ruleset);
    issues.extend(of_launches);
    if let Some(ac) = places.cfg.ac_install_path.as_deref() {
        issues.extend(referee::csp_issue(ac, referee::app_needed(&ruleset, &champ)));
    }
    let table = standings(
        &classed,
        &lines,
        &penalties,
        &ruleset,
        champ.state == ChampionshipState::Finished,
    );
    let previous = before_last_round(&classed, &lines, &penalties, &ruleset);
    let races = (0..champ.rounds.len())
        .map(|i| {
            let empty = pitbox_championship::simulate::empty_races(&classed, &ruleset, &lines, &penalties, i);
            let left = results::races_left(&classed, &results, &empty, i);
            RoundRaces { empty, left }
        })
        .collect();
    let rounds = round_views(&champ, &ruleset, &lines, &issues, &table, timelines, races);
    let success_ballast = rounds
        .iter()
        .position(|r| r.state != RoundState::Run)
        .map(|next| pitbox_championship::ballast::success_ballast(&classed, &lines, &penalties, &ruleset, next))
        .unwrap_or_default();
    let tracks = champ
        .rounds
        .iter()
        .filter_map(|r| lib.track_label(&r.track_id).map(|l| (r.track_id.clone(), l)))
        .collect();
    let cars = champ
        .entries
        .iter()
        .filter_map(|e| lib.car_label(&e.car_id).map(|l| (e.car_id.clone(), l)))
        .collect();
    let has_image = overlay::championship_image(conn, id)
        .map_err(|e| e.to_string())?
        .is_some();
    let (created_at, updated_at) = overlay::championship_dates(conn, id)
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    let calendar_start = pitbox_championship::calendar::format(pitbox_championship::calendar::start(
        &champ.settings,
        overlay::calendar_year(conn, &champ),
    ));
    let retained = ruleset.retained_rounds(champ.rounds.len() as u32);
    let drift = recommended::drift(&champ.settings, &ruleset);
    let (team_seasons, team_disciplines) = team_origins(conn, id)?;
    let starts = results::starting_grids(conn, &champ, &results);
    let game = results
        .iter()
        .filter_map(|r| r.session_id)
        .max()
        .map(|s| names::of_session(conn, &champ, s))
        .unwrap_or_default();
    let drivers = names::on_screen(&champ, names::driver_names(conn, places.cfg, &champ, &game));
    Ok(ChampionshipView {
        locks: lock::locks(&champ, &lines),
        success_ballast,
        retained,
        drift,
        championship: champ,
        ruleset,
        standings: table,
        previous,
        deduced_classes,
        results,
        penalties,
        issues,
        rounds,
        tracks,
        cars,
        teams: overlay::list_teams(conn).map_err(|e| e.to_string())?,
        team_seasons,
        team_disciplines,
        has_image,
        calendar_start,
        created_at,
        updated_at,
        drivers,
        starts,
    })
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
fn next_grid(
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

fn car_name(conn: &Connection, car_id: &str) -> String {
    overlay::mod_name(conn, car_id)
        .ok()
        .flatten()
        .unwrap_or_else(|| car_id.to_string())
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

#[cfg(test)]
mod tests {
    use super::*;
    use pitbox_championship::format::SessionKind;
    use pitbox_championship::model::{Entry, PenaltyKind, PenaltySource, Round};

    /// DISC§12.3: a length the driver typed for the weather is no estimate of
    /// the race: neither the launch nor the fuel warning scales by it.
    #[test]
    fn a_length_typed_for_the_weather_is_no_estimate_of_the_race() {
        let race = |duration_min| SessionSpan {
            kind: pitbox_weather::plan::SessionKind::Race,
            start_min: 0.0,
            duration_min,
            estimated: true,
        };
        assert_eq!(estimated_race(&[race(30.0)], false), Some(30.0), "estimated");
        assert_eq!(estimated_race(&[race(30.0)], true), None, "typed");
        assert_eq!(estimated_race(&[race(0.0)], false), None, "no lap history");
    }

    fn entry(id: &str) -> Entry {
        Entry {
            id: id.into(),
            is_player: id == "me",
            driver_name: String::new(),
            nationality: None,
            car_id: "car".into(),
            skin: None,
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

    /// CHAMP§14.4: the result screen shows the grid a qualifying gives the
    /// race after it when Pit Box builds it, with the cars the 107 % rule
    /// leaves out; when the game builds it in the race's own launch, none.
    #[test]
    fn a_qualifying_shows_the_grid_pit_box_builds_from_it() {
        let mut champ: Championship = serde_json::from_value(serde_json::json!({
            "id": "c", "name": "c", "ruleset_id": "builtin-gp-2025",
            "rounds": [], "entries": []
        }))
        .unwrap();
        champ.entries = vec![entry("me"), entry("a"), entry("slow")];
        champ.rounds = vec![Round {
            id: "rd".into(),
            track_id: "spa".into(),
            track_layout: None,
            date: None,
            date_note: None,
            name: None,
            overrides: Default::default(),
            weather_seed: 1,
            real_weather: None,
            real_date: None,
            format_overridden: false,
            days: Default::default(),
            sessions: pitbox_championship::format::Template::GrandPrix.sessions(),
            event: None,
            teammate_qualifying: None,
            points_factor: None,
        }];
        let ruleset = ruleset_of_builtin();
        let line = |entry: &str, position, best| ResultLine {
            round_id: "rd".into(),
            session: 1,
            kind: SessionKind::Qualifying,
            entry_id: entry.into(),
            position,
            laps: 3,
            best_lap_ms: Some(best),
            total_ms: 0,
            dnf: false,
            laps_led: 0,
            lap_ends_ms: Vec::new(),
            second_best_lap_ms: None,
            stage_laps: Vec::new(),
            absent: false,
        };
        let lines = vec![line("a", 1, 90_000), line("me", 2, 91_000), line("slow", 3, 120_000)];

        assert!(
            next_grid(&champ, &lines, &[], &ruleset, 0, &[0, 1, 2]).is_none(),
            "the game builds the grid from the qualifying it runs before the race"
        );
        champ.settings.rule_107 = true;
        let grid =
            next_grid(&champ, &lines, &[], &ruleset, 0, &[0, 1]).expect("Pit Box builds it under the 107 % rule");
        assert_eq!(grid.race, 2, "the race after the qualifying");
        assert_eq!(grid.order, ["a", "me"], "in qualifying order, the slow car left out");
        assert_eq!(grid.not_qualified, ["slow"], "beyond 107 % of the pole");
    }

    /// CHAMP§14.1bis: a season reads its ruleset with the categories' bands
    /// moved by its shift, so the Entries tab sees the bands the field was
    /// dealt in; the ruleset itself is unchanged.
    #[test]
    fn a_season_reads_its_categories_moved_by_its_shift() {
        let dir = crate::testutil::temp_dir("champ-shift");
        let conn = overlay::open(&dir.join("o.sqlite")).unwrap();
        let mut c = create(&conn, "Season").unwrap();
        c.ruleset_id = "builtin-proto-european".into();
        let band = |r: &Ruleset| r.categories.iter().find(|k| k.id == "bronze").unwrap().ai_level;
        let own = band(&ruleset_of(&conn, &c.ruleset_id));
        assert_eq!(band(&season_ruleset(&conn, &c)), own, "no shift: the ruleset's bands");
        c.settings.category_shift = -3;
        assert_eq!(
            band(&season_ruleset(&conn, &c)),
            [own[0] - 3, own[1] - 3],
            "moved down by 3"
        );
        assert_eq!(
            band(&ruleset_of(&conn, &c.ruleset_id)),
            own,
            "the ruleset is left as it is"
        );
    }

    fn ruleset_of_builtin() -> Ruleset {
        ruleset::builtin_by_id("builtin-gp-2025").expect("a shipped ruleset")
    }

    /// A launched season of one round, `me` and `ai` entered; `ran` gives
    /// `me` a race result, simulated or not.
    fn launched(conn: &Connection, ran: Option<bool>) -> Championship {
        let mut c = create(conn, "Season").unwrap();
        let round = new_id("rd");
        c.entries = vec![entry("me"), entry("ai")];
        c.rounds = vec![Round {
            id: round.clone(),
            track_id: "spa".into(),
            track_layout: None,
            date: None,
            date_note: None,
            name: None,
            overrides: Default::default(),
            weather_seed: 1,
            real_weather: None,
            real_date: None,
            format_overridden: false,
            days: Default::default(),
            sessions: pitbox_championship::format::Template::GrandPrix.sessions(),
            event: None,
            teammate_qualifying: None,
            points_factor: None,
        }];
        overlay::save_championship(conn, &c, "t").unwrap();
        set_state(conn, &c.id, ChampionshipState::Active).unwrap();
        if let Some(simulated) = ran {
            let line = ResultLine {
                round_id: round,
                session: 2,
                kind: SessionKind::Race,
                entry_id: "me".into(),
                position: 1,
                laps: 10,
                best_lap_ms: None,
                total_ms: 1,
                dnf: false,
                laps_led: 0,
                lap_ends_ms: Vec::new(),
                second_best_lap_ms: None,
                stage_laps: Vec::new(),
                absent: false,
            };
            let stored = StoredResult {
                id: new_id("res"),
                line,
                session_id: None,
                launch_seed: None,
                recorded_at: "t".into(),
                simulated,
            };
            overlay::insert_championship_results(conn, &c.id, &[stored]).unwrap();
        }
        load(conn, &c.id).unwrap()
    }

    /// CHAMP§3.2: a save that changes what the season's time fixes is
    /// refused with its key, and nothing of it is written.
    #[test]
    fn a_launched_season_refuses_a_save_that_changes_its_shape() {
        let dir = crate::testutil::temp_dir("champ-lock-save");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let c = launched(&conn, Some(false));
        let mut other = c.clone();
        other.ruleset_id = "builtin-gp-1991".into();
        other.name = "Renamed".into();
        assert_eq!(
            save(&conn, other),
            Err(crate::errors::CHAMPIONSHIP_FROZEN_RULESET.to_string())
        );
        assert_eq!(load(&conn, &c.id).unwrap(), c, "nothing written, the name neither");
        let mut fewer = c.clone();
        fewer.entries.retain(|e| e.id != "me");
        assert_eq!(
            save(&conn, fewer),
            Err(crate::errors::CHAMPIONSHIP_FROZEN_ENTRY.to_string())
        );
        let mut renamed = c.clone();
        renamed.name = "Renamed".into();
        save(&conn, renamed).expect("what the time does not fix changes");
        assert_eq!(load(&conn, &c.id).unwrap().name, "Renamed");
    }

    /// CHAMP§3.2: a save keeps the stored state — a copy read before the
    /// launch made the season active does not put it back to a draft.
    #[test]
    fn a_save_keeps_the_stored_state() {
        let dir = crate::testutil::temp_dir("champ-lock-state");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let mut stale = launched(&conn, None);
        stale.state = ChampionshipState::Draft;
        save(&conn, stale.clone()).unwrap();
        assert_eq!(load(&conn, &stale.id).unwrap().state, ChampionshipState::Active);
    }

    /// CHAMP§3.2: « Start the season » is undone while no session has a
    /// result; a simulated race is one (CHAMP§14.4ter).
    #[test]
    fn back_to_draft_until_a_session_has_a_result_even_simulated() {
        let dir = crate::testutil::temp_dir("champ-lock-draft");
        let base = |name: &str| overlay::open(&dir.join(name)).unwrap();
        let conn = base("free.sqlite");
        let free = launched(&conn, None);
        set_state(&conn, &free.id, ChampionshipState::Draft).expect("nothing run yet");
        assert_eq!(load(&conn, &free.id).unwrap().state, ChampionshipState::Draft);
        for simulated in [false, true] {
            let conn = base(&format!("ran-{simulated}.sqlite"));
            let ran = launched(&conn, Some(simulated));
            assert_eq!(
                set_state(&conn, &ran.id, ChampionshipState::Draft),
                Err(crate::errors::CHAMPIONSHIP_HAS_RESULTS.to_string()),
                "simulated: {simulated}"
            );
            assert_eq!(load(&conn, &ran.id).unwrap().state, ChampionshipState::Active);
        }
    }

    /// CHAMP§14.4bis: a launch left behind is passed once a later one ran;
    /// the last ones not run yet are still to run.
    #[test]
    fn a_launch_is_passed_once_a_later_one_ran() {
        assert_eq!(passed(&[false, true, false]), [true, false, false]);
        assert_eq!(
            passed(&[true, false, false]),
            [false, false, false],
            "nothing ran after them"
        );
        assert!(passed(&[]).is_empty());
    }

    /// A result line of `me` at the session of rank `session` of the round.
    fn result_at(round: &str, session: usize, kind: SessionKind) -> StoredResult {
        StoredResult {
            id: new_id("res"),
            line: ResultLine {
                round_id: round.into(),
                session,
                kind,
                entry_id: "me".into(),
                position: 1,
                laps: 10,
                best_lap_ms: None,
                total_ms: 1,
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
        }
    }

    #[test]
    fn a_team_names_the_other_seasons_entering_it() {
        // CHAMP§4: a saved team says which seasons it comes from; the season
        // asking is not one of them.
        let dir = crate::testutil::temp_dir("champ-team-seasons");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let mut f1 = create(&conn, "F1 1991").unwrap();
        f1.team_ids = vec!["rossa".into(), "bianca".into()];
        save(&conn, f1.clone()).unwrap();
        let mut btcc = create(&conn, "BTCC").unwrap();
        btcc.team_ids = vec!["rossa".into()];
        save(&conn, btcc.clone()).unwrap();
        let seen = team_origins(&conn, &btcc.id).unwrap().0;
        assert_eq!(
            seen.get("rossa"),
            Some(&vec!["F1 1991".to_string()]),
            "the season asking is left out"
        );
        assert_eq!(
            seen.get("bianca"),
            Some(&vec!["F1 1991".to_string()]),
            "a team of another season"
        );
        assert_eq!(
            team_origins(&conn, &f1.id).unwrap().0.get("bianca"),
            None,
            "entered nowhere else"
        );
    }

    #[test]
    fn a_team_names_the_disciplines_of_the_other_seasons_entering_it() {
        // CHAMP§14.1bis: saved teams are offered by discipline first.
        let dir = crate::testutil::temp_dir("champ-team-disciplines");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let mut f1 = create(&conn, "F1 2021").unwrap();
        f1.ruleset_id = "builtin-gp-2021".into();
        f1.team_ids = vec!["rossa".into()];
        save(&conn, f1.clone()).unwrap();
        let mut gp = create(&conn, "F1 1991").unwrap();
        gp.ruleset_id = "builtin-gp-1991".into();
        gp.team_ids = vec!["rossa".into()];
        save(&conn, gp.clone()).unwrap();
        let other = create(&conn, "Mine").unwrap();
        let seen = team_origins(&conn, &other.id).unwrap().1;
        assert_eq!(
            seen.get("rossa"),
            Some(&vec!["grand_prix".to_string()]),
            "each discipline once"
        );
        assert_eq!(
            team_origins(&conn, &f1.id).unwrap().1.get("rossa"),
            Some(&vec!["grand_prix".to_string()]),
            "from the other season"
        );
    }

    /// CHAMP§14.4: running a launch again clears what it left — results and
    /// penalties of its sessions — and nothing of the launches around it.
    #[test]
    fn run_again_clears_its_launch_and_nothing_else() {
        let dir = crate::testutil::temp_dir("champ-run-again");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let mut c = launched(&conn, None);
        // The race on its own start: qualifying and race are two launches.
        c.rounds[0].sessions[2].start_hours = Some(15.0);
        c.rounds[0].format_overridden = true;
        save(&conn, c.clone()).unwrap();
        let round = c.rounds[0].id.clone();
        overlay::insert_championship_results(
            &conn,
            &c.id,
            &[
                result_at(&round, 1, SessionKind::Qualifying),
                result_at(&round, 2, SessionKind::Race),
            ],
        )
        .unwrap();
        let penalty = |id: &str, session: usize| Penalty {
            id: id.into(),
            entry_id: "me".into(),
            round_id: round.clone(),
            session,
            kind: PenaltyKind::Disqualified,
            reason: String::new(),
            source: PenaltySource::Manual,
        };
        for p in [penalty("p-race", 2), penalty("p-quali", 1)] {
            overlay::insert_championship_penalty(&conn, &c.id, &p, "t").unwrap();
        }
        clear_launch(&conn, &c.id, &round, 2).unwrap();
        let left: Vec<usize> = result_lines(&conn, &c.id).unwrap().iter().map(|l| l.session).collect();
        assert_eq!(left, [1], "the qualifying's result stays");
        let penalties: Vec<String> = overlay::list_championship_penalties(&conn, &c.id)
            .unwrap()
            .into_iter()
            .map(|p| p.id)
            .collect();
        assert_eq!(penalties, ["p-quali"], "the race's penalty went with its result");
    }

    /// CHAMP§3.2: a finished season keeps its results; « Run again » is
    /// refused and clears nothing.
    #[test]
    fn a_finished_season_refuses_to_run_a_launch_again() {
        let dir = crate::testutil::temp_dir("champ-run-again-finished");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let c = launched(&conn, Some(false));
        set_state(&conn, &c.id, ChampionshipState::Finished).unwrap();
        assert_eq!(
            clear_launch(&conn, &c.id, &c.rounds[0].id, 0),
            Err(crate::errors::CHAMPIONSHIP_FROZEN_FINISHED.to_string())
        );
        assert_eq!(result_lines(&conn, &c.id).unwrap().len(), 1, "the result stays");
    }

    /// CHAMP§14.4bis: a season whose first start was passed ends once its
    /// last start has run, as the round screen counts it.
    #[test]
    fn a_season_ends_when_a_passed_launch_has_no_result() {
        let dir = crate::testutil::temp_dir("champ-passed-complete");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let c = launched(&conn, None);
        let round = c.rounds[0].id.clone();
        let race = [result_at(&round, 2, SessionKind::Race).line];
        assert!(
            c.rounds[0].launches(&c.settings).len() > 1,
            "the race on a start of its own"
        );
        assert!(results::season_complete(&c, &race), "the first start was passed");
        assert!(
            !results::season_complete(&c, &[result_at(&round, 0, SessionKind::Practice).line]),
            "the last start has not run"
        );
    }

    /// CHAMP§3.2: a started round takes another weekend only by clearing its
    /// results; a refused save clears nothing.
    #[test]
    fn a_started_round_changes_its_format_by_clearing_its_results() {
        let dir = crate::testutil::temp_dir("champ-reformat");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let c = launched(&conn, Some(false));
        let round = c.rounds[0].id.clone();
        let mut sprint = c.clone();
        sprint.rounds[0].sessions = pitbox_championship::format::Template::Sprint.sessions();
        sprint.rounds[0].format_overridden = true;
        assert_eq!(
            save(&conn, sprint.clone()),
            Err(crate::errors::CHAMPIONSHIP_FROZEN_ROUND_SHAPE.to_string()),
            "a plain save is refused"
        );
        let mut refused = sprint.clone();
        refused.ruleset_id = "builtin-other".into();
        assert!(reformat(&conn, refused, &round).is_err(), "the ruleset stays fixed");
        assert_eq!(
            result_lines(&conn, &c.id).unwrap().len(),
            1,
            "a refused save clears nothing"
        );
        reformat(&conn, sprint.clone(), &round).expect("the round's results go first");
        assert!(
            result_lines(&conn, &c.id).unwrap().is_empty(),
            "the round has no result left"
        );
        assert_eq!(
            load(&conn, &c.id).unwrap().rounds[0].sessions,
            sprint.rounds[0].sessions
        );
    }

    /// CHAMP§3.1: a duplicate is a new draft with the source's definition and
    /// picture, and none of its results or penalties; the source is untouched.
    #[test]
    fn a_duplicate_starts_the_season_anew() {
        let dir = crate::testutil::temp_dir("champ-duplicate");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let mut src = create(&conn, "Season").unwrap();
        src.state = ChampionshipState::Active;
        src.entries = vec![entry("me"), entry("ai")];
        src.rounds = vec![Round {
            id: "rd-1".into(),
            track_id: "spa".into(),
            track_layout: None,
            date: None,
            date_note: None,
            name: Some("Belgian GP".into()),
            overrides: Default::default(),
            weather_seed: 1,
            real_weather: None,
            real_date: None,
            format_overridden: false,
            days: Default::default(),
            sessions: pitbox_championship::format::Template::GrandPrix.sessions(),
            event: None,
            teammate_qualifying: None,
            points_factor: None,
        }];
        overlay::save_championship(&conn, &src, "t").unwrap();
        overlay::set_championship_image(&conn, &src.id, Some(b"jpeg")).unwrap();
        let line = ResultLine {
            round_id: "rd-1".into(),
            session: 2,
            kind: SessionKind::Race,
            entry_id: "me".into(),
            position: 1,
            laps: 10,
            best_lap_ms: None,
            total_ms: 1,
            dnf: false,
            laps_led: 0,
            lap_ends_ms: Vec::new(),
            second_best_lap_ms: None,
            stage_laps: Vec::new(),
            absent: false,
        };
        overlay::insert_championship_results(
            &conn,
            &src.id,
            &[StoredResult {
                id: "res-1".into(),
                line,
                session_id: None,
                launch_seed: None,
                recorded_at: "t".into(),
                simulated: false,
            }],
        )
        .unwrap();
        let penalty = Penalty {
            id: "pen-1".into(),
            entry_id: "ai".into(),
            round_id: "rd-1".into(),
            session: 2,
            kind: PenaltyKind::Disqualified,
            reason: String::new(),
            source: PenaltySource::Manual,
        };
        overlay::insert_championship_penalty(&conn, &src.id, &penalty, "t").unwrap();
        let link = overlay::ProposedSource {
            kind: "car".into(),
            id: "car".into(),
            name: "Car".into(),
            url: "https://example.com/car".into(),
            client: "Claude".into(),
        };
        overlay::set_championship_sources(&conn, &src.id, std::slice::from_ref(&link)).unwrap();
        let proposal = overlay::Proposal {
            client: "Claude".into(),
            digest: "digest".into(),
        };
        overlay::set_championship_proposal(&conn, &src.id, &proposal).unwrap();

        let copy = duplicate(&conn, &src.id, "Season (copy)").unwrap();
        let stored = load(&conn, &copy.id).unwrap();
        assert_eq!(stored, copy, "the copy is saved as returned");
        assert_eq!(stored.state, ChampionshipState::Draft);
        assert_eq!(
            stored.rounds[0].name.as_deref(),
            Some("Belgian GP"),
            "the calendar came"
        );
        assert_eq!(stored.entries.len(), 2, "the entries came");
        assert!(
            overlay::list_championship_results(&conn, &copy.id).unwrap().is_empty(),
            "no results"
        );
        assert!(
            overlay::list_championship_penalties(&conn, &copy.id)
                .unwrap()
                .is_empty(),
            "no penalties"
        );
        assert_eq!(
            overlay::championship_image(&conn, &copy.id).unwrap().as_deref(),
            Some(&b"jpeg"[..]),
            "the picture came"
        );
        assert_eq!(
            overlay::championship_sources(&conn, &copy.id).unwrap(),
            vec![link],
            "the sources proposed for its content came (MCP§8)"
        );
        let summary = |id: &str| {
            overlay::list_championships(&conn)
                .unwrap()
                .into_iter()
                .find(|s| s.id == id)
                .unwrap()
        };
        assert_eq!(
            summary(&copy.id).proposed_by,
            None,
            "the copy is the user's, not the connector's"
        );
        assert_eq!(summary(&src.id).proposed_by.as_deref(), Some("Claude"));
        // The source as it reads back: dated and sorted, as every season is
        // (CHAMP§5.6) — untouched by the copy beyond that.
        let mut expected = src.clone();
        let year = overlay::calendar_year(&conn, &expected);
        pitbox_championship::calendar::settle(&mut expected, year);
        assert_eq!(load(&conn, &src.id).unwrap(), expected, "the source is untouched");
        assert_eq!(overlay::list_championship_results(&conn, &src.id).unwrap().len(), 1);
        assert_eq!(overlay::list_championship_penalties(&conn, &src.id).unwrap().len(), 1);
    }
}
