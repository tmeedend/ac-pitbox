//! A new catalogue of rules, and what it did (REGLES§6).
//!
//! The catalogue is embedded in the application, so it changes with an
//! update. At startup the embedded catalogue is compared to the one seen last
//! time (`catalog-state.json`): when it differs, the new one is **applied
//! automatically**, the library is re-classified, and a report says what
//! changed — rules added, corrected, retired, and how many mods it
//! reclassified. Never an assistant asking beforehand (REGLES§6.2): the user
//! is told after, with the real effect in front of him, and undoing costs one
//! click.
//!
//! **Undoing** ("go back to the previous catalogue", REGLES§6.4) pins the
//! previous catalogue, kept whole in the state file, until the next update.
//! One previous version only: a full history would be storage for a case that
//! does not happen. The user's overlays are never touched either way.
//!
//! **Why re-classify here at all.** The classification is computed at import
//! and STORED; before this module, only a change of `ENGINE_VERSION` triggered
//! a re-classification at startup — so an improved catalogue reached new
//! imports and never the mods already in the library.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::RwLock;

use serde::{Deserialize, Serialize};

use crate::rules::{Rules, YearToTag};

/// A catalogue as the application embeds it: its JSON texts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CatalogTexts {
    pub rules: String,
    pub taxonomy: String,
    /// The class catalogue (SPEC-classes.md), watched so that a correction of
    /// a class reaches the libraries already classed. Empty in a state file
    /// written before it was watched: the first start after reads that as an
    /// update, and reclasses once.
    ///
    /// shortcut: watched, not pinned - going back to the previous catalogue
    /// keeps this build's classes (`car_classes::catalog` reads the embedded
    /// one) and the report shows no class line; thread it through
    /// `car_classes` if a class change ever has to be undone.
    #[serde(default)]
    pub classes: String,
}

