//! Dossiers proposés par l'auteur (§4.6ter) : ce qu'une archive livre **à côté**
//! du mod sans que le disque dise quoi en faire.
//!
//! Le balayage des restes (§7.3) sait classer deux choses : ce qui est un
//! chemin de jeu (ajout au jeu, §4.5.3) et ce qui est un document isolé
//! (annexe, §4.5.2). Entre les deux, il restait un fourre-tout où le *chemin*
//! décidait tout seul — et il décidait mal, parce que ce qui s'y trouve n'est
//! presque jamais un chemin :
//!
//! - `2K Skins/`, `No Dust Skins/` (Ferrari F2002) — des livrées de meilleure
//!   qualité qui remplacent celles de la voiture ;
//! - `Optional Textures/` (VRC Pageau) — deux `.dds` à poser dans la voiture ;
//! - `MODS/<variante>/` (LA Canyons) — la convention JSGME, un sous-dossier par
//!   option, dont un patch qui masque le personnel des stands **sur toutes les
//!   pistes** ;
//! - `Wallpapers/`, `Templates/`, `CM Previews Template/` — de la matière qui
//!   n'a rien à faire dans le jeu.
//!
//! Aucune règle ne les sépare depuis le disque, et c'est bien le problème :
//! l'information est dans la notice, en prose, ou dans l'intention de
//! l'utilisateur. Le §4.6 tranche ce cas-là depuis toujours — **information de
//! préférence → demander**. Ce module est la mise en œuvre de cette réponse.
//!
//! **Rangé, jamais posé, jamais perdu.** Un dossier proposé attend dans
//! `<lib>/pending/<id>/`, sa ligne en base survit à un redémarrage, et rien de
//! lui n'entre dans le jeu tant que personne n'a tranché. Ne rien décider reste
//! une réponse valable.
//!
//! **Ce qui est écarté est supprimé.** C'est l'amendement à « l'import ne jette
//! rien » (§4.5.3) : la règle protégeait la *recalculabilité* de la décision,
//! pas les octets. Un dossier que l'utilisateur a explicitement écarté n'a plus
//! de décision à recalculer — il laisse une ligne au journal d'import
//! (`userDiscarded`), donc l'information reste, et la matière part.
//!
//! **An answer is given once.** It is remembered per owner and folder name
//! (`pending_answers`), and the next archive of the same mod delivering the
//! same folder gets it again without a question — even with different
//! content: it is the same folder of the author, in a newer edition. Changing
//! one's mind happens where the answer's result lives (the mod's resources,
//! its layers), and removing that result becomes the new answer.

use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::Serialize;

use crate::config::AppConfig;
use crate::extras::OwnerKind;
use crate::modscan::ModKind;
use crate::overlay::{self, PendingFolderRow};
use crate::resources::{self, ExtractionMode};

/// Formes reconnues. Elles ne décident de rien : elles choisissent la
/// proposition **pré-remplie** et ce qu'on montre à l'utilisateur pour qu'il
/// tranche vite. Le nom est une clé i18n côté front.
pub const SHAPE_JSGME: &str = "jsgme";
pub const SHAPE_GAME_TREE: &str = "gameTree";
pub const SHAPE_SKIN_VARIANT: &str = "skinVariant";
pub const SHAPE_DOCUMENTS: &str = "documents";
pub const SHAPE_UNKNOWN: &str = "unknown";
/// An app the library already holds, delivered again in an edition that is not
/// known to be newer (§8.4): not an author's offer, but parked the same way,
/// because which of the two copies to keep is the user's call.
pub const SHAPE_OLDER_APP: &str = "olderApp";
/// The files of an app the user edited (or the app wrote) and its update ships
/// again (§8.4): the user's stay in place, the update's are parked here until
/// the user picks one of the two.
pub const SHAPE_APP_SETTINGS: &str = "appSettings";

/// Sorts possibles d'un dossier proposé.
pub const ACTION_DISCARD: &str = "discard";
pub const ACTION_RESOURCES: &str = "resources";
pub const ACTION_GAME: &str = "game";
pub const ACTION_LAYER: &str = "layer";
pub const ACTION_OTHER: &str = "other";
/// Only for [`SHAPE_OLDER_APP`]: the parked copy replaces the app's.
pub const ACTION_REPLACE_APP: &str = "replaceApp";
/// Only for [`SHAPE_APP_SETTINGS`]: the user's files stay, the update's go.
pub const ACTION_KEEP_SETTINGS: &str = "keepSettings";
/// Only for [`SHAPE_APP_SETTINGS`]: the update's files replace the user's.
pub const ACTION_TAKE_NEW_SETTINGS: &str = "takeNewSettings";

/// Un dossier proposé, tel que l'écran d'arbitrage le montre. Taille et nombre
/// de fichiers sont **lus en direct sur disque**, comme les ressources et les
/// ajouts au jeu (§4.5.5) : une ligne en base qui mentirait sur le poids ferait
/// prendre une décision sur une information périmée.
#[derive(Debug, Clone, Serialize)]
pub struct PendingFolder {
    pub id: String,
    pub archive: String,
    /// Chemin dans l'archive — c'est ce qui identifie le dossier pour
    /// l'utilisateur, bien mieux que l'id interne.
    pub rel_path: String,
    pub owner_id: Option<String>,
    /// "cars" | "tracks" | "apps".
    pub owner_kind: Option<String>,
    pub shape: String,
    /// Titre donné par l'auteur (première ligne d'un `description.jsgme`).
    pub title: Option<String>,
    /// Le reste de ce que l'auteur a écrit.
    pub description: Option<String>,
    /// Nom du document d'explication trouvé dans le dossier, s'il y en a un.
    pub readme: Option<String>,
    /// Contenu dont les livrées recouvrent celles de ce mod.
    pub skin_target: Option<String>,
    /// Fichiers du **jeu de base** que ce dossier remplacerait s'il était posé
    /// (§4.6bis) : la mesure de son rayon d'action, et le seul chiffre qui dit
    /// « ceci ne concerne pas que ce mod ».
    pub replaced: usize,
    pub file_count: usize,
    pub size_bytes: u64,
    /// Action pré-remplie. Jamais appliquée toute seule.
    pub suggestion: String,
    /// Actions qui ont un sens pour ce dossier-ci. Proposer « poser comme
    /// couche » sans propriétaire, ou « installer dans le jeu » sur un dossier
    /// de fonds d'écran, c'est offrir un bouton qui ne peut que décevoir.
    pub actions: Vec<String>,
    /// The answer given to this folder at a previous import, when it is still
    /// among `actions` and was not applied again by itself — adding to the game
    /// a folder that replaces base-game files is always asked again.
    pub previous: Option<String>,
    /// [`SHAPE_OLDER_APP`] only: the `VERSION` of each copy's `manifest.ini`,
    /// read live like the weight. `None` when that copy does not say.
    pub incoming_version: Option<String>,
    pub installed_version: Option<String>,
    /// [`SHAPE_APP_SETTINGS`] only: the files in question, relative to the
    /// app's folder, read live like the weight.
    pub files: Vec<String>,
}

/// A proposed folder given the answer remembered for it (§4.6ter), as the
/// import report tells it. Mirrored by `ReappliedFolder` in `library.ts`.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Reapplied {
    pub owner_id: String,
    /// The folder's name, as the author wrote it.
    pub name: String,
    pub action: String,
}

/// Ce que la détection a reconnu, avant rangement.
#[derive(Debug, Clone, Default)]
pub struct Detected {
    pub shape: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub readme: Option<String>,
    pub skin_target: Option<String>,
}

// --- Détection --------------------------------------------------------------

