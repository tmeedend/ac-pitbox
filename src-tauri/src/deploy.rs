//! Déploiement dans `content/` par **hardlinks par fichier** (§2), comme
//! Vortex : une vraie arborescence de dossiers sous `content/<type>s/<id>`,
//! chaque fichier est un hardlink NTFS vers son original en bibliothèque —
//! zéro duplication (même enregistrement de fichier, `data.acd` excepté, voir
//! [`always_copied`]), zéro reparse point,
//! **pas de droits admin** (contrairement à `mklink /D`, qui exige le mode
//! développeur ou une élévation). Repli en **copie physique** fichier par
//! fichier si bibliothèque et jeu sont sur des disques différents (le
//! hardlink échoue alors nativement — `CreateHardLinkW` refuse de traverser
//! les volumes — on rattrape avec une copie, exactement comme le déplacement
//! adaptatif de l'import, §4.2).
//!
//! **Garde-fou** : contrairement à une junction/symlink (détectable par son
//! type de reparse point via `symlink_metadata`), une arborescence de
//! hardlinks est un **vrai dossier**, indiscernable d'un dossier Kunos ou de
//! tout autre contenu par les seuls attributs du système de fichiers. On pose
//! donc un marqueur (`MARKER_FILE`) à la racine du dossier déployé une fois le
//! déploiement terminé : sa présence est la preuve que *nous* avons créé ce
//! dossier — jamais de suppression dans `content/` sans lui (ni sans être une
//! junction/symlink, pour les mods encore sous l'ancien mécanisme).
//!
//! Les mods déjà actifs par symlink (`mklink /D`, ancien mécanisme) restent
//! tels quels indéfiniment — inoffensif — et ne sont migrés vers les
//! hardlinks qu'à leur prochaine (ré)activation (§7, `activation.rs`).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

use crate::layers::HostKind;

/// Fichier caché posé à la racine de chaque dossier déployé par hardlinks —
/// le garde-fou de suppression en dépend, ne jamais le supprimer à la main.
pub const MARKER_FILE: &str = ".pitbox-deployed.json";

#[derive(Debug, Serialize, Deserialize)]
struct Marker {
    mod_id: String,
    kind: String,
    deployed_at: String,
    /// `data.acd` was laid as a copy ([`always_copied`]). Absent from the
    /// markers of 0.12 and before, which laid it as a hardlink.
    #[serde(default)]
    acd_copied: bool,
}

/// Vrai si `path` est un dossier déployé par nous (marqueur présent). Ne suit
/// jamais un reparse point (un symlink n'a pas ce marqueur, même s'il pointe
/// vers un dossier qui en a un — non pertinent ici, on teste le chemin direct).
pub fn is_deployed(path: &Path) -> bool {
    path.join(MARKER_FILE).is_file()
}

/// `data.acd` is laid as a copy, never a link: Content Manager rewrites it in
/// place for a race, and through a link the library would keep that version.
pub(crate) fn always_copied(dst: &Path) -> bool {
    dst.file_name().is_some_and(|n| n.eq_ignore_ascii_case("data.acd"))
}

/// Pose un hardlink `dst` → `src` ; repli en copie physique si le hardlink
/// échoue (disques différents, système de fichiers qui ne le supporte pas…).
/// Toujours une copie pour [`always_copied`].
pub(crate) fn link_or_copy(src: &Path, dst: &Path) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    if !always_copied(dst) && std::fs::hard_link(src, dst).is_ok() {
        return Ok(());
    }
    std::fs::copy(src, dst)
        .map(|_| ())
        .map_err(|e| format!("liaison/copie de {} : {e}", src.display()))
}

