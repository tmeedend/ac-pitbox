//! Development only: replays, in a dev build, the catalogue update a user of
//! the last published version goes through (REGLES§6.2) - the real banner,
//! the real "go back" - without publishing anything. Compiled out of a shipped
//! build (`debug_assertions`), so nothing of it exists for a user.
//!
//! Asked by `PITBOX_REPLAY_PUBLISHED_UPDATE=1` in the environment (see the
//! `tauri (rejeu mise à jour du catalogue)` entry of `.claude/launch.json`).

use std::path::Path;

use crate::catalog_update::{save_state, CatalogState, CatalogTexts, Seen};

const ASKED: &str = "PITBOX_REPLAY_PUBLISHED_UPDATE";

/// The catalogue of the last published version: this one's taxonomy with
/// Street and Race back as the two catch-all families, none of the families
/// added since, Classic reading the vintage tags, and no year rule. An
/// approximation of the published files (the other rules are this build's),
/// good enough to see the families come and go.
pub fn published_texts() -> CatalogTexts {
    const ADDED: [&str; 11] = [
        "muscle",
        "supercar",
        "touring",
        "offroad",
        "kart",
        "misc",
        "gt",
        "hatchback",
        "cup",
        "stockcar",
        "tuner",
    ];
    let mut tax: serde_json::Value = serde_json::from_str(crate::taxonomy::CATALOG).unwrap();
    let families = tax["families"].as_array_mut().unwrap();
    families.retain(|f| !ADDED.contains(&f["id"].as_str().unwrap()));
    families.push(serde_json::json!({"id": "street", "icon": "street", "tags": ["street", "suv"]}));
    families.push(serde_json::json!({"id": "race", "icon": "race", "tags": ["race", "gt3"]}));
    for f in families.iter_mut().filter(|f| f["id"] == "classic") {
        f["tags"] = serde_json::json!([
            "vintage",
            "classic",
            "historic",
            "vintage gt",
            "vintage supercars",
            "vintage touring",
            "vintage racecar",
            "vintage can am"
        ]);
    }
    let mut rules: serde_json::Value = serde_json::from_str(crate::rules::DEFAULT_RULES).unwrap();
    rules["car"].as_object_mut().unwrap().remove("year_to_tag");
    CatalogTexts {
        rules: rules.to_string(),
        taxonomy: tax.to_string(),
        classes: crate::car_classes::CATALOG.to_string(),
    }
}

/// When asked, makes the catalogue the app last saw the published one, with no
/// previous catalogue, no report and no "went back": the startup that follows
/// then sees an update from the published version to this one.
pub fn replay_if_asked(dir: &Path) {
    if std::env::var_os(ASKED).is_none() {
        return;
    }
    let state = CatalogState {
        current: Some(Seen {
            app_version: "0.12.0".into(),
            texts: published_texts(),
        }),
        ..CatalogState::default()
    };
    match save_state(dir, &state) {
        Ok(()) => log::warn!("{ASKED}: replaying the update from the published catalogue"),
        Err(e) => log::warn!("{ASKED}: could not rewrite catalog-state.json: {e}"),
    }
}
