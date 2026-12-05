//! The three writes of the AI connector (MCP§5): validate a proposal, create
//! a draft from it, rewrite a draft the connector made.
//!
//! A proposal is not a `Championship`: it carries no id, no weather seed, no
//! state, no real-weather reading — Pit Box draws or reads all of these, and an
//! assistant that sent them would be inventing them. It names tracks, cars,
//! teams and a ruleset by what the catalog gave it, and may bring new teams
//! and a new ruleset, created with the draft.
//!
//! The rules the spec promises are all here, not in the protocol: a blocking
//! issue refuses the write, the state is always `draft`, and a draft the user
//! has touched is no longer the connector's to rewrite.

use std::collections::{HashMap, HashSet};

use pitbox_championship::conditions::{resolve, ConditionOverrides, WeatherChoice};
use pitbox_championship::model::{Championship, ChampionshipState, Entry, Launch, Round, SeasonSettings, Team};
use pitbox_championship::ruleset::{self, Ruleset, TeamScoring};
use pitbox_championship::validate::{ChampionshipIssue, IssueCode, Severity};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::{short, Context, ToolError};
use crate::championship::{self as champ, Places};
use crate::overlay::{self, Proposal};

/// MCP§5: an assistant that loops does not fill the base.
pub const MAX_ROUNDS: usize = 50;
pub const MAX_ENTRIES: usize = 100;

// --- The proposal ------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct DraftInput {
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// A built-in ruleset or one of the user's; the default when absent.
    #[serde(default)]
    pub ruleset_id: Option<String>,
    /// A new ruleset, created with the draft; wins over `ruleset_id`.
    #[serde(default)]
    pub ruleset: Option<RulesetInput>,
    /// The teams entered, strongest first (CHAMP§4.2).
    #[serde(default)]
    pub teams: Vec<TeamInput>,
    #[serde(default)]
    pub settings: SeasonSettings,
    pub rounds: Vec<RoundInput>,
    pub entries: Vec<EntryInput>,
    /// Where the content the library lacks can be found (MCP§8): a missing
    /// car or track named here does not refuse the draft.
    #[serde(default)]
    pub sources: Vec<SourceInput>,
    /// A saved grid whose opponents join the entries (MCP§9): a grid built
    /// once serves a session and a season alike.
    #[serde(default)]
    pub grid: Option<String>,
}