/// Reproduit l'arborescence de `source` dans `dest` (dossiers réels + hardlink
/// par fichier). `dest` doit être vide/inexistant — le garde-fou (junction,
/// déploiement existant, vrai dossier étranger) est du ressort de l'appelant.
fn link_tree(source: &Path, dest: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    for entry in walk_following(source) {
        let rel = entry.path().strip_prefix(source).unwrap();
        if rel.as_os_str().is_empty() {
            continue; // la racine elle-même
        }
        let target = dest.join(rel);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        } else if entry.file_type().is_file() {
            link_or_copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// Superpose `source` sur `dest` déjà peuplé (§4.3) : hardlink chaque fichier,
/// en remplaçant l'entrée existante le cas échéant (chemin déjà fourni par la
/// base ou une couche de priorité inférieure). Toujours un hardlink vers le
/// fichier réellement gagnant — jamais de copie de fusion, la bibliothèque a
/// déjà un fichier physique distinct par entité (mod/couche).
fn overlay_tree(source: &Path, dest: &Path) -> Result<(), String> {
    for entry in walk_following(source) {
        let rel = entry.path().strip_prefix(source).unwrap();
        if rel.as_os_str().is_empty() {
            continue;
        }
        let target = dest.join(rel);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        } else if entry.file_type().is_file() {
            if target.exists() {
                std::fs::remove_file(&target).map_err(|e| e.to_string())?;
            }
            link_or_copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// Walks `source`, **following junctions**.
///
/// A separately stored livery is projected into the host folder as a junction
/// (`submods::skins::project_skin`, §8.3), and a junction is neither a file nor a
/// directory to `symlink_metadata`: `is_dir()` and `is_file()` are **both**
/// false on it (verified empirically — Rust std reports a mount point as a
/// symlink). Left unfollowed, `WalkDir` hands back an entry that both branches
/// of `link_tree`/`overlay_tree` reject, so the whole livery is skipped without
/// a word.
///
/// Real bug this exists for: a 20-livery skin pack imported onto a managed car
/// landed in the library, showed up in the car's fiche and in its 3D preview,
/// and never reached `content/` — redeploying changed nothing, since the walk
/// had never seen it. Only our own projections are junctions here (an archive
/// carries none), so following them is exactly materialising what the library
/// says the host holds.
///
/// Walk errors (broken junction, unreadable folder) are skipped as before, but
/// logged: a packaged build has no console, so a silently missing file would be
/// undiagnosable after the fact.
fn walk_following(source: &Path) -> impl Iterator<Item = walkdir::DirEntry> {
    WalkDir::new(source)
        .follow_links(true)
        .into_iter()
        .filter_map(|e| e.inspect_err(|err| log::warn!("deploy: {err}")).ok())
}

fn write_marker(dest: &Path, mod_id: &str, kind: HostKind) -> Result<(), String> {
    let marker = Marker {
        mod_id: mod_id.to_string(),
        kind: kind.as_str().to_string(),
        deployed_at: chrono::Local::now().to_rfc3339(),
        acd_copied: true,
    };
    let json = serde_json::to_string_pretty(&marker).map_err(|e| e.to_string())?;
    std::fs::write(dest.join(MARKER_FILE), json).map_err(|e| e.to_string())
}

/// Déploie `source` (la version active en bibliothèque, ou le dossier de base
/// Kunos sauvegardé) directement dans `dest` (`content/<type>s/<id>`) par
/// hardlinks. `dest` ne doit pas exister — l'appelant (`activation.rs`,
/// `compose.rs`) a déjà retiré tout déploiement précédent (garde-fou compris).
pub fn deploy_tree(source: &Path, dest: &Path, mod_id: &str, kind: HostKind) -> Result<(), String> {
    link_tree(source, dest)?;
    write_marker(dest, mod_id, kind)
}

/// Déploie `base` puis superpose `layers` (dans l'ordre, la dernière gagne)
/// directement dans `dest`, en hardlinks (§4.3) — composition base + couches
/// sans dossier de composition intermédiaire : `dest` (`content/<type>s/<id>`)
/// EST le résultat composé, pas une projection d'une copie ailleurs.
pub fn compose_tree(base: &Path, layers: &[PathBuf], dest: &Path, mod_id: &str, kind: HostKind) -> Result<(), String> {
    link_tree(base, dest)?;
    for layer_dir in layers {
        overlay_tree(layer_dir, dest)?;
    }
    write_marker(dest, mod_id, kind)
}

/// Recompose `dest` comme l'union de `layers` (dans l'ordre, la dernière
/// gagne) — pour un usage **hors mods** (ex. `skins/default/` d'un circuit,
/// §8 : Content Manager y copie les fichiers des skins de circuit
/// actifs, vérifié empiriquement — décocher tous les skins vide entièrement
/// ce dossier côté CM, aucun « fond » à préserver). Pas de marqueur
/// `.pitbox-deployed.json` ici : ce n'est pas un déploiement de mod, juste
/// une composition de fichiers dans un sous-dossier. `dest` est entièrement
/// vidé puis reconstruit à chaque appel (pas de mise à jour incrémentale).
pub fn compose_layers_into(layers: &[PathBuf], dest: &Path) -> Result<(), String> {
    if dest.exists() {
        std::fs::remove_dir_all(dest).map_err(|e| format!("nettoyage de {} : {e}", dest.display()))?;
    }
    std::fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    for layer_dir in layers {
        overlay_tree(layer_dir, dest)?;
    }
    Ok(())
}

/// Who a hardlink deployment belongs to, as its marker says: `(mod_id, kind)`,
/// `kind` being [`HostKind::as_str`]. Read only - the game folder screen
/// (DOSSIER§4.1) uses it to name the owner of a folder, and to spot a marker
/// whose mod no longer exists. `None` without a readable marker.
pub fn read_marker(dir: &Path) -> Option<(String, String)> {
    marker(dir).map(|m| (m.mod_id, m.kind))
}

/// Whether `dir` was laid when `data.acd` was still a hardlink, through which
/// the library's could be rewritten (`authoracd`).
pub(crate) fn laid_with_linked_acd(dir: &Path) -> bool {
    marker(dir).is_some_and(|m| !m.acd_copied)
}

fn marker(dir: &Path) -> Option<Marker> {
    let raw = std::fs::read_to_string(dir.join(MARKER_FILE)).ok()?;
    serde_json::from_str(&raw)
        .inspect_err(|e| log::warn!("deploy marker {}: {e}", dir.display()))
        .ok()
}

/// The files a deployment of `base` topped by `layers` holds, **without
/// writing anything**: path relative to the deployed folder → the library file
/// that provides it.
///
/// Same walk as [`compose_tree`] (junctions followed, the last layer wins), so
/// that what the game folder screen calls "missing" or "modified" (DOSSIER§4.3)
/// is measured against what the engine really lays down, not against a second
/// reading of it that could drift apart. The marker is not listed: it is
/// written after the files, it is not part of the content.
pub fn planned_files(base: &Path, layers: &[PathBuf]) -> std::collections::HashMap<PathBuf, PathBuf> {
    let mut plan = std::collections::HashMap::new();
    for source in std::iter::once(base).chain(layers.iter().map(PathBuf::as_path)) {
        for entry in walk_following(source) {
            if !entry.file_type().is_file() {
                continue;
            }
            if let Ok(rel) = entry.path().strip_prefix(source) {
                plan.insert(rel.to_path_buf(), entry.path().to_path_buf());
            }
        }
    }
    plan
}

/// Retire un déploiement hardlinks. Garde-fou : refuse si le marqueur est
/// absent (jamais un dossier qu'on n'a pas soi-même créé). Les fichiers de la
/// bibliothèque source ne sont jamais affectés — un hardlink est une entrée de
/// répertoire parmi d'autres vers les mêmes données ; en retirer une (ce
/// dossier) ne touche pas les autres (les fichiers de la bibliothèque).
///
/// **The marker goes last.** `remove_dir_all` takes the entries in directory
/// order, so the marker could go before a file another program held open — and
/// the removal stopped there, leaving a folder the guard no longer recognised
/// and refused for good. Real case: `bg_mercedes_amg_gt_black_series` was left
/// with only `extension/ext_config.ini`, which the startup scan then took for a
/// car. Everything else first, as far as it goes; the marker and the folder
/// only once nothing else is left, so an interrupted removal can be resumed.
pub fn remove_deployment(path: &Path) -> Result<(), String> {
    if !is_deployed(path) {
        return Err(crate::errors::NOT_DEPLOYED_BY_PITBOX.into());
    }
    let entries = std::fs::read_dir(path).map_err(|e| format!("lecture du déploiement : {e}"))?;
    let mut first_error = None;
    for entry in entries.flatten() {
        if entry.file_name() == MARKER_FILE {
            continue;
        }
        let entry_path = entry.path();
        // `symlink_metadata`: a directory is emptied, never followed.
        let is_dir = std::fs::symlink_metadata(&entry_path).is_ok_and(|m| m.is_dir());
        let removed = if is_dir {
            std::fs::remove_dir_all(&entry_path)
        } else {
            std::fs::remove_file(&entry_path)
        };
        if let Err(e) = removed {
            log::warn!("deploy: {} not removed — {e}", entry_path.display());
            first_error.get_or_insert(e);
        }
    }
    if let Some(e) = first_error {
        return Err(format!("suppression du déploiement : {e}"));
    }
    std::fs::remove_file(path.join(MARKER_FILE)).map_err(|e| format!("suppression du marqueur : {e}"))?;
    std::fs::remove_dir(path).map_err(|e| format!("suppression du déploiement : {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> crate::testutil::TempDir {
        crate::testutil::temp_dir("deploy")
    }

    #[test]
    fn deploy_tree_creates_real_dir_with_marker_and_hardlinks() {
        let base = temp();
        let source = base.join("source");
        std::fs::create_dir_all(source.join("ui")).unwrap();
        std::fs::write(source.join("ui").join("ui_track.json"), "{}").unwrap();
        std::fs::write(source.join("model.kn5"), b"FAKE").unwrap();
        let dest = base.join("dest");

        deploy_tree(&source, &dest, "spa", HostKind::Track).unwrap();

        assert!(dest.join("ui").join("ui_track.json").is_file());
        assert!(dest.join("model.kn5").is_file());
        assert!(is_deployed(&dest), "marqueur posé");
        assert!(
            std::fs::symlink_metadata(&dest).unwrap().file_type().is_dir(),
            "vrai dossier, pas un reparse point"
        );

        // Vraie liaison physique (pas une copie) : modifier l'original en
        // bibliothèque doit se répercuter dans le dossier déployé.
        std::fs::write(source.join("model.kn5"), b"CHANGED").unwrap();
        assert_eq!(std::fs::read(dest.join("model.kn5")).unwrap(), b"CHANGED");
    }

    /// Règle (§8.3) : une livrée stockée à part et projetée par junction
    /// dans le dossier de l'hôte fait partie de ce que l'hôte livre au jeu.
    ///
    /// Bug réel : `WalkDir` sans `follow_links` rend une junction ni fichier ni
    /// dossier (`is_dir()` et `is_file()` tous deux faux), donc les deux
    /// branches de `link_tree` la rejetaient — 20 livrées visibles en
    /// bibliothèque, absentes du jeu, et redéployer n'y changeait rien.
    /// §2: Content Manager rewrites `data.acd` in place for a race, then puts
    /// a fresh copy back in the game. Through a hardlink the library kept the
    /// rewritten one (17 cars of the dev install), so this file is a copy -
    /// from the base as from a layer, and never read as a drift.
    #[test]
    fn data_acd_rewritten_in_the_game_leaves_the_library_alone() {
        let base = temp();
        let (source, layer) = (base.join("source"), base.join("layer"));
        for (dir, content) in [(&source, "base"), (&layer, "layer")] {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(dir.join("data.acd"), content).unwrap();
        }
        let (plain, layered) = (base.join("plain"), base.join("layered"));
        deploy_tree(&source, &plain, "car1", HostKind::Car).unwrap();
        compose_tree(&source, std::slice::from_ref(&layer), &layered, "car1", HostKind::Car).unwrap();

        for (laid, stored) in [(&plain, &source), (&layered, &layer)] {
            let (laid, stored) = (laid.join("data.acd"), stored.join("data.acd"));
            let before = std::fs::read(&stored).unwrap();
            assert!(crate::extras::is_still_ours(&stored, &laid), "the copy is no drift");
            std::fs::write(&laid, "rewritten for a race").unwrap();
            assert_eq!(
                std::fs::read(&stored).unwrap(),
                before,
                "the library keeps the author's"
            );
        }
        assert_eq!(
            std::fs::read(source.join("data.acd")).unwrap(),
            b"base",
            "nor the base under a layer"
        );
    }

    #[test]
    fn deploy_tree_materialises_a_junction_inside_the_source() {
        let base = temp();
        let source = base.join("source");
        std::fs::create_dir_all(source.join("skins")).unwrap();
        std::fs::write(source.join("model.kn5"), b"FAKE").unwrap();

        // La livrée vit ailleurs (`library/skins/<car>/<livrée>`), comme
        // `import_skin_pack` la range, et n'est qu'un lien dans la voiture.
        let store = base.join("store").join("af_corse_51");
        std::fs::create_dir_all(store.join("nested")).unwrap();
        std::fs::write(store.join("preview.jpg"), b"IMG").unwrap();
        std::fs::write(store.join("nested").join("body.dds"), b"DDS").unwrap();
        crate::activation::create_junction(&source.join("skins").join("af_corse_51"), &store).unwrap();

        let dest = base.join("dest");
        deploy_tree(&source, &dest, "ferrari_488", HostKind::Car).unwrap();

        let deployed = dest.join("skins").join("af_corse_51");
        assert!(deployed.join("preview.jpg").is_file(), "livrée projetée déployée");
        assert!(
            deployed.join("nested").join("body.dds").is_file(),
            "y compris ses sous-dossiers"
        );
        assert!(
            !crate::activation::is_junction(&deployed),
            "matérialisée en vrai dossier : content/ ne porte aucun point d'analyse (§2)"
        );
    }

    #[test]
    fn remove_deployment_refuses_without_marker() {
        let base = temp();
        let real = base.join("real");
        std::fs::create_dir_all(&real).unwrap();
        std::fs::write(real.join("kunos.txt"), "kunos").unwrap();

        assert!(remove_deployment(&real).is_err(), "refus : pas notre marqueur");
        assert!(real.exists(), "dossier étranger jamais supprimé");
    }

    #[test]
    fn remove_deployment_removes_dir_but_spares_library_original() {
        let base = temp();
        let source = base.join("source");
        std::fs::create_dir_all(&source).unwrap();
        std::fs::write(source.join("f.txt"), "data").unwrap();
        let dest = base.join("dest");
        deploy_tree(&source, &dest, "car1", HostKind::Car).unwrap();

        remove_deployment(&dest).unwrap();

        assert!(!dest.exists(), "déploiement retiré");
        assert!(source.join("f.txt").is_file(), "original bibliothèque intact");
        assert_eq!(std::fs::read_to_string(source.join("f.txt")).unwrap(), "data");
    }

    /// Rule (golden rule 2): removing a deployment takes the whole tree,
    /// subfolders included, and nothing of the library.
    #[test]
    fn remove_deployment_takes_nested_folders_and_spares_the_library() {
        let base = temp();
        let source = base.join("source");
        std::fs::create_dir_all(source.join("extension")).unwrap();
        std::fs::create_dir_all(source.join("skins").join("red")).unwrap();
        std::fs::write(source.join("extension").join("ext_config.ini"), "cfg").unwrap();
        std::fs::write(source.join("skins").join("red").join("preview.jpg"), "img").unwrap();
        std::fs::write(source.join("car.kn5"), "kn5").unwrap();
        let dest = base.join("dest");
        deploy_tree(&source, &dest, "car1", HostKind::Car).unwrap();

        remove_deployment(&dest).unwrap();

        assert!(!dest.exists(), "the deployed tree is gone, subfolders included");
        assert!(
            source.join("extension").join("ext_config.ini").is_file()
                && source.join("skins").join("red").join("preview.jpg").is_file(),
            "the library keeps every file"
        );
    }

    /// Rule (golden rule 2): a removal that cannot finish keeps its marker, so
    /// the folder stays recognised as ours and a later removal can complete
    /// it. Real case: `bg_mercedes_amg_gt_black_series` was left with only
    /// `extension/ext_config.ini` and no marker — the guard refused it for
    /// good, and the startup scan took it for a car.
    #[test]
    fn an_interrupted_removal_keeps_the_marker_and_can_be_resumed() {
        use std::os::windows::fs::OpenOptionsExt;

        let base = temp();
        let source = base.join("source");
        std::fs::create_dir_all(source.join("extension")).unwrap();
        std::fs::write(source.join("extension").join("ext_config.ini"), "cfg").unwrap();
        std::fs::write(source.join("car.kn5"), "kn5").unwrap();
        let dest = base.join("dest");
        deploy_tree(&source, &dest, "car1", HostKind::Car).unwrap();

        // Held open without sharing deletion, as a running program can.
        let locked = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(dest.join("extension").join("ext_config.ini"))
            .unwrap();
        assert!(
            remove_deployment(&dest).is_err(),
            "a file that cannot go fails the removal"
        );
        assert!(is_deployed(&dest), "the marker stays while anything of ours is left");

        drop(locked);
        remove_deployment(&dest).expect("the removal can be resumed");
        assert!(!dest.exists(), "and then it completes");
        assert!(
            source.join("extension").join("ext_config.ini").is_file(),
            "the library file was never at stake"
        );
    }

    #[test]
    fn compose_tree_last_layer_wins_without_intermediate_dir() {
        let base = temp();
        let src = base.join("base");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("conf.txt"), "base").unwrap();
        std::fs::write(src.join("only_base.txt"), "b").unwrap();

        let la = base.join("layer_a");
        std::fs::create_dir_all(&la).unwrap();
        std::fs::write(la.join("conf.txt"), "A").unwrap();

        let lb = base.join("layer_b");
        std::fs::create_dir_all(&lb).unwrap();
        std::fs::write(lb.join("conf.txt"), "B").unwrap();
        std::fs::write(lb.join("only_b.txt"), "new").unwrap();

        let dest = base.join("dest");
        compose_tree(&src, &[la.clone(), lb.clone()], &dest, "spa", HostKind::Track).unwrap();

        assert_eq!(
            std::fs::read_to_string(dest.join("conf.txt")).unwrap(),
            "B",
            "dernière couche gagne"
        );
        assert!(
            dest.join("only_base.txt").is_file(),
            "fichier de base non touché conservé"
        );
        assert!(dest.join("only_b.txt").is_file(), "ajout de couche présent");
        assert!(is_deployed(&dest));
    }

    /// Rule (DOSSIER§4.3): the game folder screen measures a deployed folder
    /// against `planned_files`, so the plan must be exactly what `compose_tree`
    /// lays down - same files, each from the source that wins. A plan that
    /// disagreed would report healthy files as drifted, or miss real drift.
    #[test]
    fn planned_files_is_exactly_what_compose_tree_lays_down() {
        let base = temp();
        let src = base.join("base");
        std::fs::create_dir_all(src.join("data")).unwrap();
        std::fs::write(src.join("conf.txt"), "base").unwrap();
        std::fs::write(src.join("data").join("car.ini"), "base").unwrap();
        // A livery projected into the base by junction: followed by the walk.
        let store = base.join("store").join("red");
        std::fs::create_dir_all(&store).unwrap();
        std::fs::write(store.join("livery.dds"), "DDS").unwrap();
        std::fs::create_dir_all(src.join("skins")).unwrap();
        crate::activation::create_junction(&src.join("skins").join("red"), &store).unwrap();
        let layer = base.join("layer");
        std::fs::create_dir_all(layer.join("data")).unwrap();
        std::fs::write(layer.join("data").join("car.ini"), "layer").unwrap();
        std::fs::write(layer.join("extra.txt"), "new").unwrap();

        let dest = base.join("dest");
        compose_tree(&src, std::slice::from_ref(&layer), &dest, "car", HostKind::Car).unwrap();
        let plan = planned_files(&src, std::slice::from_ref(&layer));

        let laid: std::collections::BTreeSet<PathBuf> = WalkDir::new(&dest)
            .into_iter()
            .flatten()
            .filter(|e| e.file_type().is_file() && e.file_name() != MARKER_FILE)
            .map(|e| e.path().strip_prefix(&dest).unwrap().to_path_buf())
            .collect();
        let planned: std::collections::BTreeSet<PathBuf> = plan.keys().cloned().collect();
        assert_eq!(planned, laid, "the plan lists exactly the files laid down");
        for (rel, from) in &plan {
            assert_eq!(
                std::fs::read(dest.join(rel)).unwrap(),
                std::fs::read(from).unwrap(),
                "{} comes from the source the plan names",
                rel.display()
            );
        }
        assert_eq!(
            plan[Path::new("data").join("car.ini").as_path()],
            layer.join("data").join("car.ini"),
            "the last layer wins"
        );
        assert_eq!(
            read_marker(&dest),
            Some(("car".to_string(), "Car".to_string())),
            "the marker names the deployed mod"
        );
    }

    #[test]
    fn link_or_copy_falls_back_to_copy_when_hardlink_fails() {
        // Force l'échec du hardlink (destination déjà existante — même code
        // d'erreur système que le cas disques différents empruntent le même
        // repli, non simulable sans deux volumes réels) puis vérifie le repli
        // en copie physique.
        let base = temp();
        std::fs::create_dir_all(&base).unwrap();
        let src = base.join("src.txt");
        std::fs::write(&src, "source").unwrap();
        let dst = base.join("dst.txt");
        std::fs::write(&dst, "already here").unwrap();

        link_or_copy(&src, &dst).unwrap();
        assert_eq!(
            std::fs::read_to_string(&dst).unwrap(),
            "source",
            "repli copie a bien écrasé/copié le contenu"
        );
    }
}
