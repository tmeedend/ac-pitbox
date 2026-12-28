//! The faceted reads of the AI connector (MCP§4).
//!
//! Every output is built field by field from what the library knows, and cut
//! to what the assistant needs to propose a season that fits on this machine:
//! ids it can reference, names it can show, the facets it can filter on.
//! Nothing here writes, and nothing here leaves out the state of a mod: a car
//! in showcase (ESPACE§) is listed, marked unavailable, because the
//! validation will refuse it anyway (MCP§4).

use std::collections::{BTreeMap, BTreeSet};

use pitbox_championship::format::Template;
use pitbox_championship::model::{Championship, ChampionshipState};
use pitbox_championship::ruleset::Ruleset;
use pitbox_championship::validate::Library;
use pitbox_weather::plan::{PlanContent, PlanOrigin, WeatherIntent};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::closest::closest;
use super::{short, short_opt, Context, Page, PageRequest, ToolError};
use crate::championship::library::AppLibrary;
use crate::overlay::{self, ModRow};
use crate::techsheet;

// --- Facets -----------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Count {
    pub value: String,
    pub count: usize,
}

/// What the library holds, and the values each facet can take (MCP§4).
#[derive(Debug, Clone, Serialize)]
pub struct Overview {
    pub cars: usize,
    pub tracks: usize,
    pub brands: Vec<Count>,
    /// The classes of the catalogue (SPEC-classes.md), by their English name.
    pub car_classes: Vec<Count>,
    /// The families of cars (TAXO§7.3), each with the cars it reaches.
    pub car_families: Vec<super::classification::FamilyCount>,
    pub car_countries: Vec<Count>,
    pub car_decades: Vec<Count>,
    pub car_tags: Vec<Count>,
    pub track_categories: Vec<Count>,
    pub track_countries: Vec<Count>,
    pub track_tags: Vec<Count>,
}

/// The most frequent values first, ties by name — the order a model reads a
/// facet in.
fn counts<'a>(values: impl Iterator<Item = &'a str>) -> Vec<Count> {
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for v in values.map(str::trim).filter(|v| !v.is_empty()) {
        *by.entry(short(v)).or_default() += 1;
    }
    let mut out: Vec<Count> = by.into_iter().map(|(value, count)| Count { value, count }).collect();
    out.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.value.cmp(&b.value)));
    out
}

/// A mod's tags from the three origins, each once whatever its case.
fn tags_of(m: &ModRow) -> Vec<String> {
    let mut seen = BTreeSet::new();
    m.tags_from_mod
        .iter()
        .chain(&m.tags_from_rule)
        .chain(&m.tags_manual)
        .filter(|t| seen.insert(crate::rules::fold(t)))
        .map(|t| short(t))
        .collect()
}

fn name_of(m: &ModRow) -> String {
    short(m.display_name.as_deref().unwrap_or(&m.id_interne))
}

fn mods(ctx: &Context) -> Result<Vec<ModRow>, ToolError> {
    overlay::list_mods(ctx.conn).map_err(ToolError::internal)
}

pub fn library_overview(ctx: &Context) -> Result<Overview, ToolError> {
    let all = mods(ctx)?;
    let cars: Vec<&ModRow> = all.iter().filter(|m| m.kind == "Car").collect();
    let tracks: Vec<&ModRow> = all.iter().filter(|m| m.kind == "Track").collect();
    let decades: Vec<String> = cars
        .iter()
        .filter_map(|m| m.year)
        .map(|y| format!("{}s", y / 10 * 10))
        .collect();
    let car_tags: Vec<String> = cars.iter().flat_map(|m| tags_of(m)).collect();
    let class_labels: Vec<String> = cars
        .iter()
        .filter_map(|m| m.class_id.as_deref())
        .map(crate::car_classes::english_label)
        .collect();
    let track_tags: Vec<String> = tracks.iter().flat_map(|m| tags_of(m)).collect();
    let car_families = super::classification::car_families(&super::classification::load(ctx), &cars);
    Ok(Overview {
        cars: cars.len(),
        tracks: tracks.len(),
        brands: counts(cars.iter().filter_map(|m| m.brand.as_deref())),
        car_classes: counts(class_labels.iter().map(String::as_str)),
        car_families,
        car_countries: counts(cars.iter().filter_map(|m| m.country.as_deref())),
        car_decades: counts(decades.iter().map(String::as_str)),
        car_tags: counts(car_tags.iter().map(String::as_str)),
        track_categories: counts(tracks.iter().flat_map(|m| m.categories.iter().map(String::as_str))),
        track_countries: counts(tracks.iter().filter_map(|m| m.country.as_deref())),
        track_tags: counts(track_tags.iter().map(String::as_str)),
    })
}

