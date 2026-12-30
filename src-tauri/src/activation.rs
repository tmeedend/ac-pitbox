//! Activation / désactivation dans `content/` (§2/§7).
//!
//! **Deux mécanismes de déploiement, au choix (`prefs.deploy_mode`, §12)** :
//! - **Hardlinks par fichier** (`deploy.rs`, défaut) : zéro duplication, zéro
//!   reparse point, pas de droits admin — exige que bibliothèque et jeu
//!   soient sur le même disque (`CreateHardLinkW` ne traverse pas les volumes).
//! - **Symlink** (`mklink /D`, ci-dessous `create_dir_symlink`) : marche sur
//!   n'importe quel disque, mais exige le mode développeur Windows ou une élévation
//!   (déconseillée). C'était l'ancien mécanisme par défaut avant la bascule
//!   hardlinks ; redevenu un choix explicite plutôt qu'un vestige.
//!
//! Le choix ne s'applique qu'à une base **sans couche active** — voir
//! `deploy_base` ci-dessous et `compose.rs` pour la raison (une junction ne
//! peut pas fusionner plusieurs sources). `is_mod_active`/`activate`/
//! `deactivate` reconnaissent les deux formes sur le disque, quel que soit le
//! réglage courant : un mod déployé sous l'autre mode reste actif tel quel et
//! ne se migre qu'à sa prochaine (ré)activation, jamais de force.
//!
//! Les apps, les livrées ajoutées et les dossiers des « autres mods » passent,
//! eux, par une vraie junction (`create_junction`), quel que soit le mode.
//! `is_junction`/`remove_junction` reconnaissent les deux sortes de lien.
//!
//! Garde-fou absolu : on ne supprime JAMAIS dans `content/` un dossier qui
//! n'est ni une junction/symlink créée par l'app, ni un déploiement hardlinks
//! marqué (`deploy::is_deployed`) — protection du contenu installé hors de
//! l'app (Kunos, autre outil).

use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use rusqlite::Connection;

use crate::config::AppConfig;
use crate::deploy;
use crate::modscan::ModKind;
use crate::overlay;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Vrai si le chemin existe et est un point de reparse (junction/symlink).
/// `symlink_metadata` ne suit pas le lien : un vrai dossier renvoie `false`.
pub fn is_junction(path: &Path) -> bool {
    std::fs::symlink_metadata(path)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
}

pub(crate) fn content_link(cfg: &AppConfig, kind: ModKind, id: &str) -> Option<PathBuf> {
    cfg.ac_install_path
        .as_ref()
        .map(|ac| ac.join("content").join(kind.content_folder()).join(id))
}

/// Vrai si le mod est actif : déploiement hardlinks marqué (mécanisme
/// courant) OU symlink géré par l'app (ancien mécanisme, toujours reconnu).
pub fn is_mod_active(cfg: &AppConfig, kind: ModKind, id: &str) -> bool {
    content_link(cfg, kind, id).is_some_and(|l| is_junction(&l) || deploy::is_deployed(&l))
}

