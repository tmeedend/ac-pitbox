//! Lancement de session (L4/SESSION§2) : on construit un **preset Quick Drive**
//! (`quickdrive.rs`) et on le passe à Content Manager via
//! `acmanager://race/quick?presetFile=…`. Remplace l'ancien mécanisme
//! `race/config`/`PreparedConfig` (race.ini) : lui seul déclenche le chemin
//! `QuickDrive.ViewModel.Go()` côté CM, qui peuple correctement
//! `StartProperties.BasicProperties` — condition pour que le téléchargement
//! CSP automatique (VAO/config manquants) se déclenche. Voir
//! `docs/L4-cm-launch-research.md`.

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::activation;
use crate::config::AppConfig;
use crate::modscan::ModKind;
use crate::overlay;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SessionType {
    Practice,
    Hotlap,
    Race,
    TrackDay,
}

/// Départ en Practice → `StartType` du `ModeData` `QuickDrive_Practice.xaml`
/// (SESSION§3). `Pit` → "PIT" (confirmée sur `pitbox-practice.cmpreset`) ; `Hotlap`
/// → "HOTLAP_START" (confirmée en usage réel — position de départ dédiée au
/// chrono, plutôt qu'un point arbitraire sur la piste) ; `Track` → "TRACK",
/// **non vérifiée sur un preset réel** — à confirmer si le départ sur piste
/// ne se comporte pas comme attendu en jeu.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PracticeStart {
    Pit,
    Track,
    Hotlap,
}

/// Niveau d'une aide au pilotage (SESSION§3), tel qu'Assetto Corsa lui-même le
/// définit : `Off` / `Factory` / `On`, et rien d'autre.
///
/// **Les trois valeurs numériques sont relevées, pas déduites.** Le launcher
/// du jeu déclare son curseur d'ABS et d'antipatinage dans
/// `launcher/themes/default/index.html` : `data-slidervalues="0,1,2"` en face
/// de `data-slidertextvalues="Off,Factory,On"`, lié à `assists?ABS` — soit la
/// clé `ABS` de `cfg/assists.ini`, celle-là même que porte l'`AssistsData`
/// d'un preset Quick Drive. Les presets de référence de l'app valent tous `1`,
/// ce qui confirme la valeur du milieu mais n'aurait jamais permis de trancher
/// les deux autres.
///
/// `Factory` garde l'équipement réel de la voiture ; c'est le défaut, et c'est
/// pourquoi `On` ne peut rien ajouter à une voiture qui n'a pas l'aide —
/// `electronics.rs` lit cette présence pour que l'écran le dise.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum AssistLevel {
    Off,
    #[default]
    Factory,
    On,
}

impl AssistLevel {
    /// La valeur qu'attend `assists.ini`, donc l'`AssistsData` du preset.
    pub fn to_ac(self) -> i32 {
        match self {
            AssistLevel::Off => 0,
            AssistLevel::Factory => 1,
            AssistLevel::On => 2,
        }
    }
}

/// Un adversaire du plateau (mode course, §4) : une voiture, sa livrée, et ce
/// que l'utilisateur a éventuellement posé sur sa ligne. Tout le reste vaut
/// `Auto` et se résout côté jeu.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Opponent {
    pub car_id: String,
    /// Force de l'IA, ou `None` pour **`Auto`** (§4.1).
    ///
    /// `Auto` n'est pas une valeur qu'on tire nous-mêmes : c'est l'absence de
    /// surcharge, et Content Manager la note déjà `-1` dans ses propres presets
    /// de grille — le jeu tire alors dans la fourchette globale. Un preset
    /// antérieur à ce champ porte un nombre, qui reste donc une valeur
    /// explicite : mieux vaut ne pas régénérer une force que l'utilisateur
    /// avait peut-être posée à la main que de l'effacer en la prenant pour un
    /// tirage.
    #[serde(default)]
    pub ai_level: Option<u32>,
    /// Aggression of this driver, 0 to 100, or `None` for `Auto` — the global
    /// band then decides, as for `ai_level`. The grid of the session screen
    /// (SESSION§3.2) has no column for it; it exists for a grid built by code,
    /// where each named driver has a character (Story Mode).
    /// Absent from every grid saved before it, hence `Auto` there.
    #[serde(default)]
    pub aggression: Option<u32>,
    /// Skin de l'adversaire (SESSION§3 : plateau réglable finement depuis la popup
    /// de sélection). `None` → le jeu applique son skin par défaut.
    #[serde(default)]
    pub car_skin: Option<String>,
    /// Nom du pilote et nationalité, ou `None` pour `Auto` — CM les note `null`
    /// et le jeu reprend alors ce que le `ui_skin.json` de la livrée déclare.
    /// La nationalité est un **nom de pays anglais entier** (« Brunei
    /// Darussalam »), relevé sur un preset réel, jamais un code ISO.
    #[serde(default)]
    pub driver_name: Option<String>,
    #[serde(default)]
    pub nationality: Option<String>,
    /// Lest et bride d'équilibrage, 0 à 100 (§4.2). Pas d'`Auto` ici, contre
    /// la force et le nom : CM écrit toujours un nombre, et « aucun lest » se
    /// dit très bien par 0.
    #[serde(default)]
    pub ballast: u32,
    #[serde(default)]
    pub restrictor: u32,
}