/// `wanted` matches `have` once both are folded: case, accents and spaces
/// never make a filter miss (TAXO§7.1).
fn same(have: Option<&str>, wanted: &str) -> bool {
    have.is_some_and(|h| crate::rules::fold(h) == crate::rules::fold(wanted))
}

fn has_tags(m: &ModRow, wanted: &[String]) -> bool {
    let tags: BTreeSet<String> = tags_of(m).iter().map(|t| crate::rules::fold(t)).collect();
    wanted.iter().all(|w| tags.contains(&crate::rules::fold(w)))
}

fn text_hit(m: &ModRow, text: &str) -> bool {
    let wanted = crate::rules::fold(text);
    [
        Some(m.id_interne.as_str()),
        m.display_name.as_deref(),
        m.brand.as_deref(),
    ]
    .into_iter()
    .flatten()
    .any(|h| crate::rules::fold(h).contains(&wanted))
}

// --- Cars ------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct CarSummary {
    pub id: String,
    pub name: String,
    pub brand: Option<String>,
    pub year: Option<i64>,
    /// The class of the catalogue (SPEC-classes.md): its id, and its English
    /// name.
    pub class_id: Option<String>,
    pub class_label: Option<String>,
    /// `class_id` is a guess from power and weight, not yet confirmed by the
    /// player: no proof backs it, and the app's championships ignore it.
    pub class_deduced: bool,
    /// Road car or race car, from `ui_car.json`.
    pub car_type: Option<String>,
    pub country: Option<String>,
    pub tags: Vec<String>,
    pub power_hp: Option<f64>,
    pub weight_kg: Option<f64>,
    /// `false` for a car in showcase: it cannot run (ESPACE§).
    pub available: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct CarQuery {
    pub text: Option<String>,
    pub brand: Option<String>,
    /// A class, by its id or its English name (`category` is the name it had).
    #[serde(alias = "category")]
    pub class: Option<String>,
    pub country: Option<String>,
    pub year_min: Option<i64>,
    pub year_max: Option<i64>,
    pub tags: Vec<String>,
    pub power_min: Option<f64>,
    pub power_max: Option<f64>,
    pub weight_min: Option<f64>,
    pub weight_max: Option<f64>,
    #[serde(flatten)]
    pub page: PageRequest,
}

/// A number of the tech sheet (FICHE§4), `{n, unit}`, in horsepower or
/// kilograms. A kW figure is converted; any other unit is taken as read.
fn sheet_number(sheet: &techsheet::TechSheet, field: &str) -> Option<f64> {
    let v = &sheet.values.get(field)?.value;
    let n = v.get("n")?.as_f64()?;
    Some(match v.get("unit").and_then(Value::as_str) {
        Some("kw") | Some("kW") => (n * 1.341).round(),
        _ => n,
    })
}

fn car_summary(ctx: &Context, m: &ModRow) -> CarSummary {
    let sheet = techsheet::effective(ctx.conn, &m.id_interne)
        .inspect_err(|e| log::warn!("mcp: tech sheet of {} unreadable ({e})", m.id_interne))
        .unwrap_or_default();
    CarSummary {
        id: m.id_interne.clone(),
        name: name_of(m),
        brand: short_opt(m.brand.as_deref()),
        year: m.year,
        class_id: m.class_id.clone(),
        class_label: m.class_id.as_deref().map(crate::car_classes::english_label),
        class_deduced: m.class_deduced,
        car_type: short_opt(m.car_class.as_deref()),
        country: short_opt(m.country.as_deref()),
        tags: tags_of(m),
        power_hp: sheet_number(&sheet, techsheet::field::POWER),
        weight_kg: sheet_number(&sheet, techsheet::field::WEIGHT),
        available: !m.showcase,
    }
}

