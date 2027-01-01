//! Indexation de ce qui vit dans `content/` (§8.1). Référence les voitures
//! et circuits **présents comme vrais dossiers** (pas des junctions gérées, pas
//! déjà des mods) avec `is_stock=1` : lecture seule, non désactivable. But :
//! permettre aux sous-éléments (skins, sons) de s'y rattacher, et les afficher
//! avec les mêmes métadonnées que les mods (nom, marque, tags harmonisés, fiche
//! technique, vignette).
//!
//! **Deux populations s'y trouvent** (§8.2) : le contenu de base Kunos,
//! et les mods que l'utilisateur a installés lui-même avant Pit Box — sur une
//! install déjà moddée, ces derniers sont largement majoritaires. La table du
//! contenu officiel les sépare (`kunos_dates::is_official`) et le drapeau
//! `is_unmanaged` le consigne. Tout les confondre était plus qu'un défaut
//! d'étiquette : ça ouvrait sur les mods de l'utilisateur le chemin de couche,
//! qui **sauvegarde puis efface** le vrai dossier de `content/` pour le
//! remplacer par un composé.
//!
//! Chaque entrée reçoit une **version synthétique** pointant vers son dossier
//! `content/` (pour preview/tags/specs) et passe par la **même harmonisation**
//! que l'import. Auteur par défaut « Kunos » pour le contenu de jeu seulement.
//! Ré-indexation idempotente (`clear_stock` puis reconstruction).

use std::path::Path;

use chrono::Local;
use rusqlite::Connection;
use uuid::Uuid;

use crate::config::AppConfig;
use crate::modscan::ModKind;
use crate::rules::Rules;
use crate::{harmonize, inspect, kunos_dates, overlay, uijson};

/// Faut-il (ré)indexer le contenu de base après un enregistrement de config ?
///
/// Extrait de `commands::config::save_config` pour être testable : la règle
/// tient en deux cas, mais les avoir laissés implicites a coûté un bug de
/// premier démarrage (bibliothèque vide jusqu'au lancement suivant, parce que
/// le seul scan existant tournait au `setup` de l'app — avant que l'assistant
/// n'ait écrit le moindre chemin).
///
/// - le dossier du jeu **change** : l'index décrit l'ancienne install ;
/// - rien n'est indexé alors qu'un dossier est désigné : c'est le premier
///   démarrage, ou un scan qui a échoué.
pub fn needs_reindex(previous: Option<&Path>, current: Option<&Path>, indexed: usize) -> bool {
    match current {
        None => false,
        Some(cur) => previous != Some(cur) || indexed == 0,
    }
}

