//! What is left of the native 3D preview (`acShowroom.exe`), which the sheet no
//! longer opens (SESSION§4): the repair of a `video.ini` that an old version of
//! Pit Box changed for it. What was tried is in
//! `docs/showroom-3d-preview-research.md`.
use std::fs;

/// Nom de la sauvegarde `video.ini` laissée par les versions de Pit Box qui
/// forçaient le mode fenêtré. Plus jamais écrite ; seulement restaurée (voir
/// `restore_orphaned_video_ini`).
const LEGACY_BACKUP_NAME: &str = "video.ini.pitbox-backup";

/// Restaure `video.ini` si une sauvegarde d'une **ancienne** version de Pit Box
/// traîne encore (l'aperçu intégré forçait le mode fenêtré 1280×720 et le
/// filtre `photographic`). Appelé une fois au démarrage : sans lui, un
/// utilisateur dont la session d'aperçu s'était mal terminée resterait coincé
/// avec ces réglages dans le vrai jeu. No-op dans tous les autres cas.
pub fn restore_orphaned_video_ini() {
    let Some(documents) = dirs::document_dir() else { return };
    let dir = documents.join("Assetto Corsa").join("cfg");
    let backup = dir.join(LEGACY_BACKUP_NAME);
    if !backup.exists() {
        return;
    }
    if let Ok(original) = fs::read_to_string(&backup) {
        if fs::write(dir.join("video.ini"), original).is_ok() {
            let _ = fs::remove_file(&backup);
        }
    }
}
