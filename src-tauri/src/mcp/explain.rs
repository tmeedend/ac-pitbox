//! Why a mod is filed where it is, and what each rule does (MCP§9, lot 5.1).
//!
//! `explain_classification` replays the cascade of a mod (REGLES§3: raw file,
//! then the rules, then the user) over the files as they are now, and says
//! for each value where it came from. `list_rules` is the Rules screen's
//! counters in a form a model reads (REGLES§8.3).
//!
//! Everything sent is built field by field and cut (MCP§7). A rule's text is
//! the user's or Pit Box's, never an author's, but a mod's raw values are a
//! stranger's: they leave through `short`.

use std::collections::{BTreeMap, BTreeSet};

use pitbox_catalog::rules::Origin;
use pitbox_catalog::rules::Rule;
use serde::{Deserialize, Serialize};

use super::classification::{families_of_car, forced_categories, load, same, Loaded};
use super::closest::closest_mods;
use super::{short, short_opt, Context, Page, PageRequest, ToolError};
use crate::overlay;
use crate::rule_overlay::RowView;

// --- explain_classification ---------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Trace {
    pub field: &'static str,
    pub value: Option<String>,
    /// `raw` (the mod's file), `alias` (a spelling of the tables), `normalized`
    /// (case or spaces), `rule`, `manual` (a decision of the user's on this
    /// mod), `other` (set by something this trace does not follow: a country
    /// typed by hand, the game's table), or `stored` when the file could not
    /// be read.
    pub source: &'static str,
    /// The value in words, when it is an id: a class of the catalogue.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// What the file says, when that is not the value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw: Option<String>,
    /// What the rules alone would have given, when a decision hides it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules_gave: Option<String>,
    /// The rules that acted, by id.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TagTrace {
    pub tag: String,
    /// `raw`, `rule` or `manual`.
    pub source: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct RuleRef {
    pub id: String,
    pub section: &'static str,
    /// `catalog` when Pit Box ships the rule, `user` otherwise.
    pub origin: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct Explanation {
    pub id: String,
    pub kind: String,
    /// `false`: the mod's files could not be read (base content, a library
    /// that moved). Only the stored values are then given.
    pub raw_available: bool,
    pub values: Vec<Trace>,
    pub tags: Vec<TagTrace>,
    /// A car's families (empty for a track).
    pub families: Vec<String>,
    pub rules_fired: Vec<RuleRef>,
}

/// Rule id → its section, over the rules in force.
fn sections(loaded: &Loaded) -> BTreeMap<String, &'static str> {
    let mut out = BTreeMap::new();
    let mut put = |section: &'static str, ids: Vec<Option<&str>>| {
        for id in ids.into_iter().flatten() {
            out.insert(id.to_string(), section);
        }
    };
    let (c, s) = (&loaded.rules.car, &loaded.rules.car.extraction_specs);
    put("brand_fix", c.brand_fix.iter().map(|r| r.id()).collect());
    put("name_to_tag", c.name_to_tag.iter().map(|r| r.id()).collect());
    put("class_fix", c.class_fix.iter().map(|r| r.id()).collect());
    put("year_to_tag", c.year_to_tag.iter().map(|r| r.id()).collect());
    put("car_tag_merge", c.tag_merge.iter().map(|r| r.id()).collect());
    put("drivetrain", s.drivetrain.iter().map(|r| r.id()).collect());
    put("aspiration", s.aspiration.iter().map(|r| r.id()).collect());
    put("engine_config", s.engine_config.iter().map(|r| r.id()).collect());
    put("engine_pos", s.engine_pos.iter().map(|r| r.id()).collect());
    put("gearbox", s.gearbox.iter().map(|r| r.id()).collect());
    put(
        "track_tag_merge",
        loaded.rules.track.tag_merge.iter().map(|r| r.id()).collect(),
    );
    out
}

/// The ids of the rules Pit Box ships, every section together.
fn shipped_ids(loaded: &Loaded) -> BTreeSet<String> {
    let (c, s) = (&loaded.catalog.car, &loaded.catalog.car.extraction_specs);
    let ids = c
        .brand_fix
        .iter()
        .filter_map(|r| r.id())
        .chain(c.name_to_tag.iter().filter_map(|r| r.id()))
        .chain(c.class_fix.iter().filter_map(|r| r.id()))
        .chain(c.year_to_tag.iter().filter_map(|r| r.id()))
        .chain(c.tag_merge.iter().filter_map(|r| r.id()))
        .chain(s.drivetrain.iter().filter_map(|r| r.id()))
        .chain(s.aspiration.iter().filter_map(|r| r.id()))
        .chain(s.engine_config.iter().filter_map(|r| r.id()))
        .chain(s.engine_pos.iter().filter_map(|r| r.id()))
        .chain(s.gearbox.iter().filter_map(|r| r.id()))
        .chain(loaded.catalog.track.tag_merge.iter().filter_map(|r| r.id()));
    ids.map(str::to_string).collect()
}

