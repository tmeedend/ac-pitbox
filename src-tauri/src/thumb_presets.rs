//! A grid thumbnail preset of the user's as an item of a `.pitbox`
//! (PITBOX§5.8). The presets live in `ui_prefs.json`, whose schema belongs
//! to the frontend (`gridThumbPrefs.svelte.ts`) and which the frontend writes
//! whole: this module decides what arrives, and the frontend adds it to its
//! list, so that no write of the backend's races one of the screen's.

use std::path::Path;

use serde_json::Value;

use crate::share::{Kind, Landed, Outcome, Outgoing};

/// The key of the user's presets in `ui_prefs.json`: a JSON array, as a string.
const KEY: &str = "pitbox.gridThumbs.presets";

/// The user's presets, as saved; none when the file or the key cannot be read.
fn presets_here(config_dir: &Path) -> Vec<Value> {
    crate::ui_prefs::read_store(&config_dir.join("ui_prefs.json"))
        .ok()
        .and_then(|prefs| serde_json::from_str::<Vec<Value>>(prefs.get(KEY)?.as_str()?).ok())
        .unwrap_or_default()
}

fn text<'a>(p: &'a Value, key: &str) -> &'a str {
    p.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// The user's preset `id`. A built-in one is never exported: every Pit Box
/// has it already.
pub fn export_item(config_dir: &Path, id: &str) -> Result<Outgoing, String> {
    let preset = presets_here(config_dir)
        .into_iter()
        .find(|p| text(p, "id") == id && p.get("builtin") != Some(&Value::Bool(true)))
        .ok_or_else(|| crate::errors::SHARE_NOT_EXPORTABLE.to_string())?;
    Outgoing::new(Kind::ThumbPreset, id, text(&preset, "name"), &preset)
}

/// Decides each preset of the file against those here (PITBOX§6), and
/// returns, beside what became of each, the presets for the frontend to add.
pub fn land(config_dir: &Path, presets: Vec<Value>) -> (Vec<Landed>, Vec<Value>) {
    let here = presets_here(config_dir);
    let mut names: Vec<String> = here.iter().map(|p| text(p, "name").to_string()).collect();
    let (mut landed, mut added) = (Vec::new(), Vec::new());
    for mut p in presets {
        if !p.is_object() {
            continue;
        }
        p["builtin"] = Value::Bool(false);
        let outcome = match here.iter().find(|h| text(h, "id") == text(&p, "id")) {
            Some(h) if *h == p => Outcome::AlreadyHere,
            Some(_) => Outcome::Copied,
            None if text(&p, "id").is_empty() => Outcome::Copied,
            None => Outcome::Added,
        };
        if outcome == Outcome::Copied {
            p["id"] = Value::String(format!("u{}", uuid::Uuid::new_v4().simple()));
            let name = crate::naming::numbered(text(&p, "name"), |n| names.iter().any(|x| x == n));
            p["name"] = Value::String(name);
        }
        landed.push(Landed {
            kind: Kind::ThumbPreset,
            id: text(&p, "id").into(),
            name: text(&p, "name").into(),
            outcome,
        });
        if outcome != Outcome::AlreadyHere {
            names.push(text(&p, "name").into());
            added.push(p);
        }
    }
    (landed, added)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// PITBOX§5.8 and §6: a preset of the user's leaves, a built-in one does
    /// not; back here it is already here, and one that differs under the same
    /// id is handed to the frontend as a numbered copy with an id of its own.
    #[test]
    fn a_thumb_preset_travels_and_never_replaces_one() {
        let dir = crate::testutil::temp_dir("share-thumbs");
        let mine = serde_json::json!({ "id": "u1", "name": "Mine", "builtin": false, "template": { "fov": 26 } });
        let presets = serde_json::to_string(&vec![mine.clone()]).unwrap();
        std::fs::write(
            dir.join("ui_prefs.json"),
            serde_json::json!({ KEY: presets }).to_string(),
        )
        .unwrap();

        let item: Value = export_item(&dir, "u1").unwrap().body();
        assert_eq!(item, mine);
        assert!(export_item(&dir, "catalogue").is_err(), "a built-in one stays");

        let (landed, added) = land(&dir, vec![item.clone()]);
        assert_eq!((landed[0].outcome, added.len()), (Outcome::AlreadyHere, 0));

        let mut other = item;
        other["template"]["fov"] = serde_json::json!(40);
        let (landed, added) = land(&dir, vec![other]);
        assert_eq!(landed[0].outcome, Outcome::Copied);
        assert_eq!(added[0]["name"], "Mine (2)");
        assert_ne!(added[0]["id"], "u1", "an id of its own");
    }
}
