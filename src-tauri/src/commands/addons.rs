//! Commandes des add-ons (§8) : contenu de base Kunos, skins, skins de
//! circuit, sons et apps Python/Lua.

use super::prelude::*;

/// Indexe le contenu de base Kunos présent dans content/ (§8.1).
///
/// `reset_user_edits` : efface aussi ce que l'utilisateur a saisi sur ce
/// contenu (§5bis.3). Absent = préserver, le seul défaut acceptable — c'est le
/// contraire qui était fait, et il perdait un renommage sans prévenir.
#[tauri::command]
pub fn index_stock_content(app: AppHandle, db: State<Db>, reset_user_edits: Option<bool>) -> Result<usize, String> {
    let cfg = crate::config::load(&app);
    let rules = crate::rules::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::stock::index_stock_content(&conn, &cfg, &rules, reset_user_edits.unwrap_or(false))
}

/// Sous-éléments rattachés à une entité (skins/sons d'une voiture, §8.3).
#[tauri::command]
pub fn list_sub_mods(db: State<Db>, parent_id: String) -> Result<Vec<crate::overlay::SubModRow>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::overlay::list_subs_for_parent(&conn, &parent_id).map_err(|e| e.to_string())
}

/// Tous les sous-éléments d'un type, pour la vue transversale (§8.3) —
/// taille sur disque incluse (regroupements pesés côté UI).
#[tauri::command]
pub fn list_subs_by_type(
    app: AppHandle,
    db: State<Db>,
    sub_type: String,
) -> Result<Vec<crate::overlay::SubModRow>, String> {
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::submods::list_by_type_sized(&conn, &cfg, &sub_type).map_err(|e| e.to_string())
}

/// Reconnaît les skins de circuit fournis avec le contenu initial du mod
/// (§8, lecture live du disque, best-effort) — à appeler avant de lister
/// les skins d'un circuit pour qu'ils y apparaissent.
#[tauri::command]
pub fn sync_track_skins(app: AppHandle, db: State<Db>, track_id: String) -> Result<(), String> {
    // No `GameWrite` here: it reads the game and writes the database only. The
    // session column calls it at every start, so counting it made the game
    // folder index stale before anyone could look at it (DOSSIER§5.4).
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::submods::sync_bundled_track_skins(&conn, &cfg, &track_id);
    Ok(())
}

/// Skins de circuit actuellement actifs (§8, plusieurs possibles).
#[tauri::command]
pub fn list_active_track_skins(db: State<Db>, track_id: String) -> Result<Vec<String>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    Ok(crate::submods::list_active_track_skins(&conn, &track_id))
}

/// Skins de circuit avec image de prévisualisation résolue, pour le
/// sélecteur multi-choix de la barre latérale (§8).
#[tauri::command]
pub fn list_track_skin_options(
    app: AppHandle,
    db: State<Db>,
    track_id: String,
) -> Result<Vec<crate::submods::TrackSkinOption>, String> {
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    Ok(crate::submods::list_track_skin_options(&conn, &cfg, &track_id))
}

/// Active/désactive un skin de circuit (§8, pas exclusif).
#[tauri::command]
pub fn set_track_skin_active(
    app: AppHandle,
    db: State<Db>,
    track_id: String,
    skin_name: String,
    active: bool,
) -> Result<(), String> {
    let _game_write = crate::gamestate::GameWrite::begin();
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::submods::set_track_skin_active(&conn, &cfg, &track_id, &skin_name, active)
}

/// Active un mod de son (bascule exclusive du sfx/, §8.3).
#[tauri::command]
pub fn activate_sound(app: AppHandle, db: State<Db>, sub_id: String) -> Result<(), String> {
    let _game_write = crate::gamestate::GameWrite::begin();
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::submods::activate_sound(&conn, &cfg, &sub_id)
}

/// Auditions one entry of the "engine sound" list, deploying nothing.
///
/// `sub_id` at `null` means the stock sound. Never touches `content/`:
/// `activate_sound` is what deploys, and the two must not be confused.
///
/// **`async` is mandatory**, for the reason spelled out on
/// `audition_engine_native` just below. Decoding a bank and hunting its idle by
/// autocorrelation takes as long as it takes, and that time must not be taken
/// out of the main thread.
#[tauri::command]
pub async fn audition_engine_sound(
    app: AppHandle,
    db: State<'_, Db>,
    parent_id: String,
    sub_id: Option<String>,
) -> Result<crate::enginesound::EngineClip, String> {
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::enginesound::audition(&conn, &cfg, &parent_id, sub_id.as_deref())
}

