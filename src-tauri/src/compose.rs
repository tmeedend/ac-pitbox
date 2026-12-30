//! Moteur de composition base + couches (§4.4). Quand une base (mod géré OU
//! contenu de base Kunos) a ≥1 couche active, ce que le jeu voit dans
//! `content/<type>s/<id>` est un **résultat composé** : la base et les
//! couches actives superposées dans l'ordre de priorité, **directement dans
//! `content/<type>s/<id>` par hardlinks** (§4.3, `deploy::compose_tree`) —
//! pas de dossier de composition intermédiaire, `content/<id>` EST le
//! résultat composé. Désactiver/réordonner/retirer une couche **recompose**
//! depuis les entités intactes — jamais de « défaisage » chirurgical, donc
//! aucun état corrompu possible.
//!
//! Les entités restent intactes : la base d'un mod géré est sa version en
//! bibliothèque ; la base Kunos (qui vit dans `content/`) est **sauvegardée**
//! en bibliothèque (`stock_base/`) avant toute projection, et restaurée à
//! l'identique quand la dernière couche est retirée.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::activation::{self, is_junction};
use crate::archive;
use crate::config::AppConfig;
use crate::deploy;
use crate::layers::HostKind;
use crate::modscan::ModKind;
use crate::overlay::{self, LayerRow};

/// Dossier de sauvegarde du contenu de base Kunos original (§4.4), avant toute
/// projection de couche. Aussi utilisé par `stock.rs` : un contenu de base
/// actuellement composé doit être (ré)indexé depuis cette sauvegarde intacte,
/// jamais depuis le composé (qui contient la/les couche(s)).
pub(crate) fn stock_base_dir(library: &Path, kind: ModKind, id: &str) -> PathBuf {
    library.join("stock_base").join(kind.content_folder()).join(id)
}

/// Retire, quelle que soit sa forme, ce qui occupe déjà `link` — symlink
/// hérité ou déploiement hardlinks marqué. `Ok(())` si rien n'y était.
fn clear_link(link: &Path) -> Result<(), String> {
    if is_junction(link) {
        activation::remove_junction(link)
    } else if deploy::is_deployed(link) {
        deploy::remove_deployment(link)
    } else {
        Ok(())
    }
}

/// Rend le déploiement d'un hôte conforme à l'état courant (base + couches
/// actives). Best-effort : sans dossier AC/bibliothèque configuré, no-op.
///
/// **Un seul point d'entrée pour les trois types d'hôte** (§4.4, §8.4) :
/// l'id est cherché parmi les mods, puis parmi les apps. C'est ce qui fait que
/// les actions de couche — activer, réordonner, supprimer — n'ont pas eu à
/// connaître la différence : elles appellent toutes `recompose(parent_id)`, et
/// une couche d'app y passe exactement comme une couche de circuit.
pub fn recompose(conn: &Connection, cfg: &AppConfig, id: &str) -> Result<(), String> {
    match overlay::get_mod(conn, id).map_err(|e| e.to_string())? {
        Some(m) => {
            // A mod in the showcase is never in the game (ESPACE R5): there
            // is nothing to compose, and a layer switched, reordered or
            // removed meanwhile is simply taken into account when its files
            // come back. Not an error — the layer action itself succeeded,
            // and reporting a failure would contradict what the screen shows.
            if m.showcase {
                return Ok(());
            }
            let result = recompose_mod(conn, cfg, &m, id);
            // A car's tech sheet is read through the same stack (§4.3): a
            // layer switched, reordered or removed, another version made
            // active, and the sheet reads the files again. Best-effort, and
            // cheap when the stack did not change — a plain activation reads
            // nothing (`techsheet::refresh_active`).
            if m.kind == "Car" {
                if let Err(e) = crate::techsheet::refresh_active(conn, cfg, id, false) {
                    log::warn!("tech sheet of {id} not read again: {e}");
                }
            }
            result
        }
        // Les mods d'abord : un id d'app ne collisionne pas avec un id de
        // contenu (espaces de noms disjoints côté AC), mais l'ordre fixe le
        // comportement si cela arrivait un jour.
        None => match overlay::get_app(conn, id).map_err(|e| e.to_string())? {
            Some(app) => recompose_app(conn, cfg, &app),
            None => Err(crate::errors::MOD_NOT_FOUND.into()),
        },
    }
}

