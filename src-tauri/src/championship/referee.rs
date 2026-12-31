//! The Pit Box app in the game (DISC§6): linked for a championship launch
//! whose season needs it (`app_needed`), it enforces what it can during the race
//! and keeps a journal of the session. When the game closes, Pit Box files
//! the journal away, judges what needs the whole race (`stewarding`), and the
//! result screen lists the incidents (DISC§7.3). Never a prerequisite: a
//! launch goes ahead without the app, and every failure here is logged.
//!
//! The journals are kept as the app wrote them, under
//! `<data>/referee/journals/<championship>/<round>-s<first session>-<time>.json`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use pitbox_championship::format::SessionKind;
use pitbox_championship::model::{Championship, Entry, Penalty, PenaltySource, ResultLine, Round};
use pitbox_championship::ruleset::{Judged, Ruleset};
use pitbox_championship::scoring::{session_pay, SessionPay};
use pitbox_championship::stewarding::{self, ByDriver, CarFuel, Event, Fact, SafetyCar, Sanctions, Seat};
use pitbox_championship::validate::{ChampionshipIssue, IssueCode, Severity};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::luaapp::LuaApp;
use crate::overlay;

const APP: LuaApp = LuaApp {
    id: "pitbox_referee",
    source_parent: "referee",
    files: &[
        (
            "manifest.ini",
            include_bytes!("../../resources/csp/pitbox_referee/manifest.ini"),
        ),
        (
            "pitbox_referee.lua",
            include_bytes!("../../resources/csp/pitbox_referee/pitbox_referee.lua"),
        ),
        (
            "windows.lua",
            include_bytes!("../../resources/csp/pitbox_referee/windows.lua"),
        ),
        (
            "onelap.lua",
            include_bytes!("../../resources/csp/pitbox_referee/onelap.lua"),
        ),
        (
            "pacing.lua",
            include_bytes!("../../resources/csp/pitbox_referee/pacing.lua"),
        ),
        (
            "probes.lua",
            include_bytes!("../../resources/csp/pitbox_referee/probes.lua"),
        ),
        (
            "tyres.lua",
            include_bytes!("../../resources/csp/pitbox_referee/tyres.lua"),
        ),
        (
            "relays.lua",
            include_bytes!("../../resources/csp/pitbox_referee/relays.lua"),
        ),
        (
            "fuel.lua",
            include_bytes!("../../resources/csp/pitbox_referee/fuel.lua"),
        ),
        (
            "stops.lua",
            include_bytes!("../../resources/csp/pitbox_referee/stops.lua"),
        ),
        (
            "paint.lua",
            include_bytes!("../../resources/csp/pitbox_referee/paint.lua"),
        ),
        ("tv.lua", include_bytes!("../../resources/csp/pitbox_referee/tv.lua")),
        (
            "tvmodern.lua",
            include_bytes!("../../resources/csp/pitbox_referee/tvmodern.lua"),
        ),
        (
            "timing.lua",
            include_bytes!("../../resources/csp/pitbox_referee/timing.lua"),
        ),
        (
            "strip.lua",
            include_bytes!("../../resources/csp/pitbox_referee/strip.lua"),
        ),
        (
            "alerts.lua",
            include_bytes!("../../resources/csp/pitbox_referee/alerts.lua"),
        ),
        (
            "layout.lua",
            include_bytes!("../../resources/csp/pitbox_referee/layout.lua"),
        ),
        (
            "lexicon.lua",
            include_bytes!("../../resources/csp/pitbox_referee/lexicon.lua"),
        ),
        (
            "theme.lua",
            include_bytes!("../../resources/csp/pitbox_referee/theme.lua"),
        ),
        // Barlow (SIL Open Font License, its text beside the fonts): the windows' look.
        (
            "fonts/OFL.txt",
            include_bytes!("../../resources/csp/pitbox_referee/fonts/OFL.txt"),
        ),
        (
            "fonts/Barlow-Regular.ttf",
            include_bytes!("../../resources/csp/pitbox_referee/fonts/Barlow-Regular.ttf"),
        ),
        (
            "fonts/Barlow-SemiBold.ttf",
            include_bytes!("../../resources/csp/pitbox_referee/fonts/Barlow-SemiBold.ttf"),
        ),
        (
            "fonts/BarlowCondensed-SemiBold.ttf",
            include_bytes!("../../resources/csp/pitbox_referee/fonts/BarlowCondensed-SemiBold.ttf"),
        ),
        (
            "fonts/BarlowCondensed-Bold.ttf",
            include_bytes!("../../resources/csp/pitbox_referee/fonts/BarlowCondensed-Bold.ttf"),
        ),
        (
            "fonts/OFL.txt",
            include_bytes!("../../resources/csp/pitbox_referee/fonts/OFL.txt"),
        ),
    ],
    // Logged only: the launch goes ahead without the app.
    taken: "apps/lua/pitbox_referee is not Pit Box's",
};

/// Two contacts of the same pair this close are one incident: each car
/// notes the touch.
const SAME_CONTACT_MS: u64 = 1000;

/// What the app is told of the session it watches. The app copies it into
/// its journal, which is thereby read back on its own.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub championship_id: String,
    pub round_id: String,
    /// The launch's first session, its rank in the round: what names the
    /// launch (CHAMP§6).
    pub first: usize,
    /// Entry ids by the game's car index: the player first.
    pub entries: Vec<String>,
    /// The championship session — its rank in the round — each of the
    /// game's sessions stands for.
    pub sessions: Vec<(SessionKind, usize)>,
    pub sanctions: Sanctions,
    /// The app's test mode (docs/essais-championnats/README.md): a window
    /// of its own shows the last messages and facts, and hands the player's car to the
    /// autopilot. A development build only. Absent from the journals written
    /// before it.
    #[serde(default)]
    pub test: bool,
    /// What the app's windows show around the session (DISC§6.5). Absent
    /// from the journals written before them.
    #[serde(default)]
    pub context: Context,
}

/// The championship around the session, for the app's windows (DISC§6.5):
/// each car's name, its table and its points so far, and what each session
/// pays.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Context {
    /// By the game's car index, as `Job::entries`.
    pub cars: Vec<CarContext>,
    /// By the game's session, as `Job::sessions`.
    pub pay: Vec<SessionPay>,
    /// The running order and fuel of a one-lap qualifying (DISC§9.5), by the
    /// game's session as `pay`; empty when no session has any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub one_lap: Vec<Option<pitbox_championship::one_lap::Briefing>>,
    /// The ruleset's discipline and season, which choose the windows' look
    /// (DISC§6.5). Absent from the journals written before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discipline: Option<String>,
    /// The real season, or the first year of a format that spans several.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<u16>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CarContext {
    pub name: String,
    /// Its driver category (works, independent…), when the season has some.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Its points in the drivers' table before this launch, and its place there.
    pub points: f64,
    pub position: u32,
    /// Its team's colour, `#rrggbb`, for the modern television (DISC§6.5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Journal {
    job: Job,
    #[serde(default)]
    events: Vec<Event>,
}