/// Runs `mklink <flag> "link" "target"` without a console window. An empty
/// flag makes a file symlink.
fn mklink(flag: &str, link: &Path, target: &Path) -> Result<(), String> {
    let mut cmd = Command::new("cmd");
    cmd.arg("/C");
    // raw_arg : on maîtrise nous-mêmes les guillemets (chemins à espaces).
    #[cfg(windows)]
    {
        cmd.raw_arg(format!("mklink {flag} \"{}\" \"{}\"", link.display(), target.display()));
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = (flag, link, target);
        return Err(crate::errors::JUNCTIONS_WINDOWS_ONLY.into());
    }

    let out = cmd
        .output()
        .inspect_err(|e| {
            log::warn!(
                "mklink {flag} {} -> {}: spawn failed: {e}",
                link.display(),
                target.display()
            )
        })
        .map_err(|e| format!("impossible de créer le lien : {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        log::warn!("mklink {flag} {} -> {}: {err}", link.display(), target.display());
        Err(format!("mklink a échoué : {err}"))
    }
}

/// Creates the folder link `link` → `target` for an app, an added livery or a
/// folder of an "other" mod: a **junction**, which asks for neither Developer
/// Mode nor elevation and crosses local drives. A library on a network share
/// is out of a junction's reach: it falls back to a symlink.
///
/// Never for a whole car or track: AC crashed on a track behind a junction
/// (602950cd) - see [`create_dir_symlink`].
pub fn create_junction(link: &Path, target: &Path) -> Result<(), String> {
    mklink("/J", link, target).or_else(|_| create_dir_symlink(link, target))
}

/// Creates the directory symlink `link` → `target` for a whole car or track
/// (`deploy_mode = "symlink"`, §2). Needs Developer Mode or elevation.
pub fn create_dir_symlink(link: &Path, target: &Path) -> Result<(), String> {
    mklink("/D", link, target)
}

/// Lays the single file `src` at `dst`, for an "other" mod adding one to a
/// folder the game already has (§7.3): a hardlink, which needs no right at
/// all. On two drives, a symlink where Windows allows one, else a copy - and
/// always a copy for [`deploy::always_copied`].
///
/// A hardlink reads as an ordinary file: taking it back is the caller's to
/// prove (`others::take_back`), [`remove_junction`] refuses it.
pub fn create_file_link(dst: &Path, src: &Path) -> Result<(), String> {
    if !deploy::always_copied(dst) && (std::fs::hard_link(src, dst).is_ok() || mklink("", dst, src).is_ok()) {
        return Ok(());
    }
    std::fs::copy(src, dst)
        .map(|_| ())
        .map_err(|e| format!("copie de {} : {e}", src.display()))
}

/// Supprime la junction ou le lien fichier `link` (sans toucher à la cible).
/// Refuse si ce n'est ni l'un ni l'autre (garde-fou). `Metadata::is_dir()` ne
/// distingue pas fiablement les deux sur un point de reparse (Windows renvoie
/// `is_dir=false` pour une junction comme pour un lien fichier via
/// `symlink_metadata`) — on tente `remove_dir` (le cas historique, junctions)
/// puis on replie sur `remove_file` (lien fichier), plutôt que d'inspecter des
/// attributs peu fiables.
pub fn remove_junction(link: &Path) -> Result<(), String> {
    if !is_junction(link) {
        // Cas fréquent et bénin (garde-fou best-effort déjà inactif) : pas de
        // log, ce n'est pas un échec d'opération.
        return Err(crate::errors::NOT_A_JUNCTION.into());
    }
    if std::fs::remove_dir(link).is_ok() {
        return Ok(());
    }
    std::fs::remove_file(link)
        .inspect_err(|e| log::warn!("remove_junction {}: {e}", link.display()))
        .map_err(|e| format!("suppression du lien : {e}"))
}

/// Le garde-fou absolu du module : un vrai dossier dans `content/` n'est jamais
/// touché. Message destiné à l'utilisateur, donc clé i18n (cf. `errors.rs`).
const GUARD_MSG: &str = crate::errors::REAL_FOLDER_GUARD;

/// Déploie une base sans couche (§2) : par symlink si `cfg.prefs.deploy_mode
/// == "symlink"`, sinon par hardlinks (défaut). Partagé par `activate` et
/// `compose::recompose_managed` — les deux endroits qui déploient une base
/// telle quelle, sans fusion. Une base à composer avec des couches actives
/// n'utilise JAMAIS cette fonction : `compose_tree` fusionne plusieurs
/// sources dans un seul dossier, ce qu'une junction (un seul lien direct vers
/// UNE cible) ne peut pas faire — un mod à couches reste donc en hardlinks
/// quel que soit le mode choisi.
pub(crate) fn deploy_base(
    cfg: &AppConfig,
    source: &Path,
    link: &Path,
    mod_id: &str,
    kind: ModKind,
) -> Result<(), String> {
    if cfg.prefs.deploy_mode == "symlink" {
        create_dir_symlink(link, source)
    } else {
        deploy::deploy_tree(source, link, mod_id, kind.into())
    }
}

/// Active un mod : déploie `content/<type>s/<id>` depuis la version choisie,
/// selon le mode courant (`deploy_base`). Si `version_id` est fourni, il
/// devient la version active.
pub fn activate(conn: &Connection, cfg: &AppConfig, mod_id: &str, version_id: Option<&str>) -> Result<(), String> {
    let m = overlay::get_mod(conn, mod_id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::MOD_NOT_FOUND)?;
    if m.is_stock {
        // Deux raisons distinctes de refuser, deux messages : le contenu de
        // base est toujours là par nature, un mod non géré attend d'être
        // retiré du jeu puis importé (§8.2) — dire « contenu de base »
        // à quelqu'un qui regarde son propre mod ne lui apprend rien, et ne
        // lui dit pas ce qu'il peut faire.
        return Err(if m.is_unmanaged {
            crate::errors::UNMANAGED_NOT_ACTIVATABLE.into()
        } else {
            crate::errors::STOCK_NOT_ACTIVATABLE.to_string()
        });
    }
    let kind = ModKind::from_column(&m.kind);
    let switching = version_id.is_some_and(|v| m.active_version_id.as_deref() != Some(v));

    let vid = version_id
        .map(str::to_string)
        .or(m.active_version_id)
        .ok_or(crate::errors::NO_VERSION_TO_ACTIVATE)?;
    // A skeleton never enters the game (ESPACE R5): checked before anything
    // in `content/` is touched, so a refusal leaves the current state as is.
    crate::skeleton::guard(conn, &vid)?;
    let stored = overlay::get_version_path(conn, &vid)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::VERSION_NOT_FOUND)?;
    let target =
        crate::libpath::resolve(cfg.library_path.as_deref(), &stored).ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    let link = content_link(cfg, kind, mod_id).ok_or(crate::errors::AC_NOT_CONFIGURED)?;

    // Garde-fou + nettoyage d'un déploiement existant, quelle que soit sa
    // forme (symlink ou hardlinks). Toute réactivation redéploie selon le
    // mode courant (`deploy_base` ci-dessous), migrant transparemment un mod
    // resté sous l'autre mode. Une erreur de `symlink_metadata` = le lien
    // n'existe pas : rien à nettoyer.
    if let Ok(meta) = std::fs::symlink_metadata(&link) {
        if meta.file_type().is_symlink() {
            remove_junction(&link)?;
        } else if deploy::is_deployed(&link) {
            crate::authoracd::bring_back(conn, cfg, mod_id, &link)?;
            deploy::remove_deployment(&link)?;
        } else {
            return Err(GUARD_MSG.into());
        }
    }

    // Another version made active (§8.3): a sound mod lives in the `sfx/` of
    // the version it was laid on, so it comes off that version first - the
    // version left keeps its own sound, the one coming in plays its own. The
    // sheet lays it again if the user asks (`submods::leave_version`). After
    // the guard: a switch it refuses leaves the sound as it was.
    if switching && kind == ModKind::Car {
        crate::submods::leave_version(conn, cfg, mod_id);
    }
    // A skin stored apart is projected into the `skins/` of a version folder
    // (§8.3), and the version coming in may never have been active since the
    // skin came: projected into it before it is deployed, or the skin leaves
    // the game. Only into the library folder - `content/` is written by
    // `deploy_base` alone.
    if switching {
        crate::submods::enter_version(conn, cfg, mod_id, &target);
    }

    deploy_base(cfg, &target, &link, mod_id, kind)?;
    overlay::set_active_version(conn, mod_id, &vid).map_err(|e| e.to_string())?;
    // Compose par-dessus la base si le mod a des couches actives (§4.4) ;
    // sans couche, recompose ré-affirme simplement la junction vers la version.
    crate::compose::recompose(conn, cfg, mod_id)?;
    // Ajouts au jeu (§4.5.3) : ce que l'archive livrait hors de
    // `content/<type>/<id>` et qui appartient au mod. Best-effort — un
    // ajout non posé (emplacement déjà occupé) ne doit pas empêcher de
    // conduire, mais laisse une trace.
    if let Err(e) = crate::extras::deploy(conn, cfg, kind.into(), mod_id) {
        log::warn!("deploy_extras {mod_id}: {e}");
    }
    // Ce que le **pack** livrait autour de ses mods (§4.4) : posé dès qu'un de
    // ses membres est actif. `sync_pack` fait les deux sens, il est donc juste
    // de l'appeler ici comme à la désactivation.
    if let Some(pack) = &m.source_pack {
        crate::extras::sync_pack(conn, cfg, pack);
    }
    Ok(())
}