/// What [`recompose`] lays down for host `id` when it deploys by hardlinks,
/// **read only**: the base and its active layers, in priority order.
///
/// Same dispatch and same sources as the writing path - a managed mod's active
/// version, the saved Kunos base of a composed stock entry, an app's library
/// folder - so that the game folder screen (DOSSIER§4.3) compares the disk to
/// what the engine would write, not to its own idea of it. `None` for a host
/// that is not composed from the library: stock content without a layer is the
/// game's own folder.
pub(crate) fn planned_sources(conn: &Connection, cfg: &AppConfig, id: &str) -> Option<(PathBuf, Vec<PathBuf>)> {
    let library = cfg.library_path.as_deref();
    if let Some(m) = overlay::get_mod(conn, id).ok().flatten() {
        let kind = ModKind::from_column(&m.kind);
        let layers = overlay::active_layers(conn, id, kind.into()).ok()?;
        let base = if m.is_stock {
            if layers.is_empty() {
                return None;
            }
            stock_base_dir(library?, kind, id)
        } else {
            managed_base(conn, cfg, &m).ok()?
        };
        return Some((base, layer_dirs(library, &layers)));
    }
    let app = overlay::get_app(conn, id).ok().flatten()?;
    let base = crate::libpath::resolve(library, &app.library_path)?;
    let layers = overlay::active_layers(conn, id, HostKind::App).ok()?;
    Some((base, layer_dirs(library, &layers)))
}

fn recompose_mod(conn: &Connection, cfg: &AppConfig, m: &overlay::ModRow, mod_id: &str) -> Result<(), String> {
    let kind = ModKind::from_column(&m.kind);
    let (Some(library), Some(link)) = (cfg.library_path.as_ref(), activation::content_link(cfg, kind, mod_id)) else {
        return Ok(()); // rien à projeter tant que les chemins ne sont pas configurés
    };
    // Nettoyage best-effort d'un ancien dossier de composition intermédiaire
    // (`<lib>/composed/<type>s/<id>`) : reliquat de l'ancien mécanisme par
    // junction, plus jamais écrit ni lu depuis la bascule hardlinks (§4.3) —
    // `content/<id>` EST directement le composé. Peut traîner sur une
    // bibliothèque utilisée avant cette bascule ; sans ce nettoyage,
    // `library::entity_dir` d'une vieille version continuerait par erreur à
    // le préférer au contenu réellement déployé (bug réel).
    let _ = std::fs::remove_dir_all(library.join("composed").join(kind.content_folder()).join(mod_id));

    let layers = overlay::active_layers(conn, mod_id, kind.into()).map_err(|e| e.to_string())?;

    let result = if m.is_stock {
        recompose_stock(&link, library, kind, mod_id, &layers, m.is_unmanaged)
    } else {
        recompose_managed(conn, cfg, m, kind, mod_id, &link, &layers)
    };
    result?;

    // Les champs mis en cache en overlay (layouts, skins, CSP, tags fichier…)
    // ne reflètent que l'état au dernier import/indexage — une couche
    // ajoutée/retirée change ce que contient réellement `link` sans jamais les
    // rafraîchir autrement. Sans ça, un layout apporté par une couche continue
    // d'apparaître dans l'app après désactivation de la couche, alors qu'il a
    // bien disparu du disque (§4.4).
    crate::maintenance::reindex_mod(conn, cfg, mod_id, false)
}