fn trace(field: &'static str, value: Option<&str>, source: &'static str) -> Trace {
    Trace {
        field,
        value: short_opt(value),
        source,
        label: None,
        raw: None,
        rules_gave: None,
        rules: Vec::new(),
    }
}

/// How a value the file declares became the one stored: untouched, another
/// spelling of the same thing, or something a table rewrote.
fn from_raw(raw: Option<&str>, stored: Option<&str>, aliased: bool) -> (&'static str, Option<String>) {
    match (raw.map(str::trim).filter(|r| !r.is_empty()), stored) {
        (Some(r), Some(s)) if r == s => ("raw", None),
        (Some(r), Some(s)) if same(r, s) => ("normalized", short_opt(Some(r))),
        (Some(r), Some(_)) if aliased => ("alias", short_opt(Some(r))),
        (Some(r), _) => ("other", short_opt(Some(r))),
        (None, _) => ("other", None),
    }
}

fn fired_in(fired: &[String], sections: &BTreeMap<String, &'static str>, wanted: &[&str]) -> Vec<String> {
    fired
        .iter()
        .filter(|id| sections.get(*id).is_some_and(|s| wanted.contains(s)))
        .cloned()
        .collect()
}

pub fn explain_classification(ctx: &Context, id: &str) -> Result<Explanation, ToolError> {
    let loaded = load(ctx);
    let m = overlay::get_mod(ctx.conn, id)
        .map_err(ToolError::internal)?
        .ok_or_else(|| {
            ToolError::about("UnknownId", short(id)).closest(closest_mods(ctx.conn, &["Car", "Track"], id))
        })?;
    let is_car = m.kind == "Car";
    let forced = forced_categories(ctx)?;
    let forced = forced.get(&m.id_interne).map(String::as_str);
    let user_filed = m.category_source == "manual";
    let decision = overlay::get_category_decision(ctx.conn, &m.id_interne).map_err(ToolError::internal)?;
    let read = crate::harmonize::read_and_compute(ctx.conn, ctx.cfg, &loaded.rules, &m);
    let secs = sections(&loaded);

    let (mut values, rules_fired) = match &read {
        None => (stored_traces(&m), Vec::new()),
        Some((ui, h)) => {
            let seen = Seen {
                m: &m,
                ui,
                h,
                secs: &secs,
                loaded: &loaded,
            };
            let values = vec![
                seen.brand(),
                seen.car_type(),
                seen.class(user_filed),
                seen.country(),
                seen.year(),
            ];
            (values, rule_refs(h, &secs, &shipped_ids(&loaded)))
        }
    };
    if !is_car {
        values.extend(track_category_traces(&m, decision.as_ref()));
    }
    let families = if is_car {
        families_of_car(&loaded.rules, &m, forced)
    } else {
        Vec::new()
    };
    Ok(Explanation {
        id: m.id_interne.clone(),
        kind: m.kind.clone(),
        raw_available: read.is_some(),
        values,
        tags: tag_traces(&m),
        families,
        rules_fired,
    })
}

/// Without the mod's `ui_*.json` to read, only what is stored can be told.
fn stored_traces(m: &overlay::ModRow) -> Vec<Trace> {
    vec![
        trace("brand", m.brand.as_deref(), "stored"),
        trace("type", m.car_class.as_deref(), "stored"),
        class_trace(m, "stored"),
        trace("country", m.country.as_deref(), "stored"),
    ]
}

/// The trace of a car's class: its id, and its English name beside it.
fn class_trace(m: &overlay::ModRow, source: &'static str) -> Trace {
    let mut t = trace("class", m.class_id.as_deref(), source);
    t.label = m.class_id.as_deref().map(crate::car_classes::english_label);
    t
}

fn rule_refs(
    h: &crate::rules::Harmonized,
    secs: &BTreeMap<String, &'static str>,
    shipped: &BTreeSet<String>,
) -> Vec<RuleRef> {
    h.fired
        .iter()
        .map(|id| RuleRef {
            id: short(id),
            section: secs.get(id).copied().unwrap_or("track_category"),
            origin: if shipped.contains(id) || id.starts_with("track-category:") {
                "catalog"
            } else {
                "user"
            },
        })
        .collect()
}