/// Whether a ruleset gives the app anything to watch.
pub fn needed(judged: &Judged) -> bool {
    // A parameter set on a rule left off judges nothing.
    let rules = Judged {
        params: Default::default(),
        ..judged.clone()
    };
    rules != Judged::default()
}

/// Whether a season needs the app: something judged, in the season or one
/// of its events (DISC§4.5), stages to neutralise (DISC§4.8), crews to
/// relay and qualify (DISC§6.2), or a one-lap qualifying to conduct (DISC§13.2).
pub fn app_needed(ruleset: &Ruleset, champ: &Championship) -> bool {
    needed(&ruleset.judged)
        || !ruleset.stages.is_empty()
        || ruleset.events.iter().any(|e| needed(&ruleset.judged_for(Some(&e.id))))
        || champ.entries.iter().any(|e| !e.crew.is_empty())
        // DISC§13.2: the app conducts it.
        || champ
            .rounds
            .iter()
            .any(|r| r.sessions.iter().any(|s| s.kind == SessionKind::OneLapQualifying))
}

/// A launch of qualifying alone: the game starts a race after it, which the
/// app tells the player to leave (DISC§9.2).
fn ends_on_qualifying(sessions: &[(SessionKind, usize)]) -> bool {
    sessions.iter().any(|(k, _)| k.is_qualifying()) && !sessions.iter().any(|(k, _)| k.is_race())
}

