//! User-facing error identifiers.
//!
//! Backend errors travel to the UI as plain strings. Anything a user is meant
//! to read is therefore an **i18n key**, resolved by the frontend (see
//! `src/lib/errors.ts`) — never a sentence in one language, which could not be
//! translated. Same convention as `config::validate`.
//!
//! Technical details (IO, SQLite) keep their raw message: they are diagnostics,
//! not user guidance.

pub const MOD_NOT_FOUND: &str = "errors.modNotFound";
pub const MOD_UNKNOWN: &str = "errors.modUnknown";
// Fiche de pack (§4.4) : un pack sans membre n'existe plus — le dernier
// membre supprimé emporte ses fichiers.
pub const PACK_NOT_FOUND: &str = "errors.packNotFound";
pub const AC_NOT_CONFIGURED: &str = "errors.acNotConfigured";
// The game folder screen asked about an index no scan has produced yet
// (DOSSIER§5.4) - or one a later scan replaced, whose node ids mean nothing.
pub const GAME_FOLDER_NOT_SCANNED: &str = "errors.gameFolderNotScanned";
// "Go back to the previous catalogue" with no previous one kept (REGLES§6.4).
pub const NO_PREVIOUS_CATALOG: &str = "errors.noPreviousCatalog";
// Importing rules from a file that is neither a Pit Box rules export nor a
// library survey (REGLES§9), or one written by a newer version than this one
// reads.
pub const NOT_A_RULES_EXPORT: &str = "errors.notARulesExport";
pub const RULES_EXPORT_TOO_NEW: &str = "errors.rulesExportTooNew";
// A brand logo of the user's (TAXO§9): PNG or SVG, a PNG of at least 64 px.
pub const LOGO_FORMAT: &str = "errors.logoFormat";
pub const LOGO_TOO_SMALL: &str = "errors.logoTooSmall";
// A logo searched online (TAXO§9.1): Wikimedia could not be reached, or the
// file could not be downloaded.
pub const LOGO_SEARCH_UNAVAILABLE: &str = "errors.logoSearchUnavailable";
pub const LOGO_DOWNLOAD_FAILED: &str = "errors.logoDownloadFailed";
pub const LIBRARY_NOT_CONFIGURED: &str = "errors.libraryNotConfigured";
pub const CM_NOT_CONFIGURED: &str = "errors.cmNotConfigured";
// Launching a session onto content the game does not have (SESSION§2). Two
// keys rather than one interpolated with the id: `errorText` resolves a bare
// key, no error here carries a parameter, and knowing WHICH of the two is
// missing is what tells the user where to go - the id itself would say nothing
// they did not just pick on screen.
pub const CAR_NOT_INSTALLED: &str = "errors.carNotInstalled";
pub const TRACK_NOT_INSTALLED: &str = "errors.trackNotInstalled";
// A session asked for while Assetto Corsa still runs (SESSION§2.4): one game
// at a time, whoever started it.
pub const GAME_RUNNING: &str = "errors.gameRunning";
// The session's weather plan cannot be played as it stands on this install
// (METEO§10.1, a `Blocking` issue): the launch is refused rather than run under
// another weather than the one asked for.
pub const WEATHER_PLAN_BLOCKED: &str = "errors.weatherPlanBlocked";
// The stamp plan that has Pure play Pit Box's slots could not be written
// (METEO§4.2): the launch is refused rather than run under a plan of another
// launch.
pub const PURE_SESSION_PLAN_UNWRITABLE: &str = "errors.pureSessionPlanUnwritable";
// Championships (CHAMP§): the round or championship asked for is gone; a
// launch Quick Drive cannot start (two races, sessions out of order); a season
// without the player's entry; a round validation blocks; a file that is no
// `.champ`; a ruleset still used by a championship.
pub const CHAMPIONSHIP_NOT_FOUND: &str = "errors.championshipNotFound";
pub const CHAMPIONSHIP_ROUND_MISSING: &str = "errors.championshipRoundMissing";
pub const CHAMPIONSHIP_LAUNCH_UNSUPPORTED: &str = "errors.championshipLaunchUnsupported";
pub const CHAMPIONSHIP_NO_PLAYER: &str = "errors.championshipNoPlayer";
pub const CHAMPIONSHIP_ROUND_BLOCKED: &str = "errors.championshipRoundBlocked";
/// A race already run, drawn or without a starter: nothing to simulate.
pub const CHAMPIONSHIP_RACE_NOT_LEFT: &str = "errors.championshipRaceNotLeft";
/// Not a qualifying, or one already run or gone past: nothing to pass.
pub const CHAMPIONSHIP_QUALIFYING_NOT_LEFT: &str = "errors.championshipQualifyingNotLeft";
pub const CHAMPIONSHIP_GAME_RUNNING: &str = "errors.championshipGameRunning";
pub const CHAMPIONSHIP_NOT_A_CHAMP: &str = "errors.championshipNotAChamp";
pub const CHAMPIONSHIP_RULESET_IN_USE: &str = "errors.championshipRulesetInUse";
// What a launched season refuses (CHAMP§3.2): another ruleset or weekend
// format, another shape for a round with a result, the removal of a round or
// an entry with a result, and going back to a draft once a session has one.
pub const CHAMPIONSHIP_FROZEN_RULESET: &str = "errors.championshipFrozenRuleset";
pub const CHAMPIONSHIP_FROZEN_FORMAT: &str = "errors.championshipFrozenFormat";
pub const CHAMPIONSHIP_FROZEN_ROUND_SHAPE: &str = "errors.championshipFrozenRoundShape";
pub const CHAMPIONSHIP_FROZEN_ROUND: &str = "errors.championshipFrozenRound";
pub const CHAMPIONSHIP_FROZEN_ENTRY: &str = "errors.championshipFrozenEntry";
pub const CHAMPIONSHIP_HAS_RESULTS: &str = "errors.championshipHasResults";
pub const CHAMPIONSHIP_FROZEN_ROUND_PLACE: &str = "errors.championshipFrozenRoundPlace";
pub const CHAMPIONSHIP_FROZEN_SESSION: &str = "errors.championshipFrozenSession";
pub const CHAMPIONSHIP_FROZEN_FINISHED: &str = "errors.championshipFrozenFinished";
// A `.pitbox` of items (PITBOX§4): not one at all, or written by a newer Pit
// Box (its format, an item kind or an item version unknown here).
pub const SHARE_NOT_A_PITBOX: &str = "errors.shareNotAPitbox";
pub const SHARE_TOO_NEW: &str = "errors.shareTooNew";
/// Not an item this machine can hand over: a built-in ruleset, a Pure plan, a
/// preset of Content Manager's, a mod protected or without its files
/// (PITBOX§5).
pub const SHARE_NOT_EXPORTABLE: &str = "errors.shareNotExportable";
/// Its models are encrypted: its author did not mean it to be handed on
/// (PITBOX§5.9).
pub const SHARE_PROTECTED: &str = "errors.shareProtected";
/// An archive of mods whose `pitbox.json` lists what only a `.pitbox` carries
/// (PITBOX§6.2).
pub const ARCHIVE_IS_PITBOX: &str = "errors.archiveIsPitbox";
// The real weather of a past day (CHAMP§5.5): the round has no reading of it
// (or one with no condition at all); its date is not a date (`YYYY-MM-DD`);
// the day is not over yet, or before the archive begins (1940); the track has
// no known position; the archive could not be reached.
pub const REAL_WEATHER_MISSING: &str = "errors.realWeatherMissing";
pub const REAL_WEATHER_NO_DATE: &str = "errors.realWeatherNoDate";
pub const REAL_WEATHER_OUT_OF_RANGE: &str = "errors.realWeatherOutOfRange";
pub const REAL_WEATHER_NO_POSITION: &str = "errors.realWeatherNoPosition";
pub const REAL_WEATHER_UNREACHABLE: &str = "errors.realWeatherUnreachable";
// A track's position given by hand (§6.5): coordinates out of range; the
// place search could not reach Open-Meteo.
pub const TRACK_POSITION_INVALID: &str = "errors.trackPositionInvalid";
pub const PLACE_SEARCH_UNREACHABLE: &str = "errors.placeSearchUnreachable";
// A thumbnail rendered in the game (GRILLE§7.1): `apps/lua/pitbox_shot` is a
// real folder, not ours; the game never appeared after Content Manager was
// asked; it was still running at the deadline; or it closed without having
// produced a single image (a CSP that cannot, most likely).
pub const GAMESHOT_APP_FOLDER_TAKEN: &str = "errors.gameShotAppFolderTaken";
pub const GAMESHOT_NEVER_STARTED: &str = "errors.gameShotNeverStarted";
pub const GAMESHOT_TIMED_OUT: &str = "errors.gameShotTimedOut";
pub const GAMESHOT_NO_IMAGE: &str = "errors.gameShotNoImage";
// A car that takes its 3D models from another car absent from the game and
// from the library (SESSION§2.5): the game would crash loading it. Carries
// `{name}`, the folder of the missing car (`with_values`).
pub const CAR_MODELS_MISSING: &str = "errors.carModelsMissing";