fn within(v: Option<f64>, min: Option<f64>, max: Option<f64>) -> bool {
    match (min, max) {
        (None, None) => true,
        _ => v.is_some_and(|v| min.is_none_or(|m| v >= m) && max.is_none_or(|m| v <= m)),
    }
}

/// The filters a row answers without the tech sheet.
fn car_row_matches(m: &ModRow, q: &CarQuery) -> bool {
    m.kind == "Car"
        && q.text.as_deref().is_none_or(|t| text_hit(m, t))
        && q.brand.as_deref().is_none_or(|b| same(m.brand.as_deref(), b))
        && q.class.as_deref().is_none_or(|c| {
            same(m.class_id.as_deref(), c)
                || same(
                    m.class_id.as_deref().map(crate::car_classes::english_label).as_deref(),
                    c,
                )
        })
        && q.country.as_deref().is_none_or(|c| same(m.country.as_deref(), c))
        && q.year_min.is_none_or(|y| m.year.is_some_and(|my| my >= y))
        && q.year_max.is_none_or(|y| m.year.is_some_and(|my| my <= y))
        && has_tags(m, &q.tags)
}

pub fn search_cars(ctx: &Context, q: &CarQuery) -> Result<Page<CarSummary>, ToolError> {
    let found: Vec<CarSummary> = mods(ctx)?
        .iter()
        .filter(|m| car_row_matches(m, q))
        .map(|m| car_summary(ctx, m))
        .filter(|c| within(c.power_hp, q.power_min, q.power_max) && within(c.weight_kg, q.weight_min, q.weight_max))
        .collect();
    Ok(q.page.cut(found))
}