/// Contenu de base Kunos : la base vit dans `content/` (ou déjà sauvegardée en
/// `stock_base/`). Toujours « présent », donc toujours projeté quand il y a des
/// couches ; restaurée à l'original quand il n'y en a plus.
///
/// `unmanaged` (§8.2) verrouille la **première** sauvegarde : un mod
/// installé hors Pit Box ne voit jamais son vrai dossier copié puis effacé au
/// profit d'un composé. `layers::store_layer` refuse déjà de lui poser une
/// couche, donc le seul cas qui arrive encore ici est une couche posée
/// **avant** cette distinction, quand tout ce qui traînait dans `content/`
/// passait pour du Kunos : la sauvegarde existe alors déjà, et recomposer
/// n'ajoute aucun risque — c'est la refuser qui casserait le retrait de la
/// couche.
fn recompose_stock(
    link: &Path,
    library: &Path,
    kind: ModKind,
    id: &str,
    layers: &[LayerRow],
    unmanaged: bool,
) -> Result<(), String> {
    let stock_base = stock_base_dir(library, kind, id);
    if unmanaged && !layers.is_empty() && !stock_base.is_dir() {
        return Err(crate::errors::UNMANAGED_NO_LAYER.into());
    }

    if layers.is_empty() {
        // Plus de couche : restaurer le vrai dossier Kunos d'origine.
        if stock_base.is_dir() {
            clear_link(link)?;
            archive::move_dir(&stock_base, link).map_err(|e| format!("restauration du contenu de base : {e}"))?;
        }
        return Ok(());
    }

    // Sauvegarde de la base Kunos (une seule fois), AVANT toute suppression.
    if !stock_base.is_dir() {
        if is_junction(link) || deploy::is_deployed(link) {
            // Anormal : déjà projeté alors qu'aucune sauvegarde n'existe. On ne
            // peut pas déduire la base → on s'abstient plutôt que de risquer.
            return Err(crate::errors::INCONSISTENT_STOCK.into());
        }
        archive::copy_dir(link, &stock_base).map_err(|e| format!("sauvegarde du contenu de base : {e}"))?;
        // Vérification : la sauvegarde doit être non vide avant de toucher content/.
        let ok = std::fs::read_dir(&stock_base)
            .map(|mut d| d.next().is_some())
            .unwrap_or(false);
        if !ok {
            let _ = std::fs::remove_dir_all(&stock_base);
            return Err(crate::errors::EMPTY_STOCK_BACKUP.into());
        }
    }

    // Remplacer ce qui occupe `link` (junction / hardlinks précédents / vrai
    // dossier Kunos déjà sauvegardé — seule exception au garde-fou, strictement
    // après sauvegarde) puis reconstruire directement le composé dans `link`.
    if is_junction(link) || deploy::is_deployed(link) {
        clear_link(link)?;
    } else if link.exists() {
        std::fs::remove_dir_all(link).map_err(|e| format!("retrait du dossier de base : {e}"))?;
    }
    deploy::compose_tree(&stock_base, &layer_dirs(Some(library), layers), link, id, kind.into())
}

/// Library folders of `layers`, in the order given (the last one wins). A layer
/// whose stored path cannot be resolved is left out, as it always was.
fn layer_dirs(library: Option<&Path>, layers: &[LayerRow]) -> Vec<PathBuf> {
    layers
        .iter()
        .filter_map(|l| crate::libpath::resolve(library, &l.library_path))
        .collect()
}

/// Library folder of a managed mod's active version: the base it is deployed
/// from.
fn managed_base(conn: &Connection, cfg: &AppConfig, m: &overlay::ModRow) -> Result<PathBuf, String> {
    let vid = m.active_version_id.clone().ok_or(crate::errors::NO_ACTIVE_VERSION)?;
    let stored = overlay::get_version_path(conn, &vid)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::VERSION_NOT_FOUND)?;
    crate::libpath::resolve(cfg.library_path.as_deref(), &stored).ok_or(crate::errors::LIBRARY_NOT_CONFIGURED.into())
}