/// What a mod's file said and what the rules made of it: one value each.
struct Seen<'a> {
    m: &'a overlay::ModRow,
    ui: &'a crate::uijson::UiInfo,
    h: &'a crate::rules::Harmonized,
    secs: &'a BTreeMap<String, &'static str>,
    loaded: &'a Loaded,
}

impl Seen<'_> {
    fn brand(&self) -> Trace {
        let (m, ui, h) = (self.m, self.ui, self.h);
        let mut brand = trace("brand", m.brand.as_deref(), "rule");
        brand.rules = fired_in(&h.fired, self.secs, &["brand_fix"]);
        if brand.rules.is_empty() || h.brand.is_none() {
            let aliased = ui
                .brand
                .as_deref()
                .is_some_and(|b| self.loaded.rules.brand_aliases.contains_key(&b.trim().to_lowercase()));
            (brand.source, brand.raw) = from_raw(ui.brand.as_deref(), m.brand.as_deref(), aliased);
            brand.rules.clear();
        }
        brand
    }

    /// Road car or race car: what `ui_car.json` calls `class`.
    fn car_type(&self) -> Trace {
        let (m, ui, h) = (self.m, self.ui, self.h);
        let mut class = trace("type", m.car_class.as_deref(), "rule");
        class.rules = fired_in(&h.fired, self.secs, &["class_fix"]);
        if class.rules.is_empty() || h.car_class.is_none() {
            (class.source, class.raw) = from_raw(ui.class.as_deref(), m.car_class.as_deref(), false);
            class.rules.clear();
        }
        class
    }

    /// The class of the catalogue (SPEC-classes.md); `user_filed` when the user
    /// chose it for this car.
    fn class(&self, user_filed: bool) -> Trace {
        let m = self.m;
        let mut category = class_trace(m, if m.class_id.is_some() { "rule" } else { "other" });
        category.rules = fired_in(
            &self.h.fired,
            self.secs,
            &[
                "car_tag_merge",
                "name_to_tag",
                "class_fix",
                "year_to_tag",
                "track_tag_merge",
            ],
        );
        if user_filed {
            category.source = "manual";
            category.rules_gave = short_opt(m.class_auto.as_deref());
        }
        category
    }

    fn country(&self) -> Trace {
        let (m, ui, h) = (self.m, self.ui, self.h);
        let mut country = trace("country", m.country.as_deref(), "other");
        let aliased = ui.country.as_deref().is_some_and(|c| {
            self.loaded
                .rules
                .country_aliases
                .map
                .contains_key(&crate::rules::fold(c))
        });
        (country.source, country.raw) = from_raw(ui.country.as_deref(), m.country.as_deref(), aliased);
        if ui.country.as_deref().is_none_or(|c| c.trim().is_empty()) && h.country.is_some() {
            country.source = "rule";
        }
        country
    }

    fn year(&self) -> Trace {
        let (m, ui) = (self.m, self.ui);
        let year = trace("year", m.year.map(|y| y.to_string()).as_deref(), "raw");
        Trace {
            source: if ui.year == m.year { "raw" } else { "other" },
            raw: (ui.year != m.year).then(|| ui.year.map(|y| y.to_string()).unwrap_or_default()),
            ..year
        }
    }
}

/// A track's categories: the user's additions and removals, then the result.
fn track_category_traces(m: &overlay::ModRow, decision: Option<&overlay::CategoryDecision>) -> Vec<Trace> {
    let mut out = Vec::new();
    for (field, list) in decision
        .iter()
        .flat_map(|d| [("categories_added", &d.added), ("categories_removed", &d.removed)])
    {
        if !list.is_empty() {
            let joined = list.join(" ");
            out.push(trace(field, Some(&joined), "manual"));
        }
    }
    out.push(trace("categories", Some(&m.categories.join(" ")), "rule"));
    out
}