#[derive(Debug, Clone, Serialize)]
pub struct SkinSummary {
    pub id: String,
    pub name: String,
    pub driver: Option<String>,
    pub number: Option<String>,
    pub country: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CarDetail {
    #[serde(flatten)]
    pub summary: CarSummary,
    /// The tech sheet as shown (FICHE§6.3), curves left out.
    pub tech: BTreeMap<String, Value>,
    pub skins: Vec<SkinSummary>,
}

fn find_mod(ctx: &Context, id: &str, kind: &str) -> Result<ModRow, ToolError> {
    let mut mods = mods(ctx)?;
    if let Some(i) = mods
        .iter()
        .position(|m| m.kind == kind && m.id_interne.eq_ignore_ascii_case(id))
    {
        return Ok(mods.swap_remove(i));
    }
    let near = closest(
        id,
        mods.iter()
            .filter(|m| m.kind == kind)
            .map(|m| (m.id_interne.as_str(), m.display_name.as_deref())),
    );
    Err(ToolError::about(if kind == "Car" { "CarMissing" } else { "TrackMissing" }, id).closest(near))
}

pub fn get_car(ctx: &Context, id: &str) -> Result<CarDetail, ToolError> {
    let m = find_mod(ctx, id, "Car")?;
    let sheet = techsheet::effective(ctx.conn, &m.id_interne).map_err(ToolError::internal)?;
    let tech = sheet
        .values
        .into_iter()
        .filter(|(f, _)| f != techsheet::field::POWER_CURVE && f != techsheet::field::TORQUE_CURVE)
        .map(|(f, r)| (f, r.value))
        .collect();
    let skins = crate::library::list_mod_skins(ctx.conn, ctx.cfg, &m.id_interne)
        .into_iter()
        .map(|s| SkinSummary {
            name: short(&s.name),
            id: s.id,
            driver: short_opt(s.driver.as_deref()),
            number: short_opt(s.number.as_deref()),
            country: short_opt(s.country.as_deref()),
        })
        .collect();
    Ok(CarDetail {
        summary: car_summary(ctx, &m),
        tech,
        skins,
    })
}

// --- Tracks ----------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct TrackSummary {
    pub id: String,
    pub name: String,
    pub country: Option<String>,
    pub categories: Vec<String>,
    /// `international`, `national` or `club`, from the largest layout
    /// (SPEC-classes.md 10.2); absent for a stage or a road.
    pub level: Option<String>,
    pub tags: Vec<String>,
    /// Layout ids; empty for a track without layouts.
    pub layouts: Vec<String>,
    pub available: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TrackQuery {
    pub text: Option<String>,
    pub country: Option<String>,
    pub category: Option<String>,
    /// `international`, `national` or `club`.
    pub level: Option<String>,
    pub tags: Vec<String>,
    /// At least this many places on the grid, on one layout at least.
    pub min_pit_boxes: Option<u32>,
    #[serde(flatten)]
    pub page: PageRequest,
}

fn track_summary(m: &ModRow) -> TrackSummary {
    TrackSummary {
        id: m.id_interne.clone(),
        name: name_of(m),
        country: short_opt(m.country.as_deref()),
        categories: m.categories.iter().map(|c| short(c)).collect(),
        level: m.track_level.clone(),
        tags: tags_of(m),
        layouts: m.layouts.clone(),
        available: !m.showcase,
    }
}

fn track_row_matches(m: &ModRow, q: &TrackQuery) -> bool {
    m.kind == "Track"
        && q.text.as_deref().is_none_or(|t| text_hit(m, t))
        && q.country.as_deref().is_none_or(|c| same(m.country.as_deref(), c))
        && q.category
            .as_deref()
            .is_none_or(|c| m.categories.iter().any(|mc| same(Some(mc), c)))
        && q.level.as_deref().is_none_or(|l| same(m.track_level.as_deref(), l))
        && has_tags(m, &q.tags)
}

pub fn search_tracks(ctx: &Context, q: &TrackQuery) -> Result<Page<TrackSummary>, ToolError> {
    // The places on the grid are read in the track's files: only when asked.
    let lib = q.min_pit_boxes.map(|_| AppLibrary::new(ctx.conn, ctx.cfg));
    let found: Vec<TrackSummary> = mods(ctx)?
        .iter()
        .filter(|m| track_row_matches(m, q))
        .filter(|m| match (&lib, q.min_pit_boxes) {
            (Some(lib), Some(min)) => lib
                .track(&m.id_interne)
                .is_some_and(|t| t.pit_boxes.iter().any(|(_, n)| *n >= min)),
            _ => true,
        })
        .map(track_summary)
        .collect();
    Ok(q.page.cut(found))
}

#[derive(Debug, Clone, Serialize)]
pub struct LayoutDetail {
    /// Empty for a track without layouts.
    pub id: String,
    pub name: String,
    pub pit_boxes: Option<u32>,
    /// As the author wrote it in `ui_track.json`.
    pub length: Option<String>,
    /// The real weather of a date needs it (CHAMP§5.5).
    pub location_known: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct TrackDetail {
    #[serde(flatten)]
    pub summary: TrackSummary,
    pub layout_details: Vec<LayoutDetail>,
}

/// `length` of a layout's `ui_track.json`, number or string.
fn layout_length(ctx: &Context, track_id: &str, layout: &str) -> Option<String> {
    let dir = crate::library::folder_path(ctx.conn, ctx.cfg, track_id).ok()?;
    let ui = match layout {
        "" => dir.join("ui").join("ui_track.json"),
        id => dir.join("ui").join(id).join("ui_track.json"),
    };
    let v = crate::uijson::read_ui_json(&ui)?;
    match v.get("length")? {
        Value::String(s) => short_opt(Some(s)),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

pub fn get_track(ctx: &Context, id: &str) -> Result<TrackDetail, ToolError> {
    let m = find_mod(ctx, id, "Track")?;
    let lib = AppLibrary::new(ctx.conn, ctx.cfg);
    let label = lib
        .track_label(&m.id_interne)
        .ok_or_else(|| ToolError::about("TrackMissing", id))?;
    let boxes = lib.track(&m.id_interne).map(|t| t.pit_boxes).unwrap_or_default();
    let layout_details = label
        .layouts
        .iter()
        .map(|l| {
            let key = (!l.id.is_empty()).then(|| l.id.clone());
            let layout = key.as_deref();
            LayoutDetail {
                pit_boxes: boxes.iter().find(|(k, _)| k.as_deref() == layout).map(|(_, n)| *n),
                length: layout_length(ctx, &m.id_interne, &l.id),
                location_known: ctx
                    .cfg
                    .ac_install_path
                    .as_deref()
                    .is_some_and(|ac| crate::sun::track_location(ac, &m.id_interne, layout).is_some()),
                id: l.id.clone(),
                name: short(&l.name),
            }
        })
        .collect();
    Ok(TrackDetail {
        summary: track_summary(&m),
        layout_details,
    })
}

// --- The championship's library: teams, rulesets, weekends, weather -----------------

#[derive(Debug, Clone, Serialize)]
pub struct TeamOut {
    pub id: String,
    pub name: String,
    pub color: String,
}

pub fn list_teams(ctx: &Context) -> Result<Vec<TeamOut>, ToolError> {
    Ok(overlay::list_teams(ctx.conn)
        .map_err(ToolError::internal)?
        .into_iter()
        .map(|t| TeamOut {
            id: t.id,
            name: short(&t.name),
            color: t.color,
        })
        .collect())
}

#[derive(Debug, Default, Deserialize)]
pub struct RulesetQuery {
    /// One shipped season, with its sources; the user's rulesets come too.
    #[serde(default)]
    pub season: Option<u16>,
}

/// Every ruleset with all it carries (MCP§9, lot 6). The sources of the shipped
/// seasons only come with the season asked: repeated on 78 seasons, they would
/// weigh more than the rulesets themselves.
pub fn list_rulesets(ctx: &Context, query: &RulesetQuery) -> Result<Vec<Ruleset>, ToolError> {
    let mut all = crate::championship::rulesets(ctx.conn).map_err(ToolError::internal)?;
    match query.season {
        Some(year) => all.retain(|r| !r.builtin || r.season == Some(year)),
        None => all.iter_mut().for_each(|r| r.sources.clear()),
    }
    Ok(all)
}

#[derive(Debug, Clone, Serialize)]
pub struct WeekendFormat {
    pub id: Template,
    /// The sessions with their default day and start time, applied when the
    /// season spreads its weekend (CHAMP§6.3).
    pub sessions: Vec<pitbox_championship::model::Session>,
}

pub fn list_weekend_formats() -> Vec<WeekendFormat> {
    Template::ALL
        .iter()
        .map(|t| WeekendFormat {
            id: *t,
            sessions: t.sessions(),
        })
        .collect()
}

#[derive(Debug, Clone, Serialize)]
pub struct SimpleWeather {
    /// What `WeatherChoice::Simple` takes.
    pub weather: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanOut {
    /// What `WeatherChoice::Plan` takes.
    pub id: String,
    pub name: String,
    /// `fixed`, `generated` or `pure`.
    pub kind: &'static str,
    pub intent: Option<WeatherIntent>,
    /// The assistant that proposed it, while it is still the connector's to
    /// rewrite (MCP§9).
    pub proposed_by: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WeatherList {
    pub simple: Vec<SimpleWeather>,
    pub plans: Vec<PlanOut>,
}

pub fn list_weather(ctx: &Context) -> WeatherList {
    let simple = crate::weather::options(ctx.cfg)
        .into_iter()
        .filter(|o| o.available)
        .filter_map(|o| {
            Some(SimpleWeather {
                weather: o.weather?,
                label: short(&o.label),
            })
        })
        .collect();
    let mut plans: Vec<PlanOut> = crate::weather::plans::list(ctx.config_dir)
        .into_iter()
        .map(|p| PlanOut {
            id: p.id.0,
            name: short(&p.name),
            kind: match (&p.origin, &p.content) {
                (PlanOrigin::Pure { .. }, _) => "pure",
                (_, PlanContent::Generated(_)) => "generated",
                _ => "fixed",
            },
            intent: match p.content {
                PlanContent::Generated(r) => Some(r.intent),
                PlanContent::Fixed(_) => None,
            },
            proposed_by: short_opt(p.proposed_by.as_deref()),
        })
        .collect();
    if let Some(ac) = ctx.cfg.ac_install_path.as_deref() {
        plans.extend(crate::weather::pure::list(ac).into_iter().map(|p| PlanOut {
            name: short(&p.file_stem),
            id: p.id,
            kind: "pure",
            intent: None,
            proposed_by: None,
        }));
    }
    WeatherList { simple, plans }
}

// --- Saved grids and sessions -----------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct GridOpponent {
    pub car_id: String,
    pub skin: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GridOut {
    pub name: String,
    pub ai_level_min: Option<u64>,
    pub ai_level_max: Option<u64>,
    pub opponents: Vec<GridOpponent>,
    /// The assistant that proposed it, while it is still the connector's
    /// to rewrite (MCP§9).
    pub proposed_by: Option<String>,
}

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(short).filter(|s| !s.is_empty())
}

/// The saved grids (`savedGrids.ts`'s `SavedGrid`), the newest first.
pub fn list_saved_grids(ctx: &Context) -> Vec<GridOut> {
    let Some(all) = ctx.saved_grids.as_object() else {
        return Vec::new();
    };
    let mut grids: Vec<(String, GridOut)> = all
        .values()
        .map(|g| {
            let opponents = g
                .get("opponents")
                .and_then(Value::as_array)
                .map(|list| {
                    list.iter()
                        .filter_map(|o| {
                            Some(GridOpponent {
                                car_id: o.get("car_id")?.as_str()?.to_string(),
                                skin: text(o, "car_skin"),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            let grid = GridOut {
                name: text(g, "name").unwrap_or_default(),
                ai_level_min: g.get("aiLevelMin").and_then(Value::as_u64),
                ai_level_max: g.get("aiLevelMax").and_then(Value::as_u64),
                opponents,
                proposed_by: super::grids::connector_may_edit(g)
                    .then(|| text(g, "proposedBy"))
                    .flatten(),
            };
            (text(g, "savedAt").unwrap_or_default(), grid)
        })
        .collect();
    grids.sort_by(|a, b| b.0.cmp(&a.0));
    grids.into_iter().map(|(_, g)| g).collect()
}

#[derive(Debug, Clone, Serialize)]
pub struct SessionOut {
    pub name: String,
    /// Where it is filed under Content Manager's Quick Drive presets: two
    /// presets can share a name.
    pub source: String,
    pub track_id: Option<String>,
    pub track_layout: Option<String>,
    pub car_id: Option<String>,
    pub session_type: Option<String>,
    pub opponents: usize,
    /// The assistant that proposed it, while it is still the connector's
    /// to rewrite (MCP§9).
    pub proposed_by: Option<String>,
}

pub fn list_saved_sessions(ctx: &Context) -> Vec<SessionOut> {
    ctx.saved_sessions
        .iter()
        .map(|e| {
            let setup = e.session.as_ref().and_then(|s| s.get("setup"));
            let field = |k: &str| setup.and_then(|s| text(s, k));
            SessionOut {
                name: short(&e.name),
                source: short(&e.source),
                track_id: field("track_id"),
                track_layout: field("track_layout"),
                car_id: field("car_id"),
                session_type: field("session_type"),
                opponents: setup
                    .and_then(|s| s.get("opponents"))
                    .and_then(Value::as_array)
                    .map_or(0, Vec::len),
                proposed_by: e
                    .session
                    .as_ref()
                    .filter(|s| super::sessions::connector_may_edit(s))
                    .and_then(|s| text(s, "proposedBy")),
            }
        })
        .collect()
}

// --- Championships ---------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct ChampionshipOut {
    pub id: String,
    pub name: String,
    pub state: ChampionshipState,
    pub rounds: usize,
    pub entries: usize,
    /// The client that proposed it, when the connector did (MCP§5).
    pub proposed_by: Option<String>,
}

pub fn list_championships(ctx: &Context) -> Result<Vec<ChampionshipOut>, ToolError> {
    let all = overlay::list_championships(ctx.conn).map_err(ToolError::internal)?;
    Ok(all
        .into_iter()
        .map(|c| ChampionshipOut {
            name: short(&c.name),
            id: c.id,
            state: c.state,
            rounds: c.rounds,
            entries: c.entries,
            proposed_by: c.proposed_by,
        })
        .collect())
}

#[derive(Debug, Clone, Serialize)]
pub struct ChampionshipDetail {
    pub championship: Championship,
    pub proposed_by: Option<String>,
    /// `update_championship_draft` would accept it (MCP§5).
    pub connector_may_edit: bool,
    /// The sources proposed with it (MCP§8).
    pub sources: Vec<overlay::ProposedSource>,
}

/// A season as the draft format writes it, minus what is not the
/// assistant's: the real weather read for a round (an archive, kept by Pit
/// Box), what an import kept, the music, and the player's name (MCP§6).
pub fn get_championship(ctx: &Context, id: &str) -> Result<ChampionshipDetail, ToolError> {
    let mut c = overlay::load_championship(ctx.conn, id)
        .map_err(ToolError::internal)?
        .ok_or_else(|| ToolError::about("ChampionshipNotFound", id))?;
    let may_edit = super::drafts::connector_may_edit(&c);
    let proposal = overlay::championship_proposal(ctx.conn, id).map_err(ToolError::internal)?;
    c.generator = None;
    c.source = None;
    c.settings.music = None;
    for r in &mut c.rounds {
        r.real_weather = None;
    }
    for e in c.entries.iter_mut().filter(|e| e.is_player) {
        e.driver_name.clear();
    }
    Ok(ChampionshipDetail {
        sources: overlay::championship_sources(ctx.conn, id).map_err(ToolError::internal)?,
        championship: c,
        proposed_by: proposal.map(|p| p.client),
        connector_may_edit: may_edit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;

    fn library() -> (crate::testutil::TempDir, rusqlite::Connection) {
        let base = crate::testutil::temp_dir("mcp-catalog");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        for (id, kind, brand, name, year) in [
            ("rss_gtm_lanzo_v8", "Car", "Lanzo", "Lanzo V8 GTM", 2022),
            ("ks_ferrari_488_gt3", "Car", "Ferrari", "Ferrari 488 GT3", 2018),
            ("ks_ferrari_312t", "Car", "Ferrari", "Ferrari 312T", 1975),
            ("ks_nordschleife", "Track", "", "Nürburgring", 0),
        ] {
            let brand = (!brand.is_empty()).then_some(brand);
            let year = (year > 0).then_some(year);
            overlay::upsert_mod(&conn, id, kind, brand, Some(name), "h", year, "2026-01-01").unwrap();
        }
        (base, conn)
    }

    fn with_ctx<T>(conn: &rusqlite::Connection, f: impl FnOnce(&Context) -> T) -> T {
        let cfg = AppConfig::default();
        let grids = serde_json::json!({});
        let ctx = Context {
            conn,
            cfg: &cfg,
            config_dir: std::path::Path::new("."),
            saved_grids: &grids,
            saved_sessions: &[],
            sessions_dir: std::path::Path::new("."),
            shown_language: "en",
        };
        f(&ctx)
    }

    /// MCP§4: the overview counts what is installed, the most frequent brand
    /// first, and folds cars into decades.
    #[test]
    fn the_overview_counts_the_facets() {
        let (_base, conn) = library();
        let o = with_ctx(&conn, |ctx| library_overview(ctx).unwrap());
        assert_eq!((o.cars, o.tracks), (3, 1), "three cars, one track");
        assert_eq!(
            o.brands[0],
            Count {
                value: "Ferrari".into(),
                count: 2
            },
            "most frequent first"
        );
        let decades: Vec<&str> = o.car_decades.iter().map(|c| c.value.as_str()).collect();
        assert!(decades.contains(&"1970s") && decades.contains(&"2010s"), "{decades:?}");
    }

    /// SPEC-classes.md section 6: a car is read by its class - its id and its
    /// English name - and filtered by either; `category`, the name the filter
    /// had, still answers.
    #[test]
    fn a_car_is_read_and_searched_by_its_class() {
        let (_base, conn) = library();
        conn.execute(
            "UPDATE mods SET class_id = 'gt3' WHERE id_interne = 'ks_ferrari_488_gt3'",
            [],
        )
        .unwrap();
        with_ctx(&conn, |ctx| {
            for wanted in ["gt3", "GT3"] {
                let q = CarQuery {
                    class: Some(wanted.into()),
                    ..Default::default()
                };
                let p = search_cars(ctx, &q).unwrap();
                assert_eq!(p.total, 1, "found by {wanted}");
                assert_eq!(p.items[0].class_id.as_deref(), Some("gt3"), "the id");
                assert_eq!(p.items[0].class_label.as_deref(), Some("GT3"), "the English name");
            }
            let q: CarQuery = serde_json::from_value(serde_json::json!({ "category": "gt3" })).unwrap();
            assert_eq!(q.class.as_deref(), Some("gt3"), "the old name of the filter is read");
            let o = library_overview(ctx).unwrap();
            assert!(
                o.car_classes.iter().any(|c| c.value == "GT3" && c.count == 1),
                "{:?}",
                o.car_classes
            );
        });
    }

    /// MCP§4: filters fold case and accents, combine, and the page says how
    /// many matched in all.
    #[test]
    fn a_car_search_combines_its_filters() {
        let (_base, conn) = library();
        with_ctx(&conn, |ctx| {
            let q = CarQuery {
                brand: Some("FERRARI".into()),
                year_min: Some(2000),
                ..Default::default()
            };
            let p = search_cars(ctx, &q).unwrap();
            assert_eq!(p.total, 1, "one modern Ferrari");
            assert_eq!(p.items[0].id, "ks_ferrari_488_gt3", "the one Ferrari after 2000");
            let q = CarQuery {
                text: Some("lanzo".into()),
                ..Default::default()
            };
            assert_eq!(
                search_cars(ctx, &q).unwrap().items[0].id,
                "rss_gtm_lanzo_v8",
                "text on the name"
            );
            let q = CarQuery {
                power_min: Some(100.0),
                ..Default::default()
            };
            assert_eq!(
                search_cars(ctx, &q).unwrap().total,
                0,
                "an unknown power never matches a bound"
            );
        });
    }

    /// MCP§4: a track is found with its accents folded, and an unknown id is
    /// refused with a code the assistant can act on.
    #[test]
    fn tracks_are_found_and_unknown_ids_refused() {
        let (_base, conn) = library();
        with_ctx(&conn, |ctx| {
            let q = TrackQuery {
                text: Some("nurburgring".into()),
                ..Default::default()
            };
            assert_eq!(
                search_tracks(ctx, &q).unwrap().items[0].id,
                "ks_nordschleife",
                "accents folded"
            );
            let err = get_car(ctx, "nope").unwrap_err();
            assert_eq!(err, ToolError::about("CarMissing", "nope"), "refused by code and id");
        });
    }

    /// MCP§6: a saved grid gives its cars and liveries, never the names the
    /// user typed for its drivers; the newest comes first.
    #[test]
    fn saved_grids_carry_cars_not_typed_names() {
        let (_base, conn) = library();
        let grids = serde_json::json!({
            "Old": {"name": "Old", "savedAt": "2026-01-01", "opponents": [], "aiLevelMin": 80, "aiLevelMax": 90},
            "GT3": {"name": "GT3", "savedAt": "2026-05-01", "aiLevelMin": 90, "aiLevelMax": 100,
                    "opponents": [{"car_id": "ks_ferrari_488_gt3", "car_skin": "red", "driver_name": "My friend"}]}
        });
        let cfg = AppConfig::default();
        let ctx = Context {
            conn: &conn,
            cfg: &cfg,
            config_dir: std::path::Path::new("."),
            saved_grids: &grids,
            saved_sessions: &[],
            sessions_dir: std::path::Path::new("."),
            shown_language: "en",
        };
        let list = list_saved_grids(&ctx);
        assert_eq!(list[0].name, "GT3", "newest first");
        assert_eq!(list[0].opponents[0].car_id, "ks_ferrari_488_gt3", "its car is listed");
        let out = serde_json::to_string(&list).unwrap();
        assert!(!out.contains("My friend"), "a typed driver name stays home: {out}");
    }
}