/// The proposal with the opponents of its saved grid added to its entries.
fn with_grid(ctx: &Context, input: &DraftInput) -> Result<DraftInput, ToolError> {
    let mut out = input.clone();
    if let Some(name) = &input.grid {
        out.entries.extend(
            super::grids::grid_opponents(ctx, name)?
                .into_iter()
                .map(|o| EntryInput {
                    is_player: false,
                    driver_name: o.driver_name.unwrap_or_default(),
                    nationality: o.nationality,
                    car_id: o.car_id,
                    skin: o.skin,
                    team: None,
                    ballast: o.ballast,
                    restrictor: o.restrictor,
                    ai_level: o.ai_level,
                    aggression: o.aggression,
                }),
        );
    }
    Ok(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Car,
    Track,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SourceInput {
    pub kind: SourceKind,
    /// The folder id the content will have once installed.
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    pub url: String,
}

/// MCP§8: a proposal does not carry a whole download catalogue.
pub const MAX_SOURCES: usize = 100;
const MAX_URL: usize = 2048;

#[derive(Debug, Clone, Deserialize)]
pub struct RulesetInput {
    pub name: String,
    #[serde(default)]
    pub points: Vec<u32>,
    #[serde(default)]
    pub sprint_points: Vec<u32>,
    #[serde(default)]
    pub participation_points: u32,
    #[serde(default)]
    pub pole_points: u32,
    #[serde(default)]
    pub fastest_lap_points: u32,
    #[serde(default)]
    pub dropped_results: u32,
    #[serde(default)]
    pub team: TeamScoring,
}

/// A team of the library (`id`), or a new one (`name`, `color`). Entries
/// refer to it by its `id`, or by its `key` — the name when none is given.
#[derive(Debug, Clone, Deserialize)]
pub struct TeamInput {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RoundInput {
    /// Only to keep a round of the draft being rewritten (and its seed).
    #[serde(default)]
    pub id: Option<String>,
    pub track_id: String,
    #[serde(default)]
    pub track_layout: Option<String>,
    /// `YYYY-MM-DD` for the real weather of the date (CHAMP§5.5).
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub overrides: ConditionOverrides,
    /// The round's own weekend; the season's when absent.
    #[serde(default)]
    pub launches: Option<Vec<Launch>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EntryInput {
    #[serde(default)]
    pub is_player: bool,
    /// Empty: the livery's driver (CHAMP§7.2). Ignored for the player.
    #[serde(default)]
    pub driver_name: String,
    #[serde(default)]
    pub nationality: Option<String>,
    pub car_id: String,
    #[serde(default)]
    pub skin: Option<String>,
    /// A team's `id` or `key` from `teams`.
    #[serde(default)]
    pub team: Option<String>,
    #[serde(default)]
    pub ballast: u32,
    #[serde(default)]
    pub restrictor: u32,
    #[serde(default)]
    pub ai_level: Option<u32>,
    #[serde(default)]
    pub aggression: Option<u32>,
}

// --- Building a season from it ------------------------------------------------------

/// A season ready to validate, and what it would create beside itself.
struct Built {
    champ: Championship,
    ruleset: Ruleset,
    new_ruleset: bool,
    new_teams: Vec<Team>,
    sources: Vec<SourceInput>,
}

/// The sources of a proposal, checked as the list of links will treat them
/// (§4.8): an address aimed at this machine or its network, or carrying
/// credentials, can be used for nothing — refused rather than kept.
fn check_sources(sources: &[SourceInput]) -> Result<(), ToolError> {
    if sources.len() > MAX_SOURCES {
        return Err(ToolError::about("TooManySources", MAX_SOURCES.to_string()));
    }
    for s in sources {
        let web = s.url.starts_with("https://") || s.url.starts_with("http://");
        if !web || s.url.len() > MAX_URL || s.id.trim().is_empty() {
            return Err(ToolError::about("InvalidSource", short(&s.url)));
        }
        if crate::linklist::state_of(&s.url).0 == crate::linklist::LinkState::Refused {
            return Err(ToolError::about("SourceRefused", short(&s.url)));
        }
    }
    Ok(())
}

fn is_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// The teams entered, in order, the new ones among them, and how the entries
/// name them (an id or a key, each to a team id).
#[derive(Default)]
struct Teams {
    order: Vec<String>,
    created: Vec<Team>,
    refs: HashMap<String, String>,
}

/// A team named in the proposal: one of the library by id, the library's
/// team of the same name (a rewrite names again the team its first version
/// created), or a new one.
fn team_id(library: &[Team], t: &TeamInput, created: &mut Vec<Team>) -> Result<String, ToolError> {
    if let Some(id) = &t.id {
        return library
            .iter()
            .find(|l| &l.id == id)
            .map(|l| l.id.clone())
            .ok_or_else(|| ToolError::about("UnknownTeam", id.as_str()));
    }
    let name = t.name.as_deref().map(short).filter(|n| !n.is_empty());
    let name = name.ok_or_else(|| ToolError::new("TeamNameMissing"))?;
    let folded = crate::rules::fold(&name);
    if let Some(same) = library.iter().find(|l| crate::rules::fold(&l.name) == folded) {
        return Ok(same.id.clone());
    }
    let color = t
        .color
        .clone()
        .filter(|c| is_color(c))
        .unwrap_or_else(|| "#808080".into());
    let team = Team {
        id: champ::new_id("team"),
        name,
        color,
        has_logo: false,
    };
    let id = team.id.clone();
    created.push(team);
    Ok(id)
}

fn resolve_teams(conn: &Connection, input: &[TeamInput]) -> Result<Teams, ToolError> {
    let library = overlay::list_teams(conn).map_err(ToolError::internal)?;
    let mut out = Teams::default();
    for t in input {
        let id = team_id(&library, t, &mut out.created)?;
        if out.order.contains(&id) {
            return Err(ToolError::about("DuplicateTeam", id));
        }
        for key in [Some(&id), t.key.as_ref().or(t.name.as_ref())].into_iter().flatten() {
            if out
                .refs
                .insert(key.clone(), id.clone())
                .is_some_and(|other| other != id)
            {
                return Err(ToolError::about("DuplicateTeam", key.as_str()));
            }
        }
        out.order.push(id);
    }
    Ok(out)
}

/// The proposal's ruleset: a new one, unless one of the user's says exactly
/// the same (a rewrite brings again the ruleset its first version created);
/// otherwise the one it names, or the default.
fn resolve_ruleset(conn: &Connection, input: &DraftInput) -> Result<(Ruleset, bool), ToolError> {
    let all = champ::rulesets(conn).map_err(ToolError::internal)?;
    if let Some(r) = &input.ruleset {
        let ruleset = Ruleset {
            id: champ::new_id("rs"),
            name: short(&r.name),
            points: r.points.clone(),
            sprint_points: r.sprint_points.clone(),
            participation_points: r.participation_points,
            pole_points: r.pole_points,
            fastest_lap_points: r.fastest_lap_points,
            dropped_results: r.dropped_results,
            team: r.team.clone(),
            builtin: false,
        };
        let same = all.into_iter().find(|u| {
            !u.builtin
                && Ruleset {
                    id: u.id.clone(),
                    ..ruleset.clone()
                } == *u
        });
        return Ok(match same {
            Some(u) => (u, false),
            None => (ruleset, true),
        });
    }
    let id = input.ruleset_id.clone().unwrap_or_else(ruleset::default_id);
    let found = all.into_iter().find(|r| r.id == id);
    found
        .map(|r| (r, false))
        .ok_or_else(|| ToolError::about("UnknownRuleset", id))
}

fn build_entries(input: &[EntryInput], teams: &HashMap<String, String>) -> Result<Vec<Entry>, ToolError> {
    if input.iter().filter(|e| e.is_player).count() > 1 {
        return Err(ToolError::new("TooManyPlayers"));
    }
    input
        .iter()
        .map(|e| {
            let team_id = match &e.team {
                Some(t) => Some(
                    teams
                        .get(t)
                        .cloned()
                        .ok_or_else(|| ToolError::about("UnknownTeam", t.as_str()))?,
                ),
                None => None,
            };
            Ok(Entry {
                id: champ::new_id("en"),
                is_player: e.is_player,
                // The player's name is Pit Box's to fill (MCP§5).
                driver_name: if e.is_player {
                    String::new()
                } else {
                    short(&e.driver_name)
                },
                nationality: e.nationality.as_deref().map(short),
                car_id: e.car_id.clone(),
                skin: e.skin.clone(),
                team_id,
                ballast: e.ballast,
                restrictor: e.restrictor,
                ai_level: e.ai_level,
                aggression: e.aggression,
                hand_edited: Vec::new(),
            })
        })
        .collect()
}

/// A round keeps its id, seed and real-weather reading when it names a round
/// of the draft being rewritten; otherwise Pit Box draws them (CHAMP§13.1).
fn build_rounds(input: &[RoundInput], settings: &SeasonSettings, previous: Option<&Championship>) -> Vec<Round> {
    input
        .iter()
        .map(|r| {
            let kept = previous.and_then(|p| p.rounds.iter().find(|o| Some(&o.id) == r.id.as_ref()));
            let launches = r
                .launches
                .clone()
                .unwrap_or_else(|| settings.format.iter().map(|l| l.to_launch()).collect());
            Round {
                id: kept.map_or_else(|| champ::new_id("rd"), |k| k.id.clone()),
                track_id: r.track_id.clone(),
                track_layout: r.track_layout.clone().filter(|l| !l.is_empty()),
                date: r.date.clone(),
                date_note: None,
                name: r.name.as_deref().map(short),
                overrides: r.overrides.clone(),
                weather_seed: kept.map_or_else(champ::new_seed, |k| k.weather_seed),
                real_weather: kept.and_then(|k| k.real_weather.clone()),
                format_overridden: r.launches.is_some(),
                launches,
            }
        })
        .collect()
}

fn build(conn: &Connection, input: &DraftInput, previous: Option<&Championship>) -> Result<Built, ToolError> {
    let name = short(&input.name);
    if name.is_empty() {
        return Err(ToolError::new("NameMissing"));
    }
    if input.rounds.len() > MAX_ROUNDS {
        return Err(ToolError::about("TooManyRounds", MAX_ROUNDS.to_string()));
    }
    if input.entries.len() > MAX_ENTRIES {
        return Err(ToolError::about("TooManyEntries", MAX_ENTRIES.to_string()));
    }
    let teams = resolve_teams(conn, &input.teams)?;
    let (ruleset, new_ruleset) = resolve_ruleset(conn, input)?;
    let mut settings = input.settings.clone();
    settings.music = previous.and_then(|p| p.settings.music.clone());
    let champ = Championship {
        id: previous.map_or_else(|| champ::new_id("ch"), |p| p.id.clone()),
        name,
        description: input.description.trim().to_string(),
        author: previous.map(|p| p.author.clone()).unwrap_or_default(),
        state: ChampionshipState::Draft,
        ruleset_id: ruleset.id.clone(),
        team_ids: teams.order,
        rounds: build_rounds(&input.rounds, &settings, previous),
        entries: build_entries(&input.entries, &teams.refs)?,
        settings,
        generator: None,
        source: None,
    };
    check_sources(&input.sources)?;
    Ok(Built {
        champ,
        ruleset,
        new_ruleset,
        new_teams: teams.created,
        sources: input.sources.clone(),
    })
}

// --- What the validation of CHAMP§13 does not see ------------------------------------

/// A weather the launch would silently drop is refused before it is written:
/// a plan that is not in the library, a real weather without a finished day
/// to read. (Content in showcase is the validation's: `car_in_showcase`.)
fn pre_checks(ctx: &Context, c: &Championship) -> Result<(), ToolError> {
    let plans: Vec<String> = super::catalog::list_weather(ctx)
        .plans
        .into_iter()
        .map(|p| p.id)
        .collect();
    weather_checks(c, &plans, chrono::Utc::now().date_naive())
}

fn weather_checks(c: &Championship, plans: &[String], today: chrono::NaiveDate) -> Result<(), ToolError> {
    for r in &c.rounds {
        for l in &r.launches {
            match resolve(&c.settings.conditions, &r.overrides, &l.overrides)
                .weather
                .value
            {
                WeatherChoice::Plan { id, .. } if !plans.contains(&id) => {
                    return Err(ToolError::about("WeatherPlanMissing", id));
                }
                WeatherChoice::Real if !past_day(r.date.as_deref(), today) => {
                    return Err(ToolError::about("RealWeatherNeedsPastDate", r.id.as_str()));
                }
                _ => {}
            }
        }
    }
    Ok(())
}

/// `YYYY-MM-DD`, a day already over, from 1940 on (CHAMP§5.5).
fn past_day(date: Option<&str>, today: chrono::NaiveDate) -> bool {
    date.and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        .is_some_and(|d| d < today && d >= chrono::NaiveDate::from_ymd_opt(1940, 1, 1).expect("valid date"))
}

// --- What the proposal left to Pit Box ----------------------------------------------

/// The conditions an assistant is expected to choose, or ask about.
const CONDITIONS: [&str; 11] = [
    "practice_min",
    "qualifying_min",
    "race_laps",
    "weather",
    "time_hours",
    "time_multiplier",
    "wear_follows_time",
    "damage",
    "fuel_rate",
    "tyre_wear",
    "tyre_blankets",
];

/// What a proposal leaves to Pit Box (MCP§5): a condition set nowhere —
/// season, round, launch, or as a session's own length —, AI strength, the
/// default ruleset, an opponent without a livery. Read from the raw arguments:
/// once deserialized, an absent season condition is indistinguishable from
/// its default. Said back so a default never passes for a choice.
pub fn defaulted(raw: &Value) -> Vec<&'static str> {
    fn note(set: &mut HashSet<&'static str>, overrides: &Value) {
        // A key sent as `null` is a condition left to the default, not a choice.
        let keys = overrides
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(_, v)| !v.is_null());
        set.extend(keys.filter_map(|(k, _)| CONDITIONS.into_iter().find(|c| c == k)));
    }
    let mut set = HashSet::new();
    let settings = &raw["settings"];
    note(&mut set, &settings["conditions"]);
    let rounds = raw["rounds"].as_array().map(Vec::as_slice).unwrap_or_default();
    for r in rounds {
        note(&mut set, &r["overrides"]);
    }
    let launches = settings["format"]
        .as_array()
        .into_iter()
        .chain(rounds.iter().filter_map(|r| r["launches"].as_array()))
        .flatten();
    for l in launches {
        note(&mut set, &l["overrides"]);
        for s in l["sessions"].as_array().into_iter().flatten() {
            if !s["duration"].is_null() {
                set.insert(match s["kind"].as_str() {
                    Some("practice") => "practice_min",
                    Some("qualifying" | "qualifying_by_exit") => "qualifying_min",
                    _ => "race_laps",
                });
            }
        }
    }
    let mut out: Vec<&'static str> = CONDITIONS.into_iter().filter(|c| !set.contains(c)).collect();
    // The opponents the proposal wrote; a saved grid's were chosen by the user.
    let opponents: Vec<&Value> = raw["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["is_player"] != true)
        .collect();
    let each_has_level = opponents.iter().all(|e| !e["ai_level"].is_null());
    let has_opponents = !opponents.is_empty() || !raw["grid"].is_null();
    if settings["ai_level"].is_null() && !(each_has_level && has_opponents) {
        out.push("ai_level");
    }
    if raw["ruleset_id"].is_null() && raw["ruleset"].is_null() {
        out.push("ruleset");
    }
    if opponents.iter().any(|e| e["skin"].is_null()) {
        out.push("skin");
    }
    out
}

// --- The three tools ---------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Validation {
    /// A blocking issue refuses the creation (MCP§5).
    pub blocking: bool,
    pub issues: Vec<ChampionshipIssue>,
}

fn places<'a>(ctx: &'a Context) -> Places<'a> {
    Places {
        cfg: ctx.cfg,
        config_dir: ctx.config_dir,
    }
}

