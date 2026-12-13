//! Reading how the library is classified (MCP§9, lot 5.1): the taxonomy
//! tables, what they leave unresolved, and the families of the cars.
//!
//! **Read-only, and the files are only read.** The effective rules are
//! rebuilt here from the catalogue and the two overlays on disk
//! (`taxonomy.json`, `rules-overlay.json`), the way `rules::load_from_dir_on`
//! does, but without its migration: that one may write, and a tool that reads
//! must not. A file that is missing means "no decision", which is also what a
//! fresh install holds.
//!
//! The merge itself stays in `taxonomy::apply` and `rule_overlay::apply`
//! (REGLES§2): this module reads their result, it does not recompute it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use pitbox_catalog::rules::RulesOverlay;
use pitbox_catalog::taxonomy::{family_tag, lookup, CategoryFamily};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::{short, Context, Page, PageRequest, ToolError, MAX_PAGE};
use crate::overlay::{self, ModRow};
use crate::rules::Rules;
use crate::taxonomy::TaxonomyOverlay;

/// The rules in force and the layers they come from.
pub struct Loaded {
    pub rules: Rules,
    pub catalog: Rules,
    pub overlay: TaxonomyOverlay,
    pub lists: RulesOverlay,
}

fn read_json<T: DeserializeOwned + Default>(dir: &Path, file: &str) -> T {
    match std::fs::read_to_string(dir.join(file)) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|e| {
            log::warn!("mcp: {file} unreadable, taken as no decision ({e})");
            T::default()
        }),
        Err(_) => T::default(),
    }
}

pub fn load(ctx: &Context) -> Loaded {
    let catalog = crate::rules::default_rules();
    let overlay: TaxonomyOverlay = read_json(ctx.config_dir, "taxonomy.json");
    let lists: RulesOverlay =
        crate::rule_overlay::normalized(read_json(ctx.config_dir, "rules-overlay.json"), &catalog);
    let mut rules = catalog.clone();
    crate::taxonomy::apply(&mut rules, &crate::taxonomy::tables_of(&catalog), &overlay);
    crate::rule_overlay::apply(&mut rules, &catalog, &lists);
    Loaded {
        rules,
        catalog,
        overlay,
        lists,
    }
}

pub(super) fn same(a: &str, b: &str) -> bool {
    crate::rules::fold(a) == crate::rules::fold(b)
}

/// Mod id → the category the user forced a car under (`#tag`).
pub(super) fn forced_categories(ctx: &Context) -> Result<BTreeMap<String, String>, ToolError> {
    Ok(overlay::list_category_decisions(ctx.conn)
        .map_err(ToolError::internal)?
        .into_iter()
        .filter_map(|d| d.forced.map(|f| (d.mod_id, f)))
        .collect())
}

/// What a car's families are read from: its three origins of tags and the
/// category the user forced — the twin of `familyTagsOf` (`families.ts`). Not
/// its class: that is a filter of its own, and the two residual entries
/// (TAXO§6.1).
pub(super) fn family_tags_of(m: &ModRow, forced: Option<&str>) -> Vec<String> {
    m.tags_from_mod
        .iter()
        .chain(&m.tags_from_rule)
        .chain(&m.tags_manual)
        .cloned()
        .chain(forced.map(str::to_string))
        .collect()
}

/// A car's families: those its tags reach (`family_tags_of`), and the one its
/// class adds (SPEC-classes.md section 6) - the class `forced` means, else the
/// computed one. The twin of `familiesOfTags` (`families.ts`).
pub(super) fn families_of_car(rules: &Rules, m: &ModRow, forced: Option<&str>) -> Vec<String> {
    let class = crate::car_classes::shown(forced, m.class_auto.as_deref());
    with_class_family(rules, families_of(rules, &family_tags_of(m, forced)), class.as_deref())
}

/// `ids` and the family of `class`, each once, in the table's order.
pub(super) fn with_class_family(rules: &Rules, mut ids: Vec<String>, class: Option<&str>) -> Vec<String> {
    if let Some(f) = crate::car_classes::family_in(rules, class) {
        if !ids.contains(&f) {
            ids.push(f);
        }
    }
    let rank = |id: &String| rules.car.category_families.iter().position(|f| &f.id == id);
    ids.sort_by_key(rank);
    ids
}

