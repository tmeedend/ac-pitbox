//! Answering a pending batch (MCP§9, 5.2): accepting a line makes it a
//! decision of the user's, ignoring one remembers the refusal, and a batch
//! can be undone in one gesture.
//!
//! **The only code of the connector that changes the library**, and it runs on
//! the user's click, never on the connector's call. A line written is a
//! decision in his own overlay — the taxonomy file, the mod's header
//! correction, the tech sheet — exactly what he would have written by hand
//! (`REGLES§2`), and it records what it replaced so the batch can be taken
//! back. Nothing is written into a mod's own files (golden rule 1).

use std::path::Path;

use pitbox_catalog::taxonomy::family_tag;
use rusqlite::Connection;
use serde_json::Value;

use super::{Batch, CategoryState, LineKind, ModFix, ModUndo, Status, Store, Undo, Was};
use crate::config::AppConfig;
use crate::overlay;
use crate::techsheet::{self, field, Edit};

fn batch_mut<'a>(store: &'a mut Store, id: &str) -> Result<&'a mut Batch, String> {
    store
        .batches
        .iter_mut()
        .find(|b| b.id == id)
        .ok_or_else(|| format!("proposal batch {id} not found"))
}

/// Writes one line into the user's decisions; what it replaced is returned.
fn write_line(dir: &Path, conn: &Connection, kind: &LineKind) -> Result<Undo, String> {
    match kind {
        LineKind::BrandAlias { from, to } => {
            let mut tax = crate::rules::load_taxonomy_in(dir);
            let key = from.trim().to_lowercase();
            let undo = Undo::Alias {
                previous: tax.brand_aliases.set.insert(key.clone(), to.clone()),
                was_removed: tax.brand_aliases.removed.remove(&key),
            };
            crate::rules::save_taxonomy_in(dir, tax)?;
            Ok(undo)
        }
        LineKind::CountryAlias { from, to } => {
            let mut tax = crate::rules::load_taxonomy_in(dir);
            let key = from.trim().to_lowercase();
            let undo = Undo::Alias {
                previous: tax.country_aliases.set.insert(key.clone(), to.clone()),
                was_removed: tax.country_aliases.removed.remove(&key),
            };
            crate::rules::save_taxonomy_in(dir, tax)?;
            Ok(undo)
        }
        LineKind::FamilyTag { tag, family } => {
            let mut tax = crate::rules::load_taxonomy_in(dir);
            let previous = tax.families.tags.insert(family_tag(tag), family.clone());
            crate::rules::save_taxonomy_in(dir, tax)?;
            Ok(Undo::Tag { previous })
        }
        LineKind::ModFix(fix) => write_mod_fix(conn, dir, fix).map(Undo::Mod),
        LineKind::NameRule {
            name_contains,
            whole_word,
            add,
        } => {
            let path = dir.join("rules-overlay.json");
            let catalog = crate::rules::default_rules();
            let mut o = crate::rule_overlay::normalized(crate::rule_overlay::load_or_migrate(&path, None), &catalog);
            let known: Vec<Option<String>> = o.name_to_tag.own.iter().map(|r| r.id.clone()).collect();
            o.name_to_tag.own.insert(
                0,
                pitbox_catalog::rules::NameToTag {
                    id: None,
                    name_contains: name_contains.clone(),
                    whole_word: *whole_word,
                    add: add.clone(),
                },
            );
            // The overlay gives the new rule its `own-N`: the one id not known before.
            let o = crate::rule_overlay::normalized(o, &catalog);
            let id = o
                .name_to_tag
                .own
                .iter()
                .find_map(|r| r.id.clone().filter(|id| !known.contains(&Some(id.clone()))))
                .ok_or("the new rule has no id")?;
            crate::rule_overlay::save(&path, &o)?;
            Ok(Undo::Rule { id })
        }
        LineKind::NewFamily {
            family_id: id,
            name,
            icon,
            tags,
        } => {
            let mut tax = crate::rules::load_taxonomy_in(dir);
            tax.families.created.push(pitbox_catalog::taxonomy::CategoryFamily {
                id: id.clone(),
                name: Some(name.clone()),
                icon: Some(icon.clone()),
                tags: tags.clone(),
            });
            crate::rules::save_taxonomy_in(dir, tax)?;
            Ok(Undo::Family { id: id.clone() })
        }
    }
}