/// (Re)construit l'index du contenu de base. Renvoie le nombre d'entrées indexées.
///
/// `reset_user_edits` : repartir **vraiment** de zéro, en effaçant aussi ce que
/// l'utilisateur a saisi sur ce contenu (nom repris à la main, description,
/// tags manuels, favori, catégorie). C'était le comportement inconditionnel
/// jusqu'ici, et il perdait ces saisies sans le dire — un utilisateur ayant
/// renommé « Mugello » en « Autodromo del Mugello » retrouvait « Mugello »
/// après un simple réindex (bug réel signalé). Réservé désormais à une demande
/// explicite, confirmée à l'écran (§5bis.3).
pub fn index_stock_content(
    conn: &Connection,
    cfg: &AppConfig,
    rules: &Rules,
    reset_user_edits: bool,
) -> Result<usize, String> {
    let ac = cfg.ac_install_path.as_ref().ok_or(crate::errors::AC_NOT_CONFIGURED)?;
    let now = Local::now().to_rfc3339();

    if reset_user_edits {
        // Repart de zéro : corrige aussi les entrées indexées avant une bonne
        // config, au prix des saisies de l'utilisateur.
        overlay::clear_stock(conn).map_err(|e| e.to_string())?;
    } else {
        // Seules les versions synthétiques repartent : elles se refabriquent
        // avec un nouvel UUID à chaque passage et s'accumuleraient sinon. Les
        // lignes `mods`, qui portent l'overlay, survivent telles quelles.
        overlay::clear_stock_versions(conn).map_err(|e| e.to_string())?;
    }

    // Ids réellement trouvés sur disque : ce qui n'y est plus est retiré en fin
    // de parcours (sans le `DELETE` global, rien ne ferait disparaître un
    // contenu désinstallé du jeu).
    let mut present: Vec<String> = Vec::new();
    let mut count = 0;
    for kind in [ModKind::Car, ModKind::Track] {
        let dir = ac.join("content").join(kind.content_folder());
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            let p = e.path();
            if !p.is_dir() {
                continue;
            }
            let id = e.file_name().to_string_lossy().into_owned();

            // Dossier actuellement composé (§4.4 : symlink hérité ou hardlinks,
            // §2) : contenu de base + couche(s) superposées. Lire depuis la
            // sauvegarde intacte (`stock_base/`), jamais depuis le composé —
            // sinon les fichiers/layouts apportés par une couche seraient mis
            // en cache comme s'ils étaient d'origine Kunos, et resteraient
            // affichés même après désactivation de la couche (le composé change
            // sur disque, ce cache non). Sans sauvegarde, c'est un mod géré actif
            // (pas du contenu de base) : jamais touché.
            let composed = crate::activation::is_junction(&p) || crate::deploy::is_deployed(&p);
            let source = if composed {
                match cfg
                    .library_path
                    .as_ref()
                    .map(|lib| crate::compose::stock_base_dir(lib, kind, &id))
                {
                    Some(backup) if backup.is_dir() => backup,
                    _ => continue,
                }
            } else {
                p.clone()
            };
            // Ne jamais toucher un vrai mod (non-stock) installé dans content/.
            if let Ok(Some(m)) = overlay::get_mod(conn, &id) {
                if !m.is_stock {
                    continue;
                }
            }

            let ui = match kind {
                ModKind::Car => uijson::read_car(&source),
                ModKind::Track => uijson::read_track(&source),
            }
            .unwrap_or_default();
            // Un circuit multi-layouts n'a pas de nom à lui : `read_track` rend
            // celui du **premier** layout trouvé (§5bis.3), donc « Highlands
            // Drift » pour un circuit qui s'appelle « Highlands » — et le nom
            // dépendait de l'ordre alphabétique des dossiers. La racine commune
            // des layouts corrige ça, mais elle n'était appliquée qu'à la
            // relecture des mods : l'indexation du contenu de base, elle,
            // rendait toujours le nom du premier layout. Deux chemins qui
            // nomment la même chose doivent la nommer pareil.
            let name = match kind {
                ModKind::Track => uijson::read_track_name(&source),
                ModKind::Car => ui.name.clone(),
            }
            .or_else(|| ui.name.clone())
            .unwrap_or_else(|| id.clone());

            // Contenu de base, ou mod installé hors Pit Box ? (§8.2)
            // Un vrai dossier dans `content/` est l'un ou l'autre, et seule la
            // table du contenu officiel le dit de façon fiable — voir
            // `kunos_dates::is_official`. Sur une install déjà moddée, ce test
            // est ce qui évite de présenter 300 mods de l'utilisateur comme du
            // contenu de jeu, avec tout ce que ça autorisait dessus (couches,
            // sauvegarde/effacement du vrai dossier par `compose`).
            let unmanaged = !kunos_dates::is_official(kind, &id);

            overlay::upsert_stock_mod(
                conn,
                &id,
                &format!("{kind:?}"),
                ui.brand.as_deref(),
                Some(&name),
                &now,
                unmanaged,
            )
            .map_err(|e| e.to_string())?;

            // Year (§6): the `ui_*.json` one when set, else the static table
            // docs/kunos_content_dates.json (imported mods have no such
            // fallback). A track's year is what a season's calendar matches
            // against (CHAMP§14.1bis): an undated Monza lost to Monza 2026.
            let year = ui.year.or_else(|| match kind {
                ModKind::Car => kunos_dates::car_year(&id),
                ModKind::Track => kunos_dates::track_year(&id),
            });
            overlay::update_mod_reindexed_fields(conn, &id, None, year).map_err(|e| e.to_string())?;

            // Version synthétique : `library_path` pointe toujours sur le vrai
            // dossier `content/` (là où AC/CM lisent réellement), même si les
            // champs ci-dessus sont lus depuis la sauvegarde quand composé.
            let vid = Uuid::new_v4().to_string();
            let csp = inspect::csp_features(&source);
            let skins = if matches!(kind, ModKind::Car) {
                inspect::car_skins(&source)
            } else {
                Vec::new()
            };
            let layouts = if matches!(kind, ModKind::Track) {
                inspect::track_layouts(&source)
            } else {
                Vec::new()
            };
            // Auteur : « Kunos » par défaut pour le contenu de jeu seulement.
            // Un mod non géré dont le `ui_*.json` ne dit rien reste sans
            // auteur — inventer « Kunos » était précisément ce qui rendait la
            // méprise invisible sur une install déjà moddée.
            let author = ui.author.clone().or_else(|| (!unmanaged).then(|| "Kunos".to_string()));
            let published_at = kunos_dates::release_date(kind, &id);
            overlay::insert_version(
                conn,
                &vid,
                &id,
                ui.version.as_deref(),
                author.as_deref(),
                &now,
                &p.to_string_lossy(),
                None,
                "",
                &csp,
                &skins,
                &layouts,
                &ui.tags,
                published_at.as_deref(),
            )
            .map_err(|e| e.to_string())?;
            overlay::set_active_version(conn, &id, &vid).map_err(|e| e.to_string())?;

            // The tech sheet (FICHE§6.2), read where the game reads: `source`.
            if matches!(kind, ModKind::Car) {
                crate::techsheet::record(conn, &id, "", &source, true).map_err(|e| e.to_string())?;
            }

            // Harmonisation (tags règle, catégorie, classe, specs dérivées, pays).
            let class = ui.class.clone().unwrap_or_default();
            let h = harmonize::compute(
                rules,
                kind,
                &ui.tags,
                &name,
                &class,
                harmonize::FileValues {
                    car_id: &id,
                    country: ui.country.as_deref(),
                    brand: ui.brand.as_deref(),
                    year,
                    bhp: crate::techsheet::ui::power_bhp(ui.bhp.as_deref()),
                    weight_kg: crate::techsheet::ui::weight_kg(ui.weight.as_deref()),
                    layouts: &ui.layouts,
                },
            );
            harmonize::store(conn, &id, &h, ui.country.as_deref(), rules).map_err(|e| e.to_string())?;

            present.push(id);
            count += 1;
        }
    }
    if !reset_user_edits {
        overlay::delete_stock_absent(conn, &present).map_err(|e| e.to_string())?;
    }
    Ok(count)
}

