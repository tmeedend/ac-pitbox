//! Nettoyage (§10) : détection assistée des **mods cassés** (fichiers de
//! bibliothèque manquants/invalides) et des **junctions orphelines** (pointant
//! vers une version supprimée). Porté de l'esprit de `clean.py`, mais non
//! destructif sans confirmation et respectant le garde-fou junction.

use std::path::Path;

use rusqlite::Connection;
use serde::Serialize;

use crate::config::AppConfig;
use crate::modscan::ModKind;
use crate::overlay::ModRow;
use crate::{activation, archive, deploy, inspect, modscan, overlay, submods, uijson};

#[derive(Debug, Clone, Serialize)]
pub struct BrokenMod {
    pub id: String,
    pub kind: String,
    pub name: Option<String>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct OrphanJunction {
    pub kind: String,
    pub id: String,
    pub path: String,
}

/// Skin ou son dont la voiture/le circuit parent n'existe plus (§10).
#[derive(Debug, Clone, Serialize)]
pub struct OrphanSub {
    pub id: String,
    pub sub_type: String,
    pub parent_id: String,
    pub name: String,
}

/// Couche dont l'hôte n'est pas (ou plus) dans la bibliothèque (§4.3bis).
#[derive(Debug, Clone, Serialize)]
pub struct WaitingLayer {
    pub id: String,
    /// Hôte attendu — un id de voiture, de circuit ou d'app.
    pub parent_id: String,
    pub parent_kind: String,
    pub name: String,
    pub added_count: i64,
    pub overwritten_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct MaintenanceReport {
    pub broken: Vec<BrokenMod>,
    pub orphans: Vec<OrphanJunction>,
    /// Sous-éléments sans parent (§10). Conservés volontairement à la
    /// suppression d'un mod — réimporter le même id les retrouve — donc jamais
    /// nettoyés automatiquement : seulement listés, pour décision.
    pub orphan_subs: Vec<OrphanSub>,
    /// Couches en attente de leur hôte (§4.3bis). **Ce n'est pas une anomalie** :
    /// c'est le rangement voulu pour un contenu téléchargé avant sa base, et
    /// l'hôte la reprendra le jour où il arrive. Listées ici parce que sans ça
    /// elles sont strictement invisibles — aucune fiche ne peut les montrer,
    /// puisque la fiche qu'il faudrait ouvrir est celle d'un mod qui n'existe
    /// pas encore.
    pub waiting_layers: Vec<WaitingLayer>,
}

/// Un mod est-il cassé (fichiers de sa version active manquants/invalides) ?
/// Renvoie une clé i18n (résolue côté frontend, pas du texte affichable), ou
/// `None` si tout va bien. Contenu de base (`is_stock`) jamais cassé (vrai
/// dossier du jeu, pas géré par nous). Partagé entre `scan` (§10, écran
/// Maintenance) et `library::to_card` (§6.4, badge sur la carte bibliothèque).
pub fn broken_reason(conn: &Connection, cfg: &AppConfig, m: &ModRow) -> Option<String> {
    if m.is_stock {
        return None;
    }
    // A skeleton is not broken (ESPACE§6): it lacks its files on purpose, and
    // is read before anything else, or the missing model would say otherwise.
    if m.showcase {
        return None;
    }
    let kind = ModKind::from_column(&m.kind);
    let path = m.active_version_id.as_ref().and_then(|vid| {
        let stored = overlay::get_version_path(conn, vid).ok().flatten()?;
        crate::libpath::resolve(cfg.library_path.as_deref(), &stored)
    });
    match &path {
        None => Some("maintenance.reasonNoActiveVersion".to_string()),
        Some(dir) => {
            if !dir.is_dir() {
                Some("maintenance.reasonFilesMissing".to_string())
            } else if matches!(kind, ModKind::Car) && !dir.join("ui").join("ui_car.json").is_file() {
                Some("maintenance.reasonUiCarMissing".to_string())
            } else if matches!(kind, ModKind::Track) && !dir.join("ui").is_dir() {
                Some("maintenance.reasonUiDirMissing".to_string())
            } else {
                None
            }
        }
    }
}

/// Analyse la bibliothèque + `content/` sans rien supprimer (§10).
pub fn scan(conn: &Connection, cfg: &AppConfig) -> Result<MaintenanceReport, String> {
    let mut broken = Vec::new();
    let mut orphans = Vec::new();

    // --- Mods cassés : fichiers de la version active manquants/invalides ---
    for m in overlay::list_mods(conn).map_err(|e| e.to_string())? {
        if let Some(reason) = broken_reason(conn, cfg, &m) {
            broken.push(BrokenMod {
                id: m.id_interne,
                kind: m.kind,
                name: m.display_name,
                reason,
            });
        }
    }

    // --- Junctions orphelines : reparse présent mais cible illisible (supprimée) ---
    if let Some(ac) = &cfg.ac_install_path {
        for kind in [ModKind::Car, ModKind::Track] {
            let dir = ac.join("content").join(kind.content_folder());
            if let Ok(entries) = std::fs::read_dir(&dir) {
                for e in entries.flatten() {
                    let p = e.path();
                    // Junction dont on ne peut plus lister le contenu = cible disparue.
                    if activation::is_junction(&p) && std::fs::read_dir(&p).is_err() {
                        orphans.push(OrphanJunction {
                            kind: format!("{kind:?}"),
                            id: e.file_name().to_string_lossy().into_owned(),
                            path: p.to_string_lossy().into_owned(),
                        });
                    }
                }
            }
        }
    }

    // --- Sous-éléments sans parent : skins/sons d'un mod supprimé ---
    let orphan_subs = overlay::orphan_subs(conn)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|s| OrphanSub {
            id: s.id,
            sub_type: s.sub_type,
            parent_id: s.parent_id,
            name: s.name,
        })
        .collect();

    // --- Couches en attente de leur hôte (§4.3bis) ---
    let waiting_layers = overlay::orphan_layers(conn)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|l| WaitingLayer {
            id: l.id,
            parent_id: l.parent_id,
            parent_kind: l.parent_kind,
            name: l.source_archive.unwrap_or(l.name),
            added_count: l.added_count,
            overwritten_count: l.overwritten_count,
        })
        .collect();

    Ok(MaintenanceReport {
        broken,
        orphans,
        orphan_subs,
        waiting_layers,
    })
}

/// Efface les sous-éléments sans parent : fichiers stockés puis ligne overlay
/// (§10). Contourne délibérément le garde-fou `removable` de `remove_sub` —
/// il protège un skin fourni avec un mod **vivant**, ce qui n'a plus de sens
/// quand le parent a disparu. Aucune projection à retirer non plus : le
/// dossier `skins/` de la cible n'existe plus.
pub fn purge_orphan_subs(conn: &Connection, cfg: &AppConfig) -> Result<usize, String> {
    let mut n = 0;
    for sub in overlay::orphan_subs(conn).map_err(|e| e.to_string())? {
        if let Some(dir) = crate::libpath::resolve(cfg.library_path.as_deref(), &sub.library_path) {
            if let Err(e) = std::fs::remove_dir_all(&dir) {
                // Dossier déjà absent : rien d'anormal, la ligne part quand même.
                log::warn!("purge_orphan_sub {} ({}): {e}", sub.id, dir.display());
            }
        }
        overlay::delete_sub_mod(conn, &sub.id).map_err(|e| e.to_string())?;
        n += 1;
    }
    Ok(n)
}