/// Whether an issue refuses the write. A real weather not read yet does not:
/// Pit Box reads it once the draft is saved, as for a round typed by hand
/// (CHAMP§5.5) — never during the call, and the past date it needs was
/// checked before (MCP§5).
///
/// Nor does missing content the proposal says where to find (MCP§8): a car
/// with a car source of its id, a track — or a layout of it — with a track
/// source of the track's id.
fn refuses(i: &ChampionshipIssue, c: &Championship, sources: &[SourceInput]) -> bool {
    let has = |kind: SourceKind, id: &str| sources.iter().any(|s| s.kind == kind && s.id.eq_ignore_ascii_case(id));
    let round_track = || {
        c.rounds
            .iter()
            .find(|r| Some(&r.id) == i.round_id.as_ref())
            .map(|r| r.track_id.as_str())
    };
    let covered = match i.code {
        IssueCode::CarMissing => i.subject.as_deref().is_some_and(|id| has(SourceKind::Car, id)),
        IssueCode::TrackMissing | IssueCode::LayoutMissing => {
            round_track().is_some_and(|id| has(SourceKind::Track, id))
        }
        _ => false,
    };
    i.severity == Severity::Blocking && i.code != IssueCode::RealWeatherMissing && !covered
}

fn check(ctx: &Context, built: &Built) -> Result<Validation, ToolError> {
    pre_checks(ctx, &built.champ)?;
    let issues = champ::draft_issues(ctx.conn, &places(ctx), &built.champ, &built.ruleset);
    Ok(Validation {
        blocking: issues.iter().any(|i| refuses(i, &built.champ, &built.sources)),
        issues,
    })
}