/// Documents d'explication qu'un auteur pose à côté de ce qu'il propose. Sert à
/// **montrer** la notice, jamais à classer : c'est le §4.6bis qui le dit — pour
/// les dossiers que rien ne permet d'interpréter, la réponse honnête est de
/// rendre la notice lisible, pas de deviner d'après elle.
fn readme_in(dir: &Path) -> Option<String> {
    let mut best: Option<String> = None;
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        if !p.is_file() {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        let ext = p.extension()?.to_string_lossy().to_ascii_lowercase();
        if !matches!(ext.as_str(), "txt" | "pdf" | "md" | "nfo" | "rtf" | "doc" | "docx") {
            continue;
        }
        // Un seul suffit ; le premier dans l'ordre du disque fait l'affaire.
        if best.is_none() {
            best = Some(name);
        }
    }
    best
}

/// Titre + description d'une variante JSGME. Le fichier est une convention
/// vieille de vingt ans (Generic Mod Enabler) : première ligne le nom, le reste
/// l'explication. C'est **le seul cas** où l'auteur nous donne un libellé
/// exploitable tel quel — inutile de le paraphraser.
fn jsgme_description(dir: &Path) -> Option<(String, Option<String>)> {
    let raw = std::fs::read_to_string(dir.join("description.jsgme")).ok()?;
    let mut lines = raw.lines();
    let title = lines.find(|l| !l.trim().is_empty())?.trim().to_string();
    let rest = lines.collect::<Vec<_>>().join("\n").trim().to_string();
    Some((title, (!rest.is_empty()).then_some(rest)))
}

/// Le dossier porte-t-il un arbre de jeu ? On regarde ses **enfants directs**
/// seulement : plus profond, on retrouverait le `content/` d'un dossier de mod
/// et on prendrait un pack de skins pour une livraison de jeu.
fn holds_game_tree(dir: &Path) -> bool {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| e.path().is_dir() && crate::acpath::leads_into_game(Path::new(&e.file_name())))
}

/// Noms des sous-dossiers de `<dir>/skins`, s'il y en a un.
fn skin_names(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir.join("skins"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_ascii_lowercase())
        .collect()
}

/// Le contenu dont ce dossier recouvre les livrées, s'il y en a un.
///
/// Signal **structurel**, jamais un nom lu : les livrées proposées portent les
/// mêmes noms que celles déjà livrées par le mod. C'est ce qui distingue
/// `2K Skins/skins/a_2002_ferrari_01_michael_t` — un remplacement de qualité
/// pour la F2002 — d'un pack de skins pour une voiture qu'on n'a pas encore.
fn skin_target(conn: &Connection, cfg: &AppConfig, dir: &Path, owners: &[(String, OwnerKind)]) -> Option<String> {
    let offered = skin_names(dir);
    if offered.is_empty() {
        return None;
    }
    owners.iter().find_map(|(id, kind)| {
        if matches!(kind, OwnerKind::App) {
            return None;
        }
        let existing = skin_names(&crate::submods::parent_content_dir(conn, cfg, id)?);
        offered.iter().any(|s| existing.contains(s)).then(|| id.clone())
    })
}

/// Le contenu dont ce pack de skins recouvre les livrées, s'il y en a un —
/// c'est-à-dire : ce « pack » est-il en réalité une **variante** que l'auteur
/// propose ?
///
/// Sert à l'import (§4.6ter) pour ne **pas** consommer un tel dossier comme
/// pack de skins. Un pack, ça s'ajoute à une voiture ; une variante, ça la
/// recouvre — et l'un n'est pas l'autre. Cas réel, la Ferrari F2002 :
/// `2K Skins/skins/<skin>` importé comme pack se rattachait à une voiture
/// nommée « 2K Skins », qui n'existe pas.
///
/// Le test est **volontairement étroit** : il exige que les livrées proposées
/// recouvrent celles d'un contenu de la même source. Sans ce recoupement, un
/// pack dont la voiture cible n'est pas encore installée reste un pack — il
/// dort en bibliothèque et `repair_projections` le branchera quand la voiture
/// arrivera, ce qui est un usage parfaitement légitime qu'on ne casse pas.
pub fn offered_liveries_target(
    conn: &Connection,
    cfg: &AppConfig,
    sub: &crate::modscan::FoundSub,
    owners: &[(String, OwnerKind)],
) -> Option<String> {
    if !matches!(sub.kind, crate::modscan::SubKind::Skin) {
        return None;
    }
    // La forme multi-voitures (`skins/<voiture>/<skin>`) n'a pas de racine
    // commune : rien à interroger, et son `parent_id` vient d'un vrai nom de
    // dossier de voiture. Jamais une variante.
    let root = sub.extra_root.as_ref()?;
    // Une cible qui existe déjà n'a rien d'ambigu : c'est un pack pour elle.
    if overlay::get_mod(conn, &sub.parent_id).ok().flatten().is_some() {
        return None;
    }
    skin_target(conn, cfg, root, owners)
}

/// Tous les fichiers du dossier sont-ils inconnus d'AC ? Les extensions listées
/// sont celles qu'un moteur de jeu ne lit jamais — un dossier qui n'en contient
/// que se range en ressources sans autre question.
///
/// **Les images n'en font pas partie**, à dessein et pour la raison de §4.5.2 :
/// rien ne distingue une capture de présentation d'un asset AC. Un dossier de
/// fonds d'écran retombe donc en `Unknown`, ce qui est honnête — c'est
/// l'utilisateur qui sait que ce sont des fonds d'écran.
fn only_documents(dir: &Path) -> bool {
    let mut seen = false;
    for e in walkdir::WalkDir::new(dir).into_iter().flatten() {
        if !e.file_type().is_file() {
            continue;
        }
        seen = true;
        let ok = e
            .path()
            .extension()
            .map(|x| x.to_string_lossy().to_ascii_lowercase())
            .is_some_and(|x| {
                matches!(
                    x.as_str(),
                    "txt" | "pdf" | "md" | "doc" | "docx" | "rtf" | "nfo" | "html" | "url" | "psd" | "xcf" | "ai"
                )
            });
        if !ok {
            return false;
        }
    }
    seen
}

/// Reconnaît ce qu'est un dossier proposé, pour choisir quoi montrer et quoi
/// pré-remplir. Ne décide jamais du sort du dossier.
pub fn detect(conn: &Connection, cfg: &AppConfig, dir: &Path, owners: &[(String, OwnerKind)]) -> Detected {
    let readme = readme_in(dir);
    if let Some((title, description)) = jsgme_description(dir) {
        return Detected {
            shape: SHAPE_JSGME.into(),
            title: Some(title),
            description,
            readme,
            skin_target: None,
        };
    }
    if let Some(target) = skin_target(conn, cfg, dir, owners) {
        return Detected {
            shape: SHAPE_SKIN_VARIANT.into(),
            skin_target: Some(target),
            readme,
            ..Default::default()
        };
    }
    if holds_game_tree(dir) {
        return Detected {
            shape: SHAPE_GAME_TREE.into(),
            readme,
            ..Default::default()
        };
    }
    if only_documents(dir) {
        return Detected {
            shape: SHAPE_DOCUMENTS.into(),
            readme,
            ..Default::default()
        };
    }
    Detected {
        shape: SHAPE_UNKNOWN.into(),
        readme,
        ..Default::default()
    }
}

// --- Mise en attente --------------------------------------------------------

/// Arbre d'attente d'un dossier proposé.
fn dir_for(library: &Path, id: &str) -> PathBuf {
    library.join("pending").join(id)
}