/// The families a set of tags reaches, each once, in the table's order.
pub(super) fn families_of(rules: &Rules, tags: &[String]) -> Vec<String> {
    let owner = lookup(&rules.car.category_families);
    let hit: BTreeSet<&String> = tags.iter().filter_map(|t| owner.get(&family_tag(t))).collect();
    rules
        .car
        .category_families
        .iter()
        .filter(|f| hit.contains(&f.id))
        .map(|f| f.id.clone())
        .collect()
}

/// A shipped family has no name of its own (the interface translates its id):
/// the connector shows the id, capitalised.
fn family_name(f: &CategoryFamily) -> String {
    match &f.name {
        Some(n) => short(n),
        None => {
            let mut chars = f.id.chars();
            chars
                .next()
                .map(|c| c.to_uppercase().chain(chars).collect())
                .unwrap_or_default()
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FamilyCount {
    pub id: String,
    pub name: String,
    pub cars: usize,
}

/// Each family and the cars it reaches. A car counts in every family it
/// reaches (TAXO§7.3); one that reaches none counts nowhere.
pub fn car_families(ctx: &Context, loaded: &Loaded, cars: &[&ModRow]) -> Result<Vec<FamilyCount>, ToolError> {
    let forced = forced_categories(ctx)?;
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for m in cars {
        for id in families_of_car(&loaded.rules, m, forced.get(&m.id_interne).map(String::as_str)) {
            *by.entry(id).or_default() += 1;
        }
    }
    let mut out: Vec<FamilyCount> = loaded
        .rules
        .car
        .category_families
        .iter()
        .map(|f| FamilyCount {
            id: f.id.clone(),
            name: family_name(f),
            cars: by.get(&f.id).copied().unwrap_or(0),
        })
        .collect();
    out.sort_by(|a, b| b.cars.cmp(&a.cars).then_with(|| a.id.cmp(&b.id)));
    Ok(out)
}

// --- get_taxonomy -----------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Alias {
    pub spelling: String,
    /// `catalog` (Pit Box ships it) or `user` (a decision of the user's).
    pub origin: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    pub name: String,
    /// A family's identifier, the value `search_cars` and drafts compare.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub mods: usize,
    /// `catalog`: as Pit Box ships it. `user`: the user made it. `edited`: a
    /// shipped entry the user changed (an alias added, a tag moved, a name).
    /// A brand has no shipped list, only aliases: it is `edited` when one of
    /// them is the user's.
    pub origin: &'static str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<Alias>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// A family's tags, or the tags that give a country.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Taxonomy {
    pub kind: String,
    pub entries: Page<Entry>,
    /// What the user chose to leave as it is for this kind. Definitive
    /// (TAXO§7.2): not to be proposed again.
    pub ignored: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TaxonomyQuery {
    pub kind: String,
    #[serde(flatten)]
    pub page: PageRequest,
}

/// Distinct values of a facet, folded: the most used spelling and its count.
fn tally<'a>(values: impl Iterator<Item = &'a str>, fold: fn(&str) -> String) -> Vec<(String, usize)> {
    let mut by: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for v in values.map(str::trim).filter(|v| !v.is_empty()) {
        *by.entry(fold(v)).or_default().entry(v.to_string()).or_default() += 1;
    }
    by.into_values()
        .map(|spellings| {
            let total = spellings.values().sum();
            let best = spellings
                .into_iter()
                .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)));
            (best.map(|(s, _)| s).unwrap_or_default(), total)
        })
        .collect()
}

fn alias_origin(catalog: &BTreeMap<String, String>, key: &str, value: &str) -> &'static str {
    if catalog.get(key).is_some_and(|c| c == value) {
        "catalog"
    } else {
        "user"
    }
}

fn aliases_to(map: &BTreeMap<String, String>, catalog: &BTreeMap<String, String>, name: &str) -> Vec<Alias> {
    map.iter()
        .filter(|(_, v)| same(v, name))
        .map(|(k, v)| Alias {
            spelling: short(k),
            origin: alias_origin(catalog, k, v),
        })
        .collect()
}

fn edited_if_user(aliases: &[Alias]) -> &'static str {
    if aliases.iter().any(|a| a.origin == "user") {
        "edited"
    } else {
        "catalog"
    }
}

