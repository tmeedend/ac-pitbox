//! What a proposed line must satisfy before it waits for the user, and what it
//! would change (MCP§9, 5.2).
//!
//! **Closed vocabularies**: the target of a line is something that exists — a
//! family, a country of the game's table, a brand the library already has —
//! and an unknown id refuses the line, with a code the assistant corrects.
//!
//! **Three lessons of the library surveys are written here as rules**, not left
//! to the assistant's care (MCP§9):
//! - a tag already owned by another family is not moved by a proposal
//!   (`TagOwned`): a tag belongs to one family, and moving it takes cars out of
//!   a family the user may rely on;
//! - the effect of a family line names the cars it brings in, so a line that
//!   swells a family with cars that have nothing to do with it shows;
//! - a brand is corrected **on the mod** (`ModFix`), never by a rule: there is
//!   no brand-rule line, because a rule applies the correction to every car
//!   whose name contains the word.

use std::collections::{BTreeMap, BTreeSet};

use pitbox_catalog::taxonomy::{family_tag, lookup};

use super::{Effect, LineKind, ModFix};
use crate::mcp::classification::{families_of, family_tags_of, forced_categories, load, Loaded};
use crate::mcp::{short, Context, ToolError};
use crate::overlay::{self, ModRow};

const SAMPLE: usize = 10;

pub struct Env {
    loaded: Loaded,
    mods: Vec<ModRow>,
    forced: BTreeMap<String, String>,
    /// The game's countries, folded → their name; empty when the table is not
    /// loaded (no install configured).
    countries: BTreeMap<String, String>,
}

impl Env {
    pub fn new(ctx: &Context) -> Result<Self, ToolError> {
        let countries = crate::nationalities::with_known(|k| {
            k.iter()
                .map(|n| (crate::rules::fold(&n.name), n.name.clone()))
                .collect::<BTreeMap<_, _>>()
        });
        Ok(Self {
            loaded: load(ctx),
            mods: overlay::list_mods(ctx.conn).map_err(ToolError::internal)?,
            forced: forced_categories(ctx)?,
            countries,
        })
    }

    fn cars(&self) -> impl Iterator<Item = &ModRow> {
        self.mods.iter().filter(|m| m.kind == "Car")
    }

    /// The brand as the library spells it, from any spelling folded the same.
    fn brand_spelling(&self, name: &str) -> Option<String> {
        let key = crate::brands::fold(name);
        self.cars()
            .filter_map(|m| m.brand.as_deref())
            .find(|b| crate::brands::fold(b) == key)
            .map(str::to_string)
    }

    /// A country the game knows, or "Fictional", by its own spelling.
    fn game_country(&self, name: &str) -> Result<String, ToolError> {
        if self.countries.is_empty() {
            return Err(ToolError::new("CountryTableNotLoaded"));
        }
        let key = crate::rules::fold(name);
        if key == crate::rules::fold(crate::nationalities::FICTIONAL) {
            return Ok(crate::nationalities::FICTIONAL.to_string());
        }
        self.countries
            .get(&key)
            .cloned()
            .ok_or_else(|| ToolError::about("UnknownCountry", short(name)))
    }

    /// A country as a mod carries it, by the spelling the library uses.
    fn country_spelling(&self, name: &str) -> Option<String> {
        let key = crate::rules::fold(name);
        self.mods
            .iter()
            .filter_map(|m| m.country.as_deref())
            .find(|c| crate::rules::fold(c) == key)
            .map(str::to_string)
    }

    fn family_exists(&self, id: &str) -> Result<&str, ToolError> {
        self.loaded
            .rules
            .car
            .category_families
            .iter()
            .find(|f| f.id == id)
            .map(|f| f.id.as_str())
            .ok_or_else(|| ToolError::about("UnknownFamily", short(id)))
    }

    fn families_now(&self, m: &ModRow) -> Vec<String> {
        families_of(
            &self.loaded.rules,
            &family_tags_of(m, self.forced.get(&m.id_interne).map(String::as_str)),
        )
    }
}

/// What makes two lines the same line: the pending ones are compared on it.
pub fn key(kind: &LineKind) -> String {
    match kind {
        LineKind::BrandAlias { from, .. } => format!("brand:{}", crate::brands::fold(from)),
        LineKind::CountryAlias { from, .. } => format!("country:{}", crate::rules::fold(from)),
        LineKind::FamilyTag { tag, .. } => format!("tag:{}", family_tag(tag)),
        LineKind::ModFix(f) => format!("mod:{}", f.mod_id),
    }
}