/// Auditions one entry through the **game's own FMOD engine** (§4.1).
///
/// Returns an error — never shown — when the native path is unavailable: no
/// Assetto Corsa configured, DLLs missing, no engine event in any `GUIDs.txt`.
/// That is the caller's signal to fall back on `audition_engine_sound`, which
/// decodes a sample itself. The two paths coexist; the fallback is not a fault.
///
/// Like `audition_engine_sound`, never touches `content/`.
///
/// **`async` is not decorative here.** A Tauri command declared `fn` runs on
/// the **main thread**, hence inside the window's message loop — and this one
/// takes its time: reading the `GUIDs.txt`, decrypting `data.acd`, sometimes
/// parsing the whole bank, then `engine.play()`, which waits for the FMOD
/// thread, which is itself waiting for sample data. Real bug: the app went
/// unclickable for several seconds on the second audition while the ignition
/// key kept spinning — WebView2 composes in another process, so the animation
/// outlives the frozen clicks and hides the very symptom it should betray.
#[cfg(windows)]
#[tauri::command]
pub async fn audition_engine_native(
    app: AppHandle,
    db: State<'_, Db>,
    engine: State<'_, crate::fmod::engine::FmodEngineHandle>,
    parent_id: String,
    sub_id: Option<String>,
    interior: Option<bool>,
    rev: Option<f32>,
) -> Result<NativeAudition, String> {
    let cfg = crate::config::load(&app);
    let view = if interior.unwrap_or(false) {
        crate::fmod::guids::EngineView::Interior
    } else {
        crate::fmod::guids::EngineView::Exterior
    };
    let target = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        // Failures past this point are logged by the FMOD thread; this one
        // happens before it is even asked, and an installed app has no console
        // for the interface's own note.
        crate::enginesound::native_target(&conn, &cfg, &parent_id, sub_id.as_deref(), view).inspect_err(|e| {
            log::warn!("fmod: no native audition for {parent_id} ({sub_id:?}), falling back to the decoder: {e}")
        })?
    };
    let rev_ceiling = target.rev_ceiling;
    let idle_rev = target.idle_rev;
    let play = engine.play(crate::fmod::engine::PlayRequest {
        ac_root: target.ac_root,
        bank: target.bank,
        guid: target.guid,
        event_path: target.event_path,
        // **This** car's idle, estimated by `enginesound::idle_rev`: a flat
        // 900 rpm for everyone was out by a factor of four on a Formula 1,
        // which would not even run at that speed.
        rev: rev.unwrap_or(idle_rev),
        // The slider has not moved yet, so start on the holding value — the one
        // the model settles back to on its own the moment the slider is let go.
        // Starting at 0 would put an audible swell in the first tenth of a
        // second, meaning nothing at all.
        throttle: crate::fmod::engine::HOLD_THROTTLE,
        rev_ceiling,
        reverb_wet_db: crate::fmod::engine::DEFAULT_REVERB_WET_DB,
        limiter_guid: target.limiter_guid,
        limiter_rev: target.limiter_rev,
        ignition_guid: target.ignition_guid,
        idle_rev,
        other_view: target
            .other_view
            .map(|(event_path, guid)| crate::fmod::engine::SwitchRequest { guid, event_path }),
    })?;
    Ok(NativeAudition {
        play,
        // **The bottom of the slider is the idle, not below it.** Going under
        // the idle reveals no further sound: an engine would stall there, and
        // the bank only has its idle loop pitched down. Set at the idle, the
        // bottom of the travel becomes useful instead — it is where lifting off
        // the throttle lands (FMOD§6quater).
        rev_floor: idle_rev.max(crate::enginesound::REV_FLOOR),
        rev_ceiling,
        rev_start: rev
            .unwrap_or(idle_rev)
            .clamp(idle_rev.max(crate::enginesound::REV_FLOOR), rev_ceiling.max(idle_rev)),
    })
}

/// What the native audition hands back to the interface: the thread's report,
/// plus the slider's range, which comes from the car and not from the event.
#[cfg(windows)]
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeAudition {
    #[serde(flatten)]
    pub play: crate::fmod::engine::PlayReport,
    pub rev_floor: f32,
    pub rev_ceiling: f32,
    pub rev_start: f32,
}

/// Règle le régime de l'écoute en cours. Sans effet si rien ne joue.
#[cfg(windows)]
#[tauri::command]
pub fn set_audition_rev(engine: State<crate::fmod::engine::FmodEngineHandle>, rev: f32) {
    engine.set_rev(rev);
}