fn brand_entries(loaded: &Loaded, mods: &[ModRow]) -> Vec<Entry> {
    let cars = mods.iter().filter(|m| m.kind == "Car");
    tally(cars.filter_map(|m| m.brand.as_deref()), crate::brands::fold)
        .into_iter()
        .map(|(name, n)| {
            let aliases = aliases_to(&loaded.rules.brand_aliases, &loaded.catalog.brand_aliases, &name);
            Entry {
                origin: edited_if_user(&aliases),
                name: short(&name),
                id: None,
                mods: n,
                aliases,
                icon: None,
                tags: Vec::new(),
            }
        })
        .collect()
}

fn country_entries(loaded: &Loaded, mods: &[ModRow]) -> Vec<Entry> {
    tally(mods.iter().filter_map(|m| m.country.as_deref()), crate::rules::fold)
        .into_iter()
        .map(|(name, n)| {
            let aliases = aliases_to(
                &loaded.rules.country_aliases.map,
                &loaded.catalog.country_aliases.map,
                &name,
            );
            let tags = loaded
                .rules
                .car
                .extraction_country
                .map
                .iter()
                .filter(|(_, c)| same(c, &name))
                .map(|(t, _)| short(t))
                .collect();
            Entry {
                origin: edited_if_user(&aliases),
                name: short(&name),
                id: None,
                mods: n,
                aliases,
                icon: None,
                tags,
            }
        })
        .collect()
}

fn family_entries(ctx: &Context, loaded: &Loaded, mods: &[ModRow]) -> Result<Vec<Entry>, ToolError> {
    let cars: Vec<&ModRow> = mods.iter().filter(|m| m.kind == "Car").collect();
    let counts: BTreeMap<String, usize> = car_families(ctx, loaded, &cars)?
        .into_iter()
        .map(|f| (f.id, f.cars))
        .collect();
    let shipped: BTreeMap<&str, &CategoryFamily> = loaded
        .catalog
        .car
        .category_families
        .iter()
        .map(|f| (f.id.as_str(), f))
        .collect();
    let sorted = |f: &CategoryFamily| {
        let mut t: Vec<String> = f.tags.iter().map(|t| family_tag(t)).collect();
        t.sort();
        t
    };
    Ok(loaded
        .rules
        .car
        .category_families
        .iter()
        .map(|f| Entry {
            name: family_name(f),
            id: Some(f.id.clone()),
            mods: counts.get(&f.id).copied().unwrap_or(0),
            origin: match shipped.get(f.id.as_str()) {
                None => "user",
                Some(s) if sorted(s) == sorted(f) && s.name == f.name && s.icon == f.icon => "catalog",
                Some(_) => "edited",
            },
            aliases: Vec::new(),
            icon: f.icon.clone(),
            tags: f.tags.iter().map(|t| short(t)).collect(),
        })
        .collect())
}

fn track_category_entries(loaded: &Loaded, mods: &[ModRow]) -> Vec<Entry> {
    let tracks: Vec<&ModRow> = mods.iter().filter(|m| m.kind == "Track").collect();
    loaded
        .rules
        .track
        .category_allowlist
        .iter()
        .map(|c| {
            let key = crate::categories::key(c);
            Entry {
                name: short(c),
                id: None,
                mods: tracks
                    .iter()
                    .filter(|m| m.categories.iter().any(|x| crate::categories::key(x) == key))
                    .count(),
                origin: if loaded.catalog.track.category_allowlist.contains(c) {
                    "catalog"
                } else {
                    "user"
                },
                aliases: Vec::new(),
                icon: None,
                tags: Vec::new(),
            }
        })
        .collect()
}

pub fn get_taxonomy(ctx: &Context, q: &TaxonomyQuery) -> Result<Taxonomy, ToolError> {
    let loaded = load(ctx);
    let mods = overlay::list_mods(ctx.conn).map_err(ToolError::internal)?;
    let (mut entries, ignored) = match q.kind.as_str() {
        "brand" => (
            brand_entries(&loaded, &mods),
            loaded.overlay.ignored_brand_merges.clone(),
        ),
        "country" => (
            country_entries(&loaded, &mods),
            loaded.overlay.ignored_countries.clone(),
        ),
        "family" => (family_entries(ctx, &loaded, &mods)?, Vec::new()),
        "track_category" => (track_category_entries(&loaded, &mods), Vec::new()),
        other => return Err(ToolError::about("InvalidArguments", format!("kind: {}", short(other)))),
    };
    entries.sort_by(|a, b| b.mods.cmp(&a.mods).then_with(|| a.name.cmp(&b.name)));
    Ok(Taxonomy {
        kind: q.kind.clone(),
        entries: q.page.cut(entries),
        ignored: ignored.iter().take(MAX_PAGE).map(|s| short(s)).collect(),
    })
}

