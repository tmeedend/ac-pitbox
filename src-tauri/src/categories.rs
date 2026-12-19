//! Forcing a category (REGLES§3 level 4): the user's decision on one mod,
//! which wins over the rules and over every recomputation.
//!
//! Two shapes, one table (`overlay::category_user`):
//!
//! - **A car** is filed under one class of the catalogue (SPEC-classes.md
//!   section 6): the user picks one, and it is stored in `class_forced`, an id
//!   of the catalogue or the name of a class of their own. Choosing the class
//!   computed stores nothing - the car is followed by the rules again. A car
//!   has no category any more: the one forced before the classes was copied
//!   into `class_forced` once (`overlay::schema`) and is no longer read.
//! - **A track** has an ordered list. The user's decision is deltas on the
//!   computed list (`added`, `removed`), because a list is not a value to pin:
//!   a rule that later finds another category must still reach the track.
//!
//! What the screens read of a track (`mods.category`, `mods.categories`) is the
//! computed result with the decision laid on it, written by [`shown`] at the
//! two moments either side can change: the harmonisation (`harmonize::store`)
//! and the decision itself ([`apply`]). The computed result is kept beside it
//! (`category_auto`, `categories_auto`), for "back to computed" and for the
//! Rules screen's counters. A car's class (`mods.class_id`, `class_auto`) works
//! the same way.

use std::collections::BTreeSet;

use rusqlite::Connection;
use serde::Deserialize;

use crate::modscan::ModKind;
use crate::overlay::{self, CategoryDecision};
use crate::rules::Rules;
use pitbox_catalog::taxonomy::family_tag;

/// One gesture on the category of one or several mods.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "op", content = "tag", rename_all = "snake_case")]
pub enum CategoryOp {
    /// A car: file it under this class (an id of the catalogue, or a name).
    Force(String),
    /// A track: add this category to its list.
    Add(String),
    /// A track: take this category off its list.
    Remove(String),
    /// Forget the decision: back to what the rules compute.
    Reset,
    /// A car whose class is a guess ("to confirm"): file it under that class,
    /// as a decision of the player's. Every other car of the group is left as
    /// it is - this is what a selection of mixed cars is given.
    Confirm,
}

/// `#slug`: lower case, accents dropped, `_` as the separator - the way the
/// creation of a track category writes a tag (`tagForName`, TAXO§6.4).
/// `None` for a text with nothing in it.
pub fn slug_tag(raw: &str) -> Option<String> {
    let folded = crate::rules::fold(raw);
    let mut slug = String::new();
    let mut gap = false;
    for c in folded.chars() {
        if c.is_ascii_alphanumeric() {
            if gap && !slug.is_empty() {
                slug.push('_');
            }
            slug.push(c);
            gap = false;
        } else {
            gap = true;
        }
    }
    (!slug.is_empty()).then(|| format!("#{slug}"))
}

/// How two spellings of a category compare: with a `#`, in lower case.
pub fn key(tag: &str) -> String {
    format!("#{}", tag.trim().trim_start_matches('#').to_lowercase())
}

/// The category a typed or picked text means. A tag the rules know, or one
/// already decided somewhere, keeps its own spelling (`#gt-3` is not
/// `#gt_3`); anything else is slugged like a new category.
fn canonical(raw: &str, known: &[String]) -> Option<String> {
    let k = key(raw);
    known
        .iter()
        .find(|t| key(t) == k)
        .map(|t| key(t))
        .or_else(|| slug_tag(raw))
}

/// A track's categories: the computed list less what was taken off, plus what
/// was added, in the order of Familles › Circuits (`order`, the rules'
/// allowlist) - the first stays the main category. A category the list does
/// not know goes after the others, by name.
fn shown_track(auto: &[String], d: Option<&CategoryDecision>, order: &[String]) -> Vec<String> {
    let mut set: BTreeSet<String> = auto.iter().map(|c| key(c)).collect();
    if let Some(d) = d {
        for r in &d.removed {
            set.remove(&key(r));
        }
        set.extend(d.added.iter().map(|c| key(c)));
    }
    let mut out: Vec<String> = order.iter().map(|c| key(c)).filter(|c| set.remove(c)).collect();
    out.extend(set);
    out
}

/// What the screens show for a track: the computed categories with its
/// decision laid on. `(category, categories)`; a car has neither (it has a
/// class).
///
/// **Nothing decided, nothing touched**: the computed result goes through as it
/// is, spelling and order included - a library with no decision is classified
/// exactly as before (REGLES§13.5).
pub fn shown(
    is_car: bool,
    auto_category: Option<&str>,
    auto_categories: &[String],
    d: Option<&CategoryDecision>,
    order: &[String],
) -> (Option<String>, Vec<String>) {
    if is_car {
        return (None, Vec::new());
    }
    if d.is_none() {
        return (auto_category.map(str::to_string), auto_categories.to_vec());
    }
    let list = shown_track(auto_categories, d, order);
    (list.first().cloned(), list)
}