/// Mod géré : la base est sa version active en bibliothèque (intacte). On ne
/// projette que si le mod est actif — sinon on laisse `content/` tel quel,
/// l'état des couches est mémorisé pour la prochaine activation.
fn recompose_managed(
    conn: &Connection,
    cfg: &AppConfig,
    m: &overlay::ModRow,
    kind: ModKind,
    mod_id: &str,
    link: &Path,
    layers: &[LayerRow],
) -> Result<(), String> {
    if !activation::is_mod_active(cfg, kind, mod_id) {
        return Ok(()); // mod inactif : rien à projeter
    }
    let base = managed_base(conn, cfg, m)?;

    // Garde-fou : un mod géré ne doit jamais recouvrir un vrai dossier de content/.
    if link.exists() && !is_junction(link) && !deploy::is_deployed(link) {
        return Err(crate::errors::REAL_FOLDER_IN_CONTENT.into());
    }
    crate::authoracd::bring_back(conn, cfg, mod_id, link)?;
    clear_link(link)?;

    if layers.is_empty() {
        activation::deploy_base(cfg, &base, link, mod_id, kind)
    } else {
        deploy::compose_tree(
            &base,
            &layer_dirs(cfg.library_path.as_deref(), layers),
            link,
            mod_id,
            kind.into(),
        )
    }
}

/// Une app (§8.4) : sa base est son dossier de bibliothèque, sa cible est
/// `apps/<lang>/<id>`.
///
/// **Même règle qu'au §2 pour les mods, et pour la même raison physique** : une
/// junction ne pointe que vers *une* cible, elle ne sait rien fusionner. Une app
/// nue reste donc jonctionnée — c'est plus léger, et c'est ce qui existait — et
/// bascule en composition par hardlinks dès qu'une couche est active.
///
/// Le **langage se lit sur la base**, jamais sur le composé : il décide de la
/// cible (`apps/python/` ou `apps/lua/`), et une couche qui apporterait un
/// `<id>.lua` à une app Python ferait autrement bouger le dossier de
/// destination sous nos pieds, junction déjà posée ailleurs.
fn recompose_app(conn: &Connection, cfg: &AppConfig, app: &overlay::AppRow) -> Result<(), String> {
    // Same rule as a mod in the showcase: an app without its files
    // (ESPACE§5.6) is never in the game, and its layers wait for it.
    if app.is_skeleton() {
        return Ok(());
    }
    let Some(base) = crate::libpath::resolve(cfg.library_path.as_deref(), &app.library_path) else {
        return Ok(()); // bibliothèque non configurée : rien à projeter
    };
    let Some(link) = crate::apps::app_link(cfg, &app.id, crate::apps::app_lang(&base, &app.id)) else {
        return Ok(()); // install AC non configurée
    };
    // App inactive : rien à projeter. L'état des couches est mémorisé et
    // s'appliquera à la prochaine activation — même parti que pour un mod.
    if !crate::apps::is_app_active(cfg, &app.id) {
        return Ok(());
    }
    // Garde-fou (§8.4) : ne jamais recouvrir un vrai dossier d'app que nous
    // n'avons pas posé nous-mêmes.
    if link.exists() && !is_junction(&link) && !deploy::is_deployed(&link) {
        return Err(crate::errors::REAL_APP_FOLDER_EXISTS.into());
    }
    // The tree is rebuilt from the library: what the app wrote in it goes
    // there first (§8.4).
    crate::apps::rescue_written_files(conn, cfg, &app.id);
    clear_link(&link)?;

    let layers = overlay::active_layers(conn, &app.id, HostKind::App).map_err(|e| e.to_string())?;
    if layers.is_empty() {
        if let Some(parent) = link.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        return activation::create_junction(&link, &base);
    }
    deploy::compose_tree(
        &base,
        &layer_dirs(cfg.library_path.as_deref(), &layers),
        &link,
        &app.id,
        HostKind::App,
    )
}