/// Un état de piste tel qu'une session le retient : d'où il vient, comment il
/// s'appelle, et les quatre nombres qui partent réellement au jeu.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TrackStateRef {
    /// `"builtin"` (table du jeu) ou `"cm"` (preset utilisateur de Content
    /// Manager). **Le nom seul ne suffit pas** : rien n'empêche d'appeler son
    /// preset « Green ».
    pub origin: String,
    pub name: String,
    /// `SESSION_START`, `SESSION_TRANSFER`, `RANDOMNESS` en pourcentage entier,
    /// `LAP_GAIN` brut — l'échelle de la table du jeu, pas celle du preset CM
    /// (qui divise les trois premiers par cent).
    pub start: u32,
    pub transfer: u32,
    pub randomness: u32,
    pub lap_gain: u32,
    /// L'entrée « Auto » n'est pas un état mais le drapeau `WeatherDefined`.
    #[serde(default)]
    pub weather_defined: bool,
    #[serde(default)]
    pub description: Option<String>,
}

/// Position de départ du joueur (SETUP§2.6) — le `StartingPosition` du preset, qui
/// est un simple rang. Les quatre valeurs se résolvent au moment de construire
/// le preset, parce que `Last` dépend de la taille du plateau.
///
/// Quatre choix et pas un rang libre : au-delà du premier, du deuxième et du
/// dernier, un rang précis ne répond à aucune question qu'on se pose vraiment
/// avant une course.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum StartMode {
    /// Le défaut, et le seul qui ne fixe rien.
    #[default]
    Random,
    First,
    Second,
    Last,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RaceSetup {
    pub car_id: String,
    /// Skin du joueur : pas de champ dédié dans le schéma Quick Drive
    /// (`race/quick`), CM retombe sur le dernier skin qu'il a lui-même utilisé
    /// pour cette voiture. Appliqué en réécrivant le `race.ini` juste après CM
    /// et avant que le jeu ne le lise — voir `raceini.rs` (SESSION§2).
    pub car_skin: Option<String>,
    /// Le pilote choisi pour cette voiture, posé dans son dossier juste avant
    /// de lancer (`driverapply`). Vient du frontend, où il vit
    /// (`ui_prefs.json`, une entrée par voiture). `None` = cette voiture n'a
    /// rien de particulier, et ce qu'on avait posé pour elle est retiré.
    #[serde(default)]
    pub driver: Option<crate::driver::OutfitOverride>,
    pub track_id: String,
    pub track_layout: Option<String>,
    pub session_type: SessionType,
    /// Plateau d'adversaires (mode course uniquement) — généré par type de
    /// plateau côté front (même voiture/catégorie/ère/libre), puis ajustable.
    #[serde(default)]
    pub opponents: Vec<Opponent>,
    /// Force de l'IA : un **centre et un écart**, pas un minimum et un maximum
    /// (SETUP§2.9).
    ///
    /// Le geste fréquent est de monter tout le plateau de quelques points sans
    /// en changer la dispersion, et il ne doit pas demander deux
    /// manipulations. `quickdrive` en déduit les deux bornes que le preset
    /// attend — `AiLevel` est le **haut** de la fourchette et `AiLevelMin` le
    /// bas, relevé sur un preset réel (95 avec un minimum de 85).
    ///
    /// Ces bornes partent maintenant vraiment : elles étaient codées en dur sur
    /// 95/85, donc la difficulté réglée à l'écran n'atteignait jamais le jeu —
    /// et une ligne `Auto` (§4.1) n'aurait rien voulu dire, puisque c'est
    /// précisément dedans que le jeu tire.
    #[serde(default = "default_ai_level")]
    pub ai_level: u32,
    #[serde(default)]
    pub ai_spread: u32,
    /// Agressivité de l'IA, même modèle. Centre par défaut **0**, celui de
    /// Content Manager — à ne pas « améliorer » : c'est la valeur avec laquelle
    /// des milliers d'heures de course ont été réglées.
    #[serde(default)]
    pub aggression: u32,
    #[serde(default)]
    pub aggression_spread: u32,
    /// Lest et bride **du joueur** (SETUP§2.7), 0-200 kg et 0-100 %. Valables dans
    /// les quatre types de session, d'où leur place hors de `ModeData` pour la
    /// course : le preset de grille réel les porte au niveau de la grille
    /// (`PlayerBallast`/`PlayerRestrictor`), et les modes solo dans leur propre
    /// `ModeData`.
    #[serde(default)]
    pub player_ballast: u32,
    #[serde(default)]
    pub player_restrictor: u32,
    /// Position de départ du joueur (SETUP§2.6), **course uniquement**.
    #[serde(default)]
    pub start_mode: StartMode,
    /// An exact starting rank, 1-based, that wins over `start_mode`: a grid
    /// built by Pit Box (CHAMP§8.3) places the player where its rule says.
    /// Bounded to the grid. Absent from every setup the session screen saves.
    #[serde(default)]
    pub start_position: Option<u32>,
    #[serde(default)]
    pub laps: u32,
    /// How fast the day goes by in the game, `TimeMultipler` of the preset.
    /// `None` is 1, real time — what every session sent before it existed.
    #[serde(default)]
    pub time_multiplier: Option<u32>,
    /// How long the weather of a launch with no known end runs, in minutes
    /// (METEO§2.2): a race with no lap to estimate it, an open practice. The
    /// session does not end there; the weather stops changing. `None`: an
    /// hour, as before it existed.
    #[serde(default)]
    pub weather_minutes: Option<u32>,
    /// Nom du dossier météo (ex. "3_clear").
    #[serde(default)]
    pub weather: String,
    /// A weather plan instead of the simple weather (METEO§12). When set, the
    /// launch compiles it and replaces `weather` with the preset `WeatherId`
    /// it gives (METEO§11.1); a plan that has disappeared leaves `weather` as
    /// it is.
    #[serde(default)]
    pub weather_plan: Option<pitbox_weather::plan::WeatherPlanRef>,
    /// Real weather through base-live (METEO§3.2), instead of a plan or the
    /// simple weather. Wins over `weather_plan` if both are set.
    #[serde(default)]
    pub weather_live: Option<pitbox_weather::live::LiveWeather>,
    /// A past day's real weather at the track (CHAMP§5.5), sent by a
    /// championship round: the launch makes it into a plan for its start
    /// hour and its sessions. Wins over `weather_plan`; `weather_live` wins
    /// over it.
    #[serde(default)]
    pub weather_archive: Option<pitbox_weather::archive::WeatherArchive>,
    /// Wetness and puddles at the start, for a Pure plan only (METEO§3.2).
    #[serde(default)]
    pub weather_pure_start: pitbox_weather::compile::PureStartOptions,
    /// What the plan compiled to — slots sent and launch seed. Written by the
    /// launch, never read from the screen, and kept with the journaled setup
    /// so a race says afterwards under what weather it ran (METEO§12).
    #[serde(default)]
    pub compiled_weather: Option<pitbox_weather::compile::CompiledWeather>,
    /// Heure du jour (0-24).
    #[serde(default = "default_time")]
    pub time_hours: f32,
    /// Températures implicites (air/piste) calculées côté météo (SESSION§3.3).
    #[serde(default)]
    pub ambient_c: Option<i32>,
    #[serde(default)]
    pub road_c: Option<i32>,
    /// Vent implicite (idem température) : déduit de la météo + heure.
    #[serde(default)]
    pub wind_speed_kmh: Option<u32>,
    #[serde(default)]
    pub wind_direction_deg: Option<u32>,
    /// Saison optionnelle (SESSION§3.3) : "spring"|"summer"|"autumn"|"winter",
    /// juste persistée — c'est `season_date` qui est réellement écrite.
    #[serde(default)]
    #[allow(dead_code)]
    pub season: Option<String>,
    /// Date ISO (YYYY-MM-DD) associée à la saison choisie, calculée côté front.
    /// Écrite dans `[LIGHTING] __CM_DATE` (timestamp Unix), la clé que lit
    /// CSP pour la date de simulation (donc la saison) — validée sur une
    /// capture de race.ini produit par Content Manager (SESSION§3.3).
    #[serde(default)]
    pub season_date: Option<String>,
    // --- Options de course (SESSION§3, toutes visibles, pas de bloc repliable) ---
    /// The game's own penalties. A championship always sends them off (DISC§5).
    #[serde(default)]
    pub penalties: bool,
    /// Jump start: 0 = none, 1 = teleport to pits, 2 = drive-through.
    #[serde(default)]
    pub jump_start_penalty: u32,
    /// L'état de piste retenu, **porté en entier** plutôt que désigné par un
    /// nombre (§4.6/L4§4.7).
    ///
    /// Le réglage n'était que le pourcentage de départ, qui servait
    /// d'identifiant. Ça ne tient plus dès que des presets utilisateur de
    /// Content Manager s'ajoutent aux sept entrées du jeu : deux états peuvent
    /// partager le même pourcentage, et rien n'empêche de nommer le sien
    /// « Green ». D'où l'origine **et** le nom — et surtout les quatre valeurs
    /// résolues, puisque ce qui part au jeu, ce sont les nombres. Un preset
    /// supprimé ou renommé dans CM ne change donc jamais une session déjà
    /// enregistrée.
    ///
    /// `None` sur un preset antérieur : `grip` est alors relu, et l'état de la
    /// table du jeu le plus proche est repris.
    #[serde(default)]
    pub track_state: Option<TrackStateRef>,
    /// Ancien réglage — le seul pourcentage de départ. Gardé pour cette seule
    /// relecture, jamais réécrit.
    #[serde(default = "default_grip")]
    pub grip: u32,
    /// Essais libres avant la course (mode course uniquement, weekend Quick
    /// Drive) : phase optionnelle indépendante de la qualification — les deux
    /// peuvent être activées ensemble ou séparément.
    #[serde(default)]
    pub practice_enabled: bool,
    #[serde(default = "default_practice_minutes")]
    pub practice_minutes: u32,
    /// Qualification avant la course (SESSION§3). Le mode Weekend de CM n'a pas
    /// d'état « pas de qualif » : son curseur va de 5 à 90 min et son `Save()`
    /// n'écrit jamais de durée nulle (`QuickDrive_Weekend.xaml.cs`) — envoyer
    /// `null` retombe juste sur son défaut interne de 30 min. Décochée, on
    /// bascule donc sur l'**autre** mode de CM, `QuickDrive_Race.xaml`, dont
    /// le `ModeData` ne porte aucune durée : c'est lui, la course sèche
    /// (schéma confirmé sur `pitbox-race.cmpreset`).
    #[serde(default = "default_true")]
    pub qualify_enabled: bool,
    #[serde(default = "default_qualify_minutes")]
    pub qualify_minutes: u32,
    // --- Réglages dépendants du type (SESSION§3) ---
    /// Ghost car (Hotlap uniquement) → [GHOST_CAR] du race.ini.
    #[serde(default)]
    pub ghost_car: bool,
    /// Avance du fantôme, en secondes (SETUP§2.8) — le `GhostCarAdvantage` du preset,
    /// qui y était codé en dur à 0. Hotlap uniquement.
    #[serde(default)]
    pub ghost_advantage: f64,
    /// Départ en Practice (mode Practice uniquement) — voir `PracticeStart`.
    #[serde(default = "default_practice_start")]
    pub practice_start: PracticeStart,
    /// Simulation — dégâts/usure/carburant → assists.ini. Actifs quel que
    /// soit le type de session (SESSION§3, pas réservés à la Course). En %.
    #[serde(default = "default_damage")]
    pub damage: u32,
    #[serde(default = "default_rate")]
    pub fuel_rate: u32,
    #[serde(default = "default_rate")]
    pub tyre_wear: u32,
    /// Chauffe-pneus au départ. Actif quel que soit le type de session.
    #[serde(default)]
    pub tyre_blankets: bool,
    /// Tyre wear and fuel consumption are multiplied by `time_multiplier`
    /// (SESSION§3.3): an hour of race driven in a quarter of an hour wears
    /// and burns an hour's worth. Off in every setup saved before it existed.
    #[serde(default)]
    pub wear_follows_time: bool,
    // --- Aides à la conduite (Course uniquement, SESSION§3) ---
    /// Trois états, pas deux (SESSION§3) : une case à cocher ne pouvait pas dire la
    /// différence entre « comme la vraie voiture » et « forcée ».
    #[serde(default)]
    pub abs: AssistLevel,
    #[serde(default)]
    pub traction_control: AssistLevel,
    #[serde(default)]
    pub ideal_line: bool,
}

