//! Commandes de session (§8) : météo, lancement via Content Manager et
//! aperçu 3D natif.

use super::prelude::*;

/// Météos installées (pour le sélecteur de lancement).
#[tauri::command]
pub fn list_weather(app: AppHandle) -> Vec<String> {
    crate::library::list_weather(&crate::config::load(&app))
}

/// Stack météo détectée (CSP/SOL/vanilla) — SESSION§3.3.
#[tauri::command]
pub fn weather_stack(app: AppHandle) -> crate::weather::WeatherStack {
    crate::weather::detect_stack(&crate::config::load(&app))
}

/// Intentions météo résolues selon la stack (dégradé gracieux).
#[tauri::command]
pub fn weather_options(app: AppHandle) -> Vec<crate::weather::WeatherOption> {
    crate::weather::options(&crate::config::load(&app))
}

/// Température + vent **recommandés** (air/piste/vent) pour une intention +
/// heure + saison optionnelle (SESSION§3.3). L'écran de session propose
/// ces valeurs par défaut ; l'air et la piste restent ensuite modifiables à la
/// main tant que la météo/saison ne change pas.
#[tauri::command]
pub fn weather_conditions(intent: String, hour: f32, season: Option<String>) -> crate::weather::ImplicitConditions {
    crate::weather::implicit_conditions(&intent, hour, season.as_deref())
}

/// What a weather plan is validated against on this track (METEO§10): CSP
/// build, installed controllers, RainFX. Off the window thread: it lists a
/// folder and reads a few files.
#[tauri::command]
pub async fn weather_context(
    app: AppHandle,
    track_id: String,
) -> Result<pitbox_weather::validate::WeatherContext, String> {
    off_window(app, move |app| {
        let ac = crate::config::load(app)
            .ac_install_path
            .ok_or(crate::errors::AC_NOT_CONFIGURED)?;
        Ok(crate::weather::context::collect_weather_context(&ac, &track_id))
    })
    .await
}

/// Lever/coucher de soleil du circuit, tels que CSP les calculera (SESSION§3.3) :
/// coordonnées et fuseau de `data_track_params.ini`, date effective décidée
/// par `[SEASONS] ALLOW_ADJUSTMENTS`. `None` quand le circuit n'a de position
/// nulle part — pas de bande jour/nuit plutôt qu'une bande fausse.
#[tauri::command]
pub fn track_sun(
    app: AppHandle,
    track_id: String,
    layout: Option<String>,
    season_date: Option<String>,
) -> Option<crate::sun::TrackSun> {
    let cfg = crate::config::load(&app);
    let ac = cfg.ac_install_path?;
    crate::sun::track_sun(
        &ac,
        &track_id,
        layout.as_deref(),
        season_date.as_deref(),
        chrono::Local::now().date_naive(),
    )
}

/// What the car had as aids from the factory (SESSION§3): ABS and traction
/// control, as its tech sheet has them (FICHE§5).
///
/// `None` as soon as the car does not say — sections absent (ten cars of the
/// reference install), or physics not read. Not an error: the screen then
/// shows no line, rather than a hedged one.
#[tauri::command]
pub fn car_factory_assists(db: State<Db>, car_id: String) -> Option<crate::electronics::FactoryAssists> {
    let conn = db.0.lock().ok()?;
    crate::electronics::read(&conn, &car_id)
}

/// Who asks for a session: the session screen, or Story Mode — whose sessions
/// are never recorded (RESULTAT§3.4).
#[derive(Debug, Clone, Copy, Default, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LaunchPurpose {
    #[default]
    Session,
    Story,
}