impl CatalogTexts {
    /// FNV-1a 64 over the texts, line endings ignored (a checkout with
    /// `autocrlf` must not look like a new catalogue).
    pub fn fingerprint(&self) -> String {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let texts = [&self.rules, &self.taxonomy, &self.classes];
        for b in texts.iter().flat_map(|t| t.bytes().chain([0u8])) {
            if b == b'\r' {
                continue;
            }
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        format!("{h:016x}")
    }
}

/// The catalogue embedded in this build.
pub fn embedded() -> CatalogTexts {
    CatalogTexts {
        rules: crate::rules::DEFAULT_RULES.to_string(),
        taxonomy: crate::taxonomy::CATALOG.to_string(),
        classes: crate::car_classes::CATALOG.to_string(),
    }
}

/// The previous catalogue, when the user went back to it. Process-wide because
/// every reader of the catalogue (`rules::default_rules`, `taxonomy::catalog`)
/// must see the same one, and threading it through would reach every caller.
static PINNED: RwLock<Option<CatalogTexts>> = RwLock::new(None);

/// The catalogue in force: the pinned previous one, or the embedded one.
pub fn active() -> CatalogTexts {
    match PINNED.read() {
        Ok(p) => p.clone().unwrap_or_else(embedded),
        Err(_) => embedded(),
    }
}

fn pin(texts: Option<CatalogTexts>) {
    match PINNED.write() {
        Ok(mut p) => *p = texts,
        Err(e) => log::warn!("catalogue pin not set: {e}"),
    }
}

// --- What changed ---------------------------------------------------------------

/// One line of the report: which list, which entry, what it says now.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Change {
    /// The list: `brand_fix`, `tag_merge`, `family`, `country_alias`…
    pub list: String,
    /// The entry's id, or its natural key for the taxonomy tables.
    pub key: String,
    /// What it does, in the rules' own words (tags, names) - data, not prose.
    pub label: String,
    /// The reclassified mods this rule acted on, before or after the update
    /// (REGLES§6.3: "classified 4 mods" - the measured effect, which is what
    /// lets one judge). `None` for the taxonomy tables, which the engine does
    /// not trace: a family is an index read by the library, not a rule that
    /// fires.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mods: Option<usize>,
    /// For a family: the tags it gained (`+ gt3`) and lost (`− suv`), the detail
    /// folded under its line. Empty elsewhere, and absent from an older report.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

impl Change {
    /// The id the engine records when this entry acts (`Harmonized::fired`),
    /// `None` for what it does not trace.
    fn fired_key(&self) -> Option<String> {
        match self.list.as_str() {
            "family" | "country_alias" | "country_tag" | "brand_alias" | "not_brand" => None,
            "track_category" => Some(crate::rule_overlay::category_key(&self.key)),
            _ => Some(self.key.clone()),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Changes {
    pub added: Vec<Change>,
    pub corrected: Vec<Change>,
    pub retired: Vec<Change>,
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.corrected.is_empty() && self.retired.is_empty()
    }
}

fn list_changes<T: pitbox_catalog::rules::Rule>(
    list: &str,
    old: &[T],
    new: &[T],
    label: impl Fn(&T) -> String,
    out: &mut Changes,
) {
    use pitbox_catalog::rules::content;
    let key = |r: &T| r.id().unwrap_or("").to_string();
    let change = |r: &T| Change {
        list: list.into(),
        key: key(r),
        label: label(r),
        mods: None,
        tags: Vec::new(),
    };
    for n in new {
        match old.iter().find(|o| o.id().is_some() && o.id() == n.id()) {
            None => out.added.push(change(n)),
            Some(o) if content(o) != content(n) => out.corrected.push(change(n)),
            _ => {}
        }
    }
    for o in old.iter().filter(|o| !new.iter().any(|n| n.id() == o.id())) {
        out.retired.push(change(o));
    }
}

fn map_changes(list: &str, old: &BTreeMap<String, String>, new: &BTreeMap<String, String>, out: &mut Changes) {
    for (k, v) in new {
        let c = Change {
            list: list.into(),
            key: k.clone(),
            label: format!("{k} → {v}"),
            mods: None,
            tags: Vec::new(),
        };
        match old.get(k) {
            None => out.added.push(c),
            Some(o) if o != v => out.corrected.push(c),
            _ => {}
        }
    }
    for (k, v) in old.iter().filter(|(k, _)| !new.contains_key(*k)) {
        out.retired.push(Change {
            list: list.into(),
            key: k.clone(),
            label: format!("{k} → {v}"),
            mods: None,
            tags: Vec::new(),
        });
    }
}

/// What the families of two catalogues differ by - one line per FAMILY, added,
/// retired or modified, with the tags it gained and lost folded under it
/// (TAXO§3.2). Its effect in cars is measured afterwards (`measure`).
fn family_changes(o: &crate::rules::CarRules, n: &crate::rules::CarRules, out: &mut Changes) {
    use pitbox_catalog::taxonomy::family_tag;
    let tags_of = |f: &pitbox_catalog::taxonomy::CategoryFamily| -> BTreeSet<String> {
        f.tags.iter().map(|t| family_tag(t)).collect()
    };
    let line = |id: &str, name: &Option<String>, tags: Vec<String>| Change {
        list: "family".into(),
        key: id.to_string(),
        label: name.clone().unwrap_or_else(|| capitalised(id)),
        mods: None,
        tags,
    };
    let signed =
        |sign: &str, tags: &BTreeSet<String>| -> Vec<String> { tags.iter().map(|t| format!("{sign} {t}")).collect() };
    for f in &n.category_families {
        match o.category_families.iter().find(|x| x.id == f.id) {
            None => out.added.push(line(&f.id, &f.name, signed("+", &tags_of(f)))),
            Some(was) => {
                let (before, after) = (tags_of(was), tags_of(f));
                let mut moved = signed("+", &after.difference(&before).cloned().collect());
                moved.extend(signed("−", &before.difference(&after).cloned().collect()));
                if !moved.is_empty() {
                    out.corrected.push(line(&f.id, &f.name, moved));
                }
            }
        }
    }
    for f in o
        .category_families
        .iter()
        .filter(|f| !n.category_families.iter().any(|x| x.id == f.id))
    {
        out.retired.push(line(&f.id, &f.name, signed("−", &tags_of(f))));
    }
}

/// A shipped family has no name of its own (the interface translates its id):
/// the report shows the id, capitalised, where the interface has no translation.
fn capitalised(id: &str) -> String {
    let mut c = id.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// What a year rule reads, in the rules' own words: the year it waits for (or
/// its absence and the tags) and the tags it gives.
fn year_label(r: &YearToTag) -> String {
    let add = r.add.join(", ");
    match (r.since, r.before) {
        (Some(from), Some(to)) => format!("{from}–{to} → {add}"),
        (Some(from), None) => format!("≥ {from} → {add}"),
        (None, Some(to)) => format!("< {to} → {add}"),
        (None, None) => format!("{} (no year) → {add}", r.unknown_tagged.join(", ")),
    }
}

/// Everything that differs between two catalogues, entry by entry - by id for
/// the list rules, by natural key for the taxonomy tables (a family is ONE line,
/// its moved tags detailed under it: `gt: + lmgt3`).
pub fn changes(old: &Rules, new: &Rules) -> Changes {
    let mut out = Changes::default();
    let (o, n) = (&old.car, &new.car);
    let join = |v: &[String]| v.join(", ");
    list_changes(
        "brand_fix",
        &o.brand_fix,
        &n.brand_fix,
        |r| format!("{} → {}", r.name_contains, r.set_brand),
        &mut out,
    );
    list_changes(
        "name_to_tag",
        &o.name_to_tag,
        &n.name_to_tag,
        |r| format!("{} → {}", r.name_contains, join(&r.add)),
        &mut out,
    );
    list_changes(
        "class_fix",
        &o.class_fix,
        &n.class_fix,
        |r| format!("{} → {}", join(&r.from), r.set_class.clone().unwrap_or_default()),
        &mut out,
    );
    list_changes("year_to_tag", &o.year_to_tag, &n.year_to_tag, year_label, &mut out);
    list_changes(
        "tag_merge",
        &o.tag_merge,
        &n.tag_merge,
        |r| format!("{} → {}", join(&r.from), join(&r.to)),
        &mut out,
    );
    let (os, ns) = (&o.extraction_specs, &n.extraction_specs);
    for (list, a, b) in [
        ("drivetrain", &os.drivetrain, &ns.drivetrain),
        ("aspiration", &os.aspiration, &ns.aspiration),
        ("engine_config", &os.engine_config, &ns.engine_config),
        ("engine_pos", &os.engine_pos, &ns.engine_pos),
        ("gearbox", &os.gearbox, &ns.gearbox),
    ] {
        list_changes(list, a, b, |r| format!("{} → {}", join(&r.from), r.set), &mut out);
    }
    list_changes(
        "track_tag_merge",
        &old.track.tag_merge,
        &new.track.tag_merge,
        |r| format!("{} → {}", join(&r.from), join(&r.to)),
        &mut out,
    );
    let (oa, na) = (&old.track.category_allowlist, &new.track.category_allowlist);
    for c in na.iter().filter(|c| !oa.contains(c)) {
        out.added.push(Change {
            list: "track_category".into(),
            key: c.clone(),
            label: c.clone(),
            mods: None,
            tags: Vec::new(),
        });
    }
    for c in oa.iter().filter(|c| !na.contains(c)) {
        out.retired.push(Change {
            list: "track_category".into(),
            key: c.clone(),
            label: c.clone(),
            mods: None,
            tags: Vec::new(),
        });
    }
    family_changes(o, n, &mut out);
    map_changes(
        "country_alias",
        &old.country_aliases.map,
        &new.country_aliases.map,
        &mut out,
    );
    map_changes(
        "country_tag",
        &o.extraction_country.map,
        &n.extraction_country.map,
        &mut out,
    );
    map_changes("brand_alias", &old.brand_aliases, &new.brand_aliases, &mut out);
    map_changes(
        "online_track_category",
        &old.online_track_categories,
        &new.online_track_categories,
        &mut out,
    );
    map_changes("server_keyword", &old.online_keywords, &new.online_keywords, &mut out);
    let set = |k: &String| Change {
        list: "not_brand".into(),
        key: k.clone(),
        label: k.clone(),
        mods: None,
        tags: Vec::new(),
    };
    out.added.extend(new.not_brands.difference(&old.not_brands).map(set));
    out.retired.extend(old.not_brands.difference(&new.not_brands).map(set));
    out
}

// --- The state file ---------------------------------------------------------------

/// The report of the last catalogue update, until the user closes it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// Application versions: the catalogue is embedded, so that is its name.
    pub from_version: String,
    pub to_version: String,
    pub changes: Changes,
    /// Mods whose classification the update changed (REGLES§6.3: the measured
    /// effect, not the rule alone).
    pub reclassified: Vec<String>,
    /// The ids of the families the update retired that the user's music still
    /// names (MUSIQUE§): the attribution stays in `music.json`, but no car is
    /// in that family any more, so it plays for nothing. Said here rather than
    /// left silent, and never moved to another family: the meaning is not the
    /// same.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub music_without_effect: Vec<String>,
}

/// The music attributions an update left without a family to match: the
/// families `old` had and `new` has not, that `music.json` of `dir` names.
pub fn music_without_effect(dir: &Path, old: &Rules, new: &Rules) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(dir.join("music.json")) else {
        return Vec::new();
    };
    let music: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            log::warn!("catalogue update: music.json unreadable, attributions not checked: {e}");
            return Vec::new();
        }
    };
    let Some(named) = music.pointer("/assignments/family").and_then(|m| m.as_object()) else {
        return Vec::new();
    };
    let has = |r: &Rules, id: &str| r.car.category_families.iter().any(|f| f.id == id);
    named
        .keys()
        .filter(|id| has(old, id) && !has(new, id))
        .cloned()
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Seen {
    pub app_version: String,
    pub texts: CatalogTexts,
}

/// `catalog-state.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct CatalogState {
    /// The embedded catalogue last seen at startup.
    #[serde(default)]
    pub current: Option<Seen>,
    /// The one before it - what "go back" restores.
    #[serde(default)]
    pub previous: Option<Seen>,
    /// The user went back to `previous`.
    #[serde(default)]
    pub reverted: bool,
    #[serde(default)]
    pub report: Option<Report>,
    /// The report was closed. Kept rather than deleted: "go back" stays
    /// available after the banner is gone (REGLES§6.4: until the next update).
    #[serde(default)]
    pub report_dismissed: bool,
}