// --- Actions couche (recomposent après coup) --------------------------------

/// A layer of an app is about to change: what the app wrote in its tree in the
/// game is kept first (§8.4, `apps::settle_before_layer_change`). The tree of
/// a car or a track holds nothing the game writes.
fn settle_app_host(conn: &Connection, cfg: &AppConfig, layer: &LayerRow) -> Result<(), String> {
    if HostKind::parse(&layer.parent_kind) == HostKind::App {
        crate::apps::settle_before_layer_change(conn, cfg, &layer.parent_id)?;
    }
    Ok(())
}

/// Active/désactive une couche puis recompose son parent (§4.4).
pub fn set_layer_active(conn: &Connection, cfg: &AppConfig, layer_id: &str, active: bool) -> Result<(), String> {
    let layer = overlay::get_layer(conn, layer_id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::LAYER_NOT_FOUND)?;
    settle_app_host(conn, cfg, &layer)?;
    overlay::set_layer_active(conn, layer_id, active).map_err(|e| e.to_string())?;
    recompose(conn, cfg, &layer.parent_id)
}

/// Réordonne une couche (échange sa priorité avec la voisine) puis recompose.
/// `direction` : "up" = plus prioritaire, "down" = moins prioritaire.
pub fn reorder_layer(conn: &Connection, cfg: &AppConfig, layer_id: &str, direction: &str) -> Result<(), String> {
    let layer = overlay::get_layer(conn, layer_id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::LAYER_NOT_FOUND)?;
    let siblings =
        overlay::list_layers(conn, &layer.parent_id, HostKind::parse(&layer.parent_kind)).map_err(|e| e.to_string())?;
    let pos = siblings
        .iter()
        .position(|l| l.id == layer_id)
        .ok_or(crate::errors::LAYER_NOT_FOUND)?;
    let other = match direction {
        "up" => (pos + 1 < siblings.len()).then(|| &siblings[pos + 1]),
        "down" => (pos > 0).then(|| &siblings[pos - 1]),
        _ => return Err(format!("direction inconnue : {direction}")),
    };
    if let Some(other) = other {
        settle_app_host(conn, cfg, &layer)?;
        overlay::set_layer_priority(conn, &layer.id, other.priority).map_err(|e| e.to_string())?;
        overlay::set_layer_priority(conn, &other.id, layer.priority).map_err(|e| e.to_string())?;
        recompose(conn, cfg, &layer.parent_id)?;
    }
    Ok(())
}