/// Lays one gesture on a decision. `auto` is the computed list (a car's
/// category as a list of one), `known` what the pickers offered. Pure.
fn decide(
    is_car: bool,
    auto: &[String],
    mut d: CategoryDecision,
    op: &CategoryOp,
    known: &[String],
) -> Result<CategoryDecision, String> {
    let computed = |t: &str| auto.iter().any(|a| key(a) == key(t));
    let tag = |raw: &str| canonical(raw, known).ok_or_else(|| format!("categories: nothing to file under in {raw:?}"));
    match op {
        CategoryOp::Reset => d = CategoryDecision::new(&d.mod_id),
        CategoryOp::Force(raw) if is_car => {
            let t = tag(raw)?;
            // The class the rules compute is no decision: the car follows them.
            d.class_forced = (!computed(&t)).then(|| family_tag(&t));
        }
        CategoryOp::Add(raw) if !is_car => {
            let t = tag(raw)?;
            if computed(&t) {
                // Putting back a computed category one took off cancels it.
                d.removed.retain(|r| key(r) != key(&t));
            } else if !d.added.iter().any(|a| key(a) == key(&t)) {
                d.added.push(t);
            }
        }
        CategoryOp::Remove(raw) if !is_car => {
            let t = tag(raw)?;
            d.added.retain(|a| key(a) != key(&t));
            if computed(&t) && !d.removed.iter().any(|r| key(r) == key(&t)) {
                d.removed.push(t);
            }
        }
        _ => {
            return Err(format!(
                "categories: {op:?} does not apply to a {}",
                if is_car { "car" } else { "track" }
            ))
        }
    }
    Ok(d)
}

/// Writes what a mod shows from its computed category and its decision.
fn lay(conn: &Connection, rules: &Rules, id: &str) -> Result<(), String> {
    let Some(m) = overlay::get_mod(conn, id).map_err(|e| e.to_string())? else {
        return Ok(());
    };
    let d = overlay::get_category_decision(conn, id).map_err(|e| e.to_string())?;
    if ModKind::from_column(&m.kind) == ModKind::Car {
        // The class follows the user's decision (SPEC-classes.md section 6),
        // and goes back to the computed one with it.
        let class = crate::car_classes::shown(
            d.as_ref().and_then(|d| d.class_forced.as_deref()),
            m.class_auto.as_deref(),
        );
        return overlay::set_class(conn, id, class.as_deref(), m.class_auto.as_deref()).map_err(|e| e.to_string());
    }
    let (category, categories) = shown(
        false,
        m.category_auto.as_deref(),
        &m.categories_auto,
        d.as_ref(),
        &rules.track.category_allowlist,
    );
    overlay::set_category_shown(conn, id, category.as_deref(), &categories).map_err(|e| e.to_string())
}

/// Lays `op` on every mod of `ids`, all or nothing, and rewrites what each
/// shows. `rules` gives the order of a track's categories.
pub fn apply(conn: &Connection, rules: &Rules, ids: &[String], op: &CategoryOp) -> Result<(), String> {
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    // What the pickers offered, read once per kind and not per mod: a group of
    // a few thousand tracks must not read the whole table of decisions each time.
    let mut offered: [Option<Vec<String>>; 2] = [None, None];
    for id in ids {
        // The shown category is the computed one until this decision: keep it so.
        overlay::ensure_category_auto(&tx, id).map_err(|e| e.to_string())?;
        let m = overlay::get_mod(&tx, id)
            .map_err(|e| e.to_string())?
            .ok_or(crate::errors::MOD_NOT_FOUND)?;
        let kind = ModKind::from_column(&m.kind);
        let is_car = kind == ModKind::Car;
        // Confirming is forcing the class each car was guessed into.
        let confirmed;
        let op = match op {
            CategoryOp::Confirm => match m.class_auto.as_deref().filter(|_| is_car && m.class_deduced) {
                Some(class) => {
                    confirmed = CategoryOp::Force(class.to_string());
                    &confirmed
                }
                None => continue,
            },
            other => other,
        };
        // A deduced class is no computed class to follow: confirming it is a
        // decision, even when it names the same class.
        let auto: Vec<String> = if is_car {
            m.class_auto.iter().filter(|_| !m.class_auto_deduced).cloned().collect()
        } else {
            m.categories_auto.clone()
        };
        let slot = &mut offered[usize::from(!is_car)];
        if slot.is_none() {
            *slot = Some(vocabulary(&tx, rules, kind).map_err(|e| e.to_string())?);
        }
        let known = slot.as_deref().unwrap_or_default();
        let current = overlay::get_category_decision(&tx, id)
            .map_err(|e| e.to_string())?
            .unwrap_or_else(|| CategoryDecision::new(id));
        let d = decide(is_car, &auto, current, op, known)?;
        overlay::set_category_decision(&tx, &d).map_err(|e| e.to_string())?;
        lay(&tx, rules, id)?;
    }
    tx.commit().map_err(|e| e.to_string())
}

/// What a picker offers for `kind`. A car's are classes: those of the
/// catalogue in its order, then the user's own (named by a decision). A
/// track's are categories: what the rules can produce, then what the user
/// decided on other mods, in the order of Familles › Circuits.
pub fn vocabulary(conn: &Connection, rules: &Rules, kind: ModKind) -> rusqlite::Result<Vec<String>> {
    let decided = overlay::decided_categories(conn)?;
    Ok(match kind {
        ModKind::Car => {
            let cat = crate::car_classes::catalog();
            let mut out: Vec<String> = cat.classes.iter().map(|c| c.id.clone()).collect();
            let own: BTreeSet<String> = decided.classes.into_iter().filter(|c| cat.class(c).is_none()).collect();
            out.extend(own);
            out
        }
        ModKind::Track => {
            let mut out: Vec<String> = Vec::new();
            for c in rules
                .track
                .category_allowlist
                .iter()
                .map(|c| key(c))
                .chain(decided.added)
            {
                if !out.contains(&c) {
                    out.push(c);
                }
            }
            out
        }
    })
}

#[cfg(test)]
mod tests;