pub fn load_state(dir: &Path) -> CatalogState {
    let path = dir.join("catalog-state.json");
    match std::fs::read_to_string(&path) {
        Ok(s) => serde_json::from_str(&s).unwrap_or_else(|e| {
            log::warn!("{} unreadable, catalogue history ignored: {e}", path.display());
            CatalogState::default()
        }),
        Err(_) => CatalogState::default(),
    }
}

pub fn save_state(dir: &Path, s: &CatalogState) -> Result<(), String> {
    let json = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("catalog-state.json"), json).map_err(|e| e.to_string())
}

/// The name of the catalogue in force: the application's version, or the
/// previous one's when the user went back to it (REGLES§7, the switch line).
pub fn version_in_force(dir: &Path) -> String {
    let s = load_state(dir);
    s.previous
        .filter(|_| s.reverted)
        .map(|p| p.app_version)
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string())
}

/// What startup has to do, decided from the state alone - the testable half.
#[derive(Debug, PartialEq)]
pub enum Startup {
    /// First launch with a catalogue history: remember it, nothing to report.
    FirstSeen,
    /// Same catalogue as last time.
    Unchanged,
    /// A new embedded catalogue; the classification before it is computed
    /// under this one - the pinned previous one if the user had gone back.
    Updated { before: CatalogTexts },
}