fn write_mod_fix(conn: &Connection, dir: &Path, fix: &ModFix) -> Result<ModUndo, String> {
    let id = fix.mod_id.as_str();
    let mut undo = ModUndo::default();
    if let Some(brand) = &fix.brand {
        let row = overlay::get_mod(conn, id)
            .map_err(|e| e.to_string())?
            .ok_or(crate::errors::MOD_NOT_FOUND)?;
        undo.brand_user = Some(Was { was: row.brand_user });
        // Already the library's own spelling (checked at proposal time).
        crate::brands::set_user_brand(conn, id, Some(brand), |b| Some(b.to_string()))?;
    }
    let mut edits = Vec::new();
    for (name, value, slot) in [
        (field::COUNTRY, fix.country.clone().map(Value::from), &mut undo.country),
        (field::YEAR, fix.year.map(Value::from), &mut undo.year),
    ] {
        if let Some(v) = value {
            *slot = Some(Was {
                was: techsheet::user_decision(conn, id, name).map_err(|e| e.to_string())?,
            });
            edits.push(Edit {
                field: name.to_string(),
                value: v,
                revert: false,
            });
        }
    }
    techsheet::save_user(conn, id, edits)?;
    if fix.family.is_some() || !fix.add_categories.is_empty() || !fix.remove_categories.is_empty() {
        let mut d = overlay::get_category_decision(conn, id)
            .map_err(|e| e.to_string())?
            .unwrap_or(overlay::CategoryDecision {
                mod_id: id.to_string(),
                ..Default::default()
            });
        undo.decision = Some(Was {
            was: Some(CategoryState {
                forced: d.forced.clone(),
                class_forced: d.class_forced.clone(),
                added: d.added.clone(),
                removed: d.removed.clone(),
            }),
        });
        if let Some(family) = &fix.family {
            let rules = crate::rules::load_from_dir(dir);
            let tag = rules
                .car
                .category_families
                .iter()
                .find(|f| &f.id == family)
                .and_then(|f| f.tags.first())
                .ok_or_else(|| format!("family {family} has no tag"))?;
            d.forced = Some(format!("#{}", family_tag(tag)));
        }
        for c in &fix.add_categories {
            if !d.added.contains(c) {
                d.added.push(c.clone());
            }
            d.removed.retain(|r| r != c);
        }
        for c in &fix.remove_categories {
            if !d.removed.contains(c) {
                d.removed.push(c.clone());
            }
            d.added.retain(|a| a != c);
        }
        overlay::set_category_decision(conn, &d).map_err(|e| e.to_string())?;
    }
    Ok(undo)
}

/// Puts back what a line replaced.
fn undo_line(dir: &Path, conn: &Connection, kind: &LineKind, undo: &Undo) -> Result<(), String> {
    match (kind, undo) {
        (LineKind::BrandAlias { from, .. }, Undo::Alias { previous, was_removed }) => {
            let mut tax = crate::rules::load_taxonomy_in(dir);
            restore_map(&mut tax.brand_aliases, from, previous, *was_removed);
            crate::rules::save_taxonomy_in(dir, tax).map(drop)
        }
        (LineKind::CountryAlias { from, .. }, Undo::Alias { previous, was_removed }) => {
            let mut tax = crate::rules::load_taxonomy_in(dir);
            restore_map(&mut tax.country_aliases, from, previous, *was_removed);
            crate::rules::save_taxonomy_in(dir, tax).map(drop)
        }
        (LineKind::FamilyTag { tag, .. }, Undo::Tag { previous }) => {
            let mut tax = crate::rules::load_taxonomy_in(dir);
            match previous {
                Some(p) => tax.families.tags.insert(family_tag(tag), p.clone()),
                None => tax.families.tags.remove(&family_tag(tag)),
            };
            crate::rules::save_taxonomy_in(dir, tax).map(drop)
        }
        (LineKind::ModFix(fix), Undo::Mod(u)) => undo_mod_fix(conn, &fix.mod_id, u),
        (LineKind::NameRule { .. }, Undo::Rule { id }) => {
            let path = dir.join("rules-overlay.json");
            let catalog = crate::rules::default_rules();
            let mut o = crate::rule_overlay::normalized(crate::rule_overlay::load_or_migrate(&path, None), &catalog);
            o.name_to_tag.own.retain(|r| r.id.as_ref() != Some(id));
            crate::rule_overlay::save(&path, &o)
        }
        (LineKind::NewFamily { .. }, Undo::Family { id }) => {
            let mut tax = crate::rules::load_taxonomy_in(dir);
            tax.families.created.retain(|f| &f.id != id);
            crate::rules::save_taxonomy_in(dir, tax).map(drop)
        }
        _ => Err("a line and its undo do not match".into()),
    }
}

fn restore_map(
    map: &mut pitbox_catalog::taxonomy::MapOverlay,
    from: &str,
    previous: &Option<String>,
    was_removed: bool,
) {
    let key = from.trim().to_lowercase();
    match previous {
        Some(p) => map.set.insert(key.clone(), p.clone()),
        None => map.set.remove(&key),
    };
    if was_removed {
        map.removed.insert(key);
    }
}

