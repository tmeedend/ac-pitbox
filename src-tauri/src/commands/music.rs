//! Commandes du module musique (`docs/spec-module-musique_2.md`, SPEC §16).
//! Façades minces : toute la logique vit dans `music::{config,engine,scan,steam}`.

use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, State};

use crate::music::engine::Context;
use crate::music::scan::{self, SourceInfo};
use crate::music::steam::{self, Soundtrack};
use crate::music::{self, EngineCommand, MusicConfig, MusicEngineHandle, PreviewHandle};

#[tauri::command]
pub fn get_music_config(app: AppHandle) -> MusicConfig {
    music::config::load(&app)
}

#[tauri::command]
pub fn save_music_config(app: AppHandle, config: MusicConfig, engine: State<MusicEngineHandle>) -> Result<(), String> {
    // Logged here and not only returned: the Music settings write on every
    // change, and a packaged build has no console to read the front's error.
    music::config::save(&app, &config).inspect_err(|e| log::warn!("save_music_config: {e}"))?;
    // Préchauffe les sources avant que le moteur en ait besoin : sans ça, la
    // première navigation vers une source qui vient de changer subit le scan
    // complet en pleine transition.
    music::index::warm(&app, config.clone());
    engine.send(EngineCommand::UpdateConfig(Box::new(config)));
    Ok(())
}

#[derive(Debug, Serialize)]
pub struct DefaultMusicFolders {
    pub menu: PathBuf,
    pub grid: PathBuf,
}

/// Dossiers par défaut (MUSIQUE§3.1), pour affichage côté frontend quand
/// `menu_folder`/`grid_folder` valent `None` dans la config.
#[tauri::command]
pub fn get_default_music_folders(app: AppHandle) -> DefaultMusicFolders {
    DefaultMusicFolders {
        menu: music::config::default_menu_dir(&app),
        grid: music::config::default_grid_dir(&app),
    }
}

/// What a source holds — a folder or a file (§16.3) — for the pickers.
#[tauri::command]
pub fn scan_music_source(path: PathBuf) -> SourceInfo {
    scan::scan_source(&path)
}

/// The tracks of a source, sorted (§16.8): what the track count of a picker
/// unfolds, to pick one of them as a source of its own.
#[tauri::command]
pub fn list_music_tracks(path: PathBuf) -> Vec<PathBuf> {
    scan::list_tracks(&path)
}

#[tauri::command]
pub fn music_enter_big_picture(engine: State<MusicEngineHandle>) {
    engine.send(EngineCommand::EnterBigPicture);
}

#[tauri::command]
pub fn music_exit_big_picture(engine: State<MusicEngineHandle>) {
    engine.send(EngineCommand::ExitBigPicture);
}

/// What the screen on display resolved (§16.5); applied after the engine's
/// delay, and not at all when the source is the one already playing.
#[tauri::command]
pub fn music_set_context(context: Context, engine: State<MusicEngineHandle>) {
    engine.send(EngineCommand::SetContext(context));
}

#[tauri::command]
pub fn music_set_minimized(minimized: bool, engine: State<MusicEngineHandle>) {
    engine.send(EngineCommand::SetMinimized(minimized));
}

/// Écoute au clic (MUSIQUE§6) : une piste au hasard de la source, l'ambiance
/// en cours s'effaçant le temps de l'écoute (voir `engine::PreviewHandle`).
#[tauri::command]
pub fn music_preview_start(
    app: AppHandle,
    path: PathBuf,
    volume: f32,
    preview: State<PreviewHandle>,
) -> Result<(), String> {
    let tracks = scan::list_tracks(&path);
    if tracks.is_empty() {
        return Err(crate::errors::MUSIC_FOLDER_EMPTY.into());
    }
    let track = tracks[fastrand::usize(..tracks.len())].clone();
    let source = path.clone();
    preview.start(track, volume, move || {
        use tauri::Emitter;
        if let Err(e) = app.emit("music:preview-ended", source) {
            log::warn!("music: preview end not emitted: {e}");
        }
    });
    Ok(())
}

#[tauri::command]
pub fn music_preview_stop(preview: State<PreviewHandle>) {
    preview.stop();
}

/// Read once per run, at the first opening of a picker (§16.7).
static SOUNDTRACKS: Mutex<Option<Vec<Soundtrack>>> = Mutex::new(None);

/// The Steam soundtracks installed (§16.7). Off the window thread: it lists
/// folders on every Steam library, possibly on a slow disk.
#[tauri::command]
pub async fn list_steam_soundtracks(app: AppHandle) -> Result<Vec<Soundtrack>, String> {
    super::off_window(app, |_| {
        let mut cached = SOUNDTRACKS.lock().map_err(|e| e.to_string())?;
        Ok(cached.get_or_insert_with(steam::list).clone())
    })
    .await
}