fn default_ai_level() -> u32 {
    95
}
fn default_time() -> f32 {
    13.0
}
fn default_grip() -> u32 {
    96
}
fn default_qualify_minutes() -> u32 {
    10
}
fn default_practice_minutes() -> u32 {
    20
}
fn default_damage() -> u32 {
    50
}
fn default_rate() -> u32 {
    100
}
fn default_true() -> bool {
    true
}
fn default_practice_start() -> PracticeStart {
    PracticeStart::Pit
}

/// Garantit qu'un contenu est disponible dans `content/` : présent (vrai dossier
/// ou junction) → OK ; sinon présent dans la bibliothèque → on l'active ; sinon
/// erreur.
pub(crate) fn ensure_available(conn: &Connection, cfg: &AppConfig, kind: ModKind, id: &str) -> Result<(), String> {
    let ac = cfg.ac_install_path.as_ref().ok_or(crate::errors::AC_NOT_CONFIGURED)?;
    let content = ac.join("content").join(kind.content_folder()).join(id);
    if content.exists() {
        return Ok(());
    }
    if overlay::mod_exists(conn, id).map_err(|e| e.to_string())? {
        return activation::activate(conn, cfg, id, None);
    }
    Err(match kind {
        ModKind::Car => crate::errors::CAR_NOT_INSTALLED,
        ModKind::Track => crate::errors::TRACK_NOT_INSTALLED,
    }
    .to_string())
}