fn undo_mod_fix(conn: &Connection, id: &str, u: &ModUndo) -> Result<(), String> {
    if let Some(Was { was }) = &u.brand_user {
        overlay::set_brand_user(conn, id, was.as_deref()).map_err(|e| e.to_string())?;
    }
    let mut edits = Vec::new();
    for (name, slot) in [(field::COUNTRY, &u.country), (field::YEAR, &u.year)] {
        if let Some(Was { was }) = slot {
            edits.push(match was {
                Some(v) => Edit {
                    field: name.to_string(),
                    value: v.clone(),
                    revert: false,
                },
                None => Edit {
                    field: name.to_string(),
                    value: Value::Null,
                    revert: true,
                },
            });
        }
    }
    techsheet::save_user(conn, id, edits)?;
    if let Some(Was { was }) = &u.decision {
        let CategoryState {
            forced,
            class_forced,
            added,
            removed,
        } = was.clone().unwrap_or_default();
        overlay::set_category_decision(
            conn,
            &overlay::CategoryDecision {
                mod_id: id.to_string(),
                forced,
                class_forced,
                added,
                removed,
            },
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// What the library is classified with changed: every mod is read again, once
/// per answer however many lines it held.
fn reharmonize(dir: &Path, conn: &Connection, cfg: &AppConfig) {
    let rules = crate::rules::load_from_dir(dir);
    if let Err(e) = crate::harmonize::harmonize_all(conn, cfg, &rules) {
        log::warn!("proposals: the library was not re-harmonised ({e})");
    }
}

/// Accepts the lines `ids` of a batch (all its pending lines when `None`): each
/// becomes a decision of the user's. A line that cannot be written stays
/// pending and its error is returned, after the others were applied.
pub fn accept(
    dir: &Path,
    conn: &Connection,
    cfg: &AppConfig,
    batch: &str,
    ids: Option<&[u32]>,
) -> Result<usize, String> {
    let mut store = super::load(dir);
    let b = batch_mut(&mut store, batch)?;
    b.touched = true;
    let (mut done, mut first_error) = (0, None);
    for line in b.lines.iter_mut().filter(|l| l.status == Status::Pending) {
        if ids.is_some_and(|ids| !ids.contains(&line.id)) {
            continue;
        }
        match write_line(dir, conn, &line.kind) {
            Ok(undo) => {
                line.status = Status::Accepted;
                line.undo = Some(undo);
                done += 1;
            }
            Err(e) => {
                log::warn!("proposals: line {} not applied ({e})", line.id);
                first_error.get_or_insert(e);
            }
        }
    }
    super::save(dir, &store)?;
    if done > 0 {
        reharmonize(dir, conn, cfg);
    }
    match first_error {
        Some(e) if done == 0 => Err(e),
        _ => Ok(done),
    }
}

/// Ignores the lines `ids`: the refusal is remembered, so the same proposal
/// does not come back (TAXO§7.2) — as the brand and country tables do.
pub fn ignore(dir: &Path, batch: &str, ids: &[u32]) -> Result<(), String> {
    let mut store = super::load(dir);
    let b = batch_mut(&mut store, batch)?;
    b.touched = true;
    let mut tax = crate::rules::load_taxonomy_in(dir);
    for line in b
        .lines
        .iter_mut()
        .filter(|l| l.status == Status::Pending && ids.contains(&l.id))
    {
        line.status = Status::Ignored;
        match &line.kind {
            LineKind::BrandAlias { from, to } => tax.ignored_brand_merges.push(format!("{from} → {to}")),
            LineKind::CountryAlias { from, .. } => tax.ignored_countries.push(from.clone()),
            _ => {}
        }
    }
    crate::rules::save_taxonomy_in(dir, tax)?;
    super::save(dir, &store)
}

/// Takes a batch back: every accepted line is undone, newest first, and the
/// batch leaves the file.
pub fn cancel(dir: &Path, conn: &Connection, cfg: &AppConfig, batch: &str) -> Result<usize, String> {
    let mut store = super::load(dir);
    let at = store
        .batches
        .iter()
        .position(|b| b.id == batch)
        .ok_or_else(|| format!("proposal batch {batch} not found"))?;
    let mut undone = 0;
    for line in store.batches[at].lines.iter().rev() {
        let (Status::Accepted, Some(undo)) = (line.status, &line.undo) else {
            continue;
        };
        undo_line(dir, conn, &line.kind, undo)?;
        undone += 1;
    }
    store.batches.remove(at);
    super::save(dir, &store)?;
    if undone > 0 {
        reharmonize(dir, conn, cfg);
    }
    Ok(undone)
}

/// Closes a batch without undoing anything: what was accepted stays.
pub fn close(dir: &Path, batch: &str) -> Result<(), String> {
    let mut store = super::load(dir);
    store.batches.retain(|b| b.id != batch);
    super::save(dir, &store)
}