/// What the YouTube player must do (§16.11), as `music:external`. Called on
/// the engine's thread: an emit, nothing slower.
pub fn announce_external(app: &AppHandle, external: music::External) {
    use tauri::Emitter;
    if let Err(e) = app.emit("music:external", external) {
        log::warn!("music: YouTube player event not emitted: {e}");
    }
}

/// The ✕ of the YouTube player (§16.11): music stops until the next change of
/// the music settings, or the next start.
#[tauri::command]
pub fn music_stop_by_user(engine: State<MusicEngineHandle>) {
    engine.send(EngineCommand::StopByUser);
}

/// Label of the window where the user signs in to YouTube, or out.
const YOUTUBE_ACCOUNT_WINDOW: &str = "youtube-account";

/// Opens Google's sign-in (`sign_in`) or sign-out in a window of the app
/// (§16.11). It shares the main window's WebView2 profile, hence its cookies:
/// signed in there, the embedded player plays as that account — Premium, no
/// ads. The user types their credentials in Google's own page; Pit Box never
/// sees them.
///
/// Both end on YouTube (`continue=`): the first YouTube page that finishes
/// loading closes the window and emits `music:youtube-account`. Already signed
/// in, the sign-in goes straight there.
///
/// `async` on purpose: a window built from a synchronous command deadlocks
/// with the main thread on Windows and stays white (measured,
/// `docs/youtube-music-research.md`). `title` comes translated from the front.
#[tauri::command]
pub async fn music_youtube_account(app: AppHandle, sign_in: bool, title: String) -> Result<(), String> {
    use tauri::{Emitter, Manager};
    if let Some(open) = app.get_webview_window(YOUTUBE_ACCOUNT_WINDOW) {
        return open.set_focus().map_err(|e| e.to_string());
    }
    let url = if sign_in {
        "https://accounts.google.com/ServiceLogin?service=youtube&continue=https%3A%2F%2Fwww.youtube.com%2F"
    } else {
        "https://accounts.google.com/Logout?service=youtube&continue=https%3A%2F%2Fwww.youtube.com%2F"
    };
    let url = url.parse().map_err(|e| format!("{e}"))?;
    tauri::WebviewWindowBuilder::new(&app, YOUTUBE_ACCOUNT_WINDOW, tauri::WebviewUrl::External(url))
        .title(title)
        .inner_size(520.0, 720.0)
        .on_page_load(|window, payload| {
            let url = payload.url();
            let on_youtube = url.host_str().is_some_and(|h| h.ends_with("youtube.com")) && url.path() != "/logout";
            if !on_youtube || !matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) {
                return;
            }
            if let Err(e) = window.app_handle().emit("music:youtube-account", ()) {
                log::warn!("music: YouTube account event not emitted: {e}");
            }
            if let Err(e) = window.close() {
                log::warn!("music: YouTube account window not closed: {e}");
            }
        })
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Whether the app's WebView2 profile holds a YouTube session (§16.11):
/// Google's session cookies on youtube.com. Only their names are read.
/// `async` for the same reason as the sign-in.
#[tauri::command]
pub async fn music_youtube_signed_in(app: AppHandle) -> Result<bool, String> {
    use tauri::Manager;
    let main = app.get_webview_window("main").ok_or("no main window")?;
    let url = "https://www.youtube.com/".parse().map_err(|e| format!("{e}"))?;
    let cookies = main.cookies_for_url(url).map_err(|e| e.to_string())?;
    Ok(cookies
        .iter()
        .any(|c| matches!(c.name(), "SID" | "__Secure-3PSID" | "LOGIN_INFO")))
}

/// Now-playing notification (MUSIQUE§5.5): reads the tags of the track that
/// just started and emits `music:track` to the front.
///
/// Called by the engine for every track it starts (`engine::spawn`), on its own
/// thread — so the tags and the cover thumbnail are read on a thread of their
/// own, off the 30 ms tick that drives the fades. Two quick changes in a row
/// spawn two readers that may finish out of order: a generation counter lets
/// only the latest one emit, or the notification would end on the track that
/// is no longer playing.
pub fn announce_track(app: &AppHandle, path: PathBuf) {
    use std::sync::atomic::{AtomicU64, Ordering};
    use tauri::Emitter;
    static LATEST: AtomicU64 = AtomicU64::new(0);

    let generation = LATEST.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    std::thread::spawn(move || {
        let info = music::tags::read(&path);
        if LATEST.load(Ordering::SeqCst) != generation {
            return;
        }
        if let Err(e) = app.emit("music:track", info) {
            log::warn!("music: now-playing event not emitted: {e}");
        }
    });
}