/// Range un dossier proposé en attente. Renvoie `None` si le rangement échoue —
/// l'appelant retombe alors sur le classement d'avant (ajout au jeu / autre
/// mod), qui ne perd rien non plus.
#[allow(clippy::too_many_arguments)]
pub fn park(
    conn: &Connection,
    library: &Path,
    archive: &str,
    rel: &Path,
    src: &Path,
    owner: Option<(&str, OwnerKind)>,
    detected: Detected,
    copy: bool,
    replaced: usize,
) -> Option<String> {
    let id = format!("{archive}__{}", rel.to_string_lossy());
    let dest = dir_for(library, &sanitize_id(&id));
    // Reimport de la meme archive : la source est fraiche, on repart de zero
    // plutot que de fusionner deux etats dont un peut etre a moitie resolu.
    if dest.exists() {
        if let Err(e) = std::fs::remove_dir_all(&dest) {
            log::warn!("park {}: clear previous: {e}", dest.display());
            return None;
        }
    }
    let placed = if copy {
        crate::archive::copy_dir(src, &dest)
    } else {
        crate::archive::move_dir(src, &dest)
    };
    if let Err(e) = placed {
        log::warn!("park {}: {e}", rel.display());
        return None;
    }
    let row = PendingFolderRow {
        id: sanitize_id(&id),
        archive: archive.to_string(),
        rel_path: rel.to_string_lossy().replace('\\', "/"),
        library_path: crate::libpath::to_relative(Some(library), &dest),
        owner_id: owner.map(|(id, _)| id.to_string()),
        owner_kind: owner.map(|(_, k)| k.category().to_string()),
        shape: detected.shape,
        title: detected.title,
        description: detected.description,
        readme: detected.readme,
        skin_target: detected.skin_target,
        replaced,
        found_at: chrono::Local::now().to_rfc3339(),
    };
    if let Err(e) = overlay::insert_pending_folder(conn, &row) {
        log::warn!("park {}: overlay: {e}", rel.display());
        return None;
    }
    Some(row.id)
}

/// Les séparateurs d'un chemin d'archive ne peuvent pas rester dans un nom de
/// dossier de bibliothèque. Même précaution que `others::other_id`, dont un
/// découpage trop naïf avait déjà coûté des fichiers.
fn sanitize_id(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect()
}

// --- Lecture ----------------------------------------------------------------

/// Poids et nombre de fichiers, lus sur disque.
fn weigh(dir: &Path) -> (usize, u64) {
    walkdir::WalkDir::new(dir)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .fold((0, 0), |(n, b), e| {
            (n + 1, b + e.metadata().map(|m| m.len()).unwrap_or(0))
        })
}

/// Actions qui ont un sens pour ce dossier, la proposition pré-remplie en tête.
///
/// **« Ajouter au jeu » et « Ajouter au dossier du mod » s'excluent**, et c'est
/// l'arbre du dossier qui tranche, pas une préférence :
///
/// - il **porte un arbre de jeu** (`content/`, `extension/`…) → ces chemins
///   sont relatifs à la racine d'AC, ils ne veulent rien dire dans le dossier
///   d'un mod. Composer `content/objects3D/` par-dessus un circuit donnerait
///   `content/tracks/<id>/content/objects3D/`, qui n'est lu par rien ;
/// - il **n'en porte pas** (deux `.dds`, un dossier `skins/`) → ce sont des
///   fichiers destinés au dossier du mod, et il n'y a rien à poser à la racine
///   d'AC. « Ajouter au jeu » les refuserait un par un (§4.5.3).
///
/// Offrir les deux partout, c'était laisser l'utilisateur choisir entre une
/// bonne réponse et une qui ne pouvait pas marcher.
///
/// **Aucune proposition quand le dossier remplace des fichiers du jeu de base.**
/// C'est la règle du §4.6bis, à la lettre : là, aucun des deux défauts n'est
/// sûr — installer change le jeu pour toutes les sessions, ne pas installer
/// peut priver d'un correctif que l'auteur juge nécessaire. Pré-cocher une
/// réponse donnerait l'illusion que l'app sait ; elle ne sait pas. Les boutons
/// sont alors à égalité, et c'est le décompte des fichiers remplacés qui parle.
///
/// **Limite connue** : un arbre de jeu qui vise le dossier du mod lui-même
/// (`content/cars/<id>/…` livré dans un dossier optionnel) reçoit « Ajouter au
/// jeu », alors que la couche serait plus juste — les fichiers poses la
/// atterriraient dans un arbre que la composition regenere. Aucun cas reel
/// rencontre a ce jour ; le jour ou il s'en presente un, le prefixe se retire
/// et l'action bascule.
fn actions_for(row: &PendingFolderRow, has_game_tree: bool) -> (String, Vec<String>) {
    let owned = row.owner_id.is_some();
    // « Ajouter au dossier du mod » compose par-dessus la version d'un mod de
    // contenu (§4.4) : il faut donc un mod, pas une app ni un pack.
    //
    // Et il faut surtout **savoir où** les fichiers vont dans le mod. On ne le
    // sait que pour une variante de livrées, où la structure `skins/<nom>` et
    // le recoupement des noms le prouvent. Partout ailleurs — deux `.dds` à
    // nu, un dossier quelconque — la destination n'est écrite nulle part
    // ailleurs que dans la notice de l'auteur : vérifié sur les `Optional
    // Textures` de VRC, rien dans l'arborescence ne la donne. Proposer de
    // composer à l'aveugle, c'est offrir un bouton qui a une chance sur trois
    // de poser les fichiers au mauvais endroit, en silence. La notice, elle,
    // est affichée au moment du choix : l'utilisateur peut le faire lui-même,
    // en connaissance de cause.
    let layerable =
        owned && matches!(row.owner_kind.as_deref(), Some("cars") | Some("tracks")) && row.shape == SHAPE_SKIN_VARIANT;

    let mut actions: Vec<String> = Vec::new();
    if has_game_tree {
        actions.push(ACTION_GAME.into());
    } else if layerable {
        actions.push(ACTION_LAYER.into());
    }
    if owned {
        actions.push(ACTION_RESOURCES.into());
    } else {
        actions.push(ACTION_OTHER.into());
    }
    actions.push(ACTION_DISCARD.into());

    let suggestion = if row.replaced > 0 {
        // Le jeu de base est en cause : l'app ne tranche pas.
        ""
    } else if has_game_tree {
        ACTION_GAME
    } else if layerable {
        ACTION_LAYER
    } else if owned && row.shape == SHAPE_DOCUMENTS {
        ACTION_RESOURCES
    } else {
        ""
    };
    // Une proposition qu'on n'offre pas serait un mensonge d'interface.
    let suggestion = if actions.iter().any(|a| a == suggestion) {
        suggestion.to_string()
    } else {
        String::new()
    };
    if !suggestion.is_empty() {
        actions.sort_by_key(|a| *a != suggestion);
    }
    (suggestion, actions)
}

fn to_card(conn: &Connection, cfg: &AppConfig, row: PendingFolderRow) -> PendingFolder {
    let dir = crate::libpath::resolve(cfg.library_path.as_deref(), &row.library_path);
    let is_settings = row.shape == SHAPE_APP_SETTINGS;
    let (file_count, size_bytes) = dir.as_deref().map(weigh).unwrap_or((0, 0));
    let (suggestion, actions, previous, incoming_version, installed_version) = if row.shape == SHAPE_OLDER_APP {
        let older = crate::apps::OlderCopy::read(conn, cfg, &row, dir.as_deref());
        let (suggestion, actions) = older.actions();
        (suggestion, actions, None, older.incoming, older.installed)
    } else if row.shape == SHAPE_APP_SETTINGS {
        // Keeping is what is already on disk, hence the suggestion; never
        // remembered, the next update compares afresh (§8.4).
        let actions = vec![ACTION_KEEP_SETTINGS.into(), ACTION_TAKE_NEW_SETTINGS.into()];
        (ACTION_KEEP_SETTINGS.into(), actions, None, None, None)
    } else {
        // Lu sur disque comme le poids (§4.5.5), et non depuis la forme
        // mémorisée : c'est l'arbre réel qui décide de ce qu'on peut faire du
        // dossier.
        let (suggestion, actions) = actions_for(&row, dir.as_deref().is_some_and(holds_game_tree));
        // An answer the folder can no longer receive (the new edition lost
        // its game tree) is not an answer to it.
        let previous = remembered(conn, &row).filter(|a| actions.contains(a));
        (suggestion, actions, previous, None, None)
    };
    PendingFolder {
        id: row.id,
        archive: row.archive,
        rel_path: row.rel_path,
        owner_id: row.owner_id,
        owner_kind: row.owner_kind,
        shape: row.shape,
        title: row.title,
        description: row.description,
        readme: row.readme,
        skin_target: row.skin_target,
        replaced: row.replaced,
        file_count,
        size_bytes,
        suggestion,
        actions,
        previous,
        incoming_version,
        installed_version,
        files: if is_settings {
            dir.as_deref().map(listed_files).unwrap_or_default()
        } else {
            Vec::new()
        },
    }
}