fn effect_of<'a>(mods: impl Iterator<Item = &'a ModRow>) -> Effect {
    let ids: Vec<String> = mods.map(|m| m.id_interne.clone()).collect();
    Effect {
        mods: ids.len(),
        sample: ids.into_iter().take(SAMPLE).collect(),
        ..Effect::default()
    }
}

/// The line as it will be stored (spellings as the library has them) and what
/// it changes; or the reason it is refused.
pub fn check(env: &Env, kind: &LineKind) -> Result<(LineKind, Effect), ToolError> {
    match kind {
        LineKind::BrandAlias { from, to } => brand_alias(env, from, to),
        LineKind::CountryAlias { from, to } => country_alias(env, from, to),
        LineKind::FamilyTag { tag, family } => family_tag_line(env, tag, family),
        LineKind::ModFix(fix) => mod_fix(env, fix),
    }
}

fn brand_alias(env: &Env, from: &str, to: &str) -> Result<(LineKind, Effect), ToolError> {
    let (from_name, to_name) = (
        env.brand_spelling(from)
            .ok_or_else(|| ToolError::about("UnknownBrand", short(from)))?,
        env.brand_spelling(to)
            .ok_or_else(|| ToolError::about("UnknownBrand", short(to)))?,
    );
    if crate::brands::fold(&from_name) == crate::brands::fold(&to_name) {
        return Err(ToolError::about("SameValue", short(from)));
    }
    // What the user chose to leave as it is does not come back (TAXO§7.2),
    // in either direction.
    let pair = |a: &str, b: &str| format!("{a} → {b}");
    let ignored = &env.loaded.overlay.ignored_brand_merges;
    if ignored.contains(&pair(&from_name, &to_name)) || ignored.contains(&pair(&to_name, &from_name)) {
        return Err(ToolError::about("Ignored", short(from)));
    }
    if env
        .loaded
        .rules
        .brand_aliases
        .contains_key(&from_name.trim().to_lowercase())
    {
        return Err(ToolError::about("AlreadyDone", short(from)));
    }
    let key = crate::brands::fold(&from_name);
    let effect = effect_of(
        env.cars()
            .filter(|m| m.brand.as_deref().is_some_and(|b| crate::brands::fold(b) == key)),
    );
    Ok((
        LineKind::BrandAlias {
            from: from_name,
            to: to_name,
        },
        effect,
    ))
}

fn country_alias(env: &Env, from: &str, to: &str) -> Result<(LineKind, Effect), ToolError> {
    let to_name = env.game_country(to)?;
    let from_name = env
        .country_spelling(from)
        .ok_or_else(|| ToolError::about("UnknownCountry", short(from)))?;
    if crate::rules::fold(&from_name) == crate::rules::fold(&to_name) {
        return Err(ToolError::about("SameValue", short(from)));
    }
    let ignored = &env.loaded.overlay.ignored_countries;
    if ignored
        .iter()
        .any(|c| crate::rules::fold(c) == crate::rules::fold(&from_name))
    {
        return Err(ToolError::about("Ignored", short(from)));
    }
    if env
        .loaded
        .rules
        .country_aliases
        .map
        .contains_key(&from_name.trim().to_lowercase())
    {
        return Err(ToolError::about("AlreadyDone", short(from)));
    }
    let key = crate::rules::fold(&from_name);
    let effect = effect_of(
        env.mods
            .iter()
            .filter(|m| m.country.as_deref().is_some_and(|c| crate::rules::fold(c) == key)),
    );
    Ok((
        LineKind::CountryAlias {
            from: from_name,
            to: to_name,
        },
        effect,
    ))
}

fn family_tag_line(env: &Env, tag: &str, family: &str) -> Result<(LineKind, Effect), ToolError> {
    let family = env.family_exists(family)?.to_string();
    let tag = family_tag(tag);
    if tag.is_empty() {
        return Err(ToolError::about("UnknownTag", short(&tag)));
    }
    let carrying: Vec<&ModRow> = env
        .cars()
        .filter(|m| {
            family_tags_of(m, env.forced.get(&m.id_interne).map(String::as_str))
                .iter()
                .any(|t| family_tag(t) == tag)
        })
        .collect();
    if carrying.is_empty() {
        return Err(ToolError::about("UnknownTag", short(&tag)));
    }
    match lookup(&env.loaded.rules.car.category_families).get(&tag) {
        Some(owner) if *owner == family => return Err(ToolError::about("AlreadyDone", short(&tag))),
        Some(owner) => return Err(ToolError::about("TagOwned", owner.clone())),
        None => {}
    }
    let effect = effect_of(carrying.into_iter());
    Ok((LineKind::FamilyTag { tag, family }, effect))
}