/// Rejuge le classement contenu de base / mod non géré de tout ce qui est déjà
/// indexé, **sans relire le disque** (§8.2). Renvoie le nombre d'entrées
/// dont le drapeau a changé.
///
/// L'indexation complète ne se relance ni au démarrage (elle ne tourne que si
/// rien n'est indexé) ni à l'ouverture d'un écran : sur une base écrite avant
/// cette distinction, les mods de l'utilisateur seraient donc restés étiquetés
/// « contenu de base » — avec le chemin de couche ouvert dessus — jusqu'à un
/// réindex manuel que personne n'a de raison de lancer. D'où cette passe, assez
/// bon marché (une requête, une comparaison par entrée) pour tourner à chaque
/// démarrage.
///
/// Ne touche **que** `is_unmanaged`. L'auteur « Kunos » inscrit à tort sur la
/// version synthétique d'un mod, lui, ne se corrige qu'au prochain réindex :
/// c'est de l'affichage, pas une protection.
pub fn reclassify_indexed_content(conn: &Connection) -> Result<usize, String> {
    let mut changed = 0;
    for (id, kind_str) in overlay::list_stock_ids(conn).map_err(|e| e.to_string())? {
        let kind = ModKind::from_column(&kind_str);
        let unmanaged = !kunos_dates::is_official(kind, &id);
        if overlay::set_unmanaged(conn, &id, unmanaged).map_err(|e| e.to_string())? > 0 {
            changed += 1;
        }
    }
    Ok(changed)
}