/// The files under `dir`, relative and with `/`, sorted.
fn listed_files(dir: &Path) -> Vec<String> {
    let mut files: Vec<String> = walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| {
            e.path()
                .strip_prefix(dir)
                .ok()
                .map(|r| r.to_string_lossy().replace('\\', "/"))
        })
        .collect();
    files.sort();
    files
}

pub fn list(conn: &Connection, cfg: &AppConfig) -> Result<Vec<PendingFolder>, String> {
    Ok(overlay::list_pending_folders(conn)
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|r| to_card(conn, cfg, r))
        .collect())
}

// --- Remembered answers -----------------------------------------------------

/// The answer remembered for this folder, if it has an owner and one was given.
/// Best-effort: an unreadable memory only means the question comes back.
fn remembered(conn: &Connection, row: &PendingFolderRow) -> Option<String> {
    let (owner, kind) = (row.owner_id.as_deref()?, row.owner_kind.as_deref()?);
    overlay::pending_answer(conn, owner, kind, &leaf_name(&row.rel_path))
        .inspect_err(|e| log::warn!("pending_answer {owner}: {e}"))
        .ok()
        .flatten()
}

/// Remembers `action` for this owner's folder of that name. Only folders with
/// an owner: without one, a folder becomes an entry of its own ("other mod"),
/// and there is no mod whose next version would bring it again.
fn remember(conn: &Connection, owner: &str, kind: &str, name: &str, action: &str) {
    if let Err(e) = overlay::remember_pending_answer(conn, owner, kind, name, action) {
        log::warn!("remember_pending_answer {owner}/{name}: {e}");
    }
}

/// Gives the folders parked by an import the answer remembered for them, and
/// says which ones it applied. The others stay pending, and are asked.
///
/// One exception, and it is §4.6bis: a folder that **replaces base-game
/// files** is not added to the game again by itself. The answer changes every
/// session, and a newer edition may replace other files than the ones the user
/// accepted — the question comes back, with the previous answer shown.
pub fn reapply_remembered(conn: &Connection, cfg: &AppConfig, ids: &[String]) -> Vec<Reapplied> {
    let mut out = Vec::new();
    for id in ids {
        let Ok(Some(row)) = overlay::get_pending_folder(conn, id) else {
            continue;
        };
        let card = to_card(conn, cfg, row.clone());
        let Some(action) = card.previous else {
            continue;
        };
        if action == ACTION_GAME && card.replaced > 0 {
            continue;
        }
        match resolve(conn, cfg, id, &action) {
            Ok(()) => out.push(Reapplied {
                owner_id: row.owner_id.unwrap_or_default(),
                name: leaf_name(&row.rel_path),
                action,
            }),
            Err(e) => log::warn!("reapply {} ({action}): {e}", row.rel_path),
        }
    }
    out
}

/// A layer was removed from its mod. When it came from a proposed folder
/// answered "add to the mod's folder", removing it becomes the answer: the
/// next version of the mod does not stack it again. A layer of another origin
/// (an extension archive) has no answer to change, and none is written.
pub fn layer_removed(conn: &Connection, layer: &overlay::LayerRow) {
    let kind = crate::layers::HostKind::parse(&layer.parent_kind).category();
    let answered = overlay::pending_answer(conn, &layer.parent_id, kind, &layer.name)
        .ok()
        .flatten();
    if answered.as_deref() == Some(ACTION_LAYER) {
        remember(conn, &layer.parent_id, kind, &layer.name, ACTION_DISCARD);
    }
}

/// Contenu texte de la notice d'un dossier proposé.
///
/// §4.6bis le dit déjà : pour les dossiers que rien ne permet d'interpréter, la
/// réponse honnête n'est pas de deviner, c'est de rendre la notice **lisible**.
/// Ici elle se lit sans quitter l'écran où la décision se prend — le va-et-vient
/// vers l'explorateur est précisément ce qui fait cliquer au hasard.
///
/// Garde-fou anti-traversée et plafond de taille hérités de la
/// prévisualisation des ressources (§4.5.2) : le nom vient du front, donc il
/// est traité comme tel.
pub fn read_document(conn: &Connection, cfg: &AppConfig, id: &str, name: &str) -> Result<String, String> {
    let row = overlay::get_pending_folder(conn, id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::PENDING_NOT_FOUND)?;
    let dir = crate::libpath::resolve(cfg.library_path.as_deref(), &row.library_path)
        .ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    let bytes = resources::read_resource(&dir, name)?;
    // `from_utf8_lossy` : ces notices sont souvent en Latin-1 ou en UTF-16 avec
    // BOM. Rendre un caractère de remplacement vaut mieux que refuser d'afficher
    // la seule chose qui explique quoi faire.
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

// --- Résolution -------------------------------------------------------------

/// Applique le sort choisi par l'utilisateur. La ligne et le dossier d'attente
/// disparaissent dans tous les cas : soit le contenu a été rangé ailleurs, soit
/// il a été écarté.
pub fn resolve(conn: &Connection, cfg: &AppConfig, id: &str, action: &str) -> Result<(), String> {
    let row = overlay::get_pending_folder(conn, id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::PENDING_NOT_FOUND)?;
    let library = cfg.library_path.as_ref().ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    let dir = crate::libpath::resolve(Some(library), &row.library_path).ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    if !dir.is_dir() {
        // Le dossier a disparu sous nos pieds : la ligne n'a plus d'objet.
        let _ = overlay::delete_pending_folder(conn, id);
        return Err(crate::errors::PENDING_NOT_FOUND.into());
    }

    match action {
        ACTION_DISCARD => discard(conn, &row, &dir)?,
        ACTION_RESOURCES => into_resources(&row, library, &dir)?,
        ACTION_GAME => into_game(conn, cfg, &row, library, &dir)?,
        ACTION_LAYER => into_layer(conn, cfg, &row, library, &dir)?,
        ACTION_OTHER => into_other(conn, cfg, &row, library, &dir)?,
        ACTION_REPLACE_APP if row.shape == SHAPE_OLDER_APP => crate::apps::replace_with_parked(conn, cfg, &row, &dir)?,
        ACTION_KEEP_SETTINGS if row.shape == SHAPE_APP_SETTINGS => discard(conn, &row, &dir)?,
        ACTION_TAKE_NEW_SETTINGS if row.shape == SHAPE_APP_SETTINGS => {
            crate::apps::take_new_settings(conn, cfg, &row, &dir)?
        }
        _ => return Err(crate::errors::PENDING_UNKNOWN_ACTION.into()),
    }

    let _ = std::fs::remove_dir_all(&dir);
    // An older copy of an app, or its edited settings, are never answered
    // for good: the next archive is compared afresh (§8.4).
    if row.shape != SHAPE_OLDER_APP && row.shape != SHAPE_APP_SETTINGS {
        if let (Some(owner), Some(kind)) = (&row.owner_id, &row.owner_kind) {
            remember(conn, owner, kind, &leaf_name(&row.rel_path), action);
        }
    }
    overlay::delete_pending_folder(conn, id).map_err(|e| e.to_string())
}

/// Écarté : supprimé, et **dit**. C'est le seul endroit de l'app où de la
/// matière importée disparaît, d'où la ligne de journal — sans elle, un
/// « il me manque quelque chose » six mois plus tard serait indiagnosticable.
fn discard(conn: &Connection, row: &PendingFolderRow, dir: &Path) -> Result<(), String> {
    std::fs::remove_dir_all(dir).map_err(|e| e.to_string())?;
    overlay::record_decision(
        conn,
        row.owner_id.as_deref(),
        &row.archive,
        "userDiscarded",
        &row.rel_path,
        None,
    );
    Ok(())
}

/// Dossier ressources du propriétaire, ou celui d'une entrée « autre mod »
/// portant l'id du dossier proposé quand il n'a pas de propriétaire.
fn resources_dir_of(row: &PendingFolderRow, library: &Path) -> PathBuf {
    match (&row.owner_id, &row.owner_kind) {
        (Some(id), Some(kind)) => resources::resources_dir_for(library, kind, &[id]),
        _ => resources::resources_dir_for(library, "others", &[&row.id]),
    }
}

fn into_resources(row: &PendingFolderRow, library: &Path, dir: &Path) -> Result<(), String> {
    // Sous son propre nom : deux dossiers proposés du même mod (« 2K Skins » et
    // « No Dust Skins ») ne doivent pas se mélanger une fois rangés.
    let name = leaf_name(&row.rel_path);
    if !is_plain_folder_name(&name) {
        return Err(crate::errors::PENDING_NOT_FOUND.into());
    }
    let dest = resources_dir_of(row, library).join(name);
    // The same folder kept again replaces the previous copy. It used to land
    // beside it under a suffixed name (`Wallpapers-1a2b3c4d`): every reimport
    // of a mod answered "keep" added one more copy of the same wallpapers.
    // Only ever the owner's resources — never anything under `content/`.
    if dest.is_dir() {
        std::fs::remove_dir_all(&dest).map_err(|e| e.to_string())?;
    } else if dest.exists() {
        std::fs::remove_file(&dest).map_err(|e| e.to_string())?;
    }
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    crate::archive::move_dir(dir, &dest).map_err(|e| e.to_string())
}

/// A single, ordinary folder name — the only thing allowed to name what is
/// replaced or removed inside a mod's resources. Neither empty, `.` nor `..`,
/// and no separator: joined to the resources folder, it can only designate a
/// child of it.
fn is_plain_folder_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', ':'])
}

