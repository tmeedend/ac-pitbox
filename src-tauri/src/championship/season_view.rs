//! What the season screen shows (CHAMP§14.2), and what only the disk tells of
//! a season's launches (CHAMP§13).

use std::collections::BTreeMap;
use std::path::Path;

use pitbox_championship::conditions::WeatherChoice;
use pitbox_championship::grid::{race_rules, RaceRule};
use pitbox_championship::knockout::{knockouts, Stage};
use pitbox_championship::lock::{self, Locks};
use pitbox_championship::model::{Championship, ChampionshipState, Penalty, ResultLine, Round, Team};
use pitbox_championship::one_lap::{briefing, Briefing};
use pitbox_championship::recommended;
use pitbox_championship::ruleset::{RetainedRounds, Ruleset};
use pitbox_championship::session_rules::{session_rules, SessionRules};
use pitbox_championship::standings::{before_last_round, standings, Standings};
use pitbox_championship::validate::{validate, ChampionshipIssue, IssueCode, Severity};
use pitbox_championship::weekend::Launch;
use pitbox_weather::plan::{SessionSpan, WeatherSlot};
use pitbox_weather::validate::PlanUsage;
use rusqlite::Connection;
use serde::Serialize;

use super::library::{AppLibrary, CarLabel, TrackLabel};
use super::{brief, classes, fuel, launch, load, names, referee, results, season_ruleset, team_origins};
use crate::config::AppConfig;
use crate::launch::RaceSetup;
use crate::overlay::{self, StoredResult};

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
    launch: Launch,
    start_hours: f32,
    time_multiplier: u32,
    timeline: Vec<SessionSpan>,
    found: bool,
    slots: Option<Vec<WeatherSlot>>,
    open_length: bool,
}

/// A season whose launches are read one by one. `champ`: its entries in their
/// class.
struct Launches<'a> {
    conn: &'a Connection,
    places: &'a Places<'a>,
    champ: &'a Championship,
    lines: &'a [ResultLine],
    penalties: &'a [Penalty],
    ruleset: &'a Ruleset,
    thirsts: fuel::Thirsts<'a>,
}

impl Launches<'_> {
    /// Launch `l` of round `ri` as the game would get it; `None` when it
    /// cannot be built, which validation says.
    fn setup(&self, ri: usize, l: &Launch) -> Option<(RaceSetup, launch::LaunchDetail)> {
        let plan_of = |id: &pitbox_weather::plan::WeatherPlanId| {
            let ac = self.places.cfg.ac_install_path.as_deref()?;
            crate::weather::plans::find_plan(self.places.config_dir, ac, id)
        };
        let (setup, detail) = launch::build_setup(
            self.champ,
            self.lines,
            self.penalties,
            self.ruleset,
            ri,
            l.first(),
            serde_json::json!({}),
            &plan_of,
        )
        .ok()?;
        Some((serde_json::from_value(setup).ok()?, detail))
    }

    /// Launch `l` of round `ri`, its issues added to `issues`; `prev`: the
    /// launch before it on the same day.
    fn read(
        &self,
        ri: usize,
        l: Launch,
        prev: Option<&LaunchWeather>,
        issues: &mut Vec<ChampionshipIssue>,
    ) -> LaunchWeather {
        let round = &self.champ.rounds[ri];
        let cond = round.conditions_of(&self.champ.settings, &l);
        let mut read = LaunchWeather {
            start_hours: cond.time_hours.value,
            time_multiplier: cond.time_multiplier.value.unwrap_or(1),
            launch: l,
            timeline: Vec::new(),
            found: true,
            slots: None,
            open_length: false,
        };
        let l = &read.launch;
        let (Some((setup, detail)), Some(ac)) = (self.setup(ri, l), self.places.cfg.ac_install_path.as_deref()) else {
            return read;
        };
        let preview =
            crate::weather::plans::preview_for(self.conn, ac, self.places.config_dir, &setup, PlanUsage::Championship);
        issues.extend(
            preview
                .issues
                .into_iter()
                .map(|i| ChampionshipIssue::weather(&round.id, l.first(), i)),
        );
        // A race already run is past warning.
        let run = |rank: usize| self.lines.iter().any(|r| r.round_id == round.id && r.session == rank);
        if !detail.sessions.iter().any(|&(k, rank)| k.is_race() && run(rank)) {
            issues.extend(
                self.thirsts
                    .tank_short(self.champ, self.ruleset, round, &detail, &setup),
            );
            let minutes = estimated_race(&preview.timeline, preview.open_length);
            issues.extend(
                self.thirsts
                    .short(self.champ, self.ruleset, round, &detail, &setup, minutes),
            );
        }
        // CHAMP§6: a start typed before the previous launch of the day is
        // over is said, not refused — the game simply restarts. A real or
        // typical hour is a sky, not a promise: time running faster than
        // the day overruns it on every round.
        let typed = l.start_hours.is_some() && l.placed.is_none();
        if typed && prev.is_some_and(|p| read.start_hours < launch_end(p)) {
            issues.push(
                ChampionshipIssue::new(IssueCode::StartBeforePreviousEnds, Severity::Info)
                    .round(&round.id)
                    .at_session(l.first()),
            );
        }
        read.found = preview.found || !matches!(cond.weather.value, WeatherChoice::Plan { .. });
        read.timeline = preview.timeline;
        read.slots = preview.slots;
        read.open_length = preview.open_length;
        read
    }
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
    let season = Launches {
        conn,
        places,
        champ,
        lines,
        penalties,
        ruleset,
        thirsts: fuel::Thirsts::new(conn, places.cfg),
    };
    let mut issues = Vec::new();
    let mut timelines = Vec::new();
    for (ri, round) in champ.rounds.iter().enumerate() {
        let mut per_launch: Vec<LaunchWeather> = Vec::new();
        for l in round.launches(&champ.settings) {
            let prev = per_launch.last().filter(|p| p.launch.day == l.day);
            let read = season.read(ri, l, prev, &mut issues);
            per_launch.push(read);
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
    /// The running order and fuel of each session's one lap (DISC§9.5).
    one_laps: Vec<Option<Briefing>>,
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
                    run: w.launch.ran(&r.id, lines),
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
            let session_rules = round_session_rules(ruleset, champ, r, &launches, races.one_laps);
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
    one_laps: Vec<Option<Briefing>>,
) -> Vec<SessionRules> {
    one_laps
        .into_iter()
        .enumerate()
        .map(|(rank, one_lap)| {
            let field = champ.entries.len() as u32;
            SessionRules {
                one_lap,
                ..session_rules(ruleset, r, rank, field, race_minutes_of(launches, rank))
            }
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

pub(super) fn estimated_race(timeline: &[SessionSpan], open_length: bool) -> Option<f32> {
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
pub(super) fn passed(run: &[bool]) -> Vec<bool> {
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

/// What a season not saved yet says of its cars' fuel (CHAMP§14.1bis): the
/// wizard warns before it creates it.
pub fn fuel_issues(conn: &Connection, places: &Places, champ: &Championship) -> Vec<ChampionshipIssue> {
    use IssueCode::{FuelShortAi, FuelShortPlayer, TankShort};
    let ruleset = season_ruleset(conn, champ);
    let mut issues = draft_issues(conn, places, champ, &ruleset).0;
    issues.retain(|i| matches!(i.code, FuelShortAi | FuelShortPlayer | TankShort));
    issues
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
            let one_laps = (0..classed.rounds[i].sessions.len())
                .map(|rank| briefing(&classed, &lines, &penalties, &ruleset, (i, rank)))
                .collect();
            RoundRaces { empty, left, one_laps }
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