/// Supprime une couche (fichiers bibliothèque + overlay) puis recompose le parent.
pub fn remove_layer(conn: &Connection, cfg: &AppConfig, layer_id: &str) -> Result<(), String> {
    let layer = overlay::get_layer(conn, layer_id).map_err(|e| e.to_string())?;
    if let Some(layer) = &layer {
        settle_app_host(conn, cfg, layer)?;
        if let Some(dir) = crate::libpath::resolve(cfg.library_path.as_deref(), &layer.library_path) {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
    overlay::delete_layer(conn, layer_id).map_err(|e| e.to_string())?;
    if let Some(layer) = layer {
        // A layer that came from an answered proposed folder: removing it is
        // the new answer, so the next version of the mod does not bring it
        // back (§4.6ter).
        crate::pending::layer_removed(conn, &layer);
        recompose(conn, cfg, &layer.parent_id)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn write(path: &Path, content: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap()
    }

    fn add_layer(conn: &Connection, parent: &str, kind: ModKind, dir: &Path) -> String {
        let id = Uuid::new_v4().to_string();
        let prio = overlay::next_layer_priority(conn, parent, HostKind::Track).unwrap();
        overlay::insert_layer(
            conn,
            &id,
            parent,
            &format!("{kind:?}"),
            "ext",
            &dir.to_string_lossy(),
            None,
            0,
            0,
            prio,
            "now",
        )
        .unwrap();
        id
    }

    #[test]
    fn compose_over_managed_mod() {
        let base = crate::testutil::temp_dir("cmp-mng");
        let ac = base.join("ac");
        let library = base.join("library");
        std::fs::create_dir_all(ac.join("content").join("tracks")).unwrap();
        let basever = library.join("tracks").join("spa").join("v1");
        write(&basever.join("base.txt"), "base");
        write(&basever.join("ui").join("ui_track.json"), "{}");

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        overlay::upsert_mod(&conn, "spa", "Track", Some("B"), Some("Spa"), "h", None, "now").unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "spa",
            Some("1.0"),
            None,
            "now",
            &basever.to_string_lossy(),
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
            library_path: Some(library.clone()),
            ..Default::default()
        };

        activation::activate(&conn, &cfg, "spa", None).unwrap();
        let link = ac.join("content").join("tracks").join("spa");
        assert!(deploy::is_deployed(&link), "mod actif = déploiement hardlinks");
        assert!(!is_junction(&link), "plus de reparse point");
        assert!(link.join("base.txt").is_file());

        // Couche qui ajoute un fichier.
        let layerdir = library.join("layers").join("spa").join("ext");
        write(&layerdir.join("new.txt"), "layer");
        let lid = add_layer(&conn, "spa", ModKind::Track, &layerdir);
        recompose(&conn, &cfg, "spa").unwrap();

        assert!(deploy::is_deployed(&link));
        assert!(link.join("base.txt").is_file(), "base présente dans le composé");
        assert!(
            link.join("new.txt").is_file(),
            "couche appliquée dans le composé — directement dans content/, sans dossier intermédiaire"
        );

        // Désactiver la couche → retour à la base seule.
        set_layer_active(&conn, &cfg, &lid, false).unwrap();
        assert!(link.join("base.txt").is_file());
        assert!(!link.join("new.txt").exists(), "couche retirée du contenu projeté");
    }

    /// §2 : même en mode `deploy_mode = "symlink"`, un mod à couche(s)
    /// active(s) reste en hardlinks — une junction ne peut pointer que vers
    /// UNE cible, elle ne peut pas fusionner base + couche. Le mode ne
    /// s'applique qu'à une base sans couche (voir `activation::deploy_base`).
    #[test]
    fn layered_mod_stays_on_hardlinks_even_in_symlink_mode() {
        if !cfg!(windows) {
            return;
        }
        let base = crate::testutil::temp_dir("cmp-sym-layer");
        let ac = base.join("ac");
        let library = base.join("library");
        std::fs::create_dir_all(ac.join("content").join("tracks")).unwrap();
        let basever = library.join("tracks").join("spa").join("v1");
        write(&basever.join("base.txt"), "base");
        write(&basever.join("ui").join("ui_track.json"), "{}");

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        overlay::upsert_mod(&conn, "spa", "Track", Some("B"), Some("Spa"), "h", None, "now").unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "spa",
            Some("1.0"),
            None,
            "now",
            &basever.to_string_lossy(),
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
        let mut cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };
        cfg.prefs.deploy_mode = "symlink".into();

        // Exige le mode développeur (ou une élévation, déconseillée) — sinon
        // `mklink /D` échoue en environnement standard, rien à prouver de plus.
        if activation::activate(&conn, &cfg, "spa", None).is_err() {
            return;
        }
        let link = ac.join("content").join("tracks").join("spa");
        assert!(is_junction(&link), "base sans couche : junction en mode symlink");
        assert!(!deploy::is_deployed(&link));

        // Couche active : bascule sur hardlinks, la junction ne peut pas fusionner.
        let layerdir = library.join("layers").join("spa").join("ext");
        write(&layerdir.join("new.txt"), "layer");
        let lid = add_layer(&conn, "spa", ModKind::Track, &layerdir);
        recompose(&conn, &cfg, "spa").unwrap();

        assert!(!is_junction(&link), "couche active : plus une junction");
        assert!(deploy::is_deployed(&link), "couche active : composé par hardlinks");
        assert!(link.join("base.txt").is_file());
        assert!(link.join("new.txt").is_file());

        // Couche désactivée : retour à une junction (base seule, mode respecté).
        set_layer_active(&conn, &cfg, &lid, false).unwrap();
        assert!(is_junction(&link), "sans couche active : redevient une junction");
        assert!(!deploy::is_deployed(&link));
        assert!(link.join("base.txt").is_file());
    }

    #[test]
    fn recompose_refreshes_cached_layouts_after_layer_deactivated() {
        // Bug réel : une couche qui ajoute un layout complet (ex. « Spa 2022 »)
        // sur un circuit de base doit voir ce layout disparaître du champ
        // `layouts` mis en cache dès la désactivation de la couche — sans
        // réindexation manuelle. Avant le fix, `recompose` ne rafraîchissait
        // jamais les champs mis en cache en overlay (§4.4).
        let base = crate::testutil::temp_dir("cmp-layouts");
        let ac = base.join("ac");
        let library = base.join("library");
        let link = ac.join("content").join("tracks").join("spa");
        write(&link.join("ui").join("ui_track.json"), "{}");

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        overlay::upsert_stock_mod(&conn, "spa", "Track", Some("Kunos"), Some("Spa"), "now", false).unwrap();
        // Version synthétique telle que produite par un vrai « Indexer le
        // contenu de base » : mono-layout au départ (layout = chaîne vide).
        overlay::insert_version(
            &conn,
            "v1",
            "spa",
            None,
            Some("Kunos"),
            "now",
            &link.to_string_lossy(),
            None,
            "",
            &[],
            &[],
            &[String::new()],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "spa", "v1").unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };

        // Couche qui ajoute un layout complet « 2022 » (ui/2022/ui_track.json).
        let layerdir = library.join("layers").join("spa").join("ext");
        write(&layerdir.join("ui").join("2022").join("ui_track.json"), "{}");
        let lid = add_layer(&conn, "spa", ModKind::Track, &layerdir);
        recompose(&conn, &cfg, "spa").unwrap();

        let versions = overlay::get_versions(&conn, "spa").unwrap();
        assert_eq!(
            versions.len(),
            1,
            "reindex_mod met à jour la version existante, n'en crée pas une nouvelle"
        );
        assert!(
            versions[0].layouts.iter().any(|l| l == "2022"),
            "layout de la couche pris en compte dans le cache"
        );

        // Désactiver la couche → le layout doit disparaître du cache tout seul.
        set_layer_active(&conn, &cfg, &lid, false).unwrap();
        let versions = overlay::get_versions(&conn, "spa").unwrap();
        assert!(
            !versions[0].layouts.iter().any(|l| l == "2022"),
            "layout de la couche retiré du cache après désactivation, sans réindexation manuelle"
        );
    }

    #[test]
    fn compose_over_stock_backs_up_and_restores() {
        let base = crate::testutil::temp_dir("cmp-stk");
        let ac = base.join("ac");
        let library = base.join("library");
        // Vrai dossier Kunos dans content/.
        let link = ac.join("content").join("tracks").join("spa");
        write(&link.join("kunos.txt"), "kunos");
        write(&link.join("ui").join("ui_track.json"), "{}");

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        overlay::upsert_stock_mod(&conn, "spa", "Track", Some("Kunos"), Some("Spa"), "now", false).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };

        // Couche « 2022 ».
        let layerdir = library.join("layers").join("spa").join("ext");
        write(&layerdir.join("2022.txt"), "2022");
        let lid = add_layer(&conn, "spa", ModKind::Track, &layerdir);
        recompose(&conn, &cfg, "spa").unwrap();

        assert!(
            deploy::is_deployed(&link),
            "stock composé = déploiement hardlinks directement dans content/"
        );
        assert!(
            library
                .join("stock_base")
                .join("tracks")
                .join("spa")
                .join("kunos.txt")
                .is_file(),
            "base Kunos sauvegardée en bibliothèque"
        );
        assert!(link.join("kunos.txt").is_file(), "base présente dans le composé");
        assert!(link.join("2022.txt").is_file(), "couche 2022 appliquée");

        // Désactiver la couche → l'original Kunos est restauré tel quel.
        set_layer_active(&conn, &cfg, &lid, false).unwrap();
        assert!(
            !is_junction(&link) && !deploy::is_deployed(&link),
            "retour à un vrai dossier"
        );
        assert!(link.join("kunos.txt").is_file(), "contenu de base restauré");
        assert!(!link.join("2022.txt").exists(), "couche retirée");
    }

    #[test]
    fn recompose_cleans_up_stale_pre_hardlink_composed_leftover() {
        // Bug réel : `<lib>/composed/<type>s/<id>` (ancien mécanisme par
        // junction) doit disparaître dès qu'une entité est recomposée sous le
        // nouveau mécanisme — sinon `library::entity_dir` d'une bibliothèque
        // migrée continue de préférer ce reliquat périmé au vrai contenu.
        let base = crate::testutil::temp_dir("cmp-stale");
        let ac = base.join("ac");
        let library = base.join("library");
        let link = ac.join("content").join("tracks").join("spa");
        write(&link.join("ui").join("ui_track.json"), "{}");

        // Reliquat de l'ancien mécanisme, présent avant toute recomposition.
        let stale = library.join("composed").join("tracks").join("spa");
        write(&stale.join("ui").join("2022").join("ui_track.json"), "{}");
        assert!(stale.is_dir());

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        overlay::upsert_stock_mod(&conn, "spa", "Track", Some("Kunos"), Some("Spa"), "now", false).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac),
            library_path: Some(library),
            ..Default::default()
        };

        recompose(&conn, &cfg, "spa").unwrap();

        assert!(
            !stale.exists(),
            "le reliquat périmé est nettoyé dès la première recomposition"
        );
    }

    #[test]
    fn priority_order_last_wins() {
        let base = crate::testutil::temp_dir("cmp-prio");
        let ac = base.join("ac");
        let library = base.join("library");
        std::fs::create_dir_all(ac.join("content").join("tracks")).unwrap();
        let basever = library.join("tracks").join("spa").join("v1");
        write(&basever.join("conf.txt"), "base");

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        overlay::upsert_mod(&conn, "spa", "Track", Some("B"), Some("Spa"), "h", None, "now").unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "spa",
            None,
            None,
            "now",
            &basever.to_string_lossy(),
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
            library_path: Some(library.clone()),
            ..Default::default()
        };
        activation::activate(&conn, &cfg, "spa", None).unwrap();
        let link = ac.join("content").join("tracks").join("spa");

        // Deux couches écrasant le même fichier ; B (priorité + haute) gagne.
        let la = library.join("layers").join("spa").join("a");
        let lb = library.join("layers").join("spa").join("b");
        write(&la.join("conf.txt"), "A");
        write(&lb.join("conf.txt"), "B");
        let a_id = add_layer(&conn, "spa", ModKind::Track, &la); // priorité 0
        add_layer(&conn, "spa", ModKind::Track, &lb); // priorité 1 (appliquée en dernier)
        recompose(&conn, &cfg, "spa").unwrap();
        assert_eq!(read(&link.join("conf.txt")), "B", "la couche la plus prioritaire gagne");

        // Remonter A au-dessus de B → A gagne.
        reorder_layer(&conn, &cfg, &a_id, "up").unwrap();
        assert_eq!(read(&link.join("conf.txt")), "A", "après réordonnancement, A gagne");
    }
}