/// The warning of a season that needs the app (`app_needed`), on a game
/// without Custom Shaders Patch to run it.
pub fn csp_issue(ac: &Path, app_needed: bool) -> Option<ChampionshipIssue> {
    (app_needed && crate::online::readiness::csp_build(ac).is_none())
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

/// Before a round's launch: the app linked when the season needs it
/// (`app_needed`), or the launch (`ends_on_qualifying`).
/// Best-effort, logged: the race runs without it. Whether the app will run —
/// linked, on a game with CSP: without it nobody paces a rolling start.
/// `race_minutes`: the race's estimated length, to which the regulation's
/// minutes are brought (DISC§6.1); `None` keeps them as written. `fuel_rate`:
/// the consumption sent to the game, 1.0 the real one (DISC§12.3).
pub fn before_launch(
    conn: &Connection,
    cfg: &crate::config::AppConfig,
    ac: &Path,
    data_dir: &Path,
    detail: &super::launch::LaunchDetail,
    race_minutes: Option<f32>,
    fuel_rate: f64,
) -> bool {
    let Ok(champ) = super::load(conn, &detail.championship_id) else {
        return false;
    };
    let ruleset = super::season_ruleset(conn, &champ);
    if !app_needed(&ruleset, &champ) && !ends_on_qualifying(&detail.sessions) {
        return false;
    }
    // Each entry in its class: the qualifier and the fuel depend on it.
    let champ = super::classes::with_deduced(conn, &champ, &ruleset);
    let Some(docs) = crate::media::documents_ac_dir() else {
        log::warn!("referee: no Documents\\Assetto Corsa folder, the app is not linked");
        return false;
    };
    let earlier = earlier_results(conn, &champ, detail);
    let mut sanctions = sanctions_of(&ruleset, &champ, detail, race_minutes);
    sanctions.at_fuel_rate(fuel_rate);
    let circuit = champ
        .rounds
        .iter()
        .find(|r| r.id == detail.round_id)
        .map_or_else(Default::default, |r| {
            let name = super::library::AppLibrary::new(conn, cfg)
                .track_label(&r.track_id)
                .map(|t| t.name);
            [
                r.track_id.clone(),
                r.track_layout.clone().unwrap_or_default(),
                name.unwrap_or_default(),
            ]
        });
    let job = Job {
        championship_id: detail.championship_id.clone(),
        round_id: detail.round_id.clone(),
        first: detail.sessions.first().map_or(0, |(_, rank)| *rank),
        entries: detail.entries.clone(),
        sessions: detail.sessions.clone(),
        sanctions: Sanctions {
            safety_car: at_circuit(sanctions.safety_car, sanctions.stock_car, &circuit),
            ..sanctions
        },
        // `npm run tauri dev`: whoever runs it is testing; a shipped build never is.
        test: cfg!(debug_assertions),
        context: context_of(conn, cfg, &champ, &ruleset, detail, &earlier),
    };
    if let Err(e) = prepare(ac, &docs, data_dir, &job) {
        log::warn!("referee: app not linked ({e})");
        return false;
    }
    // shortcut: a CSP whose manifest gives no build counts as none, as for the
    // RefereeWithoutCsp warning; read the extension folder if one ever shows up.
    crate::online::readiness::csp_build(ac).is_some()
}

/// The safety car at a circuit (its id, layout and name): stock car runs
/// there at the published speed (DISC§6.4).
fn at_circuit(car: Option<SafetyCar>, stock_car: bool, circuit: &[String; 3]) -> Option<SafetyCar> {
    let mph = stock_car
        .then(|| pitbox_championship::caution_speeds::mph(&circuit.each_ref().map(String::as_str)))
        .flatten();
    car.map(|c| SafetyCar { mph, ..c })
}

/// The sanctions of a launch, with what depends on its round, cars and
/// sessions: the event's rules at the race's length (DISC§4.5, DISC§6.1),
/// the category the stop minimum holds for, the crews (CHAMP§7.4), the
/// qualifying by driver (DISC§11.3), the qualifier a class imposes
/// (DISC§12.2) and each car's fuel (DISC§12.3). `champ`: its entries in
/// their class.
pub(super) fn sanctions_of(
    ruleset: &Ruleset,
    champ: &Championship,
    detail: &super::launch::LaunchDetail,
    race_minutes: Option<f32>,
) -> Sanctions {
    let round = champ.rounds.iter().find(|r| r.id == detail.round_id);
    let event = round.and_then(|r| r.event.as_deref());
    let judged = ruleset.judged_for(event);
    let mut sanctions = stewarding::sanctions(&judged, ruleset.season);
    // Rounds are kept in calendar order: the period's exceptions count them
    // (DISC§6.6, Grand Prix 1994 before Monaco).
    if let Some(at) = champ.rounds.iter().position(|r| r.id == detail.round_id) {
        sanctions.at_round(&judged, at + 1);
    }
    // The share of the written race that is played.
    let played = ruleset.played_share(event, race_minutes);
    if let Some(share) = played {
        sanctions.fit(share);
    }
    // The mandatory stop and the two compounds are the main race's: a
    // sprint has neither (DISC§13, DISC§14).
    if !detail.sessions.iter().any(|(k, _)| *k == SessionKind::Race) {
        sanctions.mandatory_stop = None;
        sanctions.two_dry_compounds = false;
    }
    let by_car: Vec<Option<&Entry>> = detail
        .entries
        .iter()
        .map(|id| champ.entries.iter().find(|e| &e.id == id))
        .collect();
    if let (Some(stop), Some(only)) = (
        sanctions.mandatory_stop.as_mut(),
        judged.params.stop_min_category.as_deref(),
    ) {
        let categories: Vec<Option<&str>> = by_car.iter().map(|e| (*e)?.category.as_deref()).collect();
        stop.only_for(only, &categories);
    }
    if judged.fuel_allocation {
        sanctions.fuel = fuel_of(ruleset, round, played, &by_car);
    }
    // DISC§4.8: the app neutralises the race at the end of each stage.
    if detail.sessions.iter().any(|(k, _)| *k == SessionKind::Race) {
        sanctions.stages = ruleset.stages.iter().map(|s| s.at_share).collect();
    }
    sanctions.crews = crews_of(&by_car);
    sanctions.best_of_qualifying = round.is_some_and(|round| best_of_qualifying(champ, round));
    if let Some(round) = round.filter(|_| !sanctions.crews.is_empty()) {
        sanctions.qualifying = qualifying_by_driver(ruleset, champ, round, detail, &by_car);
    }
    sanctions
}

/// Each entry's fuel allowance (DISC§12.3), none when no class has one.
fn fuel_of(
    ruleset: &Ruleset,
    round: Option<&Round>,
    played: Option<f64>,
    by_car: &[Option<&Entry>],
) -> Option<Vec<Option<CarFuel>>> {
    let scale = ruleset.event(round.and_then(|r| r.event.as_deref()));
    let race_km = ruleset.reference_km(round.and_then(|r| r.real_date.as_deref()));
    let fuel: Vec<_> = by_car
        .iter()
        .map(|e| CarFuel::of(ruleset, (*e)?.car_class.as_deref(), scale, played, race_km))
        .collect();
    fuel.iter().any(Option::is_some).then_some(fuel)
}

/// DISC§9.2: the round's first race on the best of its qualifyings — the
/// round's, launched with these sessions or not.
fn best_of_qualifying(champ: &Championship, round: &Round) -> bool {
    round
        .sessions
        .iter()
        .position(|s| s.kind.is_race())
        .is_some_and(|rank| {
            pitbox_championship::grid::effective_rule(&champ.settings, round, rank)
                == pitbox_championship::grid::GridRule::BestOfQualifying
        })
}

/// DISC§11.3, DISC§12.2: who drives each qualifying session of the launch;
/// none for a ruleset that does not qualify by driver or impose a qualifier.
fn qualifying_by_driver(
    ruleset: &Ruleset,
    champ: &Championship,
    round: &Round,
    detail: &super::launch::LaunchDetail,
    by_car: &[Option<&Entry>],
) -> Option<ByDriver> {
    let by_driver = ruleset.qualifying_by_driver || pitbox_championship::crew::imposes_qualifier(ruleset);
    if !by_driver {
        return None;
    }
    let season = champ.settings.ai_level;
    Some(ByDriver {
        drivers: by_car
            .iter()
            .map(
                |e| match e.and_then(|e| pitbox_championship::crew::imposed_driver(ruleset, e, season)) {
                    Some(d) => d as i32,
                    None if ruleset.qualifying_by_driver => -1,
                    None => 0,
                },
            )
            .collect(),
        index_by_session: detail
            .sessions
            .iter()
            .map(|(_, rank)| pitbox_championship::crew::qualifying_index(round, *rank))
            .collect(),
        teammate: round.teammate_qualifying.unwrap_or(champ.settings.teammate_qualifying),
    })
}

/// The season's results before a launch: a launch run again leaves out its
/// own earlier results, as the return screen does. Best-effort: results that
/// do not read are none.
fn earlier_results(conn: &Connection, champ: &Championship, detail: &super::launch::LaunchDetail) -> Vec<ResultLine> {
    let ran = detail.session_ranks();
    overlay::list_championship_results(conn, &champ.id)
        .inspect_err(|e| log::warn!("referee: results of {} unread ({e})", champ.id))
        .unwrap_or_default()
        .into_iter()
        .map(|s| s.line)
        .filter(|l| !(l.round_id == detail.round_id && ran.contains(&l.session)))
        .collect()
}

/// The championship around a launch (DISC§6.5): the table as it stands
/// before it (`results`: `earlier_results`), and what each of its
/// sessions pays.
fn context_of(
    conn: &Connection,
    cfg: &crate::config::AppConfig,
    champ: &Championship,
    ruleset: &Ruleset,
    detail: &super::launch::LaunchDetail,
    results: &[ResultLine],
) -> Context {
    let penalties = overlay::list_championship_penalties(conn, &champ.id)
        .inspect_err(|e| log::warn!("referee: penalties of {} unread ({e})", champ.id))
        .unwrap_or_default();
    let table = pitbox_championship::standings::standings(champ, results, &penalties, ruleset, false);
    let names = super::names::driver_names(conn, cfg, champ, &Default::default());
    let teams = overlay::list_teams(conn)
        .inspect_err(|e| log::warn!("referee: teams unread ({e})"))
        .unwrap_or_default();
    let cars = detail
        .entries
        .iter()
        .map(|id| {
            let entry = champ.entries.iter().find(|e| &e.id == id);
            let standing = table.drivers.iter().find(|d| &d.entry_id == id);
            CarContext {
                name: names.get(id).cloned().unwrap_or_default(),
                category: entry.and_then(|e| e.category.clone()),
                color: entry
                    .and_then(|e| e.team_id.as_ref())
                    .and_then(|team| teams.iter().find(|t| &t.id == team))
                    .map(|t| t.color.clone()),
                points: standing.map_or(0.0, |d| d.points),
                position: standing.map_or(0, |d| d.position),
            }
        })
        .collect();
    let field = detail.entries.len() as u32;
    let round = champ.rounds.iter().find(|r| r.id == detail.round_id);
    let pay = detail
        .sessions
        .iter()
        .map(|(kind, rank)| round.map_or_else(SessionPay::default, |r| session_pay(ruleset, r, *kind, *rank, field)))
        .collect();
    let at = champ.rounds.iter().position(|r| r.id == detail.round_id);
    let mut one_lap: Vec<_> = detail
        .sessions
        .iter()
        .map(|(_, rank)| pitbox_championship::one_lap::briefing(champ, results, &penalties, ruleset, (at?, *rank)))
        .collect();
    if one_lap.iter().all(Option::is_none) {
        one_lap.clear();
    }
    Context {
        cars,
        pay,
        one_lap,
        discipline: ruleset.discipline.clone(),
        season: ruleset.season.or(ruleset.years.map(|y| y[0])),
    }
}

/// Each car's crew, its own driver first, as the app relays them; none when
/// no car has teammates.
fn crews_of(by_car: &[Option<&Entry>]) -> Vec<Vec<Seat>> {
    if by_car.iter().flatten().all(|e| e.crew.is_empty()) {
        return Vec::new();
    }
    by_car
        .iter()
        .map(|e| {
            let Some(e) = e else { return Vec::new() };
            // The car's own name and level, read by the app at the start.
            let own = Seat {
                name: String::new(),
                ai_level: None,
                human: e.is_player,
            };
            std::iter::once(own)
                .chain(e.crew.iter().map(|m| Seat {
                    name: m.name.clone(),
                    ai_level: m.ai_level,
                    human: m.human,
                }))
                .collect()
        })
        .collect()
}

/// The game has closed (or Pit Box starts): the journal is filed away, the
/// app unlinked so a game started by hand afterwards does not carry it, and
/// the race judged on the facts noted.
pub fn finish(conn: &Connection, ac: &Path, ac_documents: &Path, data_dir: &Path) {
    let filed = file_journal(ac_documents, data_dir);
    APP.uninstall(ac, ac_documents);
    if let Some(path) = filed {
        if let Err(e) = judge_journal(conn, &path) {
            log::warn!("referee: journal {} not judged ({e})", path.display());
        }
    }
}

fn read_journal(path: &Path) -> Result<Journal, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

/// The sanctions of a journal, as automatic penalties of its sessions. They
/// replace the automatic ones of an earlier run of the same sessions; the ones the
/// player added by hand stay.
fn judge_journal(conn: &Connection, path: &Path) -> Result<(), String> {
    let journal = read_journal(path)?;
    let job = &journal.job;
    let verdicts = stewarding::judge(&job.sanctions, &job.sessions, &journal.events);
    let earlier = overlay::list_championship_penalties(conn, &job.championship_id).map_err(|e| e.to_string())?;
    let now = super::now();
    overlay::in_savepoint(conn, || {
        for p in earlier.iter().filter(|p| {
            p.source == PenaltySource::Auto
                && p.round_id == job.round_id
                && job.sessions.iter().any(|(_, rank)| *rank == p.session)
        }) {
            overlay::delete_championship_penalty(conn, &p.id)?;
        }
        for v in &verdicts {
            let Some(entry_id) = job.entries.get(v.car) else {
                log::warn!("referee: car {} matches no entry", v.car);
                continue;
            };
            let penalty = Penalty {
                id: super::new_id("pen"),
                entry_id: entry_id.clone(),
                round_id: job.round_id.clone(),
                session: v.session,
                kind: v.kind,
                // The rule's id: the screens say it in words.
                reason: rule_id(v.rule),
                source: PenaltySource::Auto,
            };
            overlay::insert_championship_penalty(conn, &job.championship_id, &penalty, &now)?;
        }
        Ok(())
    })
    .map_err(|e| e.to_string())
}

fn rule_id(rule: stewarding::Rule) -> String {
    serde_json::to_value(rule)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// A contact between two cars, for the result screen to show and the player
/// to judge (DISC§7.3).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Incident {
    pub session: usize,
    pub kind: SessionKind,
    pub lap: u32,
    pub time_ms: u64,
    /// The car that noted it, then the car it touched.
    pub entries: [String; 2],
    pub speed_kmh: f64,
}

/// The incidents of a launch's latest journal, if it has one.
pub fn incidents(data_dir: &Path, championship_id: &str, round_id: &str, first: usize, since_ms: i64) -> Vec<Incident> {
    latest_journal(data_dir, championship_id, round_id, first, since_ms)
        .map(|j| contacts(&j.job, &j.events))
        .unwrap_or_default()
}

/// The player's one lap in each one-lap qualifying of a launch's latest
/// journal, by the session's rank in the round (DISC§13.2): `None` when it
/// did not count or was not finished. `None` altogether without a journal:
/// the session ran without the referee, as an ordinary qualifying.
pub fn one_laps(
    data_dir: &Path,
    championship_id: &str,
    round_id: &str,
    first: usize,
    since_ms: i64,
) -> Option<BTreeMap<usize, Option<u32>>> {
    let journal = latest_journal(data_dir, championship_id, round_id, first, since_ms)?;
    Some(player_one_laps(&journal))
}

/// The leader's lap each stage of a launch's races ended on, by the session's
/// rank in the round (DISC§4.8): a caution near the end of a stage ends it
/// where it comes out. The app counts the game's laps: the formation lap of a
/// rolling start is taken off, as off the lines. `None` without a journal.
pub fn stage_laps(
    data_dir: &Path,
    championship_id: &str,
    round_id: &str,
    first: usize,
    since_ms: i64,
) -> Option<BTreeMap<usize, Vec<u32>>> {
    let journal = latest_journal(data_dir, championship_id, round_id, first, since_ms)?;
    let sessions = &journal.job.sessions;
    let formation = if journal.job.sanctions.rolling_start {
        stewarding::FORMATION_LAPS
    } else {
        0
    };
    let mut out: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
    // Events come in the order they happened, and the app notes a stage once.
    for e in journal.events.iter().filter(|e| e.car == 0) {
        if let (
            Fact::SafetyCar {
                stage: Some(_),
                stage_lap: Some(lap),
            },
            Some((_, rank)),
        ) = (&e.fact, sessions.get(e.session))
        {
            out.entry(*rank).or_default().push(lap.saturating_sub(formation));
        }
    }
    Some(out)
}

fn player_one_laps(journal: &Journal) -> BTreeMap<usize, Option<u32>> {
    let sessions = &journal.job.sessions;
    let mut out: BTreeMap<usize, Option<u32>> = sessions
        .iter()
        .filter(|(kind, _)| *kind == SessionKind::OneLapQualifying)
        .map(|(_, rank)| (*rank, None))
        .collect();
    for e in journal.events.iter().filter(|e| e.car == 0) {
        if let (Fact::OneLap { ms, valid: true }, Some((_, rank))) = (&e.fact, sessions.get(e.session)) {
            if let Some(lap) = out.get_mut(rank) {
                *lap = Some(*ms);
            }
        }
    }
    out
}

/// A launch's latest journal, if it has one. The launch is named by its first
/// session; a journal an earlier version filed under the launch's index is
/// not found. Only a journal filed since `since_ms` (the launch's start) is
/// this launch's: an earlier run's, the launch run again without the app,
/// would lend it laps and incidents it did not have.
fn latest_journal(
    data_dir: &Path,
    championship_id: &str,
    round_id: &str,
    first: usize,
    since_ms: i64,
) -> Option<Journal> {
    let dir = data_dir.join("referee").join("journals").join(championship_id);
    let prefix = format!("{round_id}-s{first}-");
    let latest = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(&prefix) && n.ends_with(".json"))
        .max();
    let name = latest?;
    // Filed at the game's close (`file_journal` writes it then).
    let filed_ms = std::fs::metadata(dir.join(&name))
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as i64);
    if filed_ms < since_ms {
        return None;
    }
    read_journal(&dir.join(&name))
        .map_err(|e| log::warn!("referee: journal {name} unreadable ({e})"))
        .ok()
}