/// Steam tourne-t-il ? (SESSION§2.3)
///
/// Assetto Corsa est un jeu Steam : c'est Steam qui le démarre, quel que soit
/// le `Starter` choisi par CM. Steam éteint, le lancement échoue **côté CM**,
/// après que Pit Box a rendu la main — donc sans erreur remontable à notre UI,
/// et souvent sans message clair non plus (au mieux Steam s'ouvre de lui-même
/// et réclame une connexion). D'où un contrôle en amont, avant de construire
/// le preset : c'est le seul moment où on peut encore expliquer la situation.
///
/// Même mécanique de détection que la surveillance du jeu (`music/watch.rs`),
/// mais ponctuelle : un scan de processus au clic, pas un thread.
pub fn steam_running() -> bool {
    !steam_pids().is_empty()
}

fn steam_pids() -> Vec<u32> {
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    sys.processes()
        .iter()
        .filter(|(_, p)| p.name().to_string_lossy().eq_ignore_ascii_case("steam.exe"))
        .map(|(pid, _)| pid.as_u32())
        .collect()
}

/// Whether the game will find the running Steam (SESSION§2.3).
///
/// The game finds Steam through the process number Steam writes in the
/// registry (`HKCU\Software\Valve\Steam\ActiveProcess`, `pid`). Seen on
/// 2026-11-11: a Steam started again had left the number of the previous
/// one there; Steam was running, and the game stopped at once on "Steam API
/// has failed to initialize". Restarting Steam rewrites it.
pub fn steam_check() -> Result<(), String> {
    steam_verdict(registered_steam_pid(), &steam_pids()).map_err(str::to_string)
}

/// `steam_check` without the system: no Steam running, or Steam running under
/// another number than the registered one. No registered number at all is let
/// through — nothing says it is wrong.
fn steam_verdict(registered: Option<u32>, running: &[u32]) -> Result<(), &'static str> {
    if running.is_empty() {
        return Err(crate::errors::STEAM_NOT_RUNNING);
    }
    match registered {
        Some(pid) if pid != 0 && !running.contains(&pid) => Err(crate::errors::STEAM_RESTART_NEEDED),
        _ => Ok(()),
    }
}

#[cfg(windows)]
fn registered_steam_pid() -> Option<u32> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Valve\Steam\ActiveProcess")
        .and_then(|k| k.get_value::<u32, _>("pid"))
        .ok()
}

#[cfg(not(windows))]
fn registered_steam_pid() -> Option<u32> {
    None
}

/// Does Assetto Corsa run already? (SESSION§2.4)
///
/// A second session sent while one runs is refused here, before anything is
/// written: the driver files of the game's car folder would be rewritten under
/// a running game, and what Content Manager does with a second race request
/// is its own business. Same detection as the game watch (`music/watch.rs`),
/// asked once at the click — the watch's own state is the screen's, and a
/// session started from CM itself is a session all the same.
pub fn game_running() -> bool {
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    crate::music::watch::ac_running(&sys)
}