pub fn decide(state: &CatalogState, embedded: &CatalogTexts) -> Startup {
    match &state.current {
        None => Startup::FirstSeen,
        Some(c) if c.texts.fingerprint() == embedded.fingerprint() => Startup::Unchanged,
        Some(c) => Startup::Updated {
            before: match (&state.previous, state.reverted) {
                (Some(p), true) => p.texts.clone(),
                _ => c.texts.clone(),
            },
        },
    }
}

/// The rules a catalogue gives once the user's overlays are applied - built
/// from texts, so a previous catalogue can be classified with. `None` when the
/// texts no longer parse (a catalogue from a build whose rule shapes differed).
pub fn rules_with(dir: &Path, texts: &CatalogTexts) -> Option<Rules> {
    crate::rules::catalog_from(texts).map(|c| crate::rules::load_from_dir_on(dir, &c))
}

/// Startup: detect a new catalogue, re-classify the library under it, write
/// the report. Also re-installs the pin of a user who had gone back. Runs
/// before anything reads the rules.
///
/// Without a reachable library (an external disk not mounted) an update is
/// left for the next start rather than recorded: measured on an empty
/// library, it would report nothing and re-classify nothing, and be marked
/// done for good.
pub fn on_startup(dir: &Path, conn: &rusqlite::Connection, cfg: &crate::config::AppConfig, library_ready: bool) {
    let mut state = load_state(dir);
    let embedded = embedded();
    let version = env!("CARGO_PKG_VERSION").to_string();
    let decision = decide(&state, &embedded);
    if !library_ready && matches!(decision, Startup::Updated { .. }) {
        log::warn!("catalogue update postponed: library not reachable");
        return;
    }
    match decision {
        Startup::FirstSeen => {
            state.current = Some(Seen {
                app_version: version,
                texts: embedded,
            });
        }
        Startup::Unchanged => {
            if state.reverted {
                if let Some(p) = &state.previous {
                    pin(Some(p.texts.clone()));
                }
            }
            return;
        }
        Startup::Updated { before } => {
            let from_version = if state.reverted {
                state.previous.as_ref().map(|p| p.app_version.clone())
            } else {
                state.current.as_ref().map(|c| c.app_version.clone())
            }
            .unwrap_or_default();
            let old_rules = rules_with(dir, &before);
            pin(None);
            let new_rules = crate::rules::load_from_dir(dir);
            let music_without_effect = old_rules
                .as_ref()
                .map(|old| music_without_effect(dir, old, &new_rules))
                .unwrap_or_default();
            let (changes, reclassified) = match &old_rules {
                Some(old) => {
                    let mut changes = changes(old, &new_rules);
                    let reclassified = match reclassify(conn, cfg, old, &new_rules) {
                        Ok(r) => {
                            measure(&mut changes, &r);
                            r.mods
                        }
                        Err(e) => {
                            log::warn!("catalogue update: classification not compared: {e}");
                            Vec::new()
                        }
                    };
                    (changes, reclassified)
                }
                None => {
                    log::warn!("catalogue update: previous catalogue unreadable, no report");
                    (Changes::default(), Vec::new())
                }
            };
            if let Err(e) = crate::harmonize::harmonize_all(conn, cfg, &new_rules) {
                log::warn!("catalogue update: re-classification failed: {e}");
            }
            state.previous = Some(Seen {
                app_version: from_version.clone(),
                texts: before,
            });
            state.current = Some(Seen {
                app_version: version.clone(),
                texts: embedded,
            });
            state.reverted = false;
            state.report_dismissed = false;
            state.report = (!changes.is_empty() || !reclassified.is_empty() || !music_without_effect.is_empty())
                .then_some(Report {
                    from_version,
                    to_version: version,
                    changes,
                    reclassified,
                    music_without_effect,
                });
        }
    }
    if let Err(e) = save_state(dir, &state) {
        log::warn!("catalogue history not written: {e}");
    }
}