// --- Kept folders, seen from the mod's page --------------------------------

/// A folder in a mod's resources, as its page lists it for removal.
#[derive(Debug, Clone, Serialize)]
pub struct KeptFolder {
    pub name: String,
    pub file_count: usize,
    pub size_bytes: u64,
}

/// Library category of the owner whose page shows these resources: `mod` is a
/// car or a track (read in the overlay), `app` and `pack` are what they say.
pub fn owner_category(conn: &Connection, id: &str, source: &str) -> Option<&'static str> {
    match source {
        "mod" => {
            let kind = overlay::get_mod(conn, id).ok().flatten()?.kind;
            Some(OwnerKind::parse(&kind)?.category())
        }
        "app" => Some(OwnerKind::App.category()),
        "pack" => Some(OwnerKind::Pack.category()),
        _ => None,
    }
}

/// The folders directly in an owner's resources — where a proposed folder
/// answered "keep" lands, under its own name. Read on disk, like the resources
/// themselves (§4.5.2). Links are not listed: nothing here is ever followed.
pub fn kept_folders(library: &Path, category: &str, owner: &str) -> Vec<KeptFolder> {
    let dir = resources::resources_dir_for(library, category, &[owner]);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out: Vec<KeptFolder> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| {
            let (file_count, size_bytes) = weigh(&e.path());
            KeptFolder {
                name: e.file_name().to_string_lossy().into_owned(),
                file_count,
                size_bytes,
            }
        })
        .collect();
    out.sort_by_key(|f| f.name.to_lowercase());
    out
}

/// Removes a folder from an owner's resources, at the user's request, and
/// makes it the answer for that folder: if the next version of the mod offers
/// it again, it is not imported (§4.6ter). This is where one changes one's
/// mind about "keep" — at import, the answer is applied without a question.
///
/// The name comes from the frontend: one plain folder name, a real folder
/// (not a link) directly in the owner's resources, and nothing else.
pub fn remove_kept_folder(
    conn: &Connection,
    library: &Path,
    category: &str,
    owner: &str,
    name: &str,
) -> Result<(), String> {
    if !is_plain_folder_name(name) {
        return Err(crate::errors::PATH_OUTSIDE_RESOURCES.into());
    }
    let dir = resources::resources_dir_for(library, category, &[owner]).join(name);
    let is_folder = std::fs::symlink_metadata(&dir).is_ok_and(|m| m.file_type().is_dir());
    if !is_folder {
        return Err(crate::errors::PATH_OUTSIDE_RESOURCES.into());
    }
    std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    remember(conn, owner, category, name, ACTION_DISCARD);
    Ok(())
}

/// Sort les documents d'information posés **à la racine** du dossier proposé
/// vers les ressources, avant que le reste ne parte en couche ou dans le jeu.
///
/// Même règle qu'à l'import (§4.5.2) et pour la même raison : à la racine de ce
/// que l'auteur a livré à côté du mod, un document est une notice. Ce qui est
/// plus profond ne bouge pas — un `.txt` dans `skins/<livrée>/` fait partie de
/// la livrée. Best-effort : une notice qu'on n'arrive pas à ranger part avec le
/// reste, ce qui est laid mais pas destructeur.
fn lift_ancillaries(res_dir: &Path, dir: &Path, mode: ExtractionMode) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if !p.is_file() || crate::resources::route_beside_root(&p, mode) != resources::Route::Resources {
            continue;
        }
        let rel = Path::new(&e.file_name()).to_path_buf();
        if let Err(err) = crate::extras::store(res_dir, &rel, &p, false) {
            log::warn!("lift_ancillaries {}: {err}", rel.display());
        }
    }
}

/// Dernier segment du chemin d'archive — le nom que l'auteur a donné.
fn leaf_name(rel_path: &str) -> String {
    rel_path
        .rsplit('/')
        .find(|s| !s.is_empty())
        .unwrap_or(rel_path)
        .to_string()
}

/// Installé dans le jeu. C'est **la réponse de l'utilisateur** qui autorise à
/// chercher la racine de jeu à l'intérieur du dossier : sans elle, l'app
/// n'avait que le chemin d'archive pour trancher, et devait donc refuser
/// (§4.5.3). Avec elle, il n'y a plus rien à deviner.
fn into_game(
    conn: &Connection,
    cfg: &AppConfig,
    row: &PendingFolderRow,
    library: &Path,
    dir: &Path,
) -> Result<(), String> {
    let root = crate::acpath::effective_root(dir);
    // Relevé **avant** le rangement, qui déplace les fichiers : ce sont les
    // chemins d'AC que l'utilisateur vient d'autoriser.
    let allowed = ac_paths_under(cfg, &root);
    match (&row.owner_id, &row.owner_kind) {
        (Some(owner), Some(kind)) => {
            let owner_kind = OwnerKind::parse(kind).ok_or(crate::errors::PENDING_UNKNOWN_ACTION)?;
            let sat = crate::extras::dir(library, owner_kind, owner);
            let res_dir = resources_dir_of(row, library);
            for e in std::fs::read_dir(&root).map_err(|e| e.to_string())?.flatten() {
                let rel = Path::new(&e.file_name()).to_path_buf();
                // Ce qui ne mène nulle part dans le jeu n'est pas un ajout au
                // jeu, même quand on vient de dire « ajoute au jeu » : le
                // `description.jsgme` d'une variante JSGME accompagne le
                // dossier sans en faire partie, et il finissait listé sur la
                // fiche comme posé dans `MODS/`. Même règle qu'à l'import.
                let dest = if crate::acpath::leads_into_game(&rel) {
                    &sat
                } else {
                    &res_dir
                };
                crate::extras::store(dest, &rel, &e.path(), false)?;
            }
            authorize(conn, owner, &allowed);
            if owner_kind == OwnerKind::Pack {
                // Un pack n'est pas déployable : ses ajouts suivent ses membres
                // (§4.4). Poser d'office mettrait dans le jeu les fichiers d'un
                // pack dont aucune voiture n'est active.
                crate::extras::sync_pack(conn, cfg, owner);
                Ok(())
            } else {
                crate::extras::deploy(conn, cfg, owner_kind, owner).map(|_| ())
            }
        }
        // Sans propriétaire, « ajouter au jeu » et « garder à part » sont le
        // même geste — à ceci près qu'on part de la racine de jeu et non du
        // dossier d'emballage.
        _ => activate_as_other(conn, cfg, library, &row.id, &root, &allowed),
    }
}