/// Brings the game's window to the front (CHAMP§14.4, « Revenir au jeu »):
/// restored if minimised. Windows lets the window in front hand the
/// foreground on, which Pit Box is at the click. False when no game window
/// is shown.
#[cfg(windows)]
pub fn focus_game() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE};
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let window = crate::music::watch::game_pids(&sys)
        .into_iter()
        .find_map(|pid| crate::cmwatch::visible_windows(pid).into_iter().next());
    let Some((hwnd, _)) = window else {
        return false;
    };
    // SAFETY: plain calls on a window handle just listed; a window gone
    // meanwhile only makes them fail.
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        SetForegroundWindow(hwnd).as_bool()
    }
}

#[cfg(not(windows))]
pub fn focus_game() -> bool {
    false
}

/// The Content Manager executable, or the user-facing error when none is
/// configured.
pub(crate) fn cm_exe(cfg: &AppConfig) -> Result<&Path, String> {
    cfg.content_manager_exe
        .as_deref()
        .ok_or_else(|| crate::errors::CM_NOT_CONFIGURED.to_string())
}

/// Starts Content Manager with at most one argument — an `acmanager://` URI or
/// a file for it to open — and returns the process started. CM is
/// single-instance: when it already runs, the argument is handed to the
/// running instance and this process ends at once, which is why it is never
/// waited on. A session goes through `cmwatch::spawn_for_session` instead.
pub(crate) fn spawn_cm(cm: &Path, arg: Option<&OsStr>) -> std::io::Result<u32> {
    let mut cmd = Command::new(cm);
    if let Some(arg) = arg {
        cmd.arg(arg);
    }
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.spawn().map(|child| child.id())
}

/// Ouvre Content Manager sans argument (§7.2) : pratique pour parcourir
/// son propre menu (réglages CM, contenu…) sans passer par une session Pit Box.
pub fn open_content_manager(cfg: &AppConfig) -> Result<(), String> {
    // The user's own Content Manager: never closed by Pit Box (SESSION§2.7).
    spawn_cm(cm_exe(cfg)?, None)
        .map(|_| ())
        .map_err(|e| format!("lancement de Content Manager : {e}"))
}

/// Lance un replay dans Content Manager (§6.1, onglet Médias). Même mécanisme
/// que l'association de fichier Windows pour `.acreplay` (double-clic = CM
/// démarre la lecture) — on passe simplement le chemin en argument à
/// l'exécutable directement plutôt que de compter sur l'association système,
/// cohérent avec `launch`/`open_content_manager` qui invoquent déjà CM ainsi.
pub fn launch_replay(cfg: &AppConfig, replay_path: &Path) -> Result<(), String> {
    let cm = cm_exe(cfg)?;
    // A replay starts the game too: not while one runs (SESSION§2.4).
    if game_running() {
        return Err(crate::errors::GAME_RUNNING.to_string());
    }
    crate::cmwatch::spawn_for_session(cm, replay_path.as_os_str()).map_err(|e| format!("lancement du replay : {e}"))
}

/// The grid as it can go on track: an opponent in the showcase is left out
/// (ESPACE§6), and the others are laid in the game. Best-effort, unlike the
/// player's car: a missing opponent must not stop the session, only be absent
/// from the final grid. Track day has a grid too (SESSION§3), handled like
/// Race.
fn ready_opponents(conn: &Connection, cfg: &AppConfig, setup: &mut RaceSetup) {
    setup.opponents.retain(|o| {
        let showcase = crate::skeleton::is_showcase(conn, &o.car_id).unwrap_or(false);
        if showcase {
            log::warn!("launch: opponent {} is in the showcase, left out", o.car_id);
        }
        !showcase
    });
    if matches!(setup.session_type, SessionType::Race | SessionType::TrackDay) {
        setup.opponents.retain(|opp| {
            if let Err(e) = ensure_available(conn, cfg, ModKind::Car, &opp.car_id) {
                log::warn!("launch: opponent {} not laid in the game: {e}", opp.car_id);
            }
            // Same fate as the player's car below, but the session goes on:
            // an opponent with no body crashes the whole race (SESSION§2.5).
            match ensure_lenders(conn, cfg, &opp.car_id) {
                Ok(()) => true,
                Err(e) => {
                    log::warn!("launch: opponent {} left out: {e}", opp.car_id);
                    false
                }
            }
        });
    }
}

/// Lays in the game the cars `car_id` borrows its models from (SESSION§2.5),
/// or refuses: without them the game loads a car with no body and crashes
/// seating its driver. A lender found nowhere is named, since the remedy is to
/// reinstall it; one in the library that cannot be laid (in the showcase, say)
/// keeps its own error, which says why.
pub(crate) fn ensure_lenders(conn: &Connection, cfg: &AppConfig, car_id: &str) -> Result<(), String> {
    let ac = cfg.ac_install_path.as_ref().ok_or(crate::errors::AC_NOT_CONFIGURED)?;
    let car_dir = ac.join("content").join("cars").join(car_id);
    for lender in crate::lods::lenders(&car_dir, car_id) {
        if let Err(e) = ensure_available(conn, cfg, ModKind::Car, &lender) {
            log::warn!("launch: {car_id} borrows its models from {lender}, which cannot be laid: {e}");
            if e == crate::errors::CAR_NOT_INSTALLED {
                return Err(crate::errors::with_values(
                    crate::errors::CAR_MODELS_MISSING,
                    &[("name", &lender)],
                ));
            }
            return Err(e);
        }
    }
    Ok(())
}