/// The mods two rule sets classify differently - measured on the library,
/// without writing anything (`harmonize::snapshot`).
fn reclassify(
    conn: &rusqlite::Connection,
    cfg: &crate::config::AppConfig,
    old: &Rules,
    new: &Rules,
) -> rusqlite::Result<Reclassified> {
    let (a, fired_before, families_before) = crate::harmonize::snapshot_fired(conn, cfg, old)?;
    let (b, fired_after, families_after) = crate::harmonize::snapshot_fired(conn, cfg, new)?;
    Ok(Reclassified {
        mods: crate::harmonize::snapshot_diff(&a, &b),
        fired_before,
        fired_after,
        families_before,
        families_after,
    })
}

/// The mods an update reclassified, and which rules acted on each, under the
/// old catalogue and under the new.
struct Reclassified {
    mods: Vec<String>,
    fired_before: crate::harmonize::Fired,
    fired_after: crate::harmonize::Fired,
    /// The families each car reaches, under the old catalogue and the new:
    /// what a family's own line is measured on.
    families_before: crate::harmonize::FamiliesOf,
    families_after: crate::harmonize::FamiliesOf,
}

/// Gives each traced line of the report its effect: the reclassified mods its
/// rule acted on, before or after. Counting only the RECLASSIFIED ones is the
/// point - a new rule that fires on 40 mods already classified the same way
/// by another did nothing, and must not look busier than one that moved 3.
fn measure(changes: &mut Changes, r: &Reclassified) {
    let acted = |key: &str| {
        r.mods
            .iter()
            .filter(|m| {
                [&r.fired_before, &r.fired_after]
                    .iter()
                    .any(|f| f.get(*m).is_some_and(|ids| ids.iter().any(|id| id == key)))
            })
            .count()
    };
    // A family is not a rule that fires: its effect is the cars that entered or
    // left it, read off the families each car reaches before and after.
    let in_family =
        |m: &crate::harmonize::FamiliesOf, car: &String, id: &str| m.get(car).is_some_and(|f| f.contains(id));
    let moved = |id: &str| {
        r.families_before
            .keys()
            .chain(r.families_after.keys().filter(|k| !r.families_before.contains_key(*k)))
            .filter(|car| in_family(&r.families_before, car, id) != in_family(&r.families_after, car, id))
            .count()
    };
    for c in changes
        .added
        .iter_mut()
        .chain(changes.corrected.iter_mut())
        .chain(changes.retired.iter_mut())
    {
        if c.list == "family" && !c.tags.is_empty() {
            c.mods = Some(moved(&c.key));
        } else if let Some(key) = c.fired_key() {
            c.mods = Some(acted(&key));
        }
    }
}

/// "Go back to the previous catalogue" (`true`), or return to the current one
/// (`false`). Re-classifies the library under the catalogue now in force.
/// Returns the number of mods processed.
pub fn set_reverted(
    dir: &Path,
    conn: &rusqlite::Connection,
    cfg: &crate::config::AppConfig,
    reverted: bool,
) -> Result<usize, String> {
    let mut state = load_state(dir);
    let previous = state.previous.clone().ok_or(crate::errors::NO_PREVIOUS_CATALOG)?;
    pin(reverted.then_some(previous.texts));
    state.reverted = reverted;
    save_state(dir, &state)?;
    let rules = crate::rules::load_from_dir(dir);
    crate::harmonize::harmonize_all(conn, cfg, &rules).map_err(|e| e.to_string())
}