/// Chemins absolus d'AC que cet arbre poserait, dans l'état où il est.
fn ac_paths_under(cfg: &AppConfig, root: &Path) -> Vec<PathBuf> {
    let Some(ac) = cfg.ac_install_path.as_ref() else {
        return Vec::new();
    };
    walkdir::WalkDir::new(root)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.path().strip_prefix(root).ok().map(|r| r.to_path_buf()))
        .filter(|rel| crate::acpath::is_ac_relative(rel))
        .map(|rel| ac.join(rel))
        .collect()
}

/// Mémorise que ces chemins ont été autorisés **explicitement** (§4.6ter).
///
/// Sans ça, l'arbitrage par date (§4.5.4) refuse en silence tout exemplaire qui
/// n'est pas plus récent que ce qu'il remplace — et c'est presque toujours le
/// cas contre un fichier du jeu, dont la date est celle du téléchargement
/// Steam. Cas réel : le patch « Hide Pit Crew » de LA Canyons n'installait que
/// son fichier neuf (`BACKUP_CREW.7z`) et laissait les deux modèles qu'il
/// devait remplacer marqués « en attente », alors que l'utilisateur venait de
/// répondre « ajouter au jeu » devant l'avertissement.
///
/// Best-effort : une autorisation non enregistrée ne fait que ramener au
/// comportement d'avant, elle ne casse rien.
fn authorize(conn: &Connection, mod_id: &str, paths: &[PathBuf]) {
    for p in paths {
        if let Err(e) = overlay::mark_forced_extra(conn, mod_id, &p.to_string_lossy()) {
            log::warn!("mark_forced_extra {mod_id} {}: {e}", p.display());
        }
    }
}

fn into_other(
    conn: &Connection,
    cfg: &AppConfig,
    row: &PendingFolderRow,
    library: &Path,
    dir: &Path,
) -> Result<(), String> {
    activate_as_other(conn, cfg, library, &row.id, dir, &[])
}

/// `allowed` : chemins d'AC que l'utilisateur vient d'autoriser explicitement,
/// à mémoriser **sous l'id que l'entrée porte réellement**. `others::import_other`
/// dérive le sien (`other_id` assainit et retire une extension d'archive), et il
/// ne coïncide pas forcément avec celui du dossier en attente : autoriser sous
/// le mauvais id laisserait `others::place` refuser par date des fichiers qu'on
/// venait d'accepter.
fn activate_as_other(
    conn: &Connection,
    cfg: &AppConfig,
    library: &Path,
    id: &str,
    src: &Path,
    allowed: &[PathBuf],
) -> Result<(), String> {
    let mode = ExtractionMode::parse(&cfg.prefs.resource_extraction_mode);
    let other =
        crate::others::import_other(conn, library, id, src, false, mode).ok_or(crate::errors::PENDING_ALREADY_KNOWN)?;
    authorize(conn, &other.id, allowed);
    crate::others::activate_other(conn, cfg, &other.id).map(|_| ())
}

