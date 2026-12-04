//! Petits réglages d'interface encore épars (§7.4/§11, vue bibliothèque,
//! vue transversale, import, fiche détail…) — fichier dédié
//! (`ui_prefs.json`), écriture synchrone. Même raison que
//! `session_state.rs`/`saved_sessions.rs`/`library_columns.rs` :
//! `localStorage` n'est pas garanti synchrone sur disque côté WebView2.
//!
//! Structure opaque côté Rust : un objet plat, une clé par réglage, le
//! schéma appartenant entièrement au frontend (`uiPrefs.ts`). Les clés
//! reprennent telles quelles les anciennes clés `localStorage` (déjà
//! préfixées/suffixées correctement côté frontend, `storage.ts`) — migrées en
//! bloc au premier démarrage après la mise à jour, pas une par une.

use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

fn file(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("ui_prefs.json"))
}

/// Objet vide si le fichier n'existe pas encore ou est illisible — premier
/// démarrage, ou fichier corrompu : jamais bloquant.
pub fn load(app: &AppHandle) -> Result<serde_json::Value, String> {
    let path = file(app).ok_or("config folder unavailable")?;
    read_store(&path)
}

/// A whole-object settings file (`ui_prefs.json`, `library_columns.json`), as
/// read before the front end writes it back in full. Empty only when it does
/// not exist yet: a read that fails is an error, never an empty object, since
/// the next save would write that empty object over every setting (golden
/// rule 6). A file that no longer parses is set aside, not lost, and reads as
/// empty - otherwise no setting could ever be saved again.
pub(crate) fn read_store(path: &Path) -> Result<serde_json::Value, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(serde_json::json!({})),
        Err(e) => {
            log::warn!("settings: {} unreadable — {e}", path.display());
            return Err(format!("{}: {e}", path.display()));
        }
    };
    match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(v) if v.is_object() => Ok(v),
        _ => {
            let aside = path.with_extension("corrupt.json");
            log::warn!(
                "settings: {} malformed, set aside as {}",
                path.display(),
                aside.display()
            );
            std::fs::rename(path, &aside).map_err(|e| format!("{}: {e}", path.display()))?;
            Ok(serde_json::json!({}))
        }
    }
}

pub fn save(app: &AppHandle, prefs: &serde_json::Value) -> Result<(), String> {
    let path = file(app).ok_or("dossier de config indisponible")?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(prefs).map_err(|e| e.to_string())?;
    // Journalisé **ici** en plus d'être remonté : un échec d'écriture est une
    // perte de réglage, et c'est la seule trace qui survivra à la fermeture de
    // l'app chez un utilisateur qui rapporte « mes favoris disparaissent ».
    std::fs::write(&path, json).map_err(|e| {
        log::warn!("ui_prefs: écriture de {} échouée — {e}", path.display());
        format!("écriture ui_prefs.json échouée : {e}")
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn round_trips_through_json() {
        let dir = crate::testutil::temp_dir("ui-prefs");
        let path = dir.join("ui_prefs.json");
        let prefs = serde_json::json!({
            "pitbox.view.cars": "table",
            "pitbox.skin.some_car": "{\"id\":\"red\"}",
        });
        let json = serde_json::to_string_pretty(&prefs).unwrap();
        std::fs::write(&path, &json).unwrap();
        let back: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(back["pitbox.view.cars"], "table");
    }

    /// Golden rule 6: a missing file is empty, a malformed one is set aside
    /// and reads empty, a valid one reads as written.
    #[test]
    fn a_settings_file_reads_empty_only_when_missing_or_set_aside() {
        let dir = crate::testutil::temp_dir("ui-prefs-read");
        let path = dir.join("ui_prefs.json");
        assert_eq!(super::read_store(&path).unwrap(), serde_json::json!({}), "first start");

        std::fs::write(&path, r#"{"pitbox.view.cars":"table"}"#).unwrap();
        assert_eq!(super::read_store(&path).unwrap()["pitbox.view.cars"], "table");

        std::fs::write(&path, "{\"pitbox.view.ca").unwrap();
        assert_eq!(super::read_store(&path).unwrap(), serde_json::json!({}), "truncated");
        assert!(!path.exists(), "the malformed file is not left to be overwritten");
        assert_eq!(
            std::fs::read_to_string(dir.join("ui_prefs.corrupt.json")).unwrap(),
            "{\"pitbox.view.ca",
            "set aside as it was"
        );
    }

    /// A read that fails is an error: an empty object would be saved back over
    /// every setting.
    #[test]
    fn an_unreadable_settings_file_is_an_error_not_an_empty_object() {
        let dir = crate::testutil::temp_dir("ui-prefs-unreadable");
        let path = dir.join("ui_prefs.json");
        std::fs::create_dir_all(&path).unwrap(); // a folder: exists, cannot be read as a file
        assert!(super::read_store(&path).is_err());
    }
}