/// Reports the mouse button being held down on the rev slider, or released.
///
/// Sent apart from the engine speed because it answers what a movement cannot:
/// what a STILL slider means. Held still, button down, is an engine held ON the
/// throttle - without it, that stillness read as "slider put down" and the sound
/// settled back to the off-throttle layers under a motionless hand. A slider
/// being dragged keeps saying what it always said (FMOD§6quater), the button
/// included: down is a lift-off, which is the deceleration.
#[cfg(windows)]
#[tauri::command]
pub fn set_audition_pedal(engine: State<crate::fmod::engine::FmodEngineHandle>, down: bool) {
    engine.set_pedal(down);
}

/// Déplace l'oreille autour de la voiture, en degrés et en mètres.
///
/// Branché sur l'orbite de l'aperçu 3D : l'événement moteur d'AC est spatialisé
/// et expose `Event Cone Angle` en paramètre automatique, donc c'est FMOD qui
/// change le timbre entre l'avant et l'arrière — on ne fait que dire où on se
/// trouve. Envoyé sans réponse : ça suit une caméra qu'on fait tourner.
#[cfg(windows)]
#[tauri::command]
pub fn set_audition_listener(
    engine: State<crate::fmod::engine::FmodEngineHandle>,
    azimuth: f32,
    elevation: f32,
    distance: f32,
) {
    engine.set_listener(crate::fmod::engine::Listener {
        azimuth,
        elevation,
        distance,
    });
}

/// Lance ou coupe les coups d'accélérateur (FMOD§6bis) : quelques secondes de
/// ralenti, puis une rafale de brefs coups de gaz, en boucle.
#[cfg(windows)]
#[tauri::command]
pub fn set_audition_showcase(engine: State<crate::fmod::engine::FmodEngineHandle>, on: bool) {
    engine.set_showcase(on);
}

/// Coupe l'écoute native. Sans effet si rien ne joue.
#[cfg(windows)]
#[tauri::command]
pub fn stop_audition_native(engine: State<crate::fmod::engine::FmodEngineHandle>) {
    engine.stop();
}

/// Switches the audition under way between the exterior and the interior
/// engine event, without restarting it (FMOD§6octies): same speed, no starter.
/// Rejects when nothing is playing or the other view cannot be played — the
/// audition then carries on as it was.
#[cfg(windows)]
#[tauri::command]
pub async fn switch_audition_view(
    app: AppHandle,
    db: State<'_, Db>,
    engine: State<'_, crate::fmod::engine::FmodEngineHandle>,
    parent_id: String,
    sub_id: Option<String>,
    interior: bool,
) -> Result<crate::fmod::engine::PlayReport, String> {
    let cfg = crate::config::load(&app);
    let view = if interior {
        crate::fmod::guids::EngineView::Interior
    } else {
        crate::fmod::guids::EngineView::Exterior
    };
    let (event_path, guid) = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        crate::enginesound::engine_event(&conn, &cfg, &parent_id, sub_id.as_deref(), view)
            .inspect_err(|e| log::warn!("fmod: no {view:?} engine event for {parent_id} ({sub_id:?}): {e}"))?
    };
    engine.switch_event(crate::fmod::engine::SwitchRequest { guid, event_path })
}

/// Puts the ear in the driver's seat (interior view): a point in the car's
/// space, the car's centre at the origin, and where the head is turned, in
/// degrees. Sent without an answer, like `set_audition_listener`.
#[cfg(windows)]
#[tauri::command]
pub fn set_audition_head(
    engine: State<crate::fmod::engine::FmodEngineHandle>,
    position: [f32; 3],
    yaw: f32,
    pitch: f32,
) {
    engine.set_listener(crate::fmod::engine::Ear::Head(crate::fmod::engine::HeadListener {
        position,
        yaw,
        pitch,
    }));
}

/// Fiche d'un mod de son : ce qu'il vise, ce qu'il pèse, et ce que son bank
/// contient réellement (§8). Tout est lu à la demande — rien de ce qui décrit
/// un fichier n'est mémorisé en base, il peut changer sous nos pieds.
#[tauri::command]
pub async fn sound_detail(app: AppHandle, sub_id: String) -> Result<crate::enginesound::SoundDetail, String> {
    read_off_window(app, move |conn, cfg| crate::enginesound::detail(conn, cfg, &sub_id)).await
}