pub fn validate_championship(ctx: &Context, input: &DraftInput) -> Result<Validation, ToolError> {
    check(ctx, &build(ctx.conn, &with_grid(ctx, input)?, None)?)
}

#[derive(Debug, Clone, Serialize)]
pub struct Written {
    /// `None` when a blocking issue refused the write: nothing was saved.
    pub id: Option<String>,
    pub issues: Vec<ChampionshipIssue>,
    pub created_teams: Vec<String>,
    pub created_ruleset: Option<String>,
}

/// The digest a draft is recognised by: the season as the base gives it back.
/// What Pit Box writes into a season on its own — the real weather it reads
/// after the save (CHAMP§5.5) — stays out: only the user's edits change it.
fn digest(c: &Championship) -> String {
    let mut c = c.clone();
    for r in &mut c.rounds {
        r.real_weather = None;
    }
    let text = serde_json::to_string(&c).unwrap_or_default();
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

/// The draft the connector proposed, still a draft, still as it wrote it.
pub fn connector_may_edit(conn: &Connection, c: &Championship) -> rusqlite::Result<bool> {
    let proposal = overlay::championship_proposal(conn, &c.id)?;
    Ok(c.state == ChampionshipState::Draft && proposal.is_some_and(|p| p.digest == digest(c)))
}

fn write(ctx: &Context, client: &str, built: Built, validation: Validation) -> Result<Written, ToolError> {
    if validation.blocking {
        return Ok(Written {
            id: None,
            issues: validation.issues,
            created_teams: Vec::new(),
            created_ruleset: None,
        });
    }
    let now = champ::now();
    let id = built.champ.id.clone();
    overlay::in_savepoint(ctx.conn, || {
        for t in &built.new_teams {
            overlay::save_team(ctx.conn, t, &now)?;
        }
        if built.new_ruleset {
            overlay::save_user_ruleset(ctx.conn, &built.ruleset, &now)?;
        }
        overlay::save_championship(ctx.conn, &built.champ, &now)?;
        let stored = overlay::load_championship(ctx.conn, &id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)?;
        let proposal = Proposal {
            client: short(client),
            digest: digest(&stored),
        };
        overlay::set_championship_proposal(ctx.conn, &id, &proposal)?;
        let sources: Vec<overlay::ProposedSource> = built
            .sources
            .iter()
            .map(|s| overlay::ProposedSource {
                kind: match s.kind {
                    SourceKind::Car => "car".into(),
                    SourceKind::Track => "track".into(),
                },
                id: s.id.trim().to_string(),
                name: s.name.as_deref().map(short).unwrap_or_else(|| short(&s.id)),
                url: s.url.clone(),
                client: short(client),
            })
            .collect();
        overlay::set_championship_sources(ctx.conn, &id, &sources)
    })
    .map_err(ToolError::internal)?;
    Ok(Written {
        id: Some(id),
        issues: validation.issues,
        created_teams: built.new_teams.into_iter().map(|t| t.name).collect(),
        created_ruleset: built.new_ruleset.then_some(built.ruleset.name),
    })
}

/// MCP§5: validates, then saves a **draft** marked as proposed by `client` —
/// or saves nothing and returns the blocking issues.
pub fn create_championship_draft(ctx: &Context, client: &str, input: &DraftInput) -> Result<Written, ToolError> {
    let built = build(ctx.conn, &with_grid(ctx, input)?, None)?;
    let validation = check(ctx, &built)?;
    write(ctx, client, built, validation)
}

/// MCP§5: replaces a draft the connector created, as long as the user has not
/// touched it since — any edit, any change of state, hands it to the user.
pub fn update_championship_draft(
    ctx: &Context,
    client: &str,
    id: &str,
    input: &DraftInput,
) -> Result<Written, ToolError> {
    let previous = overlay::load_championship(ctx.conn, id)
        .map_err(ToolError::internal)?
        .ok_or_else(|| ToolError::about("ChampionshipNotFound", id))?;
    if !connector_may_edit(ctx.conn, &previous).map_err(ToolError::internal)? {
        return Err(ToolError::about("NotEditableByConnector", id));
    }
    let built = build(ctx.conn, &with_grid(ctx, input)?, Some(&previous))?;
    let validation = check(ctx, &built)?;
    write(ctx, client, built, validation)
}

#[cfg(test)]
mod tests;