/// Every tag once, from the strongest source: the user's, the mod's, a rule's.
fn tag_traces(m: &overlay::ModRow) -> Vec<TagTrace> {
    let mut tags = Vec::new();
    let mut seen = BTreeSet::new();
    let origins: [(&Vec<String>, &'static str); 3] = [
        (&m.tags_manual, "manual"),
        (&m.tags_from_mod, "raw"),
        (&m.tags_from_rule, "rule"),
    ];
    for (list, source) in origins {
        for t in list {
            if seen.insert(crate::rules::fold(t)) {
                tags.push(TagTrace { tag: short(t), source });
            }
        }
    }
    tags
}

// --- list_rules --------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct RuleLine {
    pub id: Option<String>,
    pub section: &'static str,
    /// `catalog`, `fork` (a shipped rule the user edited) or `own`.
    pub origin: &'static str,
    pub on: bool,
    /// What the rule recognises.
    pub matches: String,
    /// What it produces.
    pub produces: String,
    /// The mods it acts on, and among them those where a decision of the
    /// user's hides its result (REGLES§8.3).
    pub mods: usize,
    pub masked: usize,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct RulesQuery {
    pub section: Option<String>,
    #[serde(flatten)]
    pub page: PageRequest,
}

fn origin_name(o: Origin) -> &'static str {
    match o {
        Origin::Catalog => "catalog",
        Origin::Fork => "fork",
        Origin::Own => "own",
    }
}

fn lines<T: Rule>(section: &'static str, rows: &[RowView<T>], text: impl Fn(&T) -> (String, String)) -> Vec<RuleLine> {
    rows.iter()
        .map(|r| {
            let (matches, produces) = text(&r.row.rule);
            RuleLine {
                id: r.row.rule.id().map(short),
                section,
                origin: origin_name(r.row.origin),
                on: !r.row.disabled,
                matches: short(&matches),
                produces: short(&produces),
                mods: r.effect,
                masked: r.masked,
            }
        })
        .collect()
}

pub const SECTIONS: [&str; 12] = [
    "brand_fix",
    "name_to_tag",
    "class_fix",
    "year_to_tag",
    "car_tag_merge",
    "drivetrain",
    "aspiration",
    "engine_config",
    "engine_pos",
    "gearbox",
    "track_tag_merge",
    "track_categories",
];

pub fn list_rules(ctx: &Context, q: &RulesQuery) -> Result<Page<RuleLine>, ToolError> {
    if let Some(s) = &q.section {
        if !SECTIONS.contains(&s.as_str()) {
            return Err(ToolError::about("InvalidArguments", format!("section: {}", short(s))));
        }
    }
    let loaded = load(ctx);
    let effects = crate::harmonize::effects(ctx.conn, ctx.cfg, &loaded.rules).map_err(ToolError::internal)?;
    let v = crate::rule_overlay::view(&loaded.lists, &loaded.catalog, &effects, String::new());
    let join = |l: &[String]| l.join(" ");
    let set = |r: &pitbox_catalog::rules::SetRule| (join(&r.from), r.set.clone());
    let mut all = Vec::new();
    all.extend(lines("brand_fix", &v.brand_fix, |r| {
        (r.name_contains.clone(), r.set_brand.clone())
    }));
    all.extend(lines("name_to_tag", &v.name_to_tag, |r| {
        (r.name_contains.clone(), join(&r.add))
    }));
    all.extend(lines("class_fix", &v.class_fix, |r| {
        (
            join(&r.from),
            format!("{} {}", r.set_class.clone().unwrap_or_default(), join(&r.add))
                .trim()
                .to_string(),
        )
    }));
    all.extend(lines("year_to_tag", &v.year_to_tag, |r| {
        (
            match (r.since, r.before) {
                (Some(from), Some(to)) => format!("{from}-{to}"),
                (Some(from), None) => format!(">= {from}"),
                (None, Some(to)) => format!("< {to}"),
                (None, None) => join(&r.unknown_tagged),
            },
            join(&r.add),
        )
    }));
    all.extend(lines("car_tag_merge", &v.car_tag_merge, |r| {
        (join(&r.from), join(&r.to))
    }));
    all.extend(lines("drivetrain", &v.drivetrain, set));
    all.extend(lines("aspiration", &v.aspiration, set));
    all.extend(lines("engine_config", &v.engine_config, set));
    all.extend(lines("engine_pos", &v.engine_pos, set));
    all.extend(lines("gearbox", &v.gearbox, set));
    all.extend(lines("track_tag_merge", &v.track_tag_merge, |r| {
        (join(&r.from), join(&r.to))
    }));
    all.extend(v.track_categories.iter().map(|c| RuleLine {
        id: None,
        section: "track_categories",
        origin: if c.shipped { "catalog" } else { "own" },
        on: c.on,
        matches: short(&c.name),
        produces: short(&c.name),
        mods: c.effect,
        masked: c.masked,
    }));
    if let Some(s) = &q.section {
        all.retain(|l| l.section == s);
    }
    Ok(q.page.cut(all))
}

#[cfg(test)]
mod tests;