/// Supprime un mod cassé : fichiers de bibliothèque (toutes versions) + junction
/// éventuelle (garde-fou) + overlay.
pub fn delete_broken(conn: &Connection, cfg: &AppConfig, id: &str) -> Result<(), String> {
    let m = overlay::get_mod(conn, id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::MOD_NOT_FOUND)?;
    let kind = ModKind::from_column(&m.kind);

    // Fichiers : versions individuelles + dossier parent du mod dans la bibliothèque.
    let versions = overlay::get_versions(conn, id).map_err(|e| e.to_string())?;
    for v in &versions {
        if let Some(dir) = crate::libpath::resolve(cfg.library_path.as_deref(), &v.library_path) {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
    if let Some(lib) = &cfg.library_path {
        let _ = std::fs::remove_dir_all(lib.join(kind.content_folder()).join(id));
    }

    // Ajouts au jeu (§4.5.3) : retirés d'AC *avant* de supprimer leur source en
    // bibliothèque — c'est la liste en base qui dit quoi retirer, mais autant
    // le faire tant que tout est cohérent. C'est ce qui manquait au passage par
    // « autre mod » : les fichiers d'une voiture supprimée restaient dans AC.
    if let Err(e) = crate::extras::undeploy(conn, cfg, id) {
        log::warn!("undeploy_extras {id}: {e}");
    }
    if let Some(lib) = &cfg.library_path {
        crate::extras::remove_tree(lib, kind.into(), id);
    }
    // Ce que le pack possédait (§4.4) : suit ses membres tant qu'il en reste
    // un, et part avec le dernier — sinon un pack entièrement supprimé
    // laisserait ses fichiers dans le jeu, rattachés à plus rien.
    let pack = crate::overlay::get_mod(conn, id)
        .ok()
        .flatten()
        .and_then(|m| m.source_pack);

    // Déploiement éventuel dans content/ (symlink hérité OU hardlinks, §2).
    // Contrairement à un symlink, un déploiement hardlinks ne devient pas
    // orphelin tout seul quand la bibliothèque disparaît (les données restent
    // vivantes via l'entrée dans content/) — il faut le retirer explicitement.
    if let Some(ac) = &cfg.ac_install_path {
        let link = ac.join("content").join(kind.content_folder()).join(id);
        if activation::is_junction(&link) {
            let _ = std::fs::remove_dir(&link);
        } else if deploy::is_deployed(&link) {
            let _ = deploy::remove_deployment(&link);
        }
    }

    overlay::delete_mod(conn, id).map_err(|e| e.to_string())?;
    // The kept source (§10/§11) once the mod is gone from the base: one archive
    // is shared by every mod found in it, so it goes only when none is left.
    for v in &versions {
        crate::importer::drop_unused_kept_source(conn, cfg, v.kept_archive_path.as_deref());
    }

    // Le pack est relu **après** la suppression : s'il ne reste aucun membre,
    // ce qu'il possédait n'a plus de raison d'être, ni dans le jeu ni en
    // bibliothèque. Tant qu'il en reste un, `sync_pack` remet simplement les
    // ajouts en accord avec ce qui est encore actif.
    if let Some(pack) = &pack {
        if overlay::list_pack_ids(conn, pack).unwrap_or_default().is_empty() {
            if let Err(e) = crate::extras::undeploy(conn, cfg, pack) {
                log::warn!("undeploy_extras pack {pack}: {e}");
            }
            if let Some(lib) = &cfg.library_path {
                crate::extras::remove_tree(lib, crate::extras::OwnerKind::Pack, pack);
                let res = crate::resources::resources_dir_for(lib, "packs", &[pack]);
                if res.exists() {
                    if let Err(e) = std::fs::remove_dir_all(&res) {
                        log::warn!("remove pack resources {}: {e}", res.display());
                    }
                }
            }
            let _ = overlay::clear_forced_extras(conn, pack);
        } else {
            crate::extras::sync_pack(conn, cfg, pack);
        }
    }
    Ok(())
}

/// Ce qu'a réellement fait [`delete_version`] — la corbeille peut refuser, et
/// l'utilisateur doit savoir laquelle des deux issues il a eue.
#[derive(Debug, Clone, Serialize)]
pub struct DeleteVersionOutcome {
    /// Vrai si les fichiers sont récupérables dans la corbeille Windows ; faux
    /// si la corbeille a refusé et qu'ils ont été effacés définitivement.
    pub recycled: bool,
    /// Octets rendus au disque (taille enregistrée de la version).
    pub freed_bytes: i64,
    /// Profils qui épinglaient cette version et pointent désormais la version
    /// en place ([`crate::overlay::repoint_profile_entries`]).
    pub profiles_repointed: Vec<String>,
}

/// Envoie les fichiers d'un dossier à la corbeille Windows, avec repli sur une
/// suppression définitive (§10).
///
/// `trash` passe par `IFileOperation` + `FOFX_RECYCLEONDELETE`, qui **échoue**
/// quand le recyclage est impossible plutôt que d'effacer en douce — et c'est
/// exactement ce qui arrive ici : une version de mod pèse couramment plusieurs
/// Go, au-delà du quota de corbeille du volume. D'où le repli explicite, dont
/// l'issue remonte jusqu'à l'écran (`recycled`) au lieu de se deviner.
pub(crate) fn trash_or_delete(dir: &Path) -> Result<bool, String> {
    if !dir.exists() {
        // Rien à effacer n'est pas un échec : la ligne overlay doit partir
        // quand même, sinon une version dont les fichiers ont disparu (disque
        // nettoyé à la main) resterait indéboulonnable de la fiche.
        return Ok(true);
    }
    // The test suite never fills the developer's recycle bin: the showcase
    // tests (ESPACE§5.5) remove real trees, and would leave one entry per
    // run. Permanent deletion is the other branch of this very function, so
    // the tests still cover a path the app takes.
    if cfg!(test) {
        std::fs::remove_dir_all(dir).map_err(|e| e.to_string())?;
        return Ok(false);
    }
    match trash::delete(dir) {
        Ok(()) => Ok(true),
        Err(e) => {
            log::warn!("recycle {} refused ({e}), deleting permanently", dir.display());
            std::fs::remove_dir_all(dir).map_err(|e| e.to_string())?;
            Ok(false)
        }
    }
}

/// Supprime **une version** d'un mod : ses fichiers en bibliothèque, l'archive
/// source qu'elle avait fait conserver, et sa ligne overlay (§10).
///
/// Trois garde-fous, dans cet ordre :
///
/// 1. **La version en place n'est jamais supprimable.** Elle est déployée dans
///    `content/` par des hardlinks qui pointent ses fichiers : les effacer
///    reviendrait à vider le mod sous les pieds du jeu. En activer une autre
///    d'abord est une décision, pas un détail qu'on prend à la place de
///    l'utilisateur.
/// 2. **Les profils qui l'épinglaient sont repointés**, pas vidés — un profil
///    amputé de son entrée *désactiverait* le mod à l'application, soit
///    l'inverse de ce qu'il dit. Leurs noms remontent pour que l'écran ait pu
///    prévenir avant.
/// 3. **La corbeille d'abord**, suppression définitive seulement si elle
///    refuse ([`trash_or_delete`]).
pub fn delete_version(conn: &Connection, cfg: &AppConfig, version_id: &str) -> Result<DeleteVersionOutcome, String> {
    let v = overlay::get_version(conn, version_id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::VERSION_NOT_FOUND)?;
    let m = overlay::get_mod(conn, &v.mod_id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::MOD_NOT_FOUND)?;
    let active = m.active_version_id.clone().ok_or(crate::errors::NO_ACTIVE_VERSION)?;
    if active == v.id {
        return Err(crate::errors::VERSION_IS_ACTIVE.to_string());
    }

    let profiles_repointed = overlay::profiles_using_version(conn, version_id).map_err(|e| e.to_string())?;

    let lib = cfg.library_path.as_deref();
    let mut recycled = true;
    if let Some(dir) = crate::libpath::resolve(lib, &v.library_path) {
        recycled &= trash_or_delete(&dir)?;
    }
    // Archive source conservée (§10/§11) : `<lib>/_source_archives/<uuid>/<nom>`,
    // un dossier par version — elle appartient à cette version-là et n'a plus
    // rien à réinstaller une fois la version partie.
    if let Some(kept) = v
        .kept_archive_path
        .as_deref()
        .and_then(|p| crate::libpath::resolve(lib, p))
        .and_then(|p| p.parent().map(Path::to_path_buf))
    {
        recycled &= trash_or_delete(&kept)?;
    }

    if !profiles_repointed.is_empty() {
        overlay::repoint_profile_entries(conn, version_id, &active).map_err(|e| e.to_string())?;
    }
    overlay::delete_version(conn, version_id).map_err(|e| e.to_string())?;

    Ok(DeleteVersionOutcome {
        recycled,
        freed_bytes: v.size_bytes.unwrap_or(0),
        profiles_repointed,
    })
}

/// Désinstalle **tout un pack** (§4.4) : supprime chaque mod partageant ce
/// `source_pack` (fichiers + junction + overlay). Renvoie le nombre supprimé.
pub fn delete_pack(conn: &Connection, cfg: &AppConfig, pack: &str) -> Result<usize, String> {
    let ids = overlay::list_pack_ids(conn, pack).map_err(|e| e.to_string())?;
    let mut n = 0;
    for id in &ids {
        // `delete_broken` réalise la suppression complète d'un mod (cf. §10).
        delete_broken(conn, cfg, id)?;
        n += 1;
    }
    Ok(n)
}

/// Réinstalle un mod depuis son archive/dossier source conservé (§10/§11) :
/// réextrait (ou recopie, si la source était un dossier) le contenu et
/// remplace les fichiers de la version active en bibliothèque. Utile en cas
/// de corruption, de modification accidentelle, ou pour repartir propre sans
/// retélécharger. Ne touche ni l'id, ni les métadonnées overlay — seuls les
/// fichiers de la version active sont remplacés, puis réindexés.
pub fn reinstall_from_archive(conn: &Connection, cfg: &AppConfig, id: &str) -> Result<(), String> {
    let m = overlay::get_mod(conn, id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::MOD_NOT_FOUND)?;
    let kind = ModKind::from_column(&m.kind);
    let versions = overlay::get_versions(conn, id).map_err(|e| e.to_string())?;
    let active_id = m.active_version_id.clone().ok_or(crate::errors::NO_ACTIVE_VERSION)?;
    let version = versions
        .iter()
        .find(|v| v.id == active_id)
        .ok_or(crate::errors::ACTIVE_VERSION_NOT_FOUND)?;
    let kept = version
        .kept_archive_path
        .as_ref()
        .ok_or(crate::errors::NO_KEPT_ARCHIVE)?;
    let kept_path =
        crate::libpath::resolve(cfg.library_path.as_deref(), kept).ok_or(crate::errors::KEPT_ARCHIVE_MISSING)?;
    if !kept_path.exists() {
        return Err(crate::errors::KEPT_ARCHIVE_MISSING.into());
    }

    let workdir = std::env::temp_dir().join(format!("pitbox-reinstall-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&workdir).map_err(|e| e.to_string())?;

    let extracted_dir = if kept_path.is_dir() {
        kept_path.to_path_buf()
    } else {
        let sevenzip = cfg
            .sevenzip_exe
            .as_ref()
            .ok_or(crate::errors::SEVENZIP_NOT_CONFIGURED)?;
        archive::extract(sevenzip, &kept_path, &workdir)?;
        workdir.clone()
    };

    // Retrouve le dossier du mod dans le contenu réextrait — priorité à un
    // dossier de même id (id_interne dérivé du nom de dossier à l'import),
    // sinon premier contenu du bon type (cas d'une archive à racine décalée).
    let found = modscan::scan(&extracted_dir);
    let fm = found
        .iter()
        .find(|fm| fm.kind == kind && fm.dir.file_name().is_some_and(|n| n.to_string_lossy() == id))
        .or_else(|| found.iter().find(|fm| fm.kind == kind))
        .ok_or(crate::errors::NO_CONTENT_IN_ARCHIVE)?;

    let dest = crate::libpath::resolve(cfg.library_path.as_deref(), &version.library_path)
        .ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    // A sound mod on rewrote this version's `sfx/` (§8.3), which the archive
    // is about to rewrite again: taken off first, so that what is kept aside
    // stays this version's original, and laid again below - the version does
    // not change, the mod was made for it.
    let sound = match kind {
        ModKind::Car => crate::submods::leave_version(conn, cfg, id),
        ModKind::Track => None,
    };
    let _ = std::fs::remove_dir_all(&dest);
    archive::copy_dir(&fm.dir, &dest).map_err(|e| e.to_string())?;

    if kept_path.is_file() {
        let _ = std::fs::remove_dir_all(&workdir);
    }
    // The first way back from the showcase (ESPACE§7.1): the skeleton and its
    // manifest went with `dest` above, so the version is complete again —
    // and must say so before the reindex, which reads a skeleton's files as
    // having nothing to say.
    if version.is_skeleton() {
        let size = inspect::dir_size_bytes(&dest) as i64;
        overlay::mark_version_full(conn, &version.id, size).map_err(|e| e.to_string())?;
    }
    // The archive knows nothing of the skins stored apart (§8.3): their
    // projections went with `dest`, laid again here. After the showcase
    // check above, which a projection refuses.
    crate::submods::enter_version(conn, cfg, id, &dest);

    reindex_mod(conn, cfg, id, true)?;
    if let Some(sound) = sound {
        if let Err(e) = crate::submods::activate_sound(conn, cfg, &sound.sub_id) {
            log::warn!("reinstall {id}: sound {} not laid again - {e}", sound.sub_id);
        }
    }
    overlay::add_history(conn, id, &chrono::Local::now().to_rfc3339(), "REINSTALL", "").map_err(|e| e.to_string())?;
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct ReinstallOutcome {
    pub id: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RepairAllReport {
    pub projections: submods::RepairReport,
    /// Mods actifs redéployés depuis la bibliothèque.
    pub redeployed: usize,
    pub redeploy_errors: Vec<ReinstallOutcome>,
    pub reinstalled: Vec<String>,
    pub reinstall_errors: Vec<ReinstallOutcome>,
}

/// Phase of a general repair, as the toast names it.
pub const REPAIR_SIZING: &str = "sizing";
pub const REPAIR_PROJECTIONS: &str = "projections";
pub const REPAIR_REDEPLOY: &str = "redeploy";
pub const REPAIR_REINSTALL: &str = "reinstall";

/// Progress of a general repair (§10). Emitted as `repair:progress` by the
/// façade — mirrored by `RepairProgress` in `src/lib/maintenance.ts`, the two
/// change together.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairProgress {
    pub phase: String,
    /// 1-based rank **within the current phase** — what the count on the toast
    /// reads. The bar does not use it: see `ratio`.
    pub index: usize,
    pub total: usize,
    /// Whole repair, in [0,1], weighted by bytes rather than by items.
    pub ratio: f64,
    /// `None` until the repair has run long enough to say anything. An
    /// estimate that appears at once and then triples is worse than none.
    pub eta_secs: Option<u64>,
    /// What is being worked on — the only landmark while three hundred mods
    /// go by.
    pub label: String,
}

/// Where progress goes. A closure, not an `AppHandle`: **this module must not
/// know about Tauri** — same measured constraint as `bulk::ProgressSink`,
/// where the mere import makes the lib's test binary refuse to start.
pub type RepairSink<'a> = &'a dyn Fn(RepairProgress);

/// Minimum delay between two emissions, same reason as everywhere else: three
/// hundred junctions recreated in a second would flood the IPC channel with
/// frames nobody can read.
const REPAIR_EMIT_INTERVAL_MS: u128 = 80;

/// Weight of one projection against one deployed byte.
///
/// A junction is created in about a millisecond, so three hundred of them are
/// nothing next to relinking a library — but *nothing* is the wrong answer
/// too: a bar that stays at zero for the whole first phase reads as a frozen
/// repair, which is the very thing this is for. One mebibyte each puts the
/// phase at well under a percent of a real library, and keeps it visible.
const PROJECTION_WEIGHT: u64 = 1 << 20;

/// Weight of a mod whose size the library never measured (imported before
/// §10). The median of the reference library, rounded — a wrong weight
/// distorts the bar, an absent one would drop the mod out of it entirely.
const UNKNOWN_MOD_WEIGHT: u64 = 400 << 20;

/// Below this share of the work, elapsed time says more about start-up than
/// about speed (same threshold as the import, §4.2bis).
const ETA_MIN_PROGRESS: f64 = 0.02;

/// Smoothing of the displayed estimate. One that jumps around is worse than
/// none at all.
const ETA_SMOOTHING: f64 = 0.3;

/// Bookkeeping of one repair: the total weight planned, what is done, and the
/// estimate that follows from the two.
pub struct RepairCtx<'a> {
    sink: Option<RepairSink<'a>>,
    started: std::time::Instant,
    total_weight: std::cell::Cell<u64>,
    done_weight: std::cell::Cell<u64>,
    last_emit: std::cell::Cell<Option<std::time::Instant>>,
    eta: std::cell::Cell<Option<f64>>,
}

impl<'a> RepairCtx<'a> {
    pub fn new(sink: RepairSink<'a>) -> Self {
        Self {
            sink: Some(sink),
            started: std::time::Instant::now(),
            total_weight: std::cell::Cell::new(1),
            done_weight: std::cell::Cell::new(0),
            last_emit: std::cell::Cell::new(None),
            eta: std::cell::Cell::new(None),
        }
    }

    /// Sans destinataire : les tests n'ont pas d'`AppHandle`. `cfg(test)` pour
    /// la même raison que `BulkCtx::silent` — une réparation muette laissée
    /// visible finirait par être appelée par mégarde.
    #[cfg(test)]
    pub fn silent() -> Self {
        Self {
            sink: None,
            started: std::time::Instant::now(),
            total_weight: std::cell::Cell::new(1),
            done_weight: std::cell::Cell::new(0),
            last_emit: std::cell::Cell::new(None),
            eta: std::cell::Cell::new(None),
        }
    }

    /// Arrête le poids total de la réparation. **Jamais zéro** — pas par
    /// prudence : le poids est le dénominateur du rapport, et la phase de pesée
    /// émet *avant* que le plan soit connu. À zéro, elle rendait `NaN`, que le
    /// `style:width` du bandeau traduit par une barre absente — trouvé par le
    /// test, pas à l'écran.
    fn plan(&self, total_weight: u64) {
        self.total_weight.set(total_weight.max(1));
    }

    /// Annonce ce qui commence, puis compte son poids comme fait. Le premier et
    /// le dernier de chaque phase passent toujours : sans le premier, une phase
    /// courte n'afficherait jamais rien.
    fn step(&self, phase: &str, index: usize, total: usize, label: &str, weight: u64) {
        let Some(sink) = self.sink else {
            self.done_weight.set(self.done_weight.get() + weight);
            return;
        };
        let now = std::time::Instant::now();
        let due = index <= 1
            || index == total
            || self
                .last_emit
                .get()
                .is_none_or(|t| now.duration_since(t).as_millis() >= REPAIR_EMIT_INTERVAL_MS);
        if due {
            self.last_emit.set(Some(now));
            let ratio = (self.done_weight.get() as f64 / self.total_weight.get() as f64).clamp(0.0, 1.0);
            sink(RepairProgress {
                phase: phase.to_string(),
                index,
                total,
                ratio,
                eta_secs: self.eta_secs(ratio),
                label: label.to_string(),
            });
        }
        self.done_weight.set(self.done_weight.get() + weight);
    }

    /// Temps restant, extrapolé du temps déjà passé. Lissé, et muet tant que
    /// la mesure ne vaut rien.
    fn eta_secs(&self, ratio: f64) -> Option<u64> {
        if !(ETA_MIN_PROGRESS..1.0).contains(&ratio) {
            return None;
        }
        let elapsed = self.started.elapsed().as_secs_f64();
        let raw = elapsed * (1.0 - ratio) / ratio;
        let smoothed = match self.eta.get() {
            Some(prev) => prev + ETA_SMOOTHING * (raw - prev),
            None => raw,
        };
        self.eta.set(Some(smoothed));
        Some(smoothed.round().max(1.0) as u64)
    }
}

/// Réparation générale (§10), à la manière du « purge & deploy » des autres
/// gestionnaires de mods. Sa définition tient en une phrase : **recalculer tout
/// ce qui dérive de la bibliothèque**.
///
/// Rien de tout cela n'a besoin de connaître les règles des versions
/// précédentes de l'app : `content/` est une fonction pure de la bibliothèque,
/// recalculée à chaque activation. Un changement de règles de déploiement se
/// rattrape donc en redéployant, sans rien versionner ni comparer.
///
/// 1. Projections skin/circuit manquantes ou cassées (`submods::repair_projections`).
/// 2. **Redéploiement des mods actifs** : `activation::activate` nettoie le
///    déploiement existant et le refait selon le mode et les règles du jour —
///    y compris les ajouts au jeu (§4.5.3), que les mods importés avant leur
///    existence n'ont jamais posés.
/// 3. Si `reinstall_broken`, réinstallation depuis l'archive source conservée
///    (§10/§11) des mods détectés cassés. Un mod sans archive conservée échoue
///    avec `NO_KEPT_ARCHIVE` — attendu si le réglage n'était pas actif à son
///    import, et ça n'arrête pas le reste du lot.
///
/// Seule la 3 touche la bibliothèque elle-même ; les deux premières sont sûres
/// et idempotentes, d'où l'opt-in sur celle-là seulement.
pub fn repair_all(
    ctx: &RepairCtx,
    conn: &Connection,
    cfg: &AppConfig,
    reinstall_broken: bool,
) -> Result<RepairAllReport, String> {
    // Tout est pesé **avant** de commencer, pour la même raison que le lot
    // d'import : une barre en items sauterait, une livrée de 3 Mo et un circuit
    // de 4 Go valant chacun un pas. Le décompte des skins et la liste des mods
    // actifs sont deux lectures de base, la liste des mods cassés un parcours
    // de bibliothèque — d'où la phase `sizing`, sans laquelle le tout premier
    // instant d'une grosse install ressemble déjà à un blocage.
    ctx.step(REPAIR_SIZING, 1, 1, "", 0);

    let projection_count = ["SKIN", "TRACK_SKIN"]
        .iter()
        .map(|t| overlay::list_subs_by_type(conn, t).map(|v| v.len()).unwrap_or(0))
        .sum::<usize>();

    let active: Vec<(String, u64)> = overlay::list_mods(conn)
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter(|m| !m.is_stock && activation::is_mod_active(cfg, ModKind::from_column(&m.kind), &m.id_interne))
        .map(|m| {
            let weight = m.size_bytes.filter(|s| *s > 0).map_or(UNKNOWN_MOD_WEIGHT, |s| s as u64);
            (m.id_interne, weight)
        })
        .collect();

    // Le parcours de bibliothèque n'a lieu que si on a demandé la
    // réinstallation : c'est la seule étape qui en a besoin, et il coûte cher.
    let broken: Vec<BrokenMod> = if reinstall_broken {
        scan(conn, cfg)?.broken
    } else {
        Vec::new()
    };

    ctx.plan(
        projection_count as u64 * PROJECTION_WEIGHT
            + active.iter().map(|(_, w)| *w).sum::<u64>()
            + broken.len() as u64 * UNKNOWN_MOD_WEIGHT,
    );

    let projections = submods::repair_projections(conn, cfg, &|index, total, label| {
        ctx.step(REPAIR_PROJECTIONS, index, total, label, PROJECTION_WEIGHT);
    });

    // Redéploiement : seulement ce qui est **déjà actif**. Activer au passage
    // un mod que l'utilisateur avait désactivé serait une surprise, pas une
    // réparation.
    let mut redeployed = 0usize;
    let mut redeploy_errors = Vec::new();
    let redeploy_total = active.len();
    for (i, (id, weight)) in active.into_iter().enumerate() {
        ctx.step(REPAIR_REDEPLOY, i + 1, redeploy_total, &id, weight);
        match activation::activate(conn, cfg, &id, None) {
            Ok(()) => redeployed += 1,
            Err(error) => {
                log::warn!("redeploy {id}: {error}");
                redeploy_errors.push(ReinstallOutcome { id, error });
            }
        }
    }

    let mut reinstalled = Vec::new();
    let mut reinstall_errors = Vec::new();
    let reinstall_total = broken.len();
    for (i, b) in broken.into_iter().enumerate() {
        ctx.step(REPAIR_REINSTALL, i + 1, reinstall_total, &b.id, UNKNOWN_MOD_WEIGHT);
        match reinstall_from_archive(conn, cfg, &b.id) {
            Ok(()) => reinstalled.push(b.id),
            Err(error) => {
                log::warn!("reinstall_from_archive {}: {error}", b.id);
                reinstall_errors.push(ReinstallOutcome { id: b.id, error });
            }
        }
    }

    Ok(RepairAllReport {
        projections,
        redeployed,
        redeploy_errors,
        reinstalled,
        reinstall_errors,
    })
}

/// Retire une junction orpheline. Garde-fou : refuse si ce n'est pas une junction.
pub fn remove_orphan(cfg: &AppConfig, kind: &str, id: &str) -> Result<(), String> {
    let ac = cfg.ac_install_path.as_ref().ok_or(crate::errors::AC_NOT_CONFIGURED)?;
    let link = ac
        .join("content")
        .join(ModKind::from_column(kind).content_folder())
        .join(id);
    activation::remove_junction(&link)
}

/// Relit le `ui_*.json` (et l'inspection CSP/skins/layouts) de chaque version
/// d'un mod depuis son `library_path` déjà en bibliothèque, et met à jour les
/// champs en cache dans l'overlay. Ne réécrit jamais les fichiers du mod
/// lui-même (lecture seule, §3) — sert à rattraper un mod déjà importé dont
/// le fichier source a changé, ou dont le parsing a été corrigé après coup.
///
/// `recalc_size` (§10) : recalcule en plus la taille sur disque de chaque
/// version. Décorrélé du reste (case à cocher dédiée côté UI, décochée par
/// défaut) car parcourir tous les fichiers de toute la bibliothèque peut être
/// lent — la plupart des réindexations n'ont pas besoin de ça (la taille ne
/// change que si les fichiers du mod ont été modifiés hors de l'app).
pub fn reindex_mod(conn: &Connection, cfg: &AppConfig, id: &str, recalc_size: bool) -> Result<(), String> {
    let m = overlay::get_mod(conn, id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::MOD_NOT_FOUND)?;
    let kind = ModKind::from_column(&m.kind);
    let versions = overlay::get_versions(conn, id).map_err(|e| e.to_string())?;

    let mut fresh_for_mod = None;
    for v in &versions {
        // Bibliothèque non configurée + chemin relatif (pas encore migré) :
        // rien à relire pour cette version, best-effort comme le reste de la
        // fonction (fichier manquant/illisible == mêmes défauts vides ci-dessous).
        let Some(dir) = crate::libpath::resolve(cfg.library_path.as_deref(), &v.library_path) else {
            continue;
        };
        let dir = dir.as_path();
        let ui = match kind {
            ModKind::Car => uijson::read_car(dir),
            ModKind::Track => uijson::read_track(dir),
        }
        .unwrap_or_default();
        // A skeleton kept its `ui/` and nothing else (ESPACE§3.1): its CSP
        // features, skin names and layouts were read before its files went,
        // and reading what is left would wipe them. Only the `ui/` fields
        // are read again.
        let skeleton = v.is_skeleton();
        let (csp, skins, layouts) = if skeleton {
            (v.csp_features.clone(), v.skins.clone(), v.layouts.clone())
        } else {
            // Config CSP propre au mod + config "chargée" séparément par CSP
            // (hors du mod, §6) — sans cette seconde source, le contenu de
            // base Kunos ne remonte quasiment jamais de features CSP.
            let mut csp = inspect::csp_features(dir);
            if let Some(ac) = &cfg.ac_install_path {
                csp.extend(inspect::csp_features_loaded(ac, kind, id));
            }
            csp.sort();
            csp.dedup();
            let skins = match kind {
                ModKind::Car => inspect::car_skins(dir),
                ModKind::Track => Vec::new(),
            };
            let layouts = match kind {
                ModKind::Track => inspect::track_layouts(dir),
                ModKind::Car => Vec::new(),
            };
            (csp, skins, layouts)
        };
        overlay::update_version_reindexed_fields(
            conn,
            &v.id,
            ui.version.as_deref(),
            ui.author.as_deref(),
            &csp,
            &skins,
            &layouts,
            &ui.tags,
        )
        .map_err(|e| e.to_string())?;

        // A skeleton keeps the size it had before its files went (ESPACE§4.1):
        // measuring its few KB would lose the one figure that says what
        // recovering it will cost.
        if recalc_size && !skeleton {
            let size_bytes = inspect::dir_size_bytes(dir) as i64;
            overlay::update_version_size(conn, &v.id, size_bytes).map_err(|e| e.to_string())?;
        }

        // The tech sheet reads the files again too (FICHE§6.2): a reindex is
        // what a physics fix made outside the app is caught up by.
        if kind == ModKind::Car && !skeleton {
            let key = crate::techsheet::version_key(m.is_stock, Some(&v.id));
            crate::techsheet::record(conn, id, &key, dir, m.is_stock).map_err(|e| e.to_string())?;
        }

        if m.active_version_id.as_deref() == Some(v.id.as_str()) {
            // Le dossier voyage avec le `UiInfo` : le nom d'un circuit se
            // recalcule sur l'ensemble de ses layouts (§5bis.3), donc sur
            // disque, pas à partir du seul fichier déjà lu.
            fresh_for_mod = Some((ui, dir.to_path_buf()));
        }
    }

    // Nom/année du mod : reflète la version active, sinon la dernière lue.
    let fresh_for_mod = fresh_for_mod.or_else(|| {
        let dir = crate::libpath::resolve(cfg.library_path.as_deref(), &versions.last()?.library_path)?;
        let ui = match kind {
            ModKind::Car => uijson::read_car(&dir),
            ModKind::Track => uijson::read_track(&dir),
        }?;
        Some((ui, dir))
    });
    if let Some((ui, dir)) = fresh_for_mod {
        // Même arbitrage qu'à l'import : pour un circuit, la racine commune de
        // ses layouts plutôt que le nom du premier d'entre eux.
        let name = match kind {
            ModKind::Track => uijson::read_track_name(&dir),
            ModKind::Car => ui.name.clone(),
        };
        overlay::update_mod_reindexed_fields(conn, id, name.as_deref(), ui.year).map_err(|e| e.to_string())?;
    }

    // Each version was read on its own above; the active one is what the game
    // sees through the car's layers, so it is read again through them (§4.3).
    if kind == ModKind::Car {
        crate::techsheet::refresh_active(conn, cfg, id, true).map_err(|e| e.to_string())?;
    }

    Ok(())
}

/// Réindexe tous les mods de la bibliothèque (§10). Renvoie le nombre traité.
pub fn reindex_all(conn: &Connection, cfg: &AppConfig, recalc_size: bool) -> Result<usize, String> {
    let mods = overlay::list_mods(conn).map_err(|e| e.to_string())?;
    for m in &mods {
        reindex_mod(conn, cfg, &m.id_interne, recalc_size)?;
    }
    Ok(mods.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fabrique un mod à deux versions, la plus récente active. Les dossiers de
    /// bibliothèque n'existent volontairement pas : `trash_or_delete` sort tout
    /// de suite sur un chemin absent, donc la suite de tests ne dépose jamais
    /// rien dans la corbeille du poste (même précaution que `media.rs`).
    fn two_versions(base: &Path) -> (Connection, AppConfig) {
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(&conn, "car", "Car", Some("B"), Some("Car"), "h", None, &now).unwrap();
        for (id, label) in [("v1", "1.0"), ("v2", "2.0")] {
            overlay::insert_version(
                &conn,
                id,
                "car",
                Some(label),
                None,
                &now,
                &base.join("lib").join(id).to_string_lossy(),
                None,
                "sig",
                &[],
                &[],
                &[],
                &[],
                None,
            )
            .unwrap();
        }
        overlay::set_active_version(&conn, "car", "v2").unwrap();
        let cfg = AppConfig {
            library_path: Some(base.join("lib")),
            ..AppConfig::default()
        };
        (conn, cfg)
    }

    #[test]
    fn the_installed_version_is_never_deletable() {
        // §10 : la version en place est celle que `content/` pointe par
        // hardlinks. L'effacer viderait le mod sous les pieds du jeu — en
        // activer une autre d'abord est une décision, pas un détail.
        let base = crate::testutil::temp_dir("del-active");
        let (conn, cfg) = two_versions(&base);
        assert_eq!(
            delete_version(&conn, &cfg, "v2").err().as_deref(),
            Some(crate::errors::VERSION_IS_ACTIVE),
            "la version installée est refusée, par sa clé i18n"
        );
        assert!(
            overlay::get_version(&conn, "v2").unwrap().is_some(),
            "et rien n'a été retiré de l'overlay"
        );
    }

    #[test]
    fn deleting_a_version_repoints_the_profiles_that_pinned_it() {
        // Vider l'entrée de profil au lieu de la repointer inverserait son
        // sens : un mod absent d'un profil est un mod que son application
        // DÉSACTIVE (profiles.rs). Le profil perd l'épinglage, jamais son
        // intention.
        let base = crate::testutil::temp_dir("del-profile");
        let (conn, cfg) = two_versions(&base);
        let now = chrono::Local::now().to_rfc3339();
        overlay::create_profile(&conn, "p1", "Endurance", &now).unwrap();
        overlay::add_profile_entry(&conn, "p1", "car", "v1").unwrap();

        assert_eq!(
            overlay::profiles_using_version(&conn, "v1").unwrap(),
            vec!["Endurance".to_string()],
            "la confirmation doit pouvoir nommer le profil avant de supprimer"
        );

        let out = delete_version(&conn, &cfg, "v1").unwrap();
        assert_eq!(out.profiles_repointed, vec!["Endurance".to_string()]);
        assert!(overlay::get_version(&conn, "v1").unwrap().is_none(), "version retirée");
        let entries = overlay::get_profile_entries(&conn, "p1").unwrap();
        assert_eq!(entries.len(), 1, "l'entrée de profil survit");
        assert_eq!(entries[0].version_id, "v2", "repointée sur la version en place");
    }

    #[test]
    fn a_version_whose_files_already_vanished_still_leaves_the_library() {
        // Un dossier effacé à la main hors de l'app ne doit pas rendre sa
        // version indéboulonnable : rien à effacer n'est pas un échec.
        let base = crate::testutil::temp_dir("del-ghost");
        let (conn, cfg) = two_versions(&base);
        let out = delete_version(&conn, &cfg, "v1").unwrap();
        assert!(out.recycled, "aucun fichier à recycler = aucune suppression définitive");
        assert!(overlay::get_version(&conn, "v1").unwrap().is_none(), "version retirée");
    }

    #[test]
    fn detects_broken_mod_missing_files() {
        let base = crate::testutil::temp_dir("maint");
        std::fs::create_dir_all(&base).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig::default();
        let now = chrono::Local::now().to_rfc3339();

        // Mod dont la version pointe vers un dossier inexistant.
        overlay::upsert_mod(&conn, "ghost", "Car", Some("B"), Some("Ghost"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "ghost",
            Some("1.0"),
            None,
            &now,
            &base.join("nope").to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "ghost", "v1").unwrap();

        let report = scan(&conn, &cfg).unwrap();
        assert_eq!(report.broken.len(), 1);
        assert_eq!(report.broken[0].id, "ghost");

        delete_broken(&conn, &cfg, "ghost").unwrap();
        assert!(overlay::get_mod(&conn, "ghost").unwrap().is_none());
    }

    #[test]
    fn delete_broken_removes_hardlink_deployment_from_content() {
        // §2 : contrairement à un symlink, un déploiement hardlinks ne devient
        // pas orphelin tout seul quand la bibliothèque disparaît (les données
        // restent vivantes dans content/) — delete_broken doit le retirer
        // explicitement, pas seulement les fichiers de bibliothèque.
        let base = crate::testutil::temp_dir("maint-hl");
        let ac = base.join("ac");
        let library = base.join("library");
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let carv = library.join("cars").join("hl_car").join("v1");
        std::fs::create_dir_all(&carv).unwrap();
        std::fs::write(carv.join("data.txt"), "hi").unwrap();

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(&conn, "hl_car", "Car", Some("B"), Some("Test"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "hl_car",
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
        overlay::set_active_version(&conn, "hl_car", "v1").unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library),
            ..Default::default()
        };

        activation::activate(&conn, &cfg, "hl_car", None).unwrap();
        let link = ac.join("content").join("cars").join("hl_car");
        assert!(deploy::is_deployed(&link), "précondition : déployé par hardlinks");

        delete_broken(&conn, &cfg, "hl_car").unwrap();

        assert!(
            !link.exists(),
            "le déploiement content/ doit être retiré, pas laissé orphelin"
        );
    }

    /// Voiture synthétique <root>/<id> avec `ui/ui_car.json` + un fichier de plus.
    fn make_car(root: &Path, id: &str, extra_content: &str) {
        let dir = root.join(id);
        std::fs::create_dir_all(dir.join("ui")).unwrap();
        std::fs::write(
            dir.join("ui").join("ui_car.json"),
            br#"{"name":"Test","brand":"B","tags":[]}"#,
        )
        .unwrap();
        std::fs::write(dir.join("data.txt"), extra_content).unwrap();
    }

    #[test]
    fn reinstall_restores_files_from_kept_source_folder() {
        // §10/§11 : « conserver l'archive source » (ici un dossier, pas un
        // .zip — pas besoin de 7-Zip) + « réinstaller depuis l'archive source »
        // doit remplacer le contenu de la version active par une copie fraîche.
        let base = crate::testutil::temp_dir("reinstall");
        std::fs::create_dir_all(&base).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig::default();
        let now = chrono::Local::now().to_rfc3339();

        // Dossier source conservé (simule la copie faite à l'import quand le
        // réglage est actif) : contenu de référence.
        let kept_root = base.join("kept");
        make_car(&kept_root, "reinst_car", "original");
        let kept_path = kept_root.join("reinst_car");

        // Version en bibliothèque, « corrompue » (fichier annexe manquant).
        let lib_path = base.join("library").join("cars").join("reinst_car").join("v1");
        std::fs::create_dir_all(lib_path.join("ui")).unwrap();
        std::fs::write(
            lib_path.join("ui").join("ui_car.json"),
            br#"{"name":"Test","brand":"B","tags":[]}"#,
        )
        .unwrap();
        // Pas de data.txt : contenu bibliothèque corrompu/incomplet.

        overlay::upsert_mod(&conn, "reinst_car", "Car", Some("B"), Some("Test"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "reinst_car",
            Some("1.0"),
            None,
            &now,
            &lib_path.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "reinst_car", "v1").unwrap();
        overlay::set_kept_archive(&conn, "v1", &kept_path.to_string_lossy()).unwrap();

        assert!(
            !lib_path.join("data.txt").exists(),
            "précondition : fichier absent avant réinstallation"
        );

        reinstall_from_archive(&conn, &cfg, "reinst_car").unwrap();

        assert!(
            lib_path.join("data.txt").is_file(),
            "réinstallation doit restaurer le fichier manquant"
        );
        assert_eq!(std::fs::read_to_string(lib_path.join("data.txt")).unwrap(), "original");
    }

    #[test]
    fn subs_survive_their_parent_and_are_purged_only_on_demand() {
        // §10 : skins et sons sont **volontairement** conservés à la
        // suppression de leur voiture — réimporter le même id les retrouve, ce
        // qui est le geste d'une réinstallation. Ils ne deviennent des déchets
        // que si le parent ne revient jamais, d'où le nettoyage sur décision et
        // jamais automatique.
        let base = crate::testutil::temp_dir("orphan-subs");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let now = chrono::Local::now().to_rfc3339();

        let car = library.join("cars").join("sub_car").join("v1");
        std::fs::create_dir_all(car.join("ui")).unwrap();
        std::fs::write(car.join("ui").join("ui_car.json"), b"{}").unwrap();
        overlay::upsert_mod(&conn, "sub_car", "Car", Some("B"), Some("N"), "h", None, &now).unwrap();

        let skin = library.join("skins").join("sub_car").join("red");
        std::fs::create_dir_all(&skin).unwrap();
        std::fs::write(skin.join("preview.jpg"), b"x").unwrap();
        overlay::insert_sub_mod(
            &conn,
            "skin1",
            "SKIN",
            "sub_car",
            "red",
            &crate::libpath::to_relative(Some(&library), &skin),
            None,
            &now,
        )
        .unwrap();

        // Parent supprimé : le skin reste, en base comme sur disque.
        delete_broken(&conn, &cfg, "sub_car").unwrap();
        assert!(skin.join("preview.jpg").is_file(), "fichiers du skin conservés");
        let report = scan(&conn, &cfg).unwrap();
        assert_eq!(report.orphan_subs.len(), 1, "et signalé comme orphelin");
        assert_eq!(report.orphan_subs[0].name, "red");

        // Nettoyage explicite seulement.
        assert_eq!(purge_orphan_subs(&conn, &cfg).unwrap(), 1);
        assert!(!skin.exists(), "fichiers effacés");
        assert!(scan(&conn, &cfg).unwrap().orphan_subs.is_empty());
    }

    /// Règle (§10) : la réparation rend compte de son avancement, et sa barre
    /// ne recule jamais.
    ///
    /// Elle est née d'un défaut de la même famille que celui qui l'a rendue
    /// nécessaire : commande **synchrone**, donc exécutée sur le thread
    /// principal, elle gelait la fenêtre entière pendant tout son travail. Ce
    /// test protège le contrat côté métier — les phases annoncées dans l'ordre
    /// et un rapport pondéré monotone ; le `spawn_blocking` de la façade, lui,
    /// ne se teste pas d'ici.
    #[test]
    fn repair_reports_its_phases_in_order_and_never_goes_backwards() {
        let base = crate::testutil::temp_dir("repair-progress");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let now = chrono::Local::now().to_rfc3339();

        let dir = library.join("cars").join("a_car").join("v1");
        std::fs::create_dir_all(dir.join("ui")).unwrap();
        std::fs::write(dir.join("ui").join("ui_car.json"), b"{}").unwrap();
        std::fs::write(dir.join("model.kn5"), b"data").unwrap();
        overlay::upsert_mod(&conn, "a_car", "Car", Some("B"), Some("A"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "a_car",
            Some("1.0"),
            None,
            &now,
            &crate::libpath::to_relative(Some(&library), &dir),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "a_car", "v1").unwrap();
        activation::activate(&conn, &cfg, "a_car", None).unwrap();

        // Une livrée stockée à part, pour que la phase des projections ait de
        // quoi faire au moins un pas.
        let store = library.join("skins").join("a_car").join("rosso");
        std::fs::create_dir_all(&store).unwrap();
        std::fs::write(store.join("preview.jpg"), b"IMG").unwrap();
        overlay::insert_sub_mod(
            &conn,
            "s1",
            "SKIN",
            "a_car",
            "rosso",
            &crate::libpath::to_relative(Some(&library), &store),
            None,
            &now,
        )
        .unwrap();

        let seen = std::cell::RefCell::new(Vec::<RepairProgress>::new());
        let sink = |p: RepairProgress| seen.borrow_mut().push(p);
        repair_all(&RepairCtx::new(&sink), &conn, &cfg, false).unwrap();

        let seen = seen.into_inner();
        assert_eq!(
            seen.first().map(|p| p.phase.as_str()),
            Some(REPAIR_SIZING),
            "la pesée passe en premier : sans elle, le premier instant d'une grosse install ressemble à un blocage"
        );
        for phase in [REPAIR_PROJECTIONS, REPAIR_REDEPLOY] {
            assert!(
                seen.iter().any(|p| p.phase == phase),
                "la phase {phase} doit s'annoncer"
            );
        }
        assert!(
            !seen.iter().any(|p| p.phase == REPAIR_REINSTALL),
            "aucune réinstallation n'a été demandée : la phase ne doit pas exister"
        );

        let mut previous = 0.0;
        for p in &seen {
            assert!(
                p.ratio >= previous - f64::EPSILON && p.ratio <= 1.0,
                "avancement monotone dans [0,1], vu {} après {previous}",
                p.ratio
            );
            previous = p.ratio;
        }
    }

    #[test]
    fn repair_redeploys_active_mods_and_leaves_inactive_ones_alone() {
        // §10 : « réparer » = recalculer tout ce qui dérive de la
        // bibliothèque. C'est ce qui rattrape un changement de règles de
        // déploiement sans avoir à connaître les anciennes — `content/` est une
        // fonction pure de la bibliothèque. Un mod que l'utilisateur avait
        // désactivé ne doit pas être réactivé au passage : ce serait une
        // surprise, pas une réparation.
        let base = crate::testutil::temp_dir("repair-redeploy");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };

        for id in ["on_car", "off_car"] {
            let dir = library.join("cars").join(id).join("v1");
            std::fs::create_dir_all(dir.join("ui")).unwrap();
            std::fs::write(dir.join("ui").join("ui_car.json"), b"{}").unwrap();
            std::fs::write(dir.join("model.kn5"), b"data").unwrap();
            let now = chrono::Local::now().to_rfc3339();
            overlay::upsert_mod(&conn, id, "Car", Some("B"), Some(id), "h", None, &now).unwrap();
            let vid = format!("{id}-v1");
            overlay::insert_version(
                &conn,
                &vid,
                id,
                Some("1.0"),
                None,
                &now,
                &crate::libpath::to_relative(Some(&library), &dir),
                None,
                "sig",
                &[],
                &[],
                &[],
                &[],
                None,
            )
            .unwrap();
            overlay::set_active_version(&conn, id, &vid).unwrap();
        }
        // Un seul des deux est réellement déployé.
        activation::activate(&conn, &cfg, "on_car", None).unwrap();
        let deployed = ac.join("content").join("cars").join("on_car");
        assert!(deploy::is_deployed(&deployed), "prérequis : on_car est actif");

        // Déploiement abîmé à la main : c'est ce que la réparation doit refaire.
        std::fs::remove_file(deployed.join("model.kn5")).unwrap();

        let report = repair_all(&RepairCtx::silent(), &conn, &cfg, false).unwrap();
        assert_eq!(report.redeployed, 1, "seul le mod actif est redéployé");
        assert!(report.redeploy_errors.is_empty());
        assert!(
            deployed.join("model.kn5").is_file(),
            "le fichier retiré du déploiement est revenu"
        );
        assert!(
            !ac.join("content").join("cars").join("off_car").exists(),
            "un mod inactif n'est pas activé au passage"
        );
    }

    #[test]
    fn repair_all_reinstalls_broken_mods_only_when_requested() {
        // §10 (réparation générale) : reinstall_broken=false doit se
        // limiter à la réparation des projections skins (toujours sûre) et
        // laisser les mods cassés intacts ; reinstall_broken=true doit en
        // plus rattraper ceux qui ont une archive source conservée.
        let base = crate::testutil::temp_dir("repair-all");
        std::fs::create_dir_all(&base).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig::default();
        let now = chrono::Local::now().to_rfc3339();

        let kept_root = base.join("kept");
        make_car(&kept_root, "reinst_car", "original");
        let kept_path = kept_root.join("reinst_car");

        // Dossier de bibliothèque absent : cassé pour `scan` (reasonFilesMissing).
        // `reinstall_from_archive` n'a pas besoin qu'il préexiste (il le recrée).
        let lib_path = base.join("library").join("cars").join("reinst_car").join("v1");

        overlay::upsert_mod(&conn, "reinst_car", "Car", Some("B"), Some("Test"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "reinst_car",
            Some("1.0"),
            None,
            &now,
            &lib_path.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "reinst_car", "v1").unwrap();
        overlay::set_kept_archive(&conn, "v1", &kept_path.to_string_lossy()).unwrap();

        assert!(
            !lib_path.join("data.txt").exists(),
            "précondition : contenu bibliothèque incomplet"
        );

        let report = repair_all(&RepairCtx::silent(), &conn, &cfg, false).unwrap();
        assert!(report.reinstalled.is_empty(), "reinstall_broken=false : rien tenté");
        assert!(report.reinstall_errors.is_empty());
        assert!(
            !lib_path.join("data.txt").exists(),
            "reinstall_broken=false ne doit pas réinstaller"
        );

        let report2 = repair_all(&RepairCtx::silent(), &conn, &cfg, true).unwrap();
        assert_eq!(report2.reinstalled, vec!["reinst_car".to_string()]);
        assert!(report2.reinstall_errors.is_empty());
        assert!(
            lib_path.join("data.txt").is_file(),
            "reinstall_broken=true doit restaurer le fichier manquant"
        );
    }

    #[test]
    fn reinstall_fails_without_kept_archive() {
        let base = crate::testutil::temp_dir("reinstall-none");
        std::fs::create_dir_all(&base).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig::default();
        let now = chrono::Local::now().to_rfc3339();

        let lib_path = base.join("library").join("cars").join("no_kept").join("v1");
        std::fs::create_dir_all(lib_path.join("ui")).unwrap();
        std::fs::write(lib_path.join("ui").join("ui_car.json"), b"{}").unwrap();

        overlay::upsert_mod(&conn, "no_kept", "Car", Some("B"), Some("Test"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "no_kept",
            Some("1.0"),
            None,
            &now,
            &lib_path.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "no_kept", "v1").unwrap();

        let err = reinstall_from_archive(&conn, &cfg, "no_kept").unwrap_err();
        assert_eq!(err, crate::errors::NO_KEPT_ARCHIVE, "clé d'erreur attendue");
    }

    #[test]
    fn delete_broken_also_removes_kept_archive_copy() {
        // §10 : supprimer un mod de la bibliothèque doit aussi libérer l'espace
        // pris par l'archive source conservée (§11), pas seulement le contenu
        // extrait — sinon la suppression laisse une copie orpheline sur le disque.
        let base = crate::testutil::temp_dir("delkept");
        std::fs::create_dir_all(&base).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(base.join("library")),
            ..Default::default()
        };
        let now = chrono::Local::now().to_rfc3339();

        let lib_path = base.join("library").join("cars").join("del_car").join("v1");
        std::fs::create_dir_all(lib_path.join("ui")).unwrap();
        std::fs::write(lib_path.join("ui").join("ui_car.json"), b"{}").unwrap();

        // Copie d'archive source conservée, dans son propre dossier `<uuid>/`.
        let kept_dir = base.join("library").join("_source_archives").join("someuuid");
        std::fs::create_dir_all(&kept_dir).unwrap();
        std::fs::write(kept_dir.join("mod.zip"), b"fake archive").unwrap();

        overlay::upsert_mod(&conn, "del_car", "Car", Some("B"), Some("Test"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "del_car",
            Some("1.0"),
            None,
            &now,
            &lib_path.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "del_car", "v1").unwrap();
        overlay::set_kept_archive(&conn, "v1", &kept_dir.join("mod.zip").to_string_lossy()).unwrap();

        assert!(kept_dir.exists());
        delete_broken(&conn, &cfg, "del_car").unwrap();
        assert!(
            !kept_dir.exists(),
            "la copie d'archive source doit être nettoyée avec le mod"
        );
    }

    /// §10/§11: one archive holding several mods is kept once for all of them.
    /// Deleting one of them leaves the copy to the others; the last one takes
    /// it away.
    #[test]
    fn delete_broken_keeps_a_source_archive_another_mod_still_uses() {
        let base = crate::testutil::temp_dir("delkept-shared");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(base.join("library")),
            ..Default::default()
        };
        let now = chrono::Local::now().to_rfc3339();
        let kept_dir = base.join("library").join("_source_archives").join("packuuid");
        std::fs::create_dir_all(&kept_dir).unwrap();
        let kept = kept_dir.join("pack.zip");
        std::fs::write(&kept, b"fake archive").unwrap();

        for id in ["car_a", "car_b"] {
            let lib_path = base.join("library").join("cars").join(id).join("v1");
            std::fs::create_dir_all(lib_path.join("ui")).unwrap();
            overlay::upsert_mod(&conn, id, "Car", Some("B"), Some(id), "h", None, &now).unwrap();
            let version = format!("{id}-v1");
            overlay::insert_version(
                &conn,
                &version,
                id,
                Some("1.0"),
                None,
                &now,
                &lib_path.to_string_lossy(),
                None,
                "sig",
                &[],
                &[],
                &[],
                &[],
                None,
            )
            .unwrap();
            overlay::set_kept_archive(&conn, &version, &kept.to_string_lossy()).unwrap();
        }

        delete_broken(&conn, &cfg, "car_a").unwrap();
        assert!(kept.is_file(), "car_b still needs the pack's source archive");
        delete_broken(&conn, &cfg, "car_b").unwrap();
        assert!(!kept_dir.exists(), "the last mod of the pack takes the copy away");
    }

    #[test]
    fn reindex_fixes_name_read_from_non_utf8_ui_json() {
        let base = crate::testutil::temp_dir("reindex");
        let track_dir = base.join("deutschlandring");
        std::fs::create_dir_all(track_dir.join("ui")).unwrap();
        // Fichier réel : "name" correct, mais un octet Windows-1252 (° en 0xB0)
        // plus loin dans "geotags" rend tout le fichier invalide en UTF-8 strict.
        let mut bytes =
            b"{\"name\": \"Deutschlandring\", \"author\": \"Fat-Alfie\", \"tags\": [\"circuit\"], \"geotags\": [\"51.8"
                .to_vec();
        bytes.push(0xB0); // degré Windows-1252, invalide en UTF-8
        bytes.extend_from_slice(b" N\"]}");
        std::fs::write(track_dir.join("ui").join("ui_track.json"), &bytes).unwrap();
        assert!(
            String::from_utf8(bytes).is_err(),
            "le fixture doit reproduire un fichier non-UTF-8"
        );

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        // Simule l'état bugué : import précédent retombé sur le nom de dossier.
        overlay::upsert_mod(
            &conn,
            "deutschlandring",
            "Track",
            None,
            Some("deutschlandring"),
            "h",
            None,
            &now,
        )
        .unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "deutschlandring",
            None,
            None,
            &now,
            &track_dir.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "deutschlandring", "v1").unwrap();

        reindex_mod(&conn, &AppConfig::default(), "deutschlandring", false).unwrap();

        let m = overlay::get_mod(&conn, "deutschlandring").unwrap().unwrap();
        assert_eq!(m.display_name.as_deref(), Some("Deutschlandring"));
        let versions = overlay::get_versions(&conn, "deutschlandring").unwrap();
        assert_eq!(versions[0].author.as_deref(), Some("Fat-Alfie"));
        assert_eq!(versions[0].tags_from_mod, vec!["circuit".to_string()]);
        assert_eq!(versions[0].size_bytes, None, "recalc_size=false : taille non touchée");
    }

    #[test]
    fn reindex_recalculates_size_only_when_requested() {
        let base = crate::testutil::temp_dir("size");
        let car_dir = base.join("abarth500");
        std::fs::create_dir_all(car_dir.join("ui")).unwrap();
        std::fs::write(car_dir.join("ui").join("ui_car.json"), b"{\"name\": \"Abarth 500\"}").unwrap();
        std::fs::write(car_dir.join("data.acd"), vec![0u8; 1000]).unwrap();

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(&conn, "abarth500", "Car", None, Some("Abarth 500"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "abarth500",
            None,
            None,
            &now,
            &car_dir.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "abarth500", "v1").unwrap();

        // Sans la case cochée : la taille reste vide (None), pas de parcours disque.
        reindex_mod(&conn, &AppConfig::default(), "abarth500", false).unwrap();
        let m = overlay::get_mod(&conn, "abarth500").unwrap().unwrap();
        assert_eq!(m.size_bytes, None);

        // Avec la case cochée : la taille est calculée et remontée agrégée sur le mod.
        reindex_mod(&conn, &AppConfig::default(), "abarth500", true).unwrap();
        let m = overlay::get_mod(&conn, "abarth500").unwrap().unwrap();
        assert!(m.size_bytes.unwrap() >= 1000, "au moins les 1000 octets de data.acd");
    }

    /// Règle (§4.3bis) : une couche dont l'hôte n'est pas là est **en attente**,
    /// pas orpheline — et elle doit être visible quelque part, sinon elle dort
    /// dans la bibliothèque sans qu'aucun écran ne puisse la montrer (la fiche
    /// qu'il faudrait ouvrir est celle d'un mod qui n'existe pas encore).
    ///
    /// Les couches d'app en font partie et ne doivent PAS y figurer quand leur
    /// app est là : une app ne vit pas dans `mods`, un test naïf les aurait
    /// toutes déclarées orphelines.
    #[test]
    fn layers_waiting_for_a_missing_host_are_listed_but_app_layers_are_not() {
        let base = crate::testutil::temp_dir("waiting-layers");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };

        // Un circuit présent, une app présente, et un id qui n'existe nulle part.
        overlay::upsert_mod(&conn, "spa", "Track", None, Some("Spa"), "h", None, &now).unwrap();
        overlay::insert_app(&conn, "CamTool_2", "apps/CamTool_2", None, &now).unwrap();

        let mk = |id: &str, parent: &str, kind: &str| {
            overlay::insert_layer(
                &conn,
                id,
                parent,
                kind,
                id,
                &format!("layers/{parent}/{id}"),
                Some("a.7z"),
                1,
                0,
                0,
                &now,
            )
            .unwrap()
        };
        mk("L_track", "spa", "Track");
        mk("L_app", "CamTool_2", "App");
        mk("L_wait", "santa_monica_mtns", "Track");

        let waiting = scan(&conn, &cfg).unwrap().waiting_layers;
        assert_eq!(waiting.len(), 1, "seule la couche sans hôte est en attente");
        assert_eq!(
            waiting[0].parent_id, "santa_monica_mtns",
            "elle nomme ce qu'elle attend"
        );
        assert_eq!(
            waiting[0].id, "L_wait",
            "une couche d'app dont l'app est là n'est pas en attente"
        );
    }
    /// Enregistre un mod voiture d'une seule version dans l'overlay, avec ses
    /// fichiers en bibliothèque sous `<lib>/cars/<id>/v`. Renvoie ce dossier.
    ///
    /// Les quatre tests de suppression ci-dessous ont tous besoin du même
    /// décor — un mod complet, déclaré ET sur disque — et ce qu'ils vérifient
    /// n'est jamais la façon de le construire.
    fn register_car(conn: &Connection, lib: &Path, id: &str, pack: Option<&str>) -> std::path::PathBuf {
        let dir = lib.join("cars").join(id).join("v");
        make_car(&lib.join("cars").join(id), "v", "contenu");
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(conn, id, "Car", Some("B"), Some(id), "h", None, &now).unwrap();
        overlay::insert_version(
            conn,
            &format!("{id}_v"),
            id,
            Some("1.0"),
            None,
            &now,
            &dir.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(conn, id, &format!("{id}_v")).unwrap();
        if let Some(pack) = pack {
            overlay::set_source(conn, id, Some(pack), None).unwrap();
        }
        dir
    }

    #[test]
    fn delete_broken_never_touches_an_unmanaged_folder_in_content() {
        // Règle d'or n°2 (§2) : avant toute suppression dans `content/`, on
        // vérifie junction/hardlink vs vrai dossier. Effacer un vrai dossier du
        // jeu est irréversible.
        //
        // Le garde-fou de `delete_broken` est **écrit sur place**
        // (`is_junction` puis `deploy::is_deployed`), il ne passe pas par
        // `activation::remove_junction` : le test de garde-fou d'`activation.rs`
        // ne couvre donc pas ce chemin-là. Un `remove_dir_all` posé ici
        // laisserait passer toute la suite de tests existante.
        let base = crate::testutil::temp_dir("maint-unmanaged");
        let ac = base.join("ac");
        let library = base.join("library");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let libdir = register_car(&conn, &library, "stock_car", None);

        // Le dossier du jeu : un VRAI dossier, ni junction ni déploiement Pit
        // Box — exactement ce qu'est une voiture Kunos d'origine.
        let real = ac.join("content").join("cars").join("stock_car");
        std::fs::create_dir_all(real.join("ui")).unwrap();
        std::fs::write(real.join("ui").join("ui_car.json"), b"{}").unwrap();
        std::fs::write(real.join("model.kn5"), b"KUNOS").unwrap();

        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library),
            ..Default::default()
        };
        assert!(
            !activation::is_junction(&real) && !deploy::is_deployed(&real),
            "précondition : le dossier du jeu n'est ni une junction ni un déploiement"
        );

        delete_broken(&conn, &cfg, "stock_car").unwrap();

        assert!(
            real.join("model.kn5").is_file(),
            "un vrai dossier de content/ survit à la suppression du mod"
        );
        assert_eq!(
            std::fs::read(real.join("model.kn5")).unwrap(),
            b"KUNOS",
            "et son contenu est intact, pas seulement le dossier"
        );
        assert!(!libdir.exists(), "les fichiers de bibliothèque, eux, sont partis");
        assert!(
            !overlay::mod_exists(&conn, "stock_car").unwrap(),
            "et la ligne overlay aussi"
        );
    }

    #[test]
    fn remove_orphan_refuses_a_real_folder_but_removes_a_junction() {
        // Règle d'or n°2 (§10) : le bouton « retirer la junction orpheline »
        // vise `content/<type>/<id>`, le dossier le plus dangereux de la
        // machine. `remove_orphan` ne fait que construire ce chemin — toute sa
        // sûreté tient à ce qu'il délègue à `activation::remove_junction`.
        // Rien dans le typage ne le garantit : le test est là pour ça.
        if !cfg!(windows) {
            return;
        }
        let base = crate::testutil::temp_dir("maint-orphan");
        let ac = base.join("ac");
        let cars = ac.join("content").join("cars");
        std::fs::create_dir_all(&cars).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };

        // 1. Un vrai dossier du jeu : refus, et il reste entier.
        let real = cars.join("ks_mazda_miata");
        std::fs::create_dir_all(&real).unwrap();
        std::fs::write(real.join("model.kn5"), b"KUNOS").unwrap();
        assert_eq!(
            remove_orphan(&cfg, "Car", "ks_mazda_miata").err().as_deref(),
            Some(crate::errors::NOT_A_JUNCTION),
            "un vrai dossier est refusé, et refusé par le garde-fou"
        );
        assert!(
            real.join("model.kn5").is_file(),
            "et il n'est pas touché — la suppression serait irréversible"
        );

        // 2. Une junction : retirée, sans emporter sa cible.
        let target = base.join("lib").join("modded_car");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("data.txt"), b"mod").unwrap();
        activation::create_junction(&cars.join("modded_car"), &target).unwrap();

        remove_orphan(&cfg, "Car", "modded_car").unwrap();

        assert!(!cars.join("modded_car").exists(), "la junction est retirée");
        assert!(
            target.join("data.txt").is_file(),
            "la cible en bibliothèque survit : on retire un lien, pas du contenu"
        );
    }

    #[test]
    fn deleting_a_pack_removes_its_members_and_nothing_else() {
        // §4.4 : désinstaller un pack supprime plusieurs mods d'un coup, ce qui
        // en fait l'opération la plus destructrice de l'écran. Sa portée tient
        // entièrement à `list_pack_ids` — un `LIKE` au lieu d'un `=`, ou un
        // `OR source_pack IS NULL` de trop, et c'est la bibliothèque qui part.
        let base = crate::testutil::temp_dir("maint-pack");
        let library = base.join("library");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let a1 = register_car(&conn, &library, "pack_a_one", Some("Pack A"));
        let a2 = register_car(&conn, &library, "pack_a_two", Some("Pack A"));
        // Un nom de pack dont « Pack A » est un préfixe : ce que `LIKE` avalerait.
        let b1 = register_car(&conn, &library, "pack_b_one", Some("Pack A bis"));
        let solo = register_car(&conn, &library, "solo_car", None);
        let cfg = AppConfig {
            library_path: Some(library),
            ..Default::default()
        };

        assert_eq!(
            delete_pack(&conn, &cfg, "Pack A").unwrap(),
            2,
            "les deux membres du pack, et eux seuls, sont comptés"
        );

        assert!(!a1.exists(), "le premier membre est supprimé");
        assert!(!a2.exists(), "le second aussi");
        assert!(b1.exists(), "un pack dont le nom commence pareil n'est pas concerné");
        assert!(solo.exists(), "un mod sans pack encore moins");
        assert!(
            overlay::mod_exists(&conn, "pack_b_one").unwrap() && overlay::mod_exists(&conn, "solo_car").unwrap(),
            "et leurs lignes overlay sont intactes"
        );
    }

    #[test]
    fn deleting_an_unknown_pack_deletes_nothing() {
        // Le cas dégénéré de §4.4, et le seul où une erreur vide toute la
        // bibliothèque : si le nom demandé ne correspond à rien, la bonne
        // réponse est « zéro mod supprimé », jamais « tous ».
        let base = crate::testutil::temp_dir("maint-pack-unknown");
        let library = base.join("library");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let member = register_car(&conn, &library, "in_a_pack", Some("Pack A"));
        let solo = register_car(&conn, &library, "no_pack", None);
        let cfg = AppConfig {
            library_path: Some(library),
            ..Default::default()
        };

        assert_eq!(
            delete_pack(&conn, &cfg, "Pack Z").unwrap(),
            0,
            "un pack inconnu ne supprime rien"
        );
        assert_eq!(delete_pack(&conn, &cfg, "").unwrap(), 0, "un nom vide non plus");

        assert!(member.exists(), "le mod d'un autre pack est là");
        assert!(solo.exists(), "et le mod sans pack, dont `source_pack` est NULL, aussi");
    }

    /// The brand is the rules' to decide (§5): a reindex runs after every
    /// deployment, with no rules behind it, and "Repair" put the studio back
    /// as the brand of forty cars.
    #[test]
    fn reading_a_mod_again_leaves_the_brand_the_rules_gave_it() {
        let base = crate::testutil::temp_dir("maint-brand");
        let library = base.join("library");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let dir = register_car(&conn, &library, "rss_gtm_lanzo_v8", None);
        std::fs::write(
            dir.join("ui").join("ui_car.json"),
            br#"{"name":"GT-M Lanzo V8","brand":"Race Sim Studio","tags":[]}"#,
        )
        .unwrap();
        conn.execute("UPDATE mods SET brand = 'Lamborghini'", []).unwrap();
        let cfg = AppConfig {
            library_path: Some(library),
            ..Default::default()
        };

        reindex_mod(&conn, &cfg, "rss_gtm_lanzo_v8", false).unwrap();

        let m = overlay::get_mod(&conn, "rss_gtm_lanzo_v8").unwrap().unwrap();
        assert_eq!(m.display_name.as_deref(), Some("GT-M Lanzo V8"), "the file was read");
        assert_eq!(m.brand.as_deref(), Some("Lamborghini"), "the brand is kept");
    }

    #[test]
    fn reindexing_never_rewrites_the_mods_own_ui_json() {
        // Règle d'or n°1 : le `ui_*.json` d'un mod est en lecture seule, jamais
        // réécrit ni « corrigé ». La réindexation est la fonction qui passe sur
        // tous ces fichiers, donc celle qui les corrigerait si quelqu'un le
        // décidait un jour — les métadonnées relues vont dans l'overlay, et
        // nulle part ailleurs.
        let base = crate::testutil::temp_dir("maint-readonly");
        let library = base.join("library");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let dir = register_car(&conn, &library, "readonly_car", None);

        // Un `ui_car.json` volontairement mal tenu : champs dans un ordre
        // inhabituel, année en chaîne, indentation à la main. Un « correcteur »
        // le normaliserait ; on le veut à l'octet près.
        let ui = dir.join("ui").join("ui_car.json");
        let original = br#"{
    "tags"  : ["street"],
  "name":"Deutschlandring",
      "year": "1998",
   "brand" : "B"
}"#;
        std::fs::write(&ui, original).unwrap();
        let cfg = AppConfig {
            library_path: Some(library),
            ..Default::default()
        };

        reindex_all(&conn, &cfg, true).unwrap();

        assert_eq!(
            std::fs::read(&ui).unwrap(),
            original,
            "le ui_car.json du mod est inchangé, à l'octet près"
        );
        assert_eq!(
            overlay::get_mod(&conn, "readonly_car")
                .unwrap()
                .unwrap()
                .display_name
                .as_deref(),
            Some("Deutschlandring"),
            "la relecture a bien eu lieu : c'est l'overlay qui reçoit le nom"
        );
    }

    #[test]
    fn reindex_all_covers_every_mod_even_when_one_lost_its_files() {
        // §10 : « Réindexer tout » sert précisément quand la
        // bibliothèque est en mauvais état. Un mod dont les fichiers ont disparu
        // ne doit donc pas interrompre le balayage — sinon le bouton ne marche
        // plus le jour où il est utile, et les mods suivants restent sur des
        // métadonnées périmées sans un mot.
        let base = crate::testutil::temp_dir("maint-reindex-all");
        let library = base.join("library");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        // L'ordre alphabétique met le mod cassé en premier : s'il interrompt,
        // le second n'est jamais atteint.
        let gone = register_car(&conn, &library, "aaa_gone", None);
        let after = register_car(&conn, &library, "zzz_after", None);
        std::fs::remove_dir_all(&gone).unwrap();
        std::fs::write(
            after.join("ui").join("ui_car.json"),
            br#"{"name":"Relu apres le casse","brand":"B","tags":[]}"#,
        )
        .unwrap();
        let cfg = AppConfig {
            library_path: Some(library),
            ..Default::default()
        };

        // `expect` plutôt qu'`unwrap` : c'est l'interruption elle-même qu'on
        // surveille, et le message doit dire la règle plutôt que « unwrap on
        // an Err value ».
        let swept = reindex_all(&conn, &cfg, false).expect("un mod aux fichiers disparus n'interrompt pas le balayage");
        assert_eq!(swept, 2, "les deux mods sont comptés");
        assert_eq!(
            overlay::get_mod(&conn, "zzz_after")
                .unwrap()
                .unwrap()
                .display_name
                .as_deref(),
            Some("Relu apres le casse"),
            "le mod qui suit le mod cassé a bien été réindexé"
        );
    }
}