/// Posé comme **couche** (§4.3) sur le mod : composé par-dessus sa version, sans
/// jamais la toucher. C'est la seule façon non destructive de répondre à ce que
/// l'auteur demande quand il propose des livrées de meilleure qualité ou des
/// textures alternatives — « copiez ceci dans le dossier de la voiture ».
/// Retirer la couche remet la voiture d'origine.
fn into_layer(
    conn: &Connection,
    cfg: &AppConfig,
    row: &PendingFolderRow,
    library: &Path,
    dir: &Path,
) -> Result<(), String> {
    let owner = row.owner_id.as_deref().ok_or(crate::errors::PENDING_UNKNOWN_ACTION)?;
    let kind = match row.owner_kind.as_deref() {
        Some("tracks") => ModKind::Track,
        Some("cars") => ModKind::Car,
        _ => return Err(crate::errors::PENDING_UNKNOWN_ACTION.into()),
    };
    let mode = ExtractionMode::parse(&cfg.prefs.resource_extraction_mode);
    // La notice sort **avant** : `store_layer` range en `Source::ModFolder`,
    // donc il n'extrait rien (règle d'or n°3) — et il a raison, une couche
    // importée est un dossier de mod. Ici ce n'en est pas un : c'est ce que
    // l'auteur a posé à côté, et son `READ ME.txt` finirait composé dans le
    // dossier de la voiture. On le range donc en ressources d'abord.
    lift_ancillaries(&resources_dir_of(row, library), dir, mode);
    // Compté contre la version active : c'est ce que la fiche affichera pour
    // dire ce que la couche apporte et ce qu'elle recouvre.
    let diff = crate::submods::parent_content_dir(conn, cfg, owner)
        .filter(|p| p.is_dir())
        .map(|base| crate::identity::diff_content(dir, &base))
        .unwrap_or_default();
    let name = leaf_name(&row.rel_path);
    // The same folder answered "layer" before: its layer gets the new content
    // rather than a second layer of the same name beside it. Only when the
    // remembered answer says the layer came from this folder — a layer of the
    // same name brought by an extension archive is someone else's, and
    // refilling it would delete its files. And only a layer stored in the
    // library, the one place `refill_layer` empties.
    let from_this_folder = remembered(conn, row).as_deref() == Some(ACTION_LAYER);
    let existing = if from_this_folder {
        overlay::list_layers(conn, owner, kind.into())
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|l| {
                l.name.eq_ignore_ascii_case(&name)
                    && crate::libpath::resolve(Some(library), &l.library_path)
                        .is_some_and(|p| p.starts_with(library.join("layers")))
            })
    } else {
        None
    };
    match existing {
        Some(layer) => crate::layers::refill_layer(conn, library, &layer, dir, &diff, &row.archive, mode, true)?,
        None => {
            crate::layers::store_layer(
                conn,
                library,
                owner,
                kind.into(),
                &name,
                dir,
                false,
                &diff,
                &row.archive,
                mode,
            )?;
        }
    }
    crate::compose::recompose(conn, cfg, owner)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(p: &Path, body: &[u8]) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, body).unwrap();
    }

    #[test]
    fn a_jsgme_variant_carries_the_title_its_author_wrote() {
        // Le `description.jsgme` est la seule notice d'un format exploitable
        // tel quel : première ligne le nom, le reste l'explication. Cas réel,
        // LA Canyons.
        let base = crate::testutil::temp_dir("pending-jsgme");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig::default();
        let dir = base.join("Hide Pit Crew");
        write(&dir.join("content").join("objects3D").join("pitcrew.kn5"), b"x");
        write(
            &dir.join("description.jsgme"),
            b"Hide Pit Crew\n\nHides the Pit Crew for more immersion\nBackup files included",
        );

        let d = detect(&conn, &cfg, &dir, &[]);
        assert_eq!(d.shape, SHAPE_JSGME);
        assert_eq!(d.title.as_deref(), Some("Hide Pit Crew"), "le nom vient de l'auteur");
        assert!(
            d.description.as_deref().is_some_and(|s| s.contains("immersion")),
            "et son explication aussi"
        );
    }

    #[test]
    fn offered_liveries_are_recognised_by_the_names_they_overwrite() {
        // Cas réel (Ferrari F2002) : `2K Skins/skins/<skin>` porte exactement
        // les noms de livrées de la voiture livrée à côté. Signal structurel —
        // le nom du dossier n'est jamais lu, il n'a rien d'un id de voiture.
        let base = crate::testutil::temp_dir("pending-skins");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let ac = base.join("ac");
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        // La voiture, telle que `parent_content_dir` la retrouve faute de mod
        // géré : sous `content/cars/<id>`.
        let car = ac.join("content").join("cars").join("ferrari_f2002");
        write(&car.join("skins").join("a_2002_michael").join("skin.dds"), b"x");
        write(&car.join("skins").join("b_2002_rubens").join("skin.dds"), b"x");

        let offered = base.join("2K Skins");
        write(&offered.join("skins").join("a_2002_michael").join("skin.dds"), b"HD");
        write(&offered.join("READ ME.txt"), b"2K liveries");

        let owners = vec![("ferrari_f2002".to_string(), OwnerKind::Car)];
        let d = detect(&conn, &cfg, &offered, &owners);
        assert_eq!(d.shape, SHAPE_SKIN_VARIANT);
        assert_eq!(d.skin_target.as_deref(), Some("ferrari_f2002"));
        assert_eq!(d.readme.as_deref(), Some("READ ME.txt"), "la notice est montrée");

        // Aucun recoupement : ce n'est pas une variante, c'est un pack pour
        // autre chose — et on ne le fait pas passer pour ce qu'il n'est pas.
        let unrelated = base.join("Some Pack");
        write(&unrelated.join("skins").join("zz_unknown").join("skin.dds"), b"x");
        assert_eq!(detect(&conn, &cfg, &unrelated, &owners).skin_target, None);
    }

    #[test]
    fn a_folder_of_documents_is_told_apart_from_one_that_holds_a_game_tree() {
        let base = crate::testutil::temp_dir("pending-shapes");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig::default();

        let docs = base.join("Templates");
        write(&docs.join("body.psd"), b"x");
        write(&docs.join("READ ME.txt"), b"x");
        assert_eq!(detect(&conn, &cfg, &docs, &[]).shape, SHAPE_DOCUMENTS);

        let tree = base.join("Optional Install");
        write(&tree.join("content").join("cars").join("x").join("y.ini"), b"x");
        assert_eq!(detect(&conn, &cfg, &tree, &[]).shape, SHAPE_GAME_TREE);

        // Des images : rien ne distingue une capture d'un asset AC (§4.5.2), on
        // ne tranche donc pas — et c'est l'utilisateur qui sait.
        let shots = base.join("Wallpapers");
        write(&shots.join("01.jpg"), b"x");
        assert_eq!(detect(&conn, &cfg, &shots, &[]).shape, SHAPE_UNKNOWN);
    }

    /// Range un dossier en attente et rend la carte que l'écran affichera.
    fn card(
        conn: &Connection,
        cfg: &AppConfig,
        library: &Path,
        name: &str,
        src: &Path,
        shape: &str,
        replaced: usize,
    ) -> PendingFolder {
        let id = park(
            conn,
            library,
            "Pack.7z",
            Path::new(name),
            src,
            Some(("la_canyons", OwnerKind::Track)),
            Detected {
                shape: shape.into(),
                ..Default::default()
            },
            true,
            replaced,
        )
        .expect("mis en attente");
        list(conn, cfg)
            .unwrap()
            .into_iter()
            .find(|f| f.id == id)
            .expect("listé")
    }

    #[test]
    fn adding_to_the_mod_is_offered_only_when_we_know_where_the_files_go() {
        // « Ajouter au jeu » et « ajouter au dossier du mod » ne sont pas deux
        // gouts, ce sont deux destinations — et un dossier qui porte un arbre
        // de jeu n'a rien a faire dans le dossier d'un mod : composer
        // `content/objects3D/` sur un circuit donnerait
        // `content/tracks/<id>/content/objects3D/`, que rien ne lit.
        //
        // Mais l'inverse n'est pas vrai pour autant. Des fichiers a nu ne
        // reçoivent pas « ajouter au dossier du mod » : **on ne sait pas ou ils
        // vont dedans**. Verifie sur les `Optional Textures` de VRC — deux
        // `.dds` sans structure, dont la destination n'est ecrite que dans la
        // notice. On ne le sait que pour une variante de livrees, ou la
        // structure `skins/<nom>` et le recoupement des noms le prouvent.
        let base = crate::testutil::temp_dir("pending-actions");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };

        let tree = base.join("src").join("Hide Pit Crew");
        write(&tree.join("content").join("objects3D").join("pitcrew.kn5"), b"x");
        let c = card(&conn, &cfg, &library, "Hide Pit Crew", &tree, SHAPE_JSGME, 0);
        assert_eq!(
            c.actions,
            vec![ACTION_GAME, ACTION_RESOURCES, ACTION_DISCARD],
            "un arbre de jeu s'ajoute au jeu, jamais au dossier du mod"
        );
        assert_eq!(c.suggestion, ACTION_GAME);

        let loose = base.join("src").join("Optional Textures");
        write(&loose.join("GEN_MATES.dds"), b"x");
        let c = card(&conn, &cfg, &library, "Optional Textures", &loose, SHAPE_UNKNOWN, 0);
        assert_eq!(
            c.actions,
            vec![ACTION_RESOURCES, ACTION_DISCARD],
            "destination inconnue dans le mod : on ne propose pas de composer a l'aveugle"
        );
        assert!(c.suggestion.is_empty(), "et rien n'est propose");

        // Une variante de livrees, elle, dit ou elle va.
        let liveries = base.join("src").join("2K Skins");
        write(&liveries.join("skins").join("a_michael").join("skin.dds"), b"x");
        let c = card(&conn, &cfg, &library, "2K Skins", &liveries, SHAPE_SKIN_VARIANT, 0);
        assert_eq!(
            c.actions,
            vec![ACTION_LAYER, ACTION_RESOURCES, ACTION_DISCARD],
            "la structure skins/<nom> prouve la destination"
        );
        assert_eq!(c.suggestion, ACTION_LAYER);
    }

    #[test]
    fn nothing_is_suggested_when_the_base_game_is_at_stake() {
        // §4.6bis, a la lettre : quand un dossier remplace des fichiers du jeu
        // de base, aucun des deux defauts n'est sur — installer change le jeu
        // pour toutes les sessions, ne pas installer peut priver d'un correctif
        // que l'auteur juge necessaire. Pre-cocher une reponse donnerait
        // l'illusion que l'app sait. Elle ne sait pas.
        let base = crate::testutil::temp_dir("pending-neutral");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };

        let tree = base.join("src").join("Hide Pit Crew");
        write(&tree.join("content").join("objects3D").join("pitcrew.kn5"), b"x");
        let c = card(&conn, &cfg, &library, "Hide Pit Crew", &tree, SHAPE_JSGME, 2);
        assert_eq!(c.replaced, 2, "le decompte est ce qui parle a la place de l'app");
        assert!(
            c.suggestion.is_empty(),
            "aucune proposition : les boutons sont a egalite"
        );
        assert_eq!(c.actions, vec![ACTION_GAME, ACTION_RESOURCES, ACTION_DISCARD]);
    }

    #[test]
    fn a_discarded_folder_leaves_the_disk_but_not_the_journal() {
        // L'amendement à « l'import ne jette rien » (§4.5.3) : ce que
        // l'utilisateur écarte est supprimé, et **dit**. L'information reste,
        // la matière part.
        let base = crate::testutil::temp_dir("pending-discard");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };

        let src = base.join("src").join("Wallpapers");
        write(&src.join("01.jpg"), b"x");
        let id = park(
            &conn,
            &library,
            "Pack.7z",
            Path::new("Wallpapers"),
            &src,
            Some(("some_car", OwnerKind::Car)),
            Detected {
                shape: SHAPE_UNKNOWN.into(),
                ..Default::default()
            },
            true,
            0,
        )
        .expect("mis en attente");

        let parked = dir_for(&library, &id);
        assert!(parked.join("01.jpg").is_file(), "rangé, pas posé");
        assert_eq!(list(&conn, &cfg).unwrap().len(), 1);

        resolve(&conn, &cfg, &id, ACTION_DISCARD).unwrap();
        assert!(!parked.exists(), "la matière part");
        assert!(list(&conn, &cfg).unwrap().is_empty());
        let journal = overlay::decisions_for_mod(&conn, "some_car").unwrap();
        assert!(
            journal
                .iter()
                .any(|d| d.kind == "userDiscarded" && d.subject == "Wallpapers"),
            "et l'information reste"
        );
    }

    /// Date de modification explicite — c'est le critère d'arbitrage (§4.5.4),
    /// il faut pouvoir le poser plutôt que dépendre de l'ordre d'écriture.
    fn set_mtime(p: &Path, secs: u64) {
        let t = std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs);
        std::fs::File::options()
            .write(true)
            .open(p)
            .unwrap()
            .set_modified(t)
            .unwrap();
    }

    #[test]
    fn an_explicit_yes_beats_the_date_of_the_file_it_replaces() {
        // Bug réel signalé sur LA Canyons. L'utilisateur lit « remplace 2
        // fichiers du jeu de base », répond « ajouter au jeu » — et seul le
        // fichier neuf du patch arrive. Les deux modèles qu'il devait remplacer
        // restaient marqués « en attente », parce que l'arbitrage par date
        // refuse un exemplaire qui n'est pas plus récent : ceux du patch datent
        // de 2020, ceux de l'install Kunos portent la date du téléchargement
        // Steam.
        //
        // Cette comparaison protège les poses **automatiques** ; elle n'a aucune
        // autorité contre une décision prise en connaissance de cause. La
        // sauvegarde de l'original, elle, reste obligatoire — c'est elle qui
        // rend l'opération sûre, pas la date.
        let base = crate::testutil::temp_dir("pending-forced");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };

        // Le fichier du jeu, plus récent que celui du patch.
        let kunos = ac.join("content").join("objects3D").join("pitcrew.kn5");
        write(&kunos, b"KUNOS");
        set_mtime(&kunos, 2_000_000);

        let src = base.join("src").join("Hide Pit Crew");
        write(&src.join("content").join("objects3D").join("pitcrew.kn5"), b"PATCH");
        write(&src.join("content").join("objects3D").join("BACKUP_CREW.7z"), b"BK");
        set_mtime(&src.join("content").join("objects3D").join("pitcrew.kn5"), 1_000_000);

        let id = park(
            &conn,
            &library,
            "LA_Canyons.7z",
            Path::new("MODS/Hide Pit Crew"),
            &src,
            Some(("la_canyons", OwnerKind::Track)),
            Detected {
                shape: SHAPE_JSGME.into(),
                ..Default::default()
            },
            true,
            1,
        )
        .expect("mis en attente");

        resolve(&conn, &cfg, &id, ACTION_GAME).unwrap();

        assert_eq!(
            std::fs::read(&kunos).unwrap(),
            b"PATCH",
            "l'exemplaire du patch est posé malgré sa date plus ancienne"
        );
        assert!(
            crate::gamebackup::is_replaced(&conn, &kunos),
            "et l'original est à l'abri, comme pour tout remplacement (§4.5.4)"
        );
        assert!(
            ac.join("content").join("objects3D").join("BACKUP_CREW.7z").is_file(),
            "le fichier neuf du patch arrive lui aussi"
        );

        // Et il reste posé : l'autorisation survit à une désactivation suivie
        // d'une réactivation, sans quoi la question se reposerait à chaque fois.
        crate::extras::undeploy(&conn, &cfg, "la_canyons").unwrap();
        assert_eq!(
            std::fs::read(&kunos).unwrap(),
            b"KUNOS",
            "l'original revient quand plus rien ne le réclame"
        );
        crate::extras::deploy(&conn, &cfg, OwnerKind::Track, "la_canyons").unwrap();
        assert_eq!(
            std::fs::read(&kunos).unwrap(),
            b"PATCH",
            "et le patch reprend sa place sans qu'on redemande"
        );
    }

    /// Rule (§4.6ter): keeping the same folder again replaces the copy kept
    /// before. Real bug: a reimported mod answered "keep" twice ended up with
    /// `Wallpapers` and `Wallpapers-1a2b3c4d` side by side.
    #[test]
    fn keeping_the_same_folder_again_replaces_the_previous_copy() {
        let base = crate::testutil::temp_dir("pending-resources-again");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        for (edition, file) in [("v1", "01.jpg"), ("v2", "02.jpg")] {
            let src = base.join("src").join(edition).join("Wallpapers");
            write(&src.join(file), edition.as_bytes());
            let id = park(
                &conn,
                &library,
                "Car.7z",
                Path::new("Wallpapers"),
                &src,
                Some(("vrc_car", OwnerKind::Car)),
                Detected {
                    shape: SHAPE_UNKNOWN.into(),
                    ..Default::default()
                },
                true,
                0,
            )
            .expect("mis en attente");
            resolve(&conn, &cfg, &id, ACTION_RESOURCES).unwrap();
        }

        let res = resources::resources_dir_for(&library, "cars", &["vrc_car"]);
        let kept: Vec<String> = std::fs::read_dir(&res)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(kept, vec!["Wallpapers".to_string()], "one copy, under its own name");
        assert!(
            res.join("Wallpapers").join("02.jpg").is_file(),
            "the new edition is kept"
        );
        assert!(
            !res.join("Wallpapers").join("01.jpg").exists(),
            "the previous edition is not merged into it"
        );
    }

    /// Rule (§4.6bis within §4.6ter): "add to the game" is never applied again
    /// by itself to a folder that replaces base-game files — a newer edition
    /// may replace other files than the ones accepted. The question comes
    /// back, showing the previous answer.
    #[test]
    fn adding_to_the_game_over_base_files_is_asked_again() {
        let base = crate::testutil::temp_dir("pending-reapply-game");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        overlay::remember_pending_answer(&conn, "la_canyons", "tracks", "Hide Pit Crew", ACTION_GAME).unwrap();

        let tree = base.join("src").join("Hide Pit Crew");
        write(&tree.join("content").join("objects3D").join("pitcrew.kn5"), b"x");
        let c = card(&conn, &cfg, &library, "MODS/Hide Pit Crew", &tree, SHAPE_JSGME, 2);
        assert_eq!(c.previous.as_deref(), Some(ACTION_GAME), "the previous answer is shown");
        assert!(
            reapply_remembered(&conn, &cfg, std::slice::from_ref(&c.id)).is_empty(),
            "but not applied by itself"
        );
        assert_eq!(list(&conn, &cfg).unwrap().len(), 1, "the question is asked again");
    }

    #[test]
    fn a_folder_name_from_outside_can_only_name_a_child() {
        for bad in ["", ".", "..", "a/b", "a\\b", "C:"] {
            assert!(!is_plain_folder_name(bad), "{bad:?} refused");
        }
        assert!(is_plain_folder_name("Wallpapers"));
        assert!(is_plain_folder_name("CM Previews Template"));
    }

    #[test]
    fn keeping_a_folder_as_resources_files_it_under_its_own_name() {
        // Deux dossiers proposés du même mod (« 2K Skins », « No Dust Skins »)
        // ne doivent pas se mélanger une fois rangés.
        let base = crate::testutil::temp_dir("pending-resources");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };

        for name in ["2K Skins", "No Dust Skins"] {
            let src = base.join("src").join(name);
            write(&src.join("READ ME.txt"), name.as_bytes());
            let id = park(
                &conn,
                &library,
                "F2002.7z",
                Path::new(name),
                &src,
                Some(("ferrari_f2002", OwnerKind::Car)),
                Detected {
                    shape: SHAPE_DOCUMENTS.into(),
                    ..Default::default()
                },
                true,
                0,
            )
            .expect("mis en attente");
            resolve(&conn, &cfg, &id, ACTION_RESOURCES).unwrap();
        }

        let res = resources::resources_dir_for(&library, "cars", &["ferrari_f2002"]);
        assert_eq!(
            std::fs::read(res.join("2K Skins").join("READ ME.txt")).unwrap(),
            b"2K Skins"
        );
        assert_eq!(
            std::fs::read(res.join("No Dust Skins").join("READ ME.txt")).unwrap(),
            b"No Dust Skins"
        );
    }
}