/// Gives the Kunos tracks indexed before the table knew their year
/// (`kunos_dates::track_year`) the year they miss, without reading the disk:
/// like the pass above, a full index would otherwise never run again for them.
/// Cars have had theirs in the table from the start.
pub fn fill_missing_track_years(conn: &Connection) -> rusqlite::Result<usize> {
    let mut changed = 0;
    for (id, kind) in overlay::list_stock_ids(conn)? {
        if let (ModKind::Track, Some(year)) = (ModKind::from_column(&kind), kunos_dates::track_year(&id)) {
            changed += overlay::fill_missing_year(conn, &id, year)?;
        }
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Arbo AC minimale : un circuit de contenu de base avec son `ui_track.json`.
    fn fake_stock_track(ac: &Path, id: &str, name: &str) {
        let dir = ac.join("content").join("tracks").join(id).join("ui");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ui_track.json"), format!("{{\"name\":\"{name}\"}}")).unwrap();
    }

    /// Arbo AC d'un circuit de base à **plusieurs layouts**, chacun avec son
    /// propre `ui_track.json` — la forme réelle de Highlands, Monza, Spa…
    fn fake_stock_multilayout(ac: &Path, id: &str, layouts: &[(&str, &str)]) {
        for (layout, name) in layouts {
            let dir = ac.join("content").join("tracks").join(id).join("ui").join(layout);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("ui_track.json"), format!("{{\"name\":\"{name}\"}}")).unwrap();
        }
    }

    #[test]
    fn stock_multilayout_track_is_named_after_the_common_root_of_its_layouts() {
        // Un circuit multi-layouts n'a pas de nom à lui : chaque layout porte le
        // sien. `read_track` rend celui du **premier trouvé** (§5bis.3), donc
        // « Highlands Drift » pour un circuit qui s'appelle « Highlands » — et
        // ce nom dépendait de l'ordre alphabétique des dossiers.
        //
        // La racine commune corrigeait déjà ça à la relecture des mods, mais
        // pas ici : l'indexation du contenu de base rendait toujours le nom du
        // premier layout. Deux chemins qui nomment la même chose doivent la
        // nommer pareil.
        let base = crate::testutil::temp_dir("stock-layouts");
        let ac = base.join("ac");
        fake_stock_multilayout(
            &ac,
            "ks_highlands",
            &[
                ("drift", "Highlands Drift"),
                ("long", "Highlands Long"),
                ("short", "Highlands Short"),
            ],
        );
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };

        index_stock_content(&conn, &cfg, &Rules::default(), false).unwrap();
        assert_eq!(
            overlay::get_mod(&conn, "ks_highlands")
                .unwrap()
                .unwrap()
                .display_name
                .as_deref(),
            Some("Highlands"),
            "la racine commune des layouts, pas le nom du premier"
        );

        // Layout unique : son nom fait foi, il n'y a rien à recouper.
        fake_stock_track(&ac, "ks_nordschleife", "Nordschleife");
        index_stock_content(&conn, &cfg, &Rules::default(), false).unwrap();
        assert_eq!(
            overlay::get_mod(&conn, "ks_nordschleife")
                .unwrap()
                .unwrap()
                .display_name
                .as_deref(),
            Some("Nordschleife")
        );
    }

    /// §6 — a Kunos track whose `ui_track.json` has no year takes the layout's
    /// year from the static table, so a 2016 season prefers it to a mod's
    /// Monza 2026 (CHAMP§14.1bis); an imaginary place stays undated.
    #[test]
    fn a_stock_track_takes_its_year_from_the_kunos_table() {
        let base = crate::testutil::temp_dir("stock-track-year");
        let ac = base.join("ac");
        fake_stock_track(&ac, "monza", "Monza");
        fake_stock_track(&ac, "ks_highlands", "Highlands");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        index_stock_content(&conn, &cfg, &Rules::default(), false).unwrap();
        let year = |id| overlay::get_mod(&conn, id).unwrap().unwrap().year;
        assert_eq!(year("monza"), Some(2014), "the scanned layout's year");
        assert_eq!(year("ks_highlands"), None, "an imaginary place has no year");
    }

    /// Règle : un réindex ordinaire ne détruit RIEN de ce que l'utilisateur a
    /// saisi sur le contenu de base (§5bis.3). Bug réel signalé : « Mugello »
    /// renommé « Autodromo del Mugello » redevenait « Mugello » au premier
    /// réindex, parce que l'indexation repartait d'un `DELETE` global.
    #[test]
    fn plain_reindex_keeps_user_edits_on_stock_content() {
        let base = crate::testutil::temp_dir("stock-keep");
        let ac = base.join("ac");
        fake_stock_track(&ac, "mugello", "Mugello");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = Rules::default();

        assert_eq!(index_stock_content(&conn, &cfg, &rules, false).unwrap(), 1);
        overlay::set_mod_field(&conn, "mugello", "display_name_user", Some("Autodromo del Mugello")).unwrap();
        overlay::set_manual_tags(&conn, "mugello", &["mon-tag".to_string()]).unwrap();
        overlay::set_favorite(&conn, "mugello", true).unwrap();

        index_stock_content(&conn, &cfg, &rules, false).unwrap();

        let m = overlay::get_mod(&conn, "mugello").unwrap().unwrap();
        assert_eq!(
            m.display_name.as_deref(),
            Some("Autodromo del Mugello"),
            "le renommage tient"
        );
        assert_eq!(m.tags_manual, vec!["mon-tag".to_string()], "les tags manuels tiennent");
        assert!(m.is_favorite, "le favori tient");
        // Les versions synthétiques ne s'accumulent pas d'un passage à l'autre.
        assert_eq!(
            overlay::get_versions(&conn, "mugello").unwrap().len(),
            1,
            "une seule version"
        );
        assert!(m.active_version_id.is_some(), "et elle est bien la version active");
    }

    /// Règle : la réinitialisation explicite, elle, efface bien ces saisies —
    /// c'est toute sa raison d'être, et c'est pourquoi l'écran la fait
    /// confirmer.
    #[test]
    fn reset_reindex_clears_user_edits() {
        let base = crate::testutil::temp_dir("stock-reset");
        let ac = base.join("ac");
        fake_stock_track(&ac, "mugello", "Mugello");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = Rules::default();

        index_stock_content(&conn, &cfg, &rules, false).unwrap();
        overlay::set_mod_field(&conn, "mugello", "display_name_user", Some("Autodromo del Mugello")).unwrap();

        index_stock_content(&conn, &cfg, &rules, true).unwrap();

        let m = overlay::get_mod(&conn, "mugello").unwrap().unwrap();
        assert_eq!(m.display_name.as_deref(), Some("Mugello"), "retour au nom du fichier");
        assert!(m.display_name_user.is_none(), "la saisie est bien effacée");
    }

    /// Règle : ne plus tout supprimer ne doit pas laisser traîner du contenu
    /// désinstallé du jeu — c'est ce que le `DELETE` global faisait
    /// gratuitement, et qu'il faut remplacer explicitement.
    #[test]
    fn plain_reindex_drops_content_removed_from_the_game() {
        let base = crate::testutil::temp_dir("stock-gone");
        let ac = base.join("ac");
        fake_stock_track(&ac, "mugello", "Mugello");
        fake_stock_track(&ac, "spa", "Spa");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = Rules::default();

        assert_eq!(index_stock_content(&conn, &cfg, &rules, false).unwrap(), 2);
        std::fs::remove_dir_all(ac.join("content").join("tracks").join("spa")).unwrap();
        assert_eq!(index_stock_content(&conn, &cfg, &rules, false).unwrap(), 1);

        assert!(
            overlay::get_mod(&conn, "mugello").unwrap().is_some(),
            "toujours installé"
        );
        assert!(
            overlay::get_mod(&conn, "spa").unwrap().is_none(),
            "désinstallé du jeu, retiré de l'index"
        );
    }

    #[test]
    fn reindex_when_the_game_folder_is_set_or_changes() {
        use super::needs_reindex;
        use std::path::Path;
        let a = Path::new("D:/ac");
        let b = Path::new("E:/ac");

        // Premier démarrage : un dossier vient d'être désigné, rien n'est
        // indexé. C'est le cas qui échouait — l'assistant écrivait les chemins
        // et la bibliothèque restait vide jusqu'au lancement suivant.
        assert!(needs_reindex(None, Some(a), 0), "premier démarrage");
        // Changement de dossier de jeu : l'index décrit l'ancienne install.
        assert!(needs_reindex(Some(a), Some(b), 200), "dossier du jeu changé");
        // Scan précédemment échoué : rien en base, on retente.
        assert!(needs_reindex(Some(a), Some(a), 0), "index vide, on retente");

        // Cas courant : on enregistre d'autres réglages, l'index est bon.
        assert!(!needs_reindex(Some(a), Some(a), 200), "aucun changement utile");
        // Pas de dossier de jeu : rien à indexer, et surtout pas d'erreur.
        assert!(!needs_reindex(Some(a), None, 200), "jeu non configuré");
        assert!(!needs_reindex(None, None, 0));
    }

    #[test]
    fn reindex_fills_year_and_release_from_kunos_table() {
        // "abarth500" (voiture) et "imola" (circuit) sont référencés dans
        // docs/kunos_content_dates.json ; dossiers volontairement sans
        // ui_car.json/ui_track.json pour vérifier le repli sur la table.
        let base = crate::testutil::temp_dir("stockdates");
        let ac = base.join("ac");
        std::fs::create_dir_all(ac.join("content").join("cars").join("abarth500")).unwrap();
        std::fs::create_dir_all(ac.join("content").join("tracks").join("imola")).unwrap();

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        index_stock_content(&conn, &cfg, &Rules::default(), false).unwrap();

        let car = overlay::get_mod(&conn, "abarth500").unwrap().unwrap();
        assert_eq!(car.year, Some(2007), "année reprise de la table faute de ui_car.json");
        assert_eq!(car.published_at.as_deref(), Some("2014-12-19"));

        let track = overlay::get_mod(&conn, "imola").unwrap().unwrap();
        assert_eq!(track.year, Some(2014), "the scanned layout's year, from the table");
        assert_eq!(track.published_at.as_deref(), Some("2014-12-19"));
    }

    #[test]
    fn reindex_composed_stock_track_indexes_from_backup_not_layer() {
        // §2/§4.4 : un circuit de base actuellement composé (couche active,
        // déploiement hardlinks marqué) ne doit ni disparaître de l'overlay ni
        // être indexé depuis le composé (qui contient les fichiers de la
        // couche) — toujours depuis la sauvegarde intacte (`stock_base/`).
        let base = crate::testutil::temp_dir("stock-composed");
        let ac = base.join("ac");
        let library = base.join("library");
        let link = ac.join("content").join("tracks").join("spa");
        std::fs::create_dir_all(link.join("ui")).unwrap();
        std::fs::write(link.join("ui").join("ui_track.json"), br#"{"name":"Spa"}"#).unwrap();

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };
        index_stock_content(&conn, &cfg, &Rules::default(), false).unwrap();
        assert!(overlay::get_mod(&conn, "spa").unwrap().is_some());

        // Couche qui ajoute un layout "2022" -> compose "spa" en hardlinks.
        let layerdir = library.join("layers").join("spa").join("ext");
        std::fs::create_dir_all(layerdir.join("ui").join("2022")).unwrap();
        std::fs::write(layerdir.join("ui").join("2022").join("ui_track.json"), "{}").unwrap();
        let lid = uuid::Uuid::new_v4().to_string();
        let prio = overlay::next_layer_priority(&conn, "spa", crate::layers::HostKind::Track).unwrap();
        overlay::insert_layer(
            &conn,
            &lid,
            "spa",
            "Track",
            "ext",
            &layerdir.to_string_lossy(),
            None,
            0,
            0,
            prio,
            "now",
        )
        .unwrap();
        crate::compose::recompose(&conn, &cfg, "spa").unwrap();
        assert!(
            crate::deploy::is_deployed(&link),
            "précondition : spa composé par hardlinks"
        );

        // Ré-indexer le contenu de base PENDANT que la couche est active.
        index_stock_content(&conn, &cfg, &Rules::default(), false).unwrap();

        let m = overlay::get_mod(&conn, "spa").unwrap();
        assert!(
            m.is_some(),
            "le circuit ne doit pas disparaître de l'overlay pendant qu'il est composé"
        );
        assert!(m.unwrap().is_stock);
        let versions = overlay::get_versions(&conn, "spa").unwrap();
        assert_eq!(versions.len(), 1);
        assert!(
            !versions[0].layouts.iter().any(|l| l == "2022"),
            "indexé depuis la sauvegarde intacte, pas depuis le composé — le layout de couche n'est pas mis en cache comme s'il était Kunos"
        );
    }

    /// Rule: a real folder in `content/` is game content only when the official
    /// table knows its id (§8.2). Anything else is a mod the user
    /// installed by hand — and it must not be handed the "Kunos" author that
    /// made the mistake invisible on an already-modded install.
    #[test]
    fn content_folder_unknown_to_the_official_table_is_an_unmanaged_mod() {
        let base = crate::testutil::temp_dir("stock-unmanaged");
        let ac = base.join("ac");
        fake_stock_track(&ac, "mugello", "Mugello");
        fake_stock_track(&ac, "shutoko_revival_project", "Shutoko Revival Project");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };

        index_stock_content(&conn, &cfg, &Rules::default(), false).unwrap();

        let official = overlay::get_mod(&conn, "mugello").unwrap().unwrap();
        assert!(official.is_stock, "Kunos track stays base content");
        assert!(!official.is_unmanaged, "a Kunos track is not an unmanaged mod");
        assert_eq!(
            overlay::get_versions(&conn, "mugello").unwrap()[0].author.as_deref(),
            Some("Kunos"),
            "game content defaults to the Kunos author"
        );

        let mine = overlay::get_mod(&conn, "shutoko_revival_project").unwrap().unwrap();
        assert!(mine.is_stock, "it does live in content/, like base content");
        assert!(mine.is_unmanaged, "but it is a mod, not game content");
        assert_eq!(
            overlay::get_versions(&conn, "shutoko_revival_project").unwrap()[0].author,
            None,
            "no author is better than a made-up Kunos"
        );
    }

    /// Rule: the startup pass reclassifies an existing base without touching
    /// the disk (§8.2) — the full scan never runs again once something
    /// is indexed, so without it a base written before the distinction would
    /// keep the user's mods filed as game content until a manual reindex.
    #[test]
    fn startup_pass_reclassifies_without_reading_the_disk() {
        let base = crate::testutil::temp_dir("stock-reclass-pass");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        // État d'avant : tout indexé comme contenu de base, aucun dossier AC.
        overlay::upsert_stock_mod(&conn, "monza", "Track", None, Some("Monza"), "now", false).unwrap();
        overlay::upsert_stock_mod(&conn, "srp", "Track", None, Some("Shutoko"), "now", false).unwrap();

        assert_eq!(
            reclassify_indexed_content(&conn).unwrap(),
            1,
            "one entry actually moves"
        );
        assert!(!overlay::get_mod(&conn, "monza").unwrap().unwrap().is_unmanaged);
        assert!(overlay::get_mod(&conn, "srp").unwrap().unwrap().is_unmanaged);

        // Idempotent : rien à reclasser au démarrage suivant.
        assert_eq!(reclassify_indexed_content(&conn).unwrap(), 0, "nothing left to move");
    }

    /// Rule: a base indexed before the table knew the tracks' years gets them
    /// at startup (§6); a year already there, and a track the table does not
    /// date, stay as they are.
    #[test]
    fn startup_pass_fills_the_years_kunos_tracks_miss() {
        let base = crate::testutil::temp_dir("stock-track-years");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        for id in ["monza", "imola", "drift"] {
            overlay::upsert_stock_mod(&conn, id, "Track", None, Some(id), "now", false).unwrap();
        }
        overlay::update_mod_reindexed_fields(&conn, "imola", None, Some(1999)).unwrap();
        let year = |id: &str| overlay::get_mod(&conn, id).unwrap().unwrap().year;
        assert_eq!(year("monza"), None, "the base as an older version left it");

        assert_eq!(
            fill_missing_track_years(&conn).unwrap(),
            1,
            "only Monza was missing one"
        );
        assert_eq!(year("monza"), Some(2014), "the table's year");
        assert_eq!(year("imola"), Some(1999), "a year already known is kept");
        assert_eq!(year("drift"), None, "an imaginary place has none");
        assert_eq!(fill_missing_track_years(&conn).unwrap(), 0, "nothing left to fill");
    }

    /// Rule: bases written before this distinction filed every real folder of
    /// `content/` as Kunos content. A plain reindex reclassifies them **in
    /// place** — the flag flips, everything the user typed on the mod stays
    /// (§8.2).
    #[test]
    fn reindex_reclassifies_a_mod_previously_taken_for_base_content() {
        let base = crate::testutil::temp_dir("stock-reclass");
        let ac = base.join("ac");
        fake_stock_track(&ac, "shutoko_revival_project", "Shutoko Revival Project");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };

        // État d'avant : indexé comme contenu de base, avec des saisies dessus.
        overlay::upsert_stock_mod(
            &conn,
            "shutoko_revival_project",
            "Track",
            None,
            Some("Shutoko Revival Project"),
            "now",
            false,
        )
        .unwrap();
        overlay::set_mod_field(&conn, "shutoko_revival_project", "display_name_user", Some("Shuto C1")).unwrap();
        overlay::set_favorite(&conn, "shutoko_revival_project", true).unwrap();

        index_stock_content(&conn, &cfg, &Rules::default(), false).unwrap();

        let m = overlay::get_mod(&conn, "shutoko_revival_project").unwrap().unwrap();
        assert!(m.is_unmanaged, "reclassified as an unmanaged mod");
        assert_eq!(m.display_name.as_deref(), Some("Shuto C1"), "the rename survives");
        assert!(m.is_favorite, "the favourite survives");
    }
}