/// Lance la session : active le contenu au besoin, écrit le race.ini, invoque CM.
pub fn launch(conn: &Connection, cfg: &AppConfig, setup: &RaceSetup) -> Result<(), String> {
    let cm = cm_exe(cfg)?;
    if game_running() {
        return Err(crate::errors::GAME_RUNNING.to_string());
    }
    // Steam absent is asked for by the screen before this (SESSION§2.3); a
    // Steam the game will not find is caught here, before anything is written.
    steam_check()?;

    // Nothing in the showcase goes on track (ESPACE R5). The session column
    // keeps its start button off for such a car or track, the opponent picker
    // leaves them out; this is the net,
    // checked before anything is activated or written. The player's car and
    // track refuse the session; an opponent is left out of the grid instead
    // (`ready_opponents`).
    for id in [&setup.car_id, &setup.track_id] {
        crate::skeleton::guard_mod(conn, id)?;
    }
    ensure_available(conn, cfg, ModKind::Car, &setup.car_id)?;
    ensure_lenders(conn, cfg, &setup.car_id)?;
    ensure_available(conn, cfg, ModKind::Track, &setup.track_id)?;
    let mut setup = setup.clone();
    ready_opponents(conn, cfg, &mut setup);
    let setup = &setup;

    // Le pilote, **après** `ensure_available` et avant de lancer : la voiture
    // doit être déployée pour qu'on ait où écrire, et le jeu doit lire le
    // fichier après nous. On vise le dossier du **jeu**, jamais celui de la
    // bibliothèque : c'est celui-là qu'AC ouvre.
    if let Some(ac) = cfg.ac_install_path.as_ref() {
        let car_dir = ac.join("content").join("cars").join(&setup.car_id);
        let skin_dir = kn5_gltf::resolve_skin(&car_dir, setup.car_skin.as_deref());
        let applied = crate::driverapply::sync(
            conn,
            cfg,
            &car_dir,
            &setup.car_id,
            skin_dir.as_deref(),
            setup.driver.as_ref(),
        );
        for file in &applied.written {
            log::info!("driver: pilote posé dans {file}");
        }
    }

    start_quick_drive(cm, setup)?;

    // Marqueur « déjà essayé » définitif (§6) : posé au lancement, fiabilise
    // les faux zéros de CM. Non bloquant si l'écriture échoue.
    let now = chrono::Local::now().to_rfc3339();
    let _ = crate::overlay::mark_launched(conn, &setup.car_id, &now);
    let _ = crate::overlay::mark_launched(conn, &setup.track_id, &now);
    Ok(())
}

/// The session a grid thumbnail is shot in (GRILLE§7.1): practice, pit start,
/// the given track, the car with its skin. Nothing else matters — the shot
/// draws the car alone — so everything else keeps its default.
fn studio_setup(car_id: &str, skin: &str, track: &str) -> Result<RaceSetup, String> {
    serde_json::from_value(serde_json::json!({
        "car_id": car_id,
        "car_skin": skin,
        "track_id": track,
        "track_layout": null,
        "session_type": "practice",
        "practice_start": "pit",
    }))
    .map_err(|e| format!("session de prise de vue : {e}"))
}

/// The session several thumbnails are shot in at once (GRILLE§7.1): a track
/// day on the given track, the first car driven by the player, the others as
/// AI cars, each in its skin. A practice holds one car only. The AI cars would
/// leave their pit boxes: the app pauses the game as soon as it can.
///
/// Measured: Content Manager shows its results window after a track day (it
/// skips it after a practice only), and ignores every request while it is
/// open — a race does the same.
fn studio_grid_setup(cars: &[(String, String)], track: &str) -> Result<RaceSetup, String> {
    let (player, others) = cars.split_first().ok_or("session de prise de vue sans voiture")?;
    let opponents: Vec<serde_json::Value> = others
        .iter()
        .map(|(car, skin)| serde_json::json!({ "car_id": car, "car_skin": skin }))
        .collect();
    serde_json::from_value(serde_json::json!({
        "car_id": player.0,
        "car_skin": player.1,
        "track_id": track,
        "track_layout": null,
        "session_type": "trackday",
        "opponents": opponents,
    }))
    .map_err(|e| format!("session de prise de vue : {e}"))
}

/// Starts the session of in-game thumbnails through Content Manager, like
/// any other session (golden rule 4): a practice for one car, a track day for
/// several. The cars (with their skins) and the track must already be in the
/// game (`ensure_available`).
pub(crate) fn launch_studio(cfg: &AppConfig, cars: &[(String, String)], track: &str) -> Result<(), String> {
    let setup = match cars {
        [(car, skin)] => studio_setup(car, skin, track)?,
        _ => studio_grid_setup(cars, track)?,
    };
    start_quick_drive(cm_exe(cfg)?, &setup)
}