/// Fiche d'une livrée (§8.3), voiture ou circuit : ce qu'elle habille, ce
/// qu'elle pèse, ses fichiers, et si le jeu la voit. Lue à la demande pour la
/// même raison que la fiche d'un son — un dossier de livrée change sous nos
/// pieds, rien de tout cela n'a sa place en base.
#[tauri::command]
pub async fn skin_detail(app: AppHandle, sub_id: String) -> Result<crate::submods::SkinDetail, String> {
    read_off_window(app, move |conn, cfg| crate::submods::skin_detail(conn, cfg, &sub_id)).await
}

/// Ouvre le dossier stocké d'une livrée dans l'explorateur.
#[tauri::command]
pub fn open_skin_folder(app: AppHandle, db: State<Db>, sub_id: String) -> Result<(), String> {
    let cfg = crate::config::load(&app);
    let dir = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        crate::submods::skin_folder(&conn, &cfg, &sub_id)?
    };
    app.opener()
        .open_path(dir.display().to_string(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// Saisit l'auteur d'un mod de son. Vide efface.
#[tauri::command]
pub fn set_sound_author(db: State<Db>, sub_id: String, author: Option<String>) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::overlay::set_sub_author(&conn, &sub_id, author.as_deref()).map_err(|e| e.to_string())
}

// Les cinq commandes de ressources ci-dessous sont le quatrième exemplaire du
// même quintuplet (mods, apps, packs, sons). La duplication est assumée pour
// rester cohérente avec l'existant plutôt que d'entamer ici un refactor non
// demandé ; le regroupement — un jeu de commandes prenant la portée en
// paramètre, ou un `ResourcesBlock` prenant ses fonctions plutôt qu'un nom de
// source — mérite son propre commit.

/// Fichiers annexes d'un mod de son (§4.5.2) : notice, changelog livrés à côté
/// du dossier `sfx/`.
#[tauri::command]
pub fn list_sound_resources(
    app: AppHandle,
    db: State<Db>,
    sub_id: String,
) -> Result<Vec<crate::resources::ResourceFile>, String> {
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    Ok(crate::resources::list_resources(&crate::enginesound::resources_dir(
        &conn, &cfg, &sub_id,
    )?))
}

/// Ouvre une annexe de mod de son avec l'application par défaut de l'OS.
#[tauri::command]
pub fn open_sound_resource(app: AppHandle, db: State<Db>, sub_id: String, rel_path: String) -> Result<(), String> {
    let cfg = crate::config::load(&app);
    let dir = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        crate::enginesound::resources_dir(&conn, &cfg, &sub_id)?
    };
    let path = crate::resources::resolve_resource_path(&dir, &rel_path)?;
    app.opener()
        .open_path(path.display().to_string(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// Chemin absolu d'une annexe de mod de son, pour l'afficher via `asset://`.
#[tauri::command]
pub fn get_sound_resource_path(
    app: AppHandle,
    db: State<Db>,
    sub_id: String,
    rel_path: String,
) -> Result<String, String> {
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let dir = crate::enginesound::resources_dir(&conn, &cfg, &sub_id)?;
    Ok(crate::resources::resolve_resource_path(&dir, &rel_path)?
        .display()
        .to_string())
}

/// Contenu brut d'une annexe de mod de son, pour la prévisualisation.
#[tauri::command]
pub fn read_sound_resource(
    app: AppHandle,
    db: State<Db>,
    sub_id: String,
    rel_path: String,
) -> Result<tauri::ipc::Response, String> {
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let dir = crate::enginesound::resources_dir(&conn, &cfg, &sub_id)?;
    Ok(tauri::ipc::Response::new(crate::resources::read_resource(
        &dir, &rel_path,
    )?))
}

/// Restaure le son d'origine d'une voiture (§8.3).
#[tauri::command]
pub fn restore_sound(app: AppHandle, db: State<Db>, parent_id: String) -> Result<(), String> {
    let _game_write = crate::gamestate::GameWrite::begin();
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::submods::restore_sound(&conn, &cfg, &parent_id)
}

/// Supprime proprement un sous-élément (skin/son) : junction + fichiers + overlay (§8.3).
#[tauri::command]
pub fn delete_sub_mod(app: AppHandle, db: State<Db>, id: String) -> Result<(), String> {
    let _game_write = crate::gamestate::GameWrite::begin();
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::submods::remove_sub(&conn, &cfg, &id)
}

/// Supprime proprement une app : junction + fichiers + overlay (§8.4).
#[tauri::command]
pub fn delete_app(app: AppHandle, db: State<Db>, id: String) -> Result<(), String> {
    let _game_write = crate::gamestate::GameWrite::begin();
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::apps::remove_app(&conn, &cfg, &id)
}

/// Liste les apps (Python ou Lua/CSP) avec leur état d'activation (§8.4).
#[tauri::command]
pub async fn list_apps(app: AppHandle) -> Result<Vec<crate::apps::AppItem>, String> {
    read_off_window(app, crate::apps::list_apps).await
}

/// Active une app (junction vers apps/python/ ou apps/lua/ selon le langage
/// détecté, §8.4).
#[tauri::command]
pub fn activate_app(app: AppHandle, db: State<Db>, id: String) -> Result<(), String> {
    let _game_write = crate::gamestate::GameWrite::begin();
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::apps::activate_app(&conn, &cfg, &id)
}

/// Désactive une app (§8.4).
#[tauri::command]
pub fn deactivate_app(app: AppHandle, db: State<Db>, id: String) -> Result<(), String> {
    let _game_write = crate::gamestate::GameWrite::begin();
    let cfg = crate::config::load(&app);
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    crate::apps::deactivate_app(&conn, &cfg, &id)
}

/// Ouvre le dossier bibliothèque d'une app dans l'explorateur (même schéma
/// que `open_mod_folder` : chemin résolu côté serveur, pas de scope ACL large
/// à ouvrir sur le plugin opener).
#[tauri::command]
pub fn open_app_folder(app: AppHandle, db: State<Db>, id: String) -> Result<(), String> {
    let cfg = crate::config::load(&app);
    let path = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        crate::apps::app_folder_path(&conn, &cfg, &id)?
    };
    app.opener()
        .open_path(path.display().to_string(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// Liste les fichiers annexes d'une app (§4.5.2, même mécanisme que les mods
/// voiture/circuit) — lue en direct sur disque à chaque appel, jamais
/// mémorisée en base.
#[tauri::command]
pub fn list_app_resources(app: AppHandle, id: String) -> Result<Vec<crate::resources::ResourceFile>, String> {
    let cfg = crate::config::load(&app);
    let library = cfg.library_path.ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    Ok(crate::resources::list_resources(&crate::resources::resources_dir_for(
        &library,
        "apps",
        &[&id],
    )))
}

/// Ouvre un fichier annexe d'une app avec l'application par défaut de l'OS
/// (§4.5.2). `rel_path` résolu et validé côté serveur (garde-fou anti-traversée).
#[tauri::command]
pub fn open_app_resource(app: AppHandle, id: String, rel_path: String) -> Result<(), String> {
    let cfg = crate::config::load(&app);
    let library = cfg.library_path.ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    let dir = crate::resources::resources_dir_for(&library, "apps", &[&id]);
    let path = crate::resources::resolve_resource_path(&dir, &rel_path)?;
    app.opener()
        .open_path(path.display().to_string(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// Chemin absolu d'une ressource d'app, pour l'afficher via `asset://`
/// (§4.5.2, prévisualisation des images) — jumeau de
/// `get_mod_resource_path`. Le front ne construit jamais ce chemin lui-même :
/// il passe par ici pour bénéficier du garde-fou anti-traversée.
#[tauri::command]
pub fn get_app_resource_path(app: AppHandle, id: String, rel_path: String) -> Result<String, String> {
    let cfg = crate::config::load(&app);
    let library = cfg.library_path.ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    let dir = crate::resources::resources_dir_for(&library, "apps", &[&id]);
    Ok(crate::resources::resolve_resource_path(&dir, &rel_path)?
        .display()
        .to_string())
}

/// Contenu brut d'une ressource d'app, pour la prévisualisation dans la fiche
/// (§4.5.2) — jumeau de `read_mod_resource`, mêmes garde-fous et même plafond.
#[tauri::command]
pub fn read_app_resource(app: AppHandle, id: String, rel_path: String) -> Result<tauri::ipc::Response, String> {
    let cfg = crate::config::load(&app);
    let library = cfg.library_path.ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    let dir = crate::resources::resources_dir_for(&library, "apps", &[&id]);
    Ok(tauri::ipc::Response::new(crate::resources::read_resource(
        &dir, &rel_path,
    )?))
}

/// Ce qu'une app installe hors de son dossier `apps/<langue>/<id>` (§4.5.3) —
/// onglet « Ajouts au jeu » de sa fiche. Une app en a autant qu'une voiture :
/// configs CSP, textures, fichiers de `cfg/` livrés à côté de son dossier.
#[tauri::command]
pub async fn list_app_extras(app: AppHandle, id: String) -> Result<Vec<crate::extras::ExtraFile>, String> {
    read_off_window(app, move |conn, cfg| {
        Ok(crate::extras::list(conn, cfg, crate::extras::OwnerKind::App, &id))
    })
    .await
}