/// A key with values for its placeholders, as `errors.key{"name":"value"}`:
/// the frontend splits the two back (`$lib/errorKey`) and hands the values to
/// the translation. For the error whose remedy is a name - which car to
/// reinstall - and is no remedy without it.
pub fn with_values(key: &str, values: &[(&str, &str)]) -> String {
    let map: serde_json::Map<String, serde_json::Value> = values
        .iter()
        .map(|(k, v)| ((*k).to_string(), serde_json::Value::String((*v).to_string())))
        .collect();
    format!("{key}{}", serde_json::Value::Object(map))
}
// Online (docs/SPEC-play-online.md). The lobby and `/JSON` ask for the signed-in
// Steam account, and the game needs Steam to play online: its absence is said,
// not worked around. The lobby and a server are told apart because the user's
// next move differs - retry later, or pick another server.
pub const STEAM_NOT_RUNNING: &str = "errors.steamNotRunning";
// Steam runs, but under another number than the one the game will look for
// (SESSION§2.3): only a restart of Steam fixes it.
pub const STEAM_RESTART_NEEDED: &str = "errors.steamRestartNeeded";
pub const STEAM_NOT_SIGNED_IN: &str = "errors.steamNotSignedIn";
pub const LOBBY_UNAVAILABLE: &str = "errors.lobbyUnavailable";
pub const SERVER_UNREACHABLE: &str = "errors.serverUnreachable";
// Presets Content Manager lus comme sessions enregistrées (SESSION§3.6). Un
// preset illisible ou d'un mode sans équivalent Pit Box est **nommé** dans la
// liste avec sa raison, jamais masqué : qui a dix presets et en voit huit se
// demande lesquels ont disparu.
pub const CM_UNREADABLE: &str = "errors.cmUnreadable";
pub const CM_NOT_A_GRID: &str = "errors.cmNotAGrid";
pub const CM_UNSUPPORTED_MODE: &str = "errors.cmUnsupportedMode";
pub const PRESET_NOT_OURS: &str = "errors.presetNotOurs";
// Ce qu'une conversion depuis un preset CM n'a pas pu porter — affiché dans le
// bandeau jaune après chargement, jamais tu.
pub const CM_NOTE_NO_PLAYER_SKIN: &str = "errors.cmNoteNoPlayerSkin";
pub const CM_NOTE_DRAWN_GRID: &str = "errors.cmNoteDrawnGrid";
pub const SEVENZIP_NOT_CONFIGURED: &str = "errors.sevenzipNotConfigured";
pub const VERSION_NOT_FOUND: &str = "errors.versionNotFound";
pub const ACTIVE_VERSION_NOT_FOUND: &str = "errors.activeVersionNotFound";
pub const NO_ACTIVE_VERSION: &str = "errors.noActiveVersion";
pub const NO_VERSION_TO_ACTIVATE: &str = "errors.noVersionToActivate";
pub const VERSION_FILES_MISSING: &str = "errors.versionFilesMissing";
// Suppression d'une version (§10) : la version en place n'est pas
// supprimable — en activer une autre d'abord est une décision, pas un détail.
pub const VERSION_IS_ACTIVE: &str = "errors.versionIsActive";
// A version in the showcase (ESPACE R5): its heavy files are gone, and a
// skeleton laid in `content/` would crash AC and Content Manager on loading.
pub const CONTENT_FREED: &str = "errors.contentFreed";
// Kunos content, or a mod installed outside Pit Box: no library copy to free,
// its only files are the game's.
pub const STOCK_NOT_FREEABLE: &str = "errors.stockNotFreeable";
pub const LAYER_NOT_FOUND: &str = "errors.layerNotFound";
pub const PENDING_NOT_FOUND: &str = "errors.pendingNotFound";
pub const PENDING_UNKNOWN_ACTION: &str = "errors.pendingUnknownAction";
pub const PENDING_ALREADY_KNOWN: &str = "errors.pendingAlreadyKnown";
pub const PENDING_APP_NOT_REPLACED: &str = "errors.pendingAppNotReplaced";
pub const APP_NOT_FOUND: &str = "errors.appNotFound";
pub const SUB_MOD_NOT_FOUND: &str = "errors.subModNotFound";
pub const SOUND_NOT_FOUND: &str = "errors.soundNotFound";
pub const TARGET_CAR_UNKNOWN: &str = "errors.targetCarUnknown";
pub const NOT_A_SOUND_MOD: &str = "errors.notASoundMod";
pub const NOT_A_SKIN: &str = "errors.notASkin";
pub const SOUND_BANK_MISSING: &str = "errors.soundBankMissing";
pub const SOUND_CODEC_UNSUPPORTED: &str = "errors.soundCodecUnsupported";
pub const SOUND_NO_ENGINE_SAMPLE: &str = "errors.soundNoEngineSample";
pub const BUNDLED_NOT_REMOVABLE: &str = "errors.bundledNotRemovable";
pub const STOCK_NOT_ACTIVATABLE: &str = "errors.stockNotActivatable";
pub const UNMANAGED_NOT_ACTIVATABLE: &str = "errors.unmanagedNotActivatable";
pub const UNMANAGED_NO_LAYER: &str = "errors.unmanagedNoLayer";
// Only a freshly imported mod — one complete version, no layers of its own —
// can become a layer of another mod of the same kind (§4.3bis).
pub const NOT_LAYERABLE: &str = "errors.notLayerable";
pub const INCONSISTENT_STOCK: &str = "errors.inconsistentStock";
pub const EMPTY_STOCK_BACKUP: &str = "errors.emptyStockBackup";
pub const REAL_FOLDER_IN_CONTENT: &str = "errors.realFolderInContent";
pub const REAL_APP_FOLDER_UNTOUCHED: &str = "errors.realAppFolderUntouched";
pub const REAL_APP_FOLDER_EXISTS: &str = "errors.realAppFolderExists";
pub const NOT_A_JUNCTION: &str = "errors.notAJunction";
/// A file an "other" mod laid could not be taken out: the game, most often.
pub const LAID_FILE_IN_USE: &str = "errors.laidFileInUse";
pub const NOT_DEPLOYED_BY_PITBOX: &str = "errors.notDeployedByPitbox";
// Chemin non-Windows (create_junction) : jamais atteint sur la cible réelle.
#[allow(dead_code)]
pub const JUNCTIONS_WINDOWS_ONLY: &str = "errors.junctionsWindowsOnly";
pub const KEPT_ARCHIVE_MISSING: &str = "errors.keptArchiveMissing";
pub const NO_KEPT_ARCHIVE: &str = "errors.noKeptArchive";
pub const NO_CONTENT_IN_ARCHIVE: &str = "errors.noContentInArchive";
pub const SHOWROOM_EXE_MISSING: &str = "errors.showroomExeMissing";
pub const DOCUMENTS_NOT_FOUND: &str = "errors.documentsNotFound";
pub const UNNAMED_MOD_FOLDER: &str = "errors.unnamedModFolder";
pub const PATH_OUTSIDE_RESOURCES: &str = "errors.pathOutsideResources";
pub const RESOURCE_TOO_LARGE: &str = "errors.resourceTooLarge";
pub const NOT_A_DIRECTORY: &str = "errors.notADirectory";
pub const REAL_FOLDER_GUARD: &str = "errors.realFolderGuard";
pub const MUSIC_FOLDER_EMPTY: &str = "errors.musicFolderEmpty";
pub const MEDIA_NOT_A_FILE: &str = "errors.mediaNotAFile";
/// "Keep" on a replay that is not one of the game's autosaves (RESULTAT§6.1).
pub const REPLAY_NOT_AN_AUTOSAVE: &str = "errors.replayNotAnAutosave";
/// "Keep" where a kept replay of that name already exists.
pub const REPLAY_NAME_TAKEN: &str = "errors.replayNameTaken";
/// "Again" on a session whose launch can no longer be read.
pub const SESSION_NOT_RELAUNCHABLE: &str = "errors.sessionNotRelaunchable";
pub const IMPORT_CANCELLED: &str = "errors.importCancelled";
pub const NOT_ENOUGH_DISK_SPACE: &str = "errors.notEnoughDiskSpace";
pub const NOTHING_TO_IMPORT_IN_ARCHIVE: &str = "errors.nothingToImportInArchive";
pub const NOTHING_TO_IMPORT_IN_FOLDER: &str = "errors.nothingToImportInFolder";
/// Un `.kn5` déposé seul, qui n'est pas un mannequin de pilote : rien ne dit
/// où il irait (voir `importer::stage_loose_model`).
pub const NOT_A_DRIVER_MODEL: &str = "errors.notADriverModel";
pub const TEMP_DIR_UNAVAILABLE: &str = "errors.tempDirUnavailable";
// Aperçu 3D des voitures (PREVIEW§7.1). Aucune de ces
// erreurs ne doit ressembler à une panne : l'aperçu 3D est un bonus visuel,
// l'UI retombe sur `preview.jpg` avec un badge discret (PREVIEW§8.5).
pub const WIKI_NOT_AN_ENTITY: &str = "errors.wikiNotAnEntity";
pub const PREVIEW_MODEL_NOT_FOUND: &str = "errors.previewModelNotFound";
pub const PREVIEW_PROTECTED: &str = "errors.previewProtected";
pub const PREVIEW_SUPERSEDED: &str = "errors.previewSuperseded";
// Mod updates (§4.7). Two keys, because they call for two different moves:
// the registry being out of reach means "try again later", a download that
// breaks off means "try that one again".
pub const UPDATE_REGISTRY_UNAVAILABLE: &str = "errors.updateRegistryUnavailable";
pub const UPDATE_DOWNLOAD_FAILED: &str = "errors.updateDownloadFailed";
// Lists of links (§4.8).
pub const LINK_LIST_TOO_LARGE: &str = "errors.linkListTooLarge";
pub const LINK_LIST_EMPTY: &str = "errors.linkListEmpty";
pub const LINK_REFUSED: &str = "errors.linkRefused";
pub const LINK_TOO_LARGE: &str = "errors.linkTooLarge";
pub const DOWNLOADS_FOLDER_NOT_FOUND: &str = "errors.downloadsFolderNotFound";
// Library transfer (EXPORT§7.3). The inspection says the same refusals with
// their count and version (`transfer::Refusal`); these are what the import
// itself returns when one is met anyway.
pub const TRANSFER_NOT_AN_EXPORT: &str = "errors.transferNotAnExport";
pub const TRANSFER_INCOMPATIBLE: &str = "errors.transferIncompatible";
// Create Your Own, the story editor (docs/story/SPEC-story-mode.md).
pub const STORY_NOT_A_STORY: &str = "errors.storyNotAStory";
pub const STORY_FOLDER_NOT_EMPTY: &str = "errors.storyFolderNotEmpty";
/// A story file changed outside Pit Box since the editor read it: reloaded,
/// never overwritten (`story::studio::save_file`).
pub const STORY_FILE_CHANGED: &str = "errors.storyFileChanged";
/// A file the author picked to bring into a story is of a kind a story
/// cannot carry (`story::frames::import_file`).
pub const STORY_FILE_KIND: &str = "errors.storyFileKind";
/// Undo or redo in the story editor refused: a file the edit touched was
/// changed outside Pit Box since, and the history was dropped.
pub const STORY_HISTORY_OUTDATED: &str = "errors.storyHistoryOutdated";
// Story Mode, the player side.
/// The story does not read, or its checks find errors: it does not start.
pub const STORY_HAS_ERRORS: &str = "errors.storyHasErrors";
/// "Continue" on a story with no game under way.
pub const STORY_NO_GAME: &str = "errors.storyNoGame";
/// The story changed since the game was saved, and the save points to what
/// it no longer has.
pub const STORY_SAVE_STALE: &str = "errors.storySaveStale";
/// The save file does not read: damaged, or from a newer Pit Box.
pub const STORY_SAVE_UNREADABLE: &str = "errors.storySaveUnreadable";
// Story packages (`story::packages`).
/// Not a story package, or one missing its manifest.
pub const STORY_PACKAGE_UNREADABLE: &str = "errors.storyPackageUnreadable";
/// A package from a newer Pit Box: a format or an item kind unknown here.
pub const STORY_PACKAGE_TOO_NEW: &str = "errors.storyPackageTooNew";
/// A file of the package is not what its manifest says.
pub const STORY_PACKAGE_DAMAGED: &str = "errors.storyPackageDamaged";
/// The packaged story does not read, or its checks find errors: not installed.
pub const STORY_PACKAGE_HAS_ERRORS: &str = "errors.storyPackageHasErrors";
/// The story or its permission register has errors: the package is not built.
pub const STORY_BUILD_BLOCKED: &str = "errors.storyBuildBlocked";
/// A package's manifest or item could not be downloaded.
pub const STORY_PACKAGE_DOWNLOAD_FAILED: &str = "errors.storyPackageDownloadFailed";
/// The player stopped the download: nothing changed.
pub const STORY_PACKAGE_CANCELLED: &str = "errors.storyPackageCancelled";
/// What a link leads to is not a story package's manifest.
pub const STORY_LINK_NOT_A_PACKAGE: &str = "errors.storyLinkNotAPackage";
/// The game's folder holds a copy of a car or track Pit Box does not
/// manage: the story's own version cannot stand in for it.
pub const STORY_VERSION_UNMANAGED: &str = "errors.storyVersionUnmanaged";
/// An install or an uninstall while a story's session has changed mods the
/// running game reads.
pub const STORY_SESSION_UNDER_WAY: &str = "errors.storySessionUnderWay";
/// The AI connector's bridge is not beside Pit Box (MCP§2): no client can
/// connect, and there is nothing to put in a package.
pub const MCP_BRIDGE_MISSING: &str = "errors.mcpBridgeMissing";