/// Hands a session to Content Manager: the Quick Drive preset, then the
/// player's skin patched into the `race.ini` CM writes (SESSION§2).
pub(crate) fn start_quick_drive(cm: &Path, setup: &RaceSetup) -> Result<(), String> {
    // Preset Quick Drive (SESSION§2) plutôt qu'un race.ini/PreparedConfig : seul ce
    // chemin peuple StartProperties.BasicProperties côté CM, condition pour
    // que le téléchargement CSP automatique (VAO/config manquants) se
    // déclenche — voir quickdrive.rs et docs/L4-cm-launch-research.md.
    let preset = crate::quickdrive::build_preset(setup)?;
    let path = std::env::temp_dir().join(format!("pitbox-quickdrive-{}.json", Uuid::new_v4()));
    std::fs::write(&path, preset).map_err(|e| format!("écriture du preset Quick Drive : {e}"))?;

    // `loadAssists=true` force `forceAssistsLoading` côté CM
    // (`ArgumentsHandler.Race.cs` → `QuickDrive.RunAsync`), indépendamment de
    // son réglage global « Charger assistances avec préréglage de course
    // rapide », désactivé par défaut. Sans ce flag, CM ignore silencieusement
    // l'`AssistsData` du preset (dégâts/carburant/pneus/aides/chauffe-pneus)
    // et garde les assistances actuellement actives dans son UI — aucune
    // exception, aucun log, juste un preset dont la moitié est ignorée.
    // Vérifié en lisant `QuickDrive.xaml.cs`/`ArgumentsHandler.Race.cs`
    // (gro-ove/actools) : pas de garde équivalente pour `TrackPropertiesData`
    // (toujours chargé), d'où l'absence du même flag pour l'état de piste.
    let uri = format!("acmanager://race/quick?presetFile={}&loadAssists=true", path.display());
    crate::cmwatch::spawn_for_session(cm, OsStr::new(&uri))
        .map_err(|e| format!("lancement de Content Manager : {e}"))?;

    // Skin du joueur (SESSION§2) : absent du schéma Quick Drive, donc réinjecté
    // dans le `race.ini` que CM écrit à l'instant où il lance `acs.exe` — le
    // jeu ne lit ce fichier que quelques centaines de ms plus tard. Démarré
    // après le `spawn` : CM n'a pas encore lu ses arguments, l'état initial du
    // fichier relevé ici est donc bien celui d'avant son écriture.
    if let Some(skin) = setup.car_skin.as_deref().filter(|s| !s.is_empty()) {
        crate::raceini::spawn_player_skin_patcher(setup.car_id.clone(), skin.to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GRILLE§7.1: the thumbnail session is a practice started in the pits,
    /// on the studio track, with the car's skin — the car stands still and the
    /// skin is the one the grid shows.
    #[test]
    fn the_studio_session_is_a_pit_start_practice_with_the_skin() {
        let setup = studio_setup("some_car", "00_orange", "magione").expect("the setup deserialises");
        assert_eq!(setup.session_type, SessionType::Practice, "a practice");
        assert_eq!(setup.practice_start, PracticeStart::Pit, "started in the pits");
        assert_eq!(setup.car_skin.as_deref(), Some("00_orange"), "the grid's skin");
        let preset: serde_json::Value =
            serde_json::from_str(&crate::quickdrive::build_preset(&setup).unwrap()).unwrap();
        assert_eq!(preset["CarId"], "some_car", "the car");
        assert_eq!(preset["TrackId"], "magione", "the studio track");
    }

    /// GRILLE§7.1: several thumbnails are shot in one race, the first car as
    /// the player's, the others as opponents in their own skins.
    #[test]
    fn the_grid_session_lines_the_other_cars_up_as_opponents() {
        let cars = vec![
            ("car_a".to_string(), "skin_a".to_string()),
            ("car_b".to_string(), "skin_b".to_string()),
            ("car_c".to_string(), "skin_c".to_string()),
        ];
        let setup = studio_grid_setup(&cars, "magione").expect("the setup deserialises");
        assert_eq!(
            setup.session_type,
            SessionType::TrackDay,
            "a track day: practice with AI cars"
        );
        assert_eq!(setup.car_id, "car_a", "the first car is the player's");
        let opponents: Vec<_> = setup
            .opponents
            .iter()
            .map(|o| (o.car_id.as_str(), o.car_skin.as_deref()))
            .collect();
        assert_eq!(
            opponents,
            vec![("car_b", Some("skin_b")), ("car_c", Some("skin_c"))],
            "the others, in their skins"
        );
    }

    /// Developer tool for the several-cars experiment: writes the Quick Drive
    /// preset of a grid session to the path in `PITBOX_SHOT_PRESET`, for the
    /// cars in `PITBOX_SHOT_CARS` (`car:skin,car:skin`).
    #[test]
    #[ignore = "developer tool, run by hand"]
    fn dump_studio_grid_preset() {
        let cars: Vec<(String, String)> = std::env::var("PITBOX_SHOT_CARS")
            .expect("PITBOX_SHOT_CARS")
            .split(',')
            .map(|pair| {
                let (car, skin) = pair.split_once(':').expect("car:skin");
                (car.to_string(), skin.to_string())
            })
            .collect();
        let setup = studio_grid_setup(&cars, "magione").unwrap();
        let path = std::env::var("PITBOX_SHOT_PRESET").expect("PITBOX_SHOT_PRESET");
        std::fs::write(path, crate::quickdrive::build_preset(&setup).unwrap()).unwrap();
    }

    /// SESSION§2.3: a Steam the game will not find — running under another
    /// number than the one in the registry — is refused before the launch, and
    /// told apart from a Steam that does not run.
    #[test]
    fn a_steam_the_game_will_not_find_is_refused() {
        assert_eq!(steam_verdict(Some(10), &[10]), Ok(()), "the registered Steam runs");
        assert_eq!(steam_verdict(None, &[10]), Ok(()), "nothing registered: let through");
        assert_eq!(
            steam_verdict(Some(13804), &[27992]),
            Err(crate::errors::STEAM_RESTART_NEEDED),
            "stale number"
        );
        assert_eq!(
            steam_verdict(Some(10), &[]),
            Err(crate::errors::STEAM_NOT_RUNNING),
            "no Steam"
        );
    }

    /// SESSION§2.5: a car whose models live in another car's folder goes on
    /// track only with that car in the game. Absent from the game and from
    /// the library, the launch is refused, naming it - the game would crash
    /// seating the driver in a car with no body (the VRC "BOP" Auriel 90).
    #[test]
    fn a_car_without_its_lender_is_refused_with_the_lender_named() {
        let base = crate::testutil::temp_dir("launch_lenders");
        let cfg = AppConfig {
            ac_install_path: Some(base.join("ac")),
            library_path: Some(base.join("lib")),
            ..Default::default()
        };
        let conn = overlay::open(&base.join("overlay.sqlite")).expect("base");
        let cars = base.join("ac").join("content").join("cars");
        std::fs::create_dir_all(cars.join("bop").join("data")).expect("variant");
        std::fs::write(cars.join("bop").join("collider.kn5"), b"KN5").expect("collider");
        std::fs::write(
            cars.join("bop").join("data").join("lods.ini"),
            "[LOD_0]
FILE=../base_car/body.kn5
",
        )
        .expect("lods");

        let refused = ensure_lenders(&conn, &cfg, "bop").expect_err("no body, no session");
        assert_eq!(
            refused,
            crate::errors::with_values(crate::errors::CAR_MODELS_MISSING, &[("name", "base_car")]),
            "the missing car is named"
        );

        std::fs::create_dir_all(cars.join("base_car")).expect("lender");
        std::fs::write(cars.join("base_car").join("body.kn5"), b"KN5").expect("body");
        assert!(
            ensure_lenders(&conn, &cfg, "bop").is_ok(),
            "with its lender in the game, it goes"
        );
    }

    /// A saved session exactly as version 0.6.0 wrote it into
    /// `saved_sessions.json`, trimmed to its `setup` object. Verbatim: the six
    /// fields that have since disappeared are still here (`ai_level_min`,
    /// `ai_level_max`, `year_min`, `year_max`, `abs_auto`,
    /// `traction_control_auto`), and the eleven that arrived after it are
    /// absent.
    const SETUP_0_6_0: &str = r#"{
        "car_id": "ks_praga_r1",
        "car_skin": "red",
        "driver": null,
        "track_id": "spa",
        "track_layout": "layout_gp",
        "session_type": "race",
        "opponents": [
            { "car_id": "ks_lotus_25", "ai_level": 92, "car_skin": "green" },
            { "car_id": "ks_praga_r1", "ai_level": 88, "car_skin": null }
        ],
        "ai_level_min": 85,
        "ai_level_max": 95,
        "laps": 7,
        "weather": "3_clear",
        "time_hours": 14.5,
        "ambient_c": 26,
        "road_c": 31,
        "wind_speed_kmh": 12,
        "wind_direction_deg": 225,
        "year_min": 1990,
        "year_max": 2020,
        "season": "summer",
        "season_date": "2026-02-19T00:00:00",
        "penalties": true,
        "jump_start_penalty": 1,
        "grip": 96,
        "practice_enabled": true,
        "practice_minutes": 15,
        "qualify_enabled": true,
        "qualify_minutes": 10,
        "ghost_car": false,
        "practice_start": "track",
        "damage": 50,
        "fuel_rate": 100,
        "tyre_wear": 150,
        "tyre_blankets": true,
        "abs_auto": true,
        "traction_control_auto": false,
        "ideal_line": false
    }"#;

    /// **The upgrade path, which no amount of use in development exercises.**
    ///
    /// `RaceSetup` lost six fields and gained eleven since 0.6.0, and every
    /// session a user saved back then is read through this very struct on first
    /// launch of the new version (`sessionpreset::migrate_legacy_file`, which
    /// converts them into Content Manager presets). A field arriving without
    /// `#[serde(default)]` would make every one of those sessions unreadable —
    /// the migration logs and skips what it cannot parse, so the user would
    /// simply find their list empty, with nothing on screen to explain it.
    ///
    /// What the assertions protect: the five fields that have no default and
    /// must therefore keep their exact names, the opponents (whose `ai_level`
    /// went from a plain number to `Option<u32>`), and the fact that a removed
    /// field is ignored rather than refused.
    #[test]
    fn a_session_saved_by_the_previous_version_still_reads_back() {
        let setup: RaceSetup = serde_json::from_str(SETUP_0_6_0).expect("a 0.6.0 setup still deserialises");

        assert_eq!(setup.car_id, "ks_praga_r1", "the car is what will be driven");
        assert_eq!(setup.car_skin.as_deref(), Some("red"), "the player skin survives");
        assert_eq!(setup.track_id, "spa");
        assert_eq!(setup.track_layout.as_deref(), Some("layout_gp"), "the layout survives");
        assert_eq!(setup.session_type, SessionType::Race, "the session type survives");
        assert_eq!(setup.laps, 7, "the race length survives");
        assert_eq!(setup.weather, "3_clear");
        assert_eq!(setup.time_hours, 14.5);
        assert_eq!(setup.grip, 96, "the grip survives");
        assert!(setup.penalties, "the flags survive");

        assert_eq!(setup.opponents.len(), 2, "the grid is the reason one saves a session");
        assert_eq!(
            setup.opponents[0].ai_level,
            Some(92),
            "a level posed by hand stays an explicit value, it is not taken for Auto"
        );
        assert_eq!(setup.opponents[0].car_skin.as_deref(), Some("green"));
        assert_eq!(setup.opponents[1].car_skin, None);
    }

    /// The other half of the same rule: what 0.6.0 could not know takes its
    /// default rather than blocking the read, and the two assists it wrote as
    /// booleans land on `Factory` — which is what `abs_auto: true` meant.
    #[test]
    fn what_the_previous_version_never_wrote_takes_its_default() {
        let setup: RaceSetup = serde_json::from_str(SETUP_0_6_0).expect("a 0.6.0 setup still deserialises");

        assert_eq!(
            setup.abs,
            AssistLevel::Factory,
            "an assist with no value left is factory"
        );
        assert_eq!(setup.traction_control, AssistLevel::Factory);
        assert_eq!(setup.start_mode, StartMode::Random, "no starting position was saved");
        assert_eq!(
            setup.ai_level,
            default_ai_level(),
            "the single level replaces the old range"
        );
        assert_eq!(setup.player_ballast, 0, "no handicap was saved");
        assert_eq!(setup.player_restrictor, 0);
        assert!(setup.track_state.is_none(), "track states did not exist yet");
    }
}