/// Construit le preset Quick Drive et lance la session via Content Manager (SESSION§2).
///
/// The launch is noted in the journal (RESULTAT§2) with the setup as sent and
/// the preset with its `PitBox` block, built from `snapshot` — the session as
/// the screen would save it — so the session can be started again.
#[tauri::command]
pub fn launch_session(
    app: AppHandle,
    db: State<Db>,
    setup: serde_json::Value,
    purpose: Option<LaunchPurpose>,
    snapshot: Option<serde_json::Value>,
) -> Result<(), String> {
    let parsed: crate::launch::RaceSetup = serde_json::from_value(setup.clone()).map_err(|e| e.to_string())?;
    let started_at = crate::sessionlog::now_ms();
    {
        let _game_write = crate::gamestate::GameWrite::begin();
        let cfg = crate::config::load(&app);
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        crate::launch::launch(&conn, &cfg, &parsed)?;
        let kind = match purpose.unwrap_or_default() {
            LaunchPurpose::Session => crate::sessionlog::LaunchKind::Session,
            LaunchPurpose::Story => crate::sessionlog::LaunchKind::Story,
        };
        let launch = crate::sessionlog::session_launch(kind, started_at, &setup, &parsed, snapshot.as_ref());
        crate::sessionlog::note_launch(&conn, launch);
    }
    Ok(())
}

/// Steam tourne-t-il ? Vérifié avant chaque lancement de session (SESSION§2.3) :
/// sans Steam, l'échec se produit côté CM, hors de notre portée.
#[tauri::command]
pub fn is_steam_running() -> bool {
    crate::launch::steam_running()
}

/// Does Assetto Corsa run? The game watch announces every change as
/// `ac://running`, but its first announcement goes out before the window
/// listens: the screen asks this once at startup (SESSION§2.4).
#[tauri::command]
pub fn is_game_running() -> bool {
    crate::launch::game_running()
}

/// The result of the session that ended after `since_ms` (milliseconds since
/// the Unix epoch, taken when the session was launched) — SESSION§2.6.
/// `None` while the game has written nothing newer.
#[tauri::command]
pub fn read_session_result(since_ms: u64) -> Result<Option<crate::raceresult::SessionResult>, String> {
    let Some(path) = crate::raceresult::result_path() else {
        return Ok(None);
    };
    let since = std::time::UNIX_EPOCH + std::time::Duration::from_millis(since_ms);
    crate::raceresult::read_since(&path, since)
}

/// Ouvre Content Manager sans argument (§7.2).
#[tauri::command]
pub fn open_content_manager(app: AppHandle) -> Result<(), String> {
    crate::launch::open_content_manager(&crate::config::load(&app))
}

/// Lance un replay dans Content Manager (§6.1, onglet Médias).
#[tauri::command]
pub fn launch_replay(app: AppHandle, replay_path: std::path::PathBuf) -> Result<(), String> {
    let started_at = crate::sessionlog::now_ms();
    crate::launch::launch_replay(&crate::config::load(&app), &replay_path)?;
    // In the journal too: a copy CM may write of it is no session of the
    // user's (RESULTAT§2).
    let header = crate::acreplay::read_header(&replay_path);
    super::sessionlog::note(
        &app,
        crate::overlay::Launch {
            kind: crate::sessionlog::LaunchKind::Replay.as_str().into(),
            started_at,
            car_id: header.as_ref().map(|h| h.car_id.clone()),
            track_id: header.as_ref().map(|h| h.track_id.clone()),
            ..Default::default()
        },
    );
    Ok(())
}

/// Lance l'aperçu 3D natif (`acShowroom.exe`, distinct de Content Manager)
/// ciblé sur une voiture (+ skin optionnel). Process indépendant, affiché
/// par-dessus l'app avec les réglages vidéo du jeu : l'utilisateur le ferme
/// lui-même pour revenir à Pit Box.
#[tauri::command]
pub fn open_native_showroom(
    app: AppHandle,
    db: State<Db>,
    car_id: String,
    skin_id: Option<String>,
) -> Result<(), String> {
    // A car in the showcase has no model for the showroom to load (ESPACE§6).
    crate::skeleton::guard_mod(&*db.0.lock().map_err(|e| e.to_string())?, &car_id)?;
    crate::showroom::open_native_showroom(&crate::config::load(&app), &car_id, skin_id.as_deref())
}

/// Showrooms installés dans AC, pour le choix de scène des réglages.
#[tauri::command]
pub fn list_showrooms(app: AppHandle) -> Vec<crate::showroom::ShowroomOption> {
    crate::showroom::list_showrooms(&crate::config::load(&app))
}