fn mod_fix(env: &Env, fix: &ModFix) -> Result<(LineKind, Effect), ToolError> {
    let m = env
        .mods
        .iter()
        .find(|m| m.id_interne == fix.mod_id)
        .ok_or_else(|| ToolError::about("UnknownId", short(&fix.mod_id)))?;
    let is_car = m.kind == "Car";
    let mut out = fix.clone();
    let mut changes = 0;
    if let Some(b) = &fix.brand {
        if !is_car {
            return Err(ToolError::about("NotACar", short(&fix.mod_id)));
        }
        let name = env
            .brand_spelling(b)
            .ok_or_else(|| ToolError::about("UnknownBrand", short(b)))?;
        if m.brand.as_deref() != Some(name.as_str()) {
            changes += 1;
        }
        out.brand = Some(name);
    }
    if let Some(c) = &fix.country {
        let name = env.game_country(c)?;
        if m.country.as_deref() != Some(name.as_str()) {
            changes += 1;
        }
        out.country = Some(name);
    }
    if let Some(y) = fix.year {
        let latest = i64::from(chrono::Datelike::year(&chrono::Local::now())) + 1;
        if !(1880..=latest).contains(&y) {
            return Err(ToolError::about("OutOfRange", "year"));
        }
        if m.year != Some(y) {
            changes += 1;
        }
    }
    let forced_tag = match &fix.family {
        None => None,
        Some(f) => {
            if !is_car {
                return Err(ToolError::about("NotACar", short(&fix.mod_id)));
            }
            let id = env.family_exists(f)?.to_string();
            let tag = env
                .loaded
                .rules
                .car
                .category_families
                .iter()
                .find(|x| x.id == id)
                .and_then(|x| x.tags.first())
                .map(|t| format!("#{}", family_tag(t)))
                .ok_or_else(|| ToolError::about("FamilyWithoutTag", id.clone()))?;
            if env.forced.get(&m.id_interne) != Some(&tag) {
                changes += 1;
            }
            out.family = Some(id);
            Some(tag)
        }
    };
    if !fix.add_categories.is_empty() || !fix.remove_categories.is_empty() {
        if is_car {
            return Err(ToolError::about("NotATrack", short(&fix.mod_id)));
        }
        let allowed: BTreeSet<String> = env
            .loaded
            .rules
            .track
            .category_allowlist
            .iter()
            .map(|c| crate::categories::key(c))
            .collect();
        for c in fix.add_categories.iter().chain(&fix.remove_categories) {
            if !allowed.contains(&crate::categories::key(c)) {
                return Err(ToolError::about("UnknownCategory", short(c)));
            }
        }
        changes += fix.add_categories.len() + fix.remove_categories.len();
    }
    if changes == 0 {
        let code = if fix.brand.is_none()
            && fix.country.is_none()
            && fix.year.is_none()
            && fix.family.is_none()
            && fix.add_categories.is_empty()
            && fix.remove_categories.is_empty()
        {
            "NothingToChange"
        } else {
            "AlreadyDone"
        };
        return Err(ToolError::about(code, short(&fix.mod_id)));
    }
    let mut effect = effect_of(std::iter::once(m));
    if is_car && (fix.year.is_some() || forced_tag.is_some()) {
        let before = env.families_now(m);
        let after = families_after(env, m, fix.year, forced_tag.as_deref());
        effect.enters = after.iter().filter(|f| !before.contains(f)).cloned().collect();
        effect.leaves = before.iter().filter(|f| !after.contains(f)).cloned().collect();
    }
    Ok((LineKind::ModFix(out), effect))
}

/// The families a car would reach with another year and/or another forced
/// category: its rule tags are drawn again from its file tags (the year rules
/// read the year, TAXO§7.3).
fn families_after(env: &Env, m: &ModRow, year: Option<i64>, forced: Option<&str>) -> Vec<String> {
    let year = year.or(m.year);
    let h = crate::rules::apply_car(
        &env.loaded.rules,
        &m.tags_from_mod,
        m.display_name.as_deref().unwrap_or(&m.id_interne),
        m.car_class.as_deref().unwrap_or(""),
        false,
        year,
    );
    let own = env.forced.get(&m.id_interne).map(String::as_str);
    let tags: Vec<String> = m
        .tags_from_mod
        .iter()
        .chain(&h.tags_from_rule)
        .chain(&m.tags_manual)
        .cloned()
        .chain(forced.or(own).map(str::to_string))
        .collect();
    families_of(&env.loaded.rules, &tags)
}