fn contacts(job: &Job, events: &[Event]) -> Vec<Incident> {
    let mut out: Vec<Incident> = Vec::new();
    let mut seen: Vec<(usize, usize, usize, u64)> = Vec::new();
    for e in events {
        let Fact::Contact {
            with: Some(other),
            speed_kmh,
        } = e.fact
        else {
            continue;
        };
        let Some(&(kind, session)) = job.sessions.get(e.session) else {
            continue;
        };
        let pair = (e.car.min(other), e.car.max(other));
        if seen
            .iter()
            .any(|&(s, a, b, t)| s == e.session && (a, b) == pair && e.time_ms.abs_diff(t) < SAME_CONTACT_MS)
        {
            continue;
        }
        seen.push((e.session, pair.0, pair.1, e.time_ms));
        let (Some(a), Some(b)) = (job.entries.get(e.car), job.entries.get(other)) else {
            continue;
        };
        out.push(Incident {
            session,
            kind,
            lap: e.lap,
            time_ms: e.time_ms,
            entries: [a.clone(), b.clone()],
            speed_kmh,
        });
    }
    out
}

/// One filing at a time: the game watch and a launch may both reach for it.
static FILING: Mutex<()> = Mutex::new(());

/// Moves the app's journal, if any, to Pit Box's data, named after its
/// championship, round and launch's first session.
fn file_journal(ac_documents: &Path, data_dir: &Path) -> Option<PathBuf> {
    let _one = FILING.lock().unwrap_or_else(|e| e.into_inner());
    let from = APP.work(ac_documents).join("journal.json");
    let text = std::fs::read_to_string(&from).ok()?;
    let head: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    let field = |k: &str| match &head["job"][k] {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        _ => "unknown".into(),
    };
    let dir = data_dir.join("referee").join("journals").join(field("championship_id"));
    let to = dir.join(format!(
        "{}-s{}-{}.json",
        field("round_id"),
        field("first"),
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
    use pitbox_championship::model::{PenaltyKind, Round};

    fn round(id: &str, format: pitbox_championship::format::Template) -> Round {
        Round {
            id: id.into(),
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
            sessions: format.sessions(),
            event: None,
            teammate_qualifying: None,
            points_factor: None,
        }
    }

    /// DISC§13.2: a journal filed before the launch started is an earlier
    /// run's: the launch run again without the app has none of its own.
    #[test]
    fn a_journal_filed_before_the_launch_is_not_its_own() {
        let base = crate::testutil::temp_dir("referee-journal-since");
        let dir = base.join("referee").join("journals").join("ch1");
        std::fs::create_dir_all(&dir).unwrap();
        let job = serde_json::to_value(job()).unwrap();
        std::fs::write(
            dir.join("r1-s1-20261210-120000.json"),
            format!(r#"{{"job":{job},"events":[]}}"#),
        )
        .unwrap();
        let now = crate::sessionlog::now_ms();
        assert!(
            latest_journal(&base, "ch1", "r1", 1, now - 60_000).is_some(),
            "filed since the launch: its own"
        );
        assert!(
            latest_journal(&base, "ch1", "r1", 1, now + 60_000).is_none(),
            "filed before: an earlier run's"
        );
    }

    /// DISC§13.2: the player's one lap is read from the journal, by the
    /// session's rank; an invalid one, or none, is no time.
    #[test]
    fn the_players_one_lap_is_read_from_the_journal() {
        let mut job = job();
        job.sessions = vec![(SessionKind::OneLapQualifying, 1), (SessionKind::Race, 2)];
        let at = |car, session, ms, valid| Event {
            car,
            lap: 2,
            session,
            time_ms: 0,
            fact: Fact::OneLap { ms, valid },
        };
        let journal = Journal {
            job: job.clone(),
            events: vec![at(1, 0, 70_000, true), at(0, 0, 90_500, true)],
        };
        assert_eq!(
            player_one_laps(&journal),
            BTreeMap::from([(1, Some(90_500))]),
            "the player's lap only, under the session's rank"
        );
        let invalid = Journal {
            job: job.clone(),
            events: vec![at(0, 0, 89_000, false)],
        };
        assert_eq!(
            player_one_laps(&invalid),
            BTreeMap::from([(1, None)]),
            "an invalid lap is no time"
        );
        let none = Journal {
            job,
            events: Vec::new(),
        };
        assert_eq!(
            player_one_laps(&none),
            BTreeMap::from([(1, None)]),
            "a lap not finished is no time"
        );
    }

    fn job() -> Job {
        Job {
            championship_id: "ch1".into(),
            round_id: "r1".into(),
            first: 1,
            entries: vec!["me".into(), "ai1".into(), "ai2".into()],
            sessions: vec![(SessionKind::Qualifying, 1), (SessionKind::Race, 2)],
            sanctions: stewarding::sanctions(
                &Judged {
                    track_limits: true,
                    drs_one_second: true,
                    ..Judged::default()
                },
                Some(2024),
            ),
            test: false,
            context: Context::default(),
        }
    }

    /// The journals filed before the test mode carry no `test` in their job:
    /// they still read, as journals out of the test mode.
    #[test]
    fn a_journal_from_before_the_test_mode_still_reads() {
        let base = crate::testutil::temp_dir("referee-old-journal");
        let path = base.join("old.json");
        let mut job = serde_json::to_value(job()).unwrap();
        job.as_object_mut().unwrap().remove("test");
        std::fs::write(&path, format!(r#"{{"job":{job},"events":[]}}"#)).unwrap();
        let journal = read_journal(&path).expect("an old journal reads");
        assert!(!journal.job.test, "read as out of the test mode");
    }

    /// The journals filed before the windows' context carry none in their
    /// job: they still read, with an empty context.
    #[test]
    fn a_journal_from_before_the_windows_still_reads() {
        let base = crate::testutil::temp_dir("referee-no-context");
        let path = base.join("old.json");
        let mut job = serde_json::to_value(job()).unwrap();
        job.as_object_mut().unwrap().remove("context");
        std::fs::write(&path, format!(r#"{{"job":{job},"events":[]}}"#)).unwrap();
        let journal = read_journal(&path).expect("an old journal reads");
        assert_eq!(journal.job.context, Context::default(), "read with no context");
    }

    /// The journals filed before the windows' look carry no discipline nor
    /// season in their context: they still read, without them.
    #[test]
    fn a_journal_from_before_the_windows_look_still_reads() {
        let base = crate::testutil::temp_dir("referee-no-look");
        let path = base.join("old.json");
        let job = serde_json::to_string(&job()).unwrap();
        assert!(!job.contains("season"), "an old job has none");
        std::fs::write(&path, format!(r#"{{"job":{job},"events":[]}}"#)).unwrap();
        let journal = read_journal(&path).expect("an old journal reads");
        assert_eq!(journal.job.context.discipline, None, "no discipline");
        assert_eq!(journal.job.context.season, None, "no season");
    }

    /// The journals of the one lap run car by car carry its order in their
    /// job: they still read, the order ignored.
    #[test]
    fn a_journal_with_the_former_one_lap_order_still_reads() {
        let base = crate::testutil::temp_dir("referee-one-lap-order");
        let path = base.join("old.json");
        let mut job = serde_json::to_value(job()).unwrap();
        job.as_object_mut()
            .unwrap()
            .insert("one_lap".into(), serde_json::json!([2, 0, 1]));
        std::fs::write(&path, format!(r#"{{"job":{job},"events":[]}}"#)).unwrap();
        assert!(read_journal(&path).is_ok(), "an old journal reads");
    }

    /// DISC§6.5: the windows get the table as it stands before the launch,
    /// the launch's own earlier result left out when it is run again, and
    /// what its race pays.
    #[test]
    fn the_context_is_the_table_before_the_launch() {
        let dir = crate::testutil::temp_dir("referee-context");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let mut c = super::super::create(&conn, "Season").unwrap();
        c.entries = ["me", "ai"]
            .iter()
            .map(|id| {
                serde_json::from_value(serde_json::json!({ "id": id, "car_id": "car", "driver_name": id })).unwrap()
            })
            .collect();
        let grand_prix = |id| round(id, pitbox_championship::format::Template::GrandPrix);
        c.rounds = vec![grand_prix("rd-1"), grand_prix("rd-2")];
        overlay::save_championship(&conn, &c, "t").unwrap();
        let race = c.rounds[0]
            .sessions
            .iter()
            .position(|s| s.kind == SessionKind::Race)
            .unwrap();
        let won = overlay::StoredResult {
            id: "res-1".into(),
            line: ResultLine {
                round_id: "rd-1".into(),
                session: race,
                kind: SessionKind::Race,
                entry_id: "me".into(),
                position: 1,
                laps: 10,
                best_lap_ms: None,
                total_ms: 1,
                dnf: false,
                laps_led: 10,
                lap_ends_ms: Vec::new(),
                second_best_lap_ms: None,
                stage_laps: Vec::new(),
                absent: false,
            },
            session_id: None,
            launch_seed: None,
            recorded_at: "t".into(),
            simulated: false,
        };
        overlay::insert_championship_results(&conn, &c.id, &[won]).unwrap();
        let ruleset = super::super::ruleset_of(&conn, &c.ruleset_id);
        let detail = |round: &str| super::super::launch::LaunchDetail {
            championship_id: c.id.clone(),
            round_id: round.into(),
            entries: vec!["me".into(), "ai".into()],
            sessions: vec![(SessionKind::Race, race)],
            in_round: true,
            player_not_starting: false,
            formation_laps: 0,
        };

        let next = context_of(
            &conn,
            &Default::default(),
            &c,
            &ruleset,
            &detail("rd-2"),
            &earlier_results(&conn, &c, &detail("rd-2")),
        );
        assert_eq!(next.cars[0].name, "me", "the car's driver");
        assert!(next.cars[0].points > 0.0, "the win of round 1 counts before round 2");
        assert_eq!(next.cars[0].position, 1, "and leads the table");
        assert_eq!(next.pay.len(), 1, "a pay for each of the launch's sessions");
        assert_eq!(next.pay[0].places.len(), 2, "a place for each car");
        assert_eq!(
            next.discipline, ruleset.discipline,
            "the ruleset's discipline, for the windows' look"
        );
        assert_eq!(next.season, ruleset.season, "and its season");
        let again = context_of(
            &conn,
            &Default::default(),
            &c,
            &ruleset,
            &detail("rd-1"),
            &earlier_results(&conn, &c, &detail("rd-1")),
        );
        assert_eq!(again.cars[0].points, 0.0, "round 1 run again leaves its own win out");
    }

    fn journal(events: &str) -> String {
        format!(
            r#"{{"job":{},"events":{events}}}"#,
            serde_json::to_string(&job()).unwrap()
        )
    }

    fn champ_with_penalty(conn: &Connection) {
        let mut c = super::super::create(conn, "Season").unwrap();
        c.id = "ch1".into();
        overlay::save_championship(conn, &c, "t").unwrap();
        let manual = Penalty {
            id: "pen-manual".into(),
            entry_id: "ai1".into(),
            round_id: "r1".into(),
            session: 2,
            kind: PenaltyKind::TimeAdded { seconds: 3 },
            reason: "by hand".into(),
            source: PenaltySource::Manual,
        };
        overlay::insert_championship_penalty(conn, "ch1", &manual, "t").unwrap();
    }

    /// DISC§6: the app is linked for the session only, with its job; when the
    /// game closes, the journal goes to Pit Box's data, nothing stays in the
    /// game's folder, and the race is judged.
    #[test]
    fn the_app_is_linked_for_the_session_and_its_journal_filed_after() {
        let base = crate::testutil::temp_dir("referee");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        champ_with_penalty(&conn);
        let (ac, docs, data) = (base.join("ac"), base.join("docs"), base.join("data"));
        std::fs::create_dir_all(ac.join("apps").join("lua")).unwrap();
        prepare(&ac, &docs, &data, &job()).unwrap();
        let link = APP.link(&ac);
        assert!(crate::activation::is_junction(&link), "linked for the session");
        assert!(
            link.join("pitbox_referee.lua").is_file(),
            "the script reachable through it"
        );
        assert!(link.join("windows.lua").is_file(), "the windows' module beside it");
        assert!(link.join("onelap.lua").is_file(), "the one-lap module beside it");
        // A module left out of `APP.files` would only fail in the game.
        let modules = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/csp/pitbox_referee");
        for file in std::fs::read_dir(modules).unwrap().map(|f| f.unwrap().file_name()) {
            assert!(link.join(&file).exists(), "{file:?} is shipped with the app");
        }
        let job_text = std::fs::read_to_string(docs.join("pitbox_referee").join("job.json")).unwrap();
        assert!(job_text.contains("\"gap_ms\":1000"), "the sanctions sent: {job_text}");

        let off = r#"{"kind":"off_track","car":1,"session":1,"lap":2,"length_ms":900}"#;
        let events = format!("[{}]", [off; 4].join(","));
        std::fs::write(docs.join("pitbox_referee").join("journal.json"), journal(&events)).unwrap();
        finish(&conn, &ac, &docs, &data);
        assert!(!link.exists(), "unlinked after the game");
        assert!(!docs.join("pitbox_referee").join("job.json").exists(), "the job gone");
        let filed: Vec<_> = std::fs::read_dir(data.join("referee").join("journals").join("ch1"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(filed.len(), 1, "one journal filed: {filed:?}");
        assert!(
            filed[0].starts_with("r1-s1-"),
            "named after round and the launch's first session: {filed:?}"
        );
        let penalties = overlay::list_championship_penalties(&conn, "ch1").unwrap();
        let auto: Vec<_> = penalties.iter().filter(|p| p.source == PenaltySource::Auto).collect();
        assert_eq!(auto.len(), 1, "one over the warnings: {penalties:?}");
        assert_eq!(
            (auto[0].entry_id.as_str(), auto[0].session, auto[0].reason.as_str()),
            ("ai1", 2, "track_limits"),
            "the car's entry, the championship's race session, the rule"
        );
    }

    /// A journal judged again (a launch run twice) replaces the automatic
    /// penalties of the launch, never the ones added by hand.
    #[test]
    fn judging_again_replaces_the_automatic_penalties_only() {
        let base = crate::testutil::temp_dir("referee-again");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        champ_with_penalty(&conn);
        let off = r#"{"kind":"off_track","car":2,"session":1,"lap":2}"#;
        let path = base.join("j.json");
        std::fs::write(&path, journal(&format!("[{}]", [off; 5].join(",")))).unwrap();
        judge_journal(&conn, &path).unwrap();
        judge_journal(&conn, &path).unwrap();
        let penalties = overlay::list_championship_penalties(&conn, "ch1").unwrap();
        assert_eq!(penalties.len(), 2, "the manual one and one automatic: {penalties:?}");
        assert!(penalties.iter().any(|p| p.id == "pen-manual"));
    }

    /// DISC§7.3: a contact between two cars is one incident, noted by both;
    /// a touch with the walls is not one.
    #[test]
    fn a_contact_between_two_cars_is_one_incident() {
        let raw = r#"[{"kind":"contact","car":1,"session":1,"lap":3,"time_ms":60000,"with":2,"speed_kmh":150},
            {"kind":"contact","car":2,"session":1,"lap":3,"time_ms":60010,"with":1,"speed_kmh":148},
            {"kind":"contact","car":0,"session":1,"lap":4,"time_ms":90000,"speed_kmh":80},
            {"kind":"contact","car":1,"session":0,"lap":1,"time_ms":1000,"with":2}]"#;
        let events: Vec<Event> = serde_json::from_str(raw).unwrap();
        let found = contacts(&job(), &events);
        assert_eq!(found.len(), 2, "{found:?}");
        assert_eq!(found[0].entries, ["ai1".to_string(), "ai2".to_string()]);
        assert_eq!((found[0].session, found[0].kind), (2, SessionKind::Race));
        assert_eq!(found[1].kind, SessionKind::Qualifying, "the qualifying's contact");
    }

    /// A ruleset that judges nothing does not need the app.
    /// CHAMP§7.4: the app is sent each car's crew, its own driver first;
    /// nothing when every car has a driver alone.
    #[test]
    fn the_app_is_sent_each_cars_crew() {
        let entry = |v| serde_json::from_value::<Entry>(v).unwrap();
        let player = entry(serde_json::json!({"id": "p", "car_id": "c", "is_player": true,
            "crew": [{"name": "A Teammate", "ai_level": 84}]}));
        let alone = entry(serde_json::json!({"id": "a", "car_id": "c"}));
        let crews = crews_of(&[Some(&player), Some(&alone), None]);
        assert_eq!(crews.len(), 3, "one per car");
        assert_eq!(crews[0].len(), 2);
        assert!(
            crews[0][0].human && crews[0][0].name.is_empty(),
            "the player, under the car's own name"
        );
        assert_eq!(
            (crews[0][1].name.as_str(), crews[0][1].ai_level),
            ("A Teammate", Some(84))
        );
        assert_eq!(crews[1].len(), 1, "a driver alone");
        assert!(crews_of(&[Some(&alone)]).is_empty(), "no crew, nothing sent");
    }

    /// DISC§12.2: a class that imposes its qualifier sends, by car, the
    /// driver it imposes; -1 for a car whose class imposes nobody.
    #[test]
    fn the_app_is_sent_the_qualifier_each_class_imposes() {
        let base = crate::testutil::temp_dir("referee-imposed");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let mut champ = super::super::create(&conn, "Season").unwrap();
        champ.rounds = vec![serde_json::from_value(serde_json::json!({"id": "r1", "track_id": "t",
            "weather_seed": "1", "sessions": [{"kind": "qualifying"}, {"kind": "race"}]}))
        .unwrap()];
        let entry = |v| serde_json::from_value::<Entry>(v).unwrap();
        champ.entries = vec![
            entry(
                serde_json::json!({"id": "gt", "car_id": "c", "car_class": "gt3", "ai_level": 97,
                "crew": [{"name": "A", "ai_level": 82}]}),
            ),
            entry(
                serde_json::json!({"id": "p", "car_id": "c", "car_class": "lmp2", "ai_level": 97,
                "crew": [{"name": "B", "ai_level": 82}]}),
            ),
        ];
        let ruleset = pitbox_championship::ruleset::builtin_by_id("builtin-proto-european").unwrap();
        assert!(!ruleset.qualifying_by_driver, "the class alone asks for it");
        let detail = super::super::launch::LaunchDetail {
            championship_id: champ.id.clone(),
            round_id: "r1".into(),
            entries: vec!["gt".into(), "p".into()],
            sessions: vec![(SessionKind::Qualifying, 0), (SessionKind::Race, 1)],
            in_round: true,
            player_not_starting: false,
            formation_laps: 0,
        };
        let sanctions = sanctions_of(&ruleset, &champ, &detail, None);
        let q = sanctions.qualifying.expect("the qualifier is sent");
        assert_eq!(
            q.drivers,
            vec![1, 0],
            "the GT3's Bronze teammate, the LMP2's own driver"
        );
        assert_eq!(q.index_by_session, vec![Some(0), None]);
    }

    /// DISC§6.4: a stock car round takes its circuit's published speed; the
    /// other series run at the race pace measured.
    #[test]
    fn the_app_is_sent_the_circuits_caution_speed_in_stock_car_only() {
        let circuit = ["ks_talladega".to_string(), String::new(), String::new()];
        let car = Some(SafetyCar::default());
        assert_eq!(at_circuit(car, true, &circuit).unwrap().mph, Some(70));
        assert_eq!(at_circuit(car, false, &circuit).unwrap().mph, None);
        assert_eq!(at_circuit(None, true, &circuit), None, "no safety car, none added");
    }

    /// DISC§12.3: each car is sent its class's allocation, nothing for a
    /// class without one; nothing at all where no car has one.
    #[test]
    fn the_app_is_sent_each_cars_fuel() {
        let base = crate::testutil::temp_dir("referee-fuel");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let mut champ = super::super::create(&conn, "Season").unwrap();
        champ.rounds = vec![serde_json::from_value(serde_json::json!({"id": "r1", "track_id": "t",
            "weather_seed": "1", "sessions": [{"kind": "race"}]}))
        .unwrap()];
        let entry = |id: &str, class: &str| {
            serde_json::from_value::<Entry>(serde_json::json!({"id": id, "car_id": "c", "car_class": class})).unwrap()
        };
        champ.entries = vec![entry("a", "c1"), entry("b", "c2")];
        let detail = super::super::launch::LaunchDetail {
            championship_id: champ.id.clone(),
            round_id: "r1".into(),
            entries: vec!["a".into(), "b".into()],
            sessions: vec![(SessionKind::Race, 0)],
            in_round: true,
            player_not_starting: false,
            formation_laps: 0,
        };
        let y = |year| pitbox_championship::ruleset::builtin_by_id(&format!("builtin-group-c-{year}")).unwrap();
        let fuel = sanctions_of(&y(1982), &champ, &detail, None)
            .fuel
            .expect("the C1 is held");
        assert_eq!(fuel[0].as_ref().and_then(|f| f.per_km), Some(0.6));
        assert_eq!(fuel[1], None, "no C2 in 1982");
        assert_eq!(
            sanctions_of(&y(1990), &champ, &detail, None).fuel,
            None,
            "no allocation from 1989"
        );
        let gp = pitbox_championship::ruleset::builtin_by_id("builtin-gp-1986").unwrap();
        champ.rounds[0].real_date = Some("1986-05-11".into());
        let monaco = sanctions_of(&gp, &champ, &detail, None).fuel.expect("1986 is held");
        assert!(
            monaco
                .iter()
                .all(|f| f.as_ref().and_then(|f| f.per_km) == Some(195.0 / 260.0)),
            "every car, 195 L over the round's own length"
        );
    }

    /// DISC§13, DISC§14: the mandatory stop and the two dry compounds of a
    /// season hold in its main race, never in a sprint race.
    #[test]
    fn a_sprint_race_has_no_mandatory_stop_nor_two_compounds() {
        let base = crate::testutil::temp_dir("referee-sprint-stop");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let mut champ = super::super::create(&conn, "Season").unwrap();
        champ.rounds = vec![serde_json::from_value(serde_json::json!({"id": "r1", "track_id": "t",
            "weather_seed": "1", "sessions": [{"kind": "sprint_race"}, {"kind": "race"}]}))
        .unwrap()];
        let launch = |kind, rank| super::super::launch::LaunchDetail {
            championship_id: champ.id.clone(),
            round_id: "r1".into(),
            entries: vec![],
            sessions: vec![(kind, rank)],
            in_round: true,
            player_not_starting: false,
            formation_laps: 0,
        };
        let touring = pitbox_championship::ruleset::builtin_by_id("builtin-touring-1998").unwrap();
        assert!(
            sanctions_of(&touring, &champ, &launch(SessionKind::SprintRace, 0), None)
                .mandatory_stop
                .is_none()
        );
        let stop = sanctions_of(&touring, &champ, &launch(SessionKind::Race, 1), None)
            .mandatory_stop
            .expect("the feature race's");
        assert_eq!(
            (stop.from_percent, stop.to_percent, stop.min_tyres),
            (Some(15), Some(70), 2)
        );
        // DISC§14: the two dry compounds of the feature race, not the sprint's.
        let f2 = pitbox_championship::ruleset::builtin_by_id("builtin-formula-f2").unwrap();
        assert!(!sanctions_of(&f2, &champ, &launch(SessionKind::SprintRace, 0), None).two_dry_compounds);
        assert!(sanctions_of(&f2, &champ, &launch(SessionKind::Race, 1), None).two_dry_compounds);
    }

    /// DISC§9.2: a season whose grid is the best of its qualifyings tells the
    /// app, which then shows each car's best of them all.
    #[test]
    fn the_app_is_told_when_the_grid_is_the_best_of_the_qualifyings() {
        let base = crate::testutil::temp_dir("referee-best-of");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let mut champ = super::super::create(&conn, "Season").unwrap();
        champ.rounds = vec![serde_json::from_value(serde_json::json!({"id": "r1", "track_id": "t",
            "weather_seed": "1", "sessions": [{"kind": "qualifying"}, {"kind": "qualifying"}, {"kind": "race"}]}))
        .unwrap()];
        let detail = super::super::launch::LaunchDetail {
            championship_id: champ.id.clone(),
            round_id: "r1".into(),
            entries: vec![],
            // The qualifyings launched without the race: told all the same.
            sessions: vec![(SessionKind::Qualifying, 0), (SessionKind::Qualifying, 1)],
            in_round: true,
            player_not_starting: false,
            formation_laps: 0,
        };
        let ruleset = pitbox_championship::ruleset::builtin_by_id("builtin-touring-1998").unwrap();
        assert!(
            !sanctions_of(&ruleset, &champ, &detail, None).best_of_qualifying,
            "the last qualifying's grid"
        );
        champ.settings.grid = pitbox_championship::grid::GridRule::BestOfQualifying;
        assert!(
            sanctions_of(&ruleset, &champ, &detail, None).best_of_qualifying,
            "the best of both"
        );
        let json = serde_json::to_string(&Sanctions::default()).unwrap();
        assert!(
            !json.contains("best_of_qualifying"),
            "absent when off, as the app reads it: {json}"
        );
        let older: Sanctions = serde_json::from_str("{}").expect("a job written before it");
        assert!(
            !older.best_of_qualifying,
            "an older job reads as the session's own grid"
        );
    }

    #[test]
    fn nothing_judged_needs_no_app() {
        assert!(!needed(&Judged::default()));
        assert!(needed(&Judged {
            jump_start: true,
            ..Judged::default()
        }));
        let only_params = Judged {
            params: pitbox_championship::ruleset::JudgedParams {
                drs_from_lap: Some(2),
                ..Default::default()
            },
            ..Judged::default()
        };
        assert!(!needed(&only_params), "a parameter alone judges nothing");
    }

    /// DISC§6: a judged ruleset on a game without CSP is a warning; with CSP,
    /// or with nothing judged, nothing is said.
    #[test]
    fn a_game_without_csp_is_warned_of_only_when_something_is_judged() {
        let ac = crate::testutil::temp_dir("referee-csp");
        let judged = Judged {
            track_limits: true,
            ..Judged::default()
        };
        assert!(csp_issue(&ac, needed(&judged)).is_some(), "judged, no CSP");
        assert!(csp_issue(&ac, needed(&Judged::default())).is_none(), "nothing judged");
        let config = ac.join("extension").join("config");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(
            config.join("data_manifest.ini"),
            "[VERSION]\nSHADERS_PATCH_BUILD=3000\n",
        )
        .unwrap();
        assert!(csp_issue(&ac, needed(&judged)).is_none(), "CSP installed");
    }

    /// DISC§9.2: only a qualifying with no race behind it in the launch has
    /// one the player must leave.
    #[test]
    fn a_launch_ends_on_qualifying_only_without_a_race_behind_it() {
        use SessionKind::*;
        assert!(
            ends_on_qualifying(&[(Practice, 0), (Qualifying, 1)]),
            "practice, then qualifying"
        );
        assert!(ends_on_qualifying(&[(OneLapQualifying, 1)]), "a one-lap qualifying too");
        assert!(
            !ends_on_qualifying(&[(Qualifying, 1), (SprintRace, 2)]),
            "its race follows"
        );
        assert!(!ends_on_qualifying(&[(Practice, 0)]), "a practice alone brings no race");
    }

    /// DISC§4.5: an event that turns on a mandatory stop the season lacks
    /// needs the app as much as the season would.
    #[test]
    fn an_events_own_stop_needs_the_app() {
        let base = crate::testutil::temp_dir("referee-event-stop");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let champ = super::super::create(&conn, "Season").unwrap();
        let mut ruleset = Ruleset::default();
        assert!(!app_needed(&ruleset, &champ), "nothing judged");
        ruleset.events.push(pitbox_championship::ruleset::EventScale {
            id: "24h".into(),
            name: None,
            race_minutes: Some(1440),
            race_km: None,
            points: Vec::new(),
            intermediate: Vec::new(),
            qualifying_scale: Vec::new(),
            mandatory_stop: Some(true),
            params: Default::default(),
            points_factor: None,
        });
        assert!(app_needed(&ruleset, &champ), "the event's stop is judged");
    }
}