pub fn dismiss_report(dir: &Path) -> Result<(), String> {
    let mut state = load_state(dir);
    state.report_dismissed = true;
    save_state(dir, &state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::default_rules;

    fn texts(rules: &str) -> CatalogTexts {
        CatalogTexts {
            rules: rules.into(),
            taxonomy: "{}".into(),
            classes: String::new(),
        }
    }

    /// REGLES§6.1: an added rule, a corrected one, a retired one - each told
    /// apart by its id; the taxonomy tables by their natural key.
    #[test]
    fn a_new_catalogue_is_described_entry_by_entry() {
        let old = default_rules();
        let mut new = old.clone();
        new.car.brand_fix[0].set_brand = "BMW M".into(); // corrected, same id
        let retired = new.car.brand_fix.remove(1);
        new.car.tag_merge.push(pitbox_catalog::rules::TagMerge {
            id: Some("pitbox.car-merge.lmgt3".into()),
            from: vec!["lmgt3".into()],
            to: vec!["#gt3".into()],
        });
        let family = new.car.category_families[2].id.clone();
        new.car.category_families[2].tags.push("lmgt3".into());
        new.country_aliases.map.insert("nippon".into(), "Japan".into());
        let c = changes(&old, &new);
        assert_eq!(c.corrected.iter().filter(|x| x.list == "brand_fix").count(), 1);
        assert_eq!(c.retired[0].key, retired.id.unwrap(), "retired by its id");
        assert!(c.added.iter().any(|x| x.key == "pitbox.car-merge.lmgt3"));
        let line = c
            .corrected
            .iter()
            .find(|x| x.list == "family")
            .expect("the family is one modified line");
        assert_eq!(line.key, family, "one line per family, keyed by its id");
        assert_eq!(line.tags, ["+ lmgt3"], "the tag it gained, detailed under it");
        assert!(c.added.iter().any(|x| x.list == "country_alias" && x.key == "nippon"));
        assert!(changes(&old, &old).is_empty(), "same catalogue, nothing to say");
    }

    /// A `catalog-state.json` written before the class catalogue was watched
    /// still reads, with no class text - and the first start after sees an
    /// update, so the library is reclassified under this build's classes.
    #[test]
    fn a_state_file_without_the_class_catalogue_reads_and_updates_once() {
        let embedded = embedded();
        let old = serde_json::json!({
            "current": {
                "app_version": "0.12.0",
                "texts": { "rules": embedded.rules, "taxonomy": embedded.taxonomy }
            },
            "reverted": false
        });
        let s: CatalogState = serde_json::from_value(old).expect("the old format reads");
        let seen = s.current.as_ref().expect("its catalogue is kept");
        assert_eq!(seen.texts.classes, "", "no class text before it was watched");
        assert_eq!(
            decide(&s, &embedded),
            Startup::Updated {
                before: seen.texts.clone()
            },
            "the class catalogue makes it an update"
        );
        let mut changed = embedded.clone();
        changed.classes.push(' ');
        assert_ne!(
            changed.fingerprint(),
            embedded.fingerprint(),
            "a change of the class catalogue alone is a new catalogue"
        );
    }

    #[test]
    fn startup_tells_a_first_run_from_an_update_and_an_unchanged_catalogue() {
        let (a, b) = (texts("{\"a\":1}"), texts("{\"a\":2}"));
        let mut s = CatalogState::default();
        assert_eq!(decide(&s, &a), Startup::FirstSeen);
        s.current = Some(Seen {
            app_version: "0.7.0".into(),
            texts: a.clone(),
        });
        assert_eq!(decide(&s, &a), Startup::Unchanged);
        assert_eq!(decide(&s, &b), Startup::Updated { before: a.clone() });
        // A user who had gone back is compared from where he actually is.
        s.previous = Some(Seen {
            app_version: "0.6.0".into(),
            texts: b.clone(),
        });
        s.reverted = true;
        let c = texts("{\"a\":3}");
        assert_eq!(decide(&s, &c), Startup::Updated { before: b });
    }

    /// The whole startup path on a real library: the previous catalogue had no
    /// drivetrain extraction, the new one has - the car is re-classified, the
    /// report names the rules and the mod, and the previous catalogue is kept
    /// for "go back".
    #[test]
    fn an_update_is_applied_measured_and_reported() {
        let base = crate::testutil::temp_dir("catalog-update");
        let lib = base.join("lib");
        let dir = lib.join("cars").join("rss_car").join("v");
        std::fs::create_dir_all(dir.join("ui")).unwrap();
        std::fs::write(
            dir.join("ui").join("ui_car.json"),
            r#"{"name":"RSS Formula","class":"race","tags":["singleseater","rwd"]}"#,
        )
        .unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        crate::overlay::upsert_mod(&conn, "rss_car", "Car", None, Some("RSS Formula"), "h", None, &now).unwrap();
        crate::overlay::insert_version(
            &conn,
            "rss_car_v",
            "rss_car",
            Some("1.0"),
            None,
            &now,
            &dir.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        crate::overlay::set_active_version(&conn, "rss_car", "rss_car_v").unwrap();
        let cfg = crate::config::AppConfig {
            library_path: Some(lib.clone()),
            ..Default::default()
        };
        let config = base.join("config");
        std::fs::create_dir_all(&config).unwrap();

        let mut old: Rules = serde_json::from_str(crate::rules::DEFAULT_RULES).unwrap();
        old.car.extraction_specs.drivetrain.clear();
        let old_texts = CatalogTexts {
            rules: serde_json::to_string(&old).unwrap(),
            taxonomy: crate::taxonomy::CATALOG.to_string(),
            classes: crate::car_classes::CATALOG.to_string(),
        };
        let state = CatalogState {
            current: Some(Seen {
                app_version: "0.6.0".into(),
                texts: old_texts.clone(),
            }),
            ..Default::default()
        };
        save_state(&config, &state).unwrap();

        on_startup(&config, &conn, &cfg, true);

        let s = load_state(&config);
        let report = s.report.expect("a report");
        assert_eq!(report.reclassified, vec!["rss_car".to_string()], "the measured effect");
        let rwd = report
            .changes
            .added
            .iter()
            .find(|c| c.key == "pitbox.spec-drivetrain.rwd")
            .expect("the rule that did it");
        assert_eq!(rwd.mods, Some(1), "with its measured effect");
        let awd = report
            .changes
            .added
            .iter()
            .find(|c| c.key == "pitbox.spec-drivetrain.awd");
        assert_eq!(awd.and_then(|c| c.mods), Some(0), "a rule that moved nothing says so");
        assert_eq!(report.from_version, "0.6.0");
        assert_eq!(s.previous.map(|p| p.texts), Some(old_texts), "kept for going back");
        assert!(!s.reverted);

        on_startup(&config, &conn, &cfg, true);
        assert_eq!(
            load_state(&config).report.map(|r| r.reclassified.len()),
            Some(1),
            "reported once, kept until closed"
        );
    }

    /// An update seen while the library is not reachable is not recorded:
    /// measured on nothing, it would be marked done for good.
    #[test]
    fn an_update_waits_for_the_library() {
        let base = crate::testutil::temp_dir("catalog-update-later");
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let state = CatalogState {
            current: Some(Seen {
                app_version: "0.6.0".into(),
                texts: texts("{}"),
            }),
            ..Default::default()
        };
        save_state(&base, &state).unwrap();
        on_startup(&base, &conn, &crate::config::AppConfig::default(), false);
        assert_eq!(load_state(&base), state, "nothing recorded");
    }

    /// A music attribution on a family the update retired is reported, not left
    /// silent - and one on a family that survives is not.
    #[test]
    fn a_music_attribution_on_a_retired_family_is_reported() {
        let base = crate::testutil::temp_dir("catalog-update-music");
        std::fs::write(
            base.join("music.json"),
            r#"{"assignments":{"family":{"touring":"D:/m/a","classic":"D:/m/b"}}}"#,
        )
        .unwrap();
        let old = default_rules();
        let mut new = old.clone();
        new.car.category_families.retain(|f| f.id != "touring");
        assert_eq!(
            music_without_effect(&base, &old, &new),
            ["touring"],
            "the retired family's attribution, and only it"
        );
        assert!(
            music_without_effect(&base, &old, &old).is_empty(),
            "nothing retired, nothing said"
        );
    }

    /// A `catalog-state.json` written before the report named the music reads
    /// back, with none.
    #[test]
    fn an_older_report_reads_without_music() {
        let r: Report = serde_json::from_str(
            r#"{"from_version":"0.11.0","to_version":"0.12.0","changes":{"added":[],"corrected":[],"retired":[]},"reclassified":["a"]}"#,
        )
        .unwrap();
        assert!(r.music_without_effect.is_empty(), "defaulted");
    }

    /// A checkout converting line endings must not look like a new catalogue.
    #[test]
    fn line_endings_do_not_make_a_new_catalogue() {
        assert_eq!(
            texts("{\n\"a\": 1\n}").fingerprint(),
            texts("{\r\n\"a\": 1\r\n}").fingerprint()
        );
    }

    /// A library of cars `(id, class, tags)`, each read from its own `ui_car.json`.
    fn library(base: &Path, cars: &[(&str, &str, &str)]) -> (rusqlite::Connection, crate::config::AppConfig) {
        let lib = base.join("lib");
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        for (id, class, tags) in cars {
            let dir = lib.join("cars").join(id).join("v");
            std::fs::create_dir_all(dir.join("ui")).unwrap();
            std::fs::write(
                dir.join("ui").join("ui_car.json"),
                format!(r#"{{"name":"{id}","class":"{class}","tags":[{tags}]}}"#),
            )
            .unwrap();
            crate::overlay::upsert_mod(&conn, id, "Car", None, Some(id), "h", None, &now).unwrap();
            let vid = format!("{id}_v");
            let stored: Vec<String> = serde_json::from_str(&format!("[{tags}]")).unwrap();
            crate::overlay::insert_version(
                &conn,
                &vid,
                id,
                Some("1.0"),
                None,
                &now,
                &dir.to_string_lossy(),
                None,
                "sig",
                &[],
                &[],
                &[],
                &stored,
                None,
            )
            .unwrap();
            crate::overlay::set_active_version(&conn, id, &vid).unwrap();
        }
        let cfg = crate::config::AppConfig {
            library_path: Some(lib),
            ..Default::default()
        };
        (conn, cfg)
    }

    /// REGLES§6.2, TAXO§3.2: a user of the published version who updates to the
    /// one that retires Street and Race gets ONE report - the cars the new
    /// families took, and none for the one nothing moved - no second
    /// re-classification for the engine (the stamp of the published version is
    /// the same), and the previous catalogue kept whole to go back to.
    #[test]
    fn updating_from_the_published_catalogue_reports_once() {
        let base = crate::testutil::temp_dir("catalog-update-families");
        let (conn, cfg) = library(
            &base,
            &[
                ("a_gt3", "race", r#""gt3""#),
                ("a_suv", "street", r#""suv""#),
                ("a_plain", "street", r#""rwd""#),
                ("a_old", "street", r#""rwd""#),
                ("a_recent_vintage", "race", r#""vintage""#),
            ],
        );
        // A 1967 car no tag calls vintage enters Classic; a 2003 one tagged
        // vintage leaves it (TAXO§7.3).
        for (id, year) in [("a_old", 1967), ("a_recent_vintage", 2003)] {
            conn.execute(
                "UPDATE mods SET year = ?1 WHERE id_interne = ?2",
                rusqlite::params![year, id],
            )
            .unwrap();
        }
        let config = base.join("config");
        std::fs::create_dir_all(&config).unwrap();
        let published = crate::catalog_replay::published_texts();
        save_state(
            &config,
            &CatalogState {
                current: Some(Seen {
                    app_version: "0.12.0".into(),
                    texts: published.clone(),
                }),
                ..Default::default()
            },
        )
        .unwrap();
        crate::overlay::set_meta(
            &conn,
            crate::overlay::META_ENGINE_VERSION,
            &crate::rules::ENGINE_VERSION.to_string(),
        )
        .unwrap();
        let before = crate::harmonize::snapshot(&conn, &cfg, &rules_with(&config, &published).unwrap()).unwrap();

        on_startup(&config, &conn, &cfg, true);

        let s = load_state(&config);
        let report = s.report.clone().expect("one report");
        let mut moved = report.reclassified.clone();
        moved.sort();
        assert_eq!(
            moved,
            ["a_gt3", "a_old", "a_recent_vintage", "a_suv"],
            "the cars the new families took and the year moved, and not the plain one"
        );
        let family = |list: &[Change], id: &str| list.iter().find(|c| c.list == "family" && c.key == id).cloned();
        let gt = family(&report.changes.added, "gt").expect("GT is announced, one line");
        assert_eq!(gt.mods, Some(1), "its effect: the one GT3 car it took in");
        assert!(
            gt.tags.iter().any(|t| t == "+ gt3"),
            "the tags it holds, detailed: {:?}",
            gt.tags
        );
        let street = family(&report.changes.retired, "street").expect("Street is retired, one line");
        assert!(street.tags.iter().all(|t| t.starts_with('−')), "its tags leave with it");
        assert!(family(&report.changes.retired, "race").is_some(), "Race is retired too");
        let classic = family(&report.changes.corrected, "classic").expect("Classic is a modified family, one line");
        assert_eq!(classic.mods, Some(2), "its effect: one car in, one car out");
        assert!(
            report
                .changes
                .added
                .iter()
                .any(|c| c.list == "year_to_tag" && c.key == "pitbox.category.classic-from-year"),
            "the year rule is announced"
        );
        assert_eq!(
            s.previous.as_ref().map(|p| &p.texts),
            Some(&published),
            "kept for going back"
        );
        assert!(
            matches!(
                crate::harmonize::catch_up_engine(&conn, &cfg, true, crate::rules::default_rules),
                Ok(None)
            ),
            "the engine has nothing more to do on top of the catalogue update"
        );
        on_startup(&config, &conn, &cfg, true);
        assert_eq!(
            load_state(&config).report.map(|r| r.reclassified.len()),
            Some(4),
            "still the one report, not replaced by a second"
        );
        // Going back classifies as the published version did, library untouched.
        let previous = s.previous.unwrap();
        let back = crate::harmonize::snapshot(&conn, &cfg, &rules_with(&config, &previous.texts).unwrap()).unwrap();
        assert_eq!(back, before, "the previous catalogue gives the previous classification");
    }
}