// --- list_unresolved --------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Counted {
    pub value: String,
    pub mods: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct CarRef {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Unresolved {
    /// `false` when the game's country table is not loaded (no install
    /// configured): Pit Box cannot then say a country is unknown, and
    /// `unknown_countries` is empty for that reason, not because all is well.
    pub countries_checked: bool,
    pub unknown_countries: Vec<Counted>,
    pub tags_without_family: Vec<Counted>,
    /// The cars no family reaches, told apart by class (TAXO§6.1): class
    /// `street` ("Autres · route"), class `race` ("Autres · course"), and the
    /// cars with no class at all ("Non classé").
    pub other_road: Page<CarRef>,
    pub other_race: Page<CarRef>,
    pub no_class: Page<CarRef>,
    pub single_car_brands: Vec<String>,
}

fn counted(by: BTreeMap<String, usize>) -> Vec<Counted> {
    let mut out: Vec<Counted> = by.into_iter().map(|(value, mods)| Counted { value, mods }).collect();
    out.sort_by(|a, b| b.mods.cmp(&a.mods).then_with(|| a.value.cmp(&b.value)));
    out.truncate(MAX_PAGE);
    out
}

fn unknown_countries(loaded: &Loaded, mods: &[ModRow]) -> (bool, Vec<Counted>) {
    let known: BTreeSet<String> =
        crate::nationalities::with_known(|k| k.iter().map(|n| crate::rules::fold(&n.name)).collect());
    if known.is_empty() {
        return (false, Vec::new());
    }
    let fictional = crate::rules::fold(crate::nationalities::FICTIONAL);
    let ignored: BTreeSet<String> = loaded
        .overlay
        .ignored_countries
        .iter()
        .map(|c| crate::rules::fold(c))
        .collect();
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for c in mods.iter().filter_map(|m| m.country.as_deref()).map(str::trim) {
        let f = crate::rules::fold(c);
        if !c.is_empty() && f != fictional && !known.contains(&f) && !ignored.contains(&f) {
            *by.entry(short(c)).or_default() += 1;
        }
    }
    (true, counted(by))
}

pub fn list_unresolved(ctx: &Context, page: PageRequest) -> Result<Unresolved, ToolError> {
    let loaded = load(ctx);
    let mods = overlay::list_mods(ctx.conn).map_err(ToolError::internal)?;
    let cars: Vec<&ModRow> = mods.iter().filter(|m| m.kind == "Car").collect();
    let forced = forced_categories(ctx)?;
    let owner = lookup(&loaded.rules.car.category_families);
    let (countries_checked, unknown_countries) = unknown_countries(&loaded, &mods);

    let mut orphan_tags: BTreeMap<String, usize> = BTreeMap::new();
    let (mut road, mut race, mut none) = (Vec::new(), Vec::new(), Vec::new());
    for m in &cars {
        let own_forced = forced.get(&m.id_interne).map(String::as_str);
        let tags = family_tags_of(m, own_forced);
        if families_of_car(&loaded.rules, m, own_forced).is_empty() {
            let car = CarRef {
                id: m.id_interne.clone(),
                name: short(m.display_name.as_deref().unwrap_or(&m.id_interne)),
            };
            match m.car_class.as_deref().map(str::to_lowercase).as_deref() {
                Some("street") => road.push(car),
                Some("race") => race.push(car),
                _ => none.push(car),
            }
        }
        let own: BTreeSet<String> = tags
            .iter()
            .map(|t| family_tag(t))
            .filter(|t| !t.is_empty() && !owner.contains_key(t))
            .collect();
        for t in own {
            *orphan_tags.entry(short(&t)).or_default() += 1;
        }
    }
    let single_car_brands = tally(cars.iter().filter_map(|m| m.brand.as_deref()), crate::brands::fold)
        .into_iter()
        .filter(|(_, n)| *n == 1)
        .map(|(b, _)| short(&b))
        .take(MAX_PAGE)
        .collect();
    Ok(Unresolved {
        countries_checked,
        unknown_countries,
        tags_without_family: counted(orphan_tags),
        other_road: page.cut(road),
        other_race: page.cut(race),
        no_class: page.cut(none),
        single_car_brands,
    })
}

#[cfg(test)]
mod tests;