/// Désactive un mod : retire son déploiement, quelle que soit sa forme
/// (junction ou hardlinks) — le contenu reste dans la bibliothèque.
pub fn deactivate(conn: &Connection, cfg: &AppConfig, mod_id: &str) -> Result<(), String> {
    let m = overlay::get_mod(conn, mod_id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::MOD_NOT_FOUND)?;
    let kind = ModKind::from_column(&m.kind);
    let link = content_link(cfg, kind, mod_id).ok_or(crate::errors::AC_NOT_CONFIGURED)?;

    // Une erreur de `symlink_metadata` = rien sur le disque, donc déjà inactif.
    if let Ok(meta) = std::fs::symlink_metadata(&link) {
        if meta.file_type().is_symlink() {
            remove_junction(&link)?;
        } else if deploy::is_deployed(&link) {
            crate::authoracd::bring_back(conn, cfg, mod_id, &link)?;
            deploy::remove_deployment(&link)?;
        } else {
            return Err(GUARD_MSG.into());
        }
    }
    // Les couches (§4.4) restent enregistrées et seront réappliquées à la
    // prochaine activation — plus de dossier de composition intermédiaire à
    // nettoyer (le contenu composé, s'il y en avait, vivait directement dans
    // `link`, déjà retiré ci-dessus).
    // Ajouts au jeu (§4.5.3) : retirés exactement comme ils ont été posés. Ils
    // restent en bibliothèque, donc réactivables sans réimport.
    if let Err(e) = crate::extras::undeploy(conn, cfg, mod_id) {
        log::warn!("undeploy_extras {mod_id}: {e}");
    }
    // Les ajouts du pack ne partent que si **aucun** membre ne reste actif :
    // désactiver une voiture d'un pack de vingt ne doit pas emporter la font
    // dont les dix-neuf autres dépendent.
    if let Some(pack) = &m.source_pack {
        crate::extras::sync_pack(conn, cfg, pack);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn junction_create_remove_and_guard() {
        // Windows uniquement (mklink). Ignoré ailleurs.
        if !cfg!(windows) {
            return;
        }
        let base = crate::testutil::temp_dir("junc");
        let target = base.join("target");
        let link = base.join("link");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("file.txt"), b"hello").unwrap();

        // Création + détection.
        create_junction(&link, &target).expect("junction créée");
        assert!(is_junction(&link), "doit être détectée comme junction");
        assert!(link.join("file.txt").is_file(), "contenu visible via la junction");

        // Suppression de la junction : la cible reste intacte.
        remove_junction(&link).expect("junction supprimée");
        assert!(!link.exists());
        assert!(target.join("file.txt").is_file(), "cible préservée");

        // Garde-fou : remove_junction refuse un vrai dossier.
        let real = base.join("real");
        std::fs::create_dir_all(&real).unwrap();
        assert!(remove_junction(&real).is_err(), "refus sur un vrai dossier");
        assert!(real.exists(), "vrai dossier non supprimé");
    }

    /// §2: a `data.acd` an "other" mod supplies on its own is a copy too, or
    /// Content Manager would rewrite the library's through the link.
    #[test]
    fn a_single_data_acd_is_a_copy() {
        let base = crate::testutil::temp_dir("file-acd");
        let (src, dst) = (base.join("stored.acd"), base.join("data.acd"));
        std::fs::write(&src, "author").unwrap();
        create_file_link(&dst, &src).unwrap();
        std::fs::write(&dst, "rewritten for a race").unwrap();
        assert_eq!(std::fs::read(&src).unwrap(), b"author", "library untouched");
    }

    /// §2: the default mode promises nothing to change in Windows, so what is
    /// laid for an app or a livery must be a junction, not a symlink - on a
    /// machine with Developer Mode on, both would work and hide it.
    #[test]
    fn a_folder_link_is_a_junction_not_a_symlink() {
        if !cfg!(windows) {
            return;
        }
        let base = crate::testutil::temp_dir("junc-kind");
        let target = base.join("target");
        std::fs::create_dir_all(&target).unwrap();
        let link = base.join("link");
        create_junction(&link, &target).unwrap();

        let out = Command::new("fsutil")
            .args(["reparsepoint", "query"])
            .arg(&link)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).to_lowercase();
        assert!(text.contains("0xa0000003"), "mount point tag expected, got: {text}");
    }

    /// §7.3: a single file is laid without any right, as a hardlink - and the
    /// guard refuses to remove it, since nothing tells it from a game file.
    #[test]
    fn a_single_file_is_hardlinked_and_the_guard_refuses_it() {
        let base = crate::testutil::temp_dir("file-link");
        let src = base.join("src.txt");
        let laid = base.join("laid.txt");
        std::fs::write(&src, b"hello").unwrap();

        create_file_link(&laid, &src).unwrap();
        assert!(!is_junction(&laid), "not a symlink");
        std::fs::write(&src, b"changed").unwrap();
        assert_eq!(std::fs::read(&laid).unwrap(), b"changed", "same file, not a copy");
        assert!(remove_junction(&laid).is_err(), "refused: reads as a real file");
        assert!(laid.is_file());
    }

    /// File symlinks laid by an earlier version still come off.
    #[cfg(windows)]
    #[test]
    fn an_earlier_file_symlink_is_removed_without_its_target() {
        let base = crate::testutil::temp_dir("file-symlink");
        let src = base.join("src.txt");
        let link = base.join("link.txt");
        std::fs::write(&src, b"hello").unwrap();
        if std::os::windows::fs::symlink_file(&src, &link).is_err() {
            return; // no Developer Mode here
        }
        remove_junction(&link).unwrap();
        assert!(!link.exists());
        assert!(src.is_file(), "target kept");
    }

    #[test]
    fn activate_deactivate_leave_no_history() {
        // Activer/désactiver un mod ne doit plus polluer son historique.
        if !cfg!(windows) {
            return;
        }
        let base = crate::testutil::temp_dir("acthist");
        let ac = base.join("ac");
        let library = base.join("library");
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let carv = library.join("cars").join("test_car").join("v1");
        std::fs::create_dir_all(&carv).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(&conn, "test_car", "Car", Some("B"), Some("Test"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "test_car",
            Some("1.0"),
            None,
            &now,
            &carv.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "test_car", "v1").unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac),
            library_path: Some(library),
            ..Default::default()
        };

        activate(&conn, &cfg, "test_car", None).unwrap();
        deactivate(&conn, &cfg, "test_car").unwrap();

        assert!(overlay::get_history(&conn, "test_car").unwrap().is_empty());
    }

    /// Circuit de test (Spa) : `activate` doit déployer par hardlinks (§2), pas
    /// par symlink — sans droits admin (aucune élévation dans ce test, comme
    /// en usage réel : `CreateHardLinkW` n'en a jamais besoin, contrairement à
    /// `CreateSymbolicLink`). Vérifie aussi que `deactivate` retire proprement
    /// le déploiement sans toucher à la bibliothèque.
    #[test]
    fn activate_deploys_spa_via_hardlinks_not_symlink() {
        let base = crate::testutil::temp_dir("hardlink-spa");
        let ac = base.join("ac");
        let library = base.join("library");
        std::fs::create_dir_all(ac.join("content").join("tracks")).unwrap();
        let spav1 = library.join("tracks").join("spa").join("v1");
        std::fs::create_dir_all(spav1.join("ui")).unwrap();
        std::fs::write(spav1.join("ui").join("ui_track.json"), br#"{"name":"Spa"}"#).unwrap();
        std::fs::create_dir_all(spav1.join("ai")).unwrap();
        std::fs::write(spav1.join("ai").join("fast_lane.ai"), b"AI_DATA").unwrap();

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(&conn, "spa", "Track", Some("B"), Some("Spa"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "spa",
            Some("1.0"),
            None,
            &now,
            &spav1.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "spa", "v1").unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library),
            ..Default::default()
        };

        activate(&conn, &cfg, "spa", None).unwrap();
        let link = ac.join("content").join("tracks").join("spa");

        assert!(!is_junction(&link), "plus de reparse point — vrai dossier");
        assert!(deploy::is_deployed(&link), "marqueur de déploiement hardlinks présent");
        assert!(
            link.join("ui").join("ui_track.json").is_file(),
            "toute l'arborescence est là (ex. ai/)"
        );
        assert!(link.join("ai").join("fast_lane.ai").is_file());
        assert!(
            is_mod_active(&cfg, ModKind::Track, "spa"),
            "détecté actif via le nouveau mécanisme"
        );

        deactivate(&conn, &cfg, "spa").unwrap();
        assert!(!link.exists(), "déploiement retiré");
        assert!(
            spav1.join("ai").join("fast_lane.ai").is_file(),
            "bibliothèque intacte après désactivation"
        );
        assert!(!is_mod_active(&cfg, ModKind::Track, "spa"));
    }

    /// Un mod encore actif sous l'ancien mécanisme (symlink `mklink /D`) doit
    /// rester détecté actif tel quel (aucune migration forcée), et se migrer
    /// tout seul, silencieusement, à sa prochaine (ré)activation.
    #[test]
    fn legacy_symlinked_mod_still_detected_active_and_migrates_on_reactivate() {
        if !cfg!(windows) {
            return;
        }
        let base = crate::testutil::temp_dir("legacy-sym");
        let ac = base.join("ac");
        let library = base.join("library");
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let carv = library.join("cars").join("legacy_car").join("v1");
        std::fs::create_dir_all(&carv).unwrap();
        std::fs::write(carv.join("data.txt"), "legacy").unwrap();

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(&conn, "legacy_car", "Car", Some("B"), Some("Legacy"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "legacy_car",
            Some("1.0"),
            None,
            &now,
            &carv.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "legacy_car", "v1").unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library),
            ..Default::default()
        };

        // Simule un mod activé sous l'ancien mécanisme, sans passer par `activate`.
        let link = ac.join("content").join("cars").join("legacy_car");
        if create_dir_symlink(&link, &carv).is_err() {
            return; // no Developer Mode: no legacy symlink to migrate
        }
        assert!(is_junction(&link));

        assert!(
            is_mod_active(&cfg, ModKind::Car, "legacy_car"),
            "symlink hérité toujours reconnu actif"
        );

        // Réactiver (ex. changement de version, ou juste re-cliquer Activer)
        // migre silencieusement vers les hardlinks.
        activate(&conn, &cfg, "legacy_car", None).unwrap();
        assert!(!is_junction(&link), "migré : plus un symlink");
        assert!(deploy::is_deployed(&link), "migré : déploiement hardlinks");
        assert!(link.join("data.txt").is_file());
    }

    /// §2 : `deploy_mode = "symlink"` doit faire déployer `activate` par
    /// junction (ancien mécanisme, redevenu un choix explicite) plutôt que par
    /// hardlinks — sans droits admin requis pour créer une junction, seule
    /// `mklink /D` en a besoin, et ce test ne s'exécute jamais élevé.
    #[test]
    fn activate_deploys_via_junction_when_symlink_mode_selected() {
        if !cfg!(windows) {
            return;
        }
        let base = crate::testutil::temp_dir("symlink-mode");
        let ac = base.join("ac");
        let library = base.join("library");
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let carv = library.join("cars").join("sym_car").join("v1");
        std::fs::create_dir_all(&carv).unwrap();
        std::fs::write(carv.join("data.txt"), "hi").unwrap();

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(&conn, "sym_car", "Car", Some("B"), Some("Sym"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "sym_car",
            Some("1.0"),
            None,
            &now,
            &carv.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "sym_car", "v1").unwrap();
        let mut cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library),
            ..Default::default()
        };
        cfg.prefs.deploy_mode = "symlink".into();

        // Exige le mode développeur (ou une élévation, déconseillée) — sans
        // l'un des deux, `mklink /D` échoue en environnement CI standard :
        // le test ne prouve alors rien de plus que « ignoré », pas un échec.
        if activate(&conn, &cfg, "sym_car", None).is_err() {
            return;
        }
        let link = ac.join("content").join("cars").join("sym_car");
        assert!(is_junction(&link), "mode symlink : junction, pas des hardlinks");
        assert!(!deploy::is_deployed(&link), "pas de marqueur hardlinks en mode symlink");
        assert!(link.join("data.txt").is_file());

        deactivate(&conn, &cfg, "sym_car").unwrap();
        assert!(!link.exists());
        assert!(carv.join("data.txt").is_file(), "bibliothèque intacte");
    }

    /// Rule (§8.2): a mod installed outside Pit Box is refused for
    /// activation like base content — the app owns neither folder — but with
    /// its own message. Being told "Kunos base content" about one's own mod
    /// explains nothing.
    #[test]
    fn unmanaged_mod_is_refused_activation_with_its_own_reason() {
        let base = crate::testutil::temp_dir("act-unmanaged");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(base.join("ac")),
            library_path: Some(base.join("library")),
            ..Default::default()
        };
        overlay::upsert_stock_mod(&conn, "srp", "Track", None, Some("Shutoko"), "now", true).unwrap();
        overlay::upsert_stock_mod(&conn, "monza", "Track", None, Some("Monza"), "now", false).unwrap();

        assert_eq!(
            activate(&conn, &cfg, "srp", None).unwrap_err(),
            crate::errors::UNMANAGED_NOT_ACTIVATABLE,
        );
        assert_eq!(
            activate(&conn, &cfg, "monza", None).unwrap_err(),
            crate::errors::STOCK_NOT_ACTIVATABLE,
        );
    }

    /// A managed track `spa` with two versions, v1 active and in the game,
    /// and a pack of one track skin, `Night`, stored apart and projected.
    fn spa_with_a_night_pack() -> (crate::testutil::TempDir, Connection, AppConfig) {
        let base = crate::testutil::temp_dir("trk-switch-skin");
        let ac = base.join("ac");
        let library = base.join("library");
        std::fs::create_dir_all(ac.join("content").join("tracks")).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(&conn, "spa", "Track", Some("B"), Some("Spa"), "h", None, &now).unwrap();
        for v in ["v1", "v2"] {
            let dir = library.join("tracks").join("spa").join(v);
            std::fs::create_dir_all(dir.join("ui")).unwrap();
            std::fs::write(dir.join("ui").join("ui_track.json"), br#"{"name":"Spa"}"#).unwrap();
            overlay::insert_version(
                &conn,
                v,
                "spa",
                Some(v),
                None,
                &now,
                &dir.to_string_lossy(),
                None,
                v,
                &[],
                &[],
                &[],
                &[],
                None,
            )
            .unwrap();
        }
        overlay::set_active_version(&conn, "spa", "v1").unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };
        activate(&conn, &cfg, "spa", None).unwrap();

        let pack = base.join("src").join("content").join("tracks").join("spa");
        let skin = pack.join("skins").join("cm_skins").join("Night");
        std::fs::create_dir_all(&skin).unwrap();
        std::fs::write(skin.join("preview.png"), b"NIGHT").unwrap();
        let subs = crate::modscan::scan_subs(&base.join("src"));
        let out = crate::submods::import_subs(
            &conn,
            &cfg,
            &library,
            "night.zip",
            &subs,
            true,
            crate::resources::ExtractionMode::InfoOnly,
        );
        assert!(out.len() == 1 && out[0].projected, "precondition: projected: {out:?}");
        let in_game = ac.join("content/tracks/spa/skins/cm_skins/Night/preview.png");
        assert!(in_game.is_file(), "precondition: the game has the skin");
        (base, conn, cfg)
    }

    /// §8.3: a track skin stored apart is projected into the `skins/cm_skins/`
    /// of the active version only. Another version made active must carry it
    /// too, or the skin leaves the game until the general repair.
    #[test]
    fn another_track_version_made_active_keeps_its_skin_pack() {
        let (base, conn, cfg) = spa_with_a_night_pack();
        activate(&conn, &cfg, "spa", Some("v2")).unwrap();
        assert!(
            is_junction(&base.join("library/tracks/spa/v2/skins/cm_skins/Night")),
            "v2 carries the projection, under cm_skins/"
        );
        assert!(
            base.join("ac/content/tracks/spa/skins/cm_skins/Night/preview.png")
                .is_file(),
            "and the game still has the skin"
        );
    }

    /// §8.3: the active track skins are composed into the `skins/default/` of
    /// a version folder. The version coming in gets the same selection, or
    /// the screen says a skin is on while the game no longer shows it.
    #[test]
    fn another_track_version_made_active_keeps_the_active_track_skins() {
        let (base, conn, cfg) = spa_with_a_night_pack();
        crate::submods::set_track_skin_active(&conn, &cfg, "spa", "Night", true).unwrap();
        activate(&conn, &cfg, "spa", Some("v2")).unwrap();
        let default = base.join("ac/content/tracks/spa/skins/default");
        assert!(default.join("preview.png").is_file(), "the game shows Night on v2");
        assert!(
            default.join("cm_skins_active.json").is_file(),
            "CM's marker came with it"
        );
        crate::submods::sync_bundled_track_skins(&conn, &cfg, "spa");
        assert_eq!(
            crate::submods::list_active_track_skins(&conn, "spa"),
            vec!["Night".to_string()],
            "and the selection is still on once read back from v2"
        );
    }

    /// With no track skin active, the `skins/default/` a version ships is its
    /// own: a switch does not empty it.
    #[test]
    fn a_track_version_with_no_active_skin_keeps_its_own_default() {
        let (base, conn, cfg) = spa_with_a_night_pack();
        let shipped = base.join("library/tracks/spa/v2/skins/default");
        std::fs::create_dir_all(&shipped).unwrap();
        std::fs::write(shipped.join("ground.dds"), b"V2").unwrap();
        activate(&conn, &cfg, "spa", Some("v2")).unwrap();
        assert!(shipped.join("ground.dds").is_file(), "v2's own default/ is untouched");
    }
}
