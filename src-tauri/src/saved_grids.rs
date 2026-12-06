//! Persistance des grilles d'adversaires enregistrées (§5) — fichier dédié
//! (`saved_grids.json`), écriture synchrone, même patron que
//! `saved_sessions.rs`.
//!
//! **Une grille et une session sont deux objets, pas deux vues du même.** Une
//! session enregistre tout — duo, météo, heure, options — plus une **copie**
//! de sa grille ; une grille n'enregistre que les adversaires, et c'est
//! précisément ce qui la rend rejouable ailleurs : le même plateau GT3 sur dix
//! circuits. La copie n'est pas une commodité d'implémentation : un lien ferait
//! que modifier une grille changerait en silence toutes les sessions qui la
//! citent.
//!
//! Un objet unique ne suffirait pas non plus dans l'autre sens — appliquer une
//! grille à une session **en cours de configuration**, sans perdre la météo,
//! l'heure et le type de session, est le cas réel, et les presets de grille de
//! Content Manager n'ont d'ailleurs aucune session attachée (§6).
//!
//! Structure opaque côté Rust : le schéma (`SavedGrid`, clé = le nom) appartient
//! au frontend (`savedGrids.ts`). Volontairement **pas** rangé par type de
//! session, contrairement aux sessions enregistrées : une grille ne dépend pas
//! du type de course qu'on va faire avec, c'est tout son intérêt.

use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

/// The file, in `app_config_dir`.
pub fn file_in(config_dir: &Path) -> PathBuf {
    config_dir.join("saved_grids.json")
}

fn file(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| file_in(&d))
}

/// An empty object when the file does not exist yet or cannot be read — a
/// first start, or a corrupt file: never blocking.
pub fn load_from(path: &Path) -> serde_json::Value {
    match std::fs::read_to_string(path) {
        Ok(s) => serde_json::from_str(&s).unwrap_or_else(|_| serde_json::json!({})),
        Err(_) => serde_json::json!({}),
    }
}

/// Writes the whole object, synchronously: the call returns once it is on
/// disk (golden rule 6).
pub fn save_to(path: &Path, all: &serde_json::Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(all).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| format!("writing saved_grids.json failed: {e}"))
}

pub fn load(app: &AppHandle) -> serde_json::Value {
    file(app).map_or_else(|| serde_json::json!({}), |path| load_from(&path))
}

pub fn save(app: &AppHandle, all: &serde_json::Value) -> Result<(), String> {
    let path = file(app).ok_or("config folder unavailable")?;
    save_to(&path, all)
}

// --- A grid in a `.pitbox` (PITBOX§5.5) ---------------------------------------

use crate::share::{car_needs, Kind, Landed, Outcome, Outgoing};

/// Who proposed a grid is this machine's affair (MCP§9), not the grid's.
fn without_proposal(mut grid: serde_json::Value) -> serde_json::Value {
    if let Some(map) = grid.as_object_mut() {
        map.remove("proposedBy");
        map.remove("proposedDigest");
    }
    grid
}

/// The cars a grid fields, with their liveries.
fn cars_of(grid: &serde_json::Value) -> Vec<crate::share::CarNeed> {
    let opponents = grid.get("opponents").and_then(|o| o.as_array());
    car_needs(opponents.into_iter().flatten().filter_map(|o| {
        let car = o.get("car_id")?.as_str()?;
        Some((car, o.get("car_skin").and_then(|s| s.as_str())))
    }))
}

/// The grid saved under `name`, as an item; its cars are its requirements.
pub fn export_item(config_dir: &Path, name: &str) -> Result<Outgoing, String> {
    let all = load_from(&file_in(config_dir));
    let grid = all
        .get(name)
        .cloned()
        .ok_or_else(|| crate::errors::SHARE_NOT_EXPORTABLE.to_string())?;
    let grid = without_proposal(grid);
    let mut o = Outgoing::new(Kind::Grid, name, name, &grid)?;
    o.item.requires.cars = cars_of(&grid);
    Ok(o)
}

/// Brings grids in, never replacing one (PITBOX§6): a grid is known by its
/// name, and one that differs from the grid of that name here arrives under
/// a numbered name.
pub fn land(config_dir: &Path, grids: Vec<serde_json::Value>) -> Result<Vec<Landed>, String> {
    let path = file_in(config_dir);
    let mut all = load_from(&path);
    let map = all.as_object_mut().ok_or("saved_grids.json is not an object")?;
    let mut landed = Vec::new();
    for grid in grids {
        // A grid is an object; anything else was not written by Pit Box.
        if !grid.is_object() {
            return Err(crate::errors::SHARE_NOT_A_PITBOX.into());
        }
        let mut grid = without_proposal(grid);
        let name = grid
            .get("name")
            .and_then(|n| n.as_str())
            .unwrap_or_default()
            .to_string();
        let outcome = match map.get(&name) {
            Some(here) if without_proposal(here.clone()) == grid => Outcome::AlreadyHere,
            Some(_) => Outcome::Copied,
            None if name.is_empty() => Outcome::Copied,
            None => Outcome::Added,
        };
        let name = if outcome == Outcome::Copied {
            crate::naming::numbered(&name, |n| map.contains_key(n))
        } else {
            name
        };
        if outcome != Outcome::AlreadyHere {
            grid["name"] = serde_json::Value::String(name.clone());
            map.insert(name.clone(), grid);
        }
        landed.push(Landed {
            kind: Kind::Grid,
            id: name.clone(),
            name,
            outcome,
        });
    }
    if landed.iter().any(|l| l.outcome != Outcome::AlreadyHere) {
        save_to(&path, &all)?;
    }
    Ok(landed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// PITBOX§5.5 and §6: a grid leaves with its cars declared, comes back
    /// already here, and one that differs under the same name arrives as a
    /// numbered copy.
    #[test]
    fn a_grid_travels_and_never_replaces_one() {
        let dir = crate::testutil::temp_dir("share-grid");
        let grid = serde_json::json!({
            "name": "GT3", "savedAt": "2026-01-01T00:00:00Z",
            "opponents": [
                { "car_id": "ks_audi_r8", "car_skin": "red" },
                { "car_id": "ks_audi_r8", "car_skin": null },
            ],
            "proposedBy": "an assistant",
        });
        save_to(&file_in(&dir), &serde_json::json!({ "GT3": grid })).unwrap();

        let out = export_item(&dir, "GT3").unwrap();
        assert_eq!(out.item.requires.cars.len(), 1, "one need per car");
        assert_eq!(out.item.requires.cars[0].skins, vec!["red".to_string()]);
        let body: serde_json::Value = out.body();
        assert!(body.get("proposedBy").is_none(), "the proposal stays here");

        let again = land(&dir, vec![body.clone()]).unwrap();
        assert_eq!(again[0].outcome, Outcome::AlreadyHere);

        let mut other = body;
        other["aggression"] = serde_json::json!(80);
        let copied = land(&dir, vec![other]).unwrap();
        assert_eq!(
            (copied[0].outcome, copied[0].name.as_str()),
            (Outcome::Copied, "GT3 (2)")
        );
        let all = load_from(&file_in(&dir));
        assert_eq!(all["GT3 (2)"]["name"], "GT3 (2)", "the copy names itself");
        assert!(all.get("GT3").is_some(), "the grid here is untouched");
    }
}
