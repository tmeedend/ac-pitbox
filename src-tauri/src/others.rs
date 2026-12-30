//! Mods « autres » (§7.3) : tout mod importé qui n'est ni voiture, circuit,
//! skin, son, ni app (shaders, configs CSP, mods d'UI, weather patterns, mods
//! de physique globale…). Jamais perdu — stocké tel quel et listé.
//!
//! Activation par junction, comme les autres types, avec le même garde-fou
//! (jamais sur un vrai **dossier**) : une jonction n'est posée que là où AC n'a
//! encore rien à cet emplacement. Un fichier isolé dont le dossier parent
//! existe déjà réellement (ex. `content/gui/flags/`) est posé par lien fichier
//! (`activation::create_file_link`).
//!
//! **Un fichier déjà présent est remplacé, pas sauté** (§4.5.4) : l'original part
//! en sauvegarde et revient à la désactivation. C'est ce qui manquait aux mods
//! qui remplacent réellement du contenu — un mod façon CMRT visant
//! `content/gui/` s'installait à moitié, en silence. Comme partout ailleurs,
//! seul un exemplaire **plus récent** prend la place de ce qui tourne déjà.
//!
//! Ce n'est pas pour autant un moteur de superposition façon MO2 : deux mods
//! « autres » visant le même emplacement se départagent à la **priorité**
//! (marquée par l'utilisateur), pas par un ordre de chargement.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use chrono::Local;
use rusqlite::Connection;
use serde::Serialize;
use walkdir::WalkDir;

use crate::activation;
use crate::config::AppConfig;
use crate::overlay::{self, OtherModRow};
use crate::resources::{self, ExtractionMode};
use crate::usermeta::EntityKind;

#[derive(Debug, Clone, Serialize)]
pub struct OtherImported {
    pub id: String,
    /// Fichiers annexes redirigés vers le dossier ressources (§4.5.2).
    pub resources_extracted: usize,
    /// Zones du jeu touchées (§7.3), pour que le rapport d'import puisse dire
    /// « 2 pilotes » plutôt que « 2 éléments » — un mod « autre » n'a pas
    /// d'autre nom de nature que celle-là.
    #[serde(default)]
    pub categories: Vec<String>,
    /// Composant **optionnel** (§4.6bis) : livré par l'auteur dans une archive
    /// à part **et** modifiant le jeu de base. Importé mais laissé inactif —
    /// c'est à l'utilisateur de dire s'il le veut.
    #[serde(default)]
    pub optional: bool,
    /// Combien de fichiers du jeu de base il remplacerait. C'est le chiffre qui
    /// rend la question répondable : « remplace 10 fichiers » se décide, « ce
    /// mod contient des trucs » non.
    #[serde(default)]
    pub game_files_replaced: usize,
    /// It was in the showcase and got its files back (ESPACE§5.6).
    pub rehydrated: bool,
    /// Its `pitbox.json` named one already here: its files are new, or the
    /// same (PITBOX§6.2).
    pub updated: bool,
    pub already_here: bool,
}

/// Id à partir du nom d'archive/dossier importé (pas du dossier temp
/// d'extraction, dont le nom — un UUID — n'a aucun sens pour une archive).
///
/// Deux pièges, tous deux à l'origine d'une perte de données réelle :
///
/// 1. **Assainir avant de découper.** Le nom reçu pour un reste d'archive est
///    `<archive>__<chemin relatif>` et peut donc contenir des séparateurs
///    (`RSS….rar__content\driver`). Passé tel quel à `Path::file_stem()`, seul
///    le dernier segment survivait.
/// 2. **Ne retirer que les extensions d'archive.** `file_stem()` coupe au
///    dernier point : sur `RSS….rar__driver`, il voyait l'extension
///    `rar__driver` et renvoyait `RSS…`. Tous les restes d'une même archive
///    tombaient donc sur le même id ; le premier était importé, les suivants
///    rejetés par `other_exists` — et leurs fichiers, déjà déplacés dans le
///    dossier temporaire d'emballage, disparaissaient à son nettoyage. Pour
///    l'archive du Lanzo : `extension/`, `system/`, `content/texture` et le PDF
///    perdus, seul `content/driver` conservé.
fn other_id(source_name: &str) -> String {
    let sanitized: String = source_name
        .chars()
        .map(|c| if r#"\/:*?"<>|"#.contains(c) { '_' } else { c })
        .collect();
    let sanitized = sanitized.trim();
    if let Some((stem, ext)) = sanitized.rsplit_once('.') {
        if !stem.trim().is_empty()
            && crate::importer::NESTED_ARCHIVE_EXTS
                .iter()
                .any(|a| a.eq_ignore_ascii_case(ext))
        {
            return folder_or_default(stem.trim());
        }
    }
    folder_or_default(sanitized)
}

/// `..`, dots or nothing would be the folder of all the "other" mods, or the
/// library itself: the name may come from a manifest anyone can edit.
fn folder_or_default(name: &str) -> String {
    if name.trim_end_matches(['.', ' ']).is_empty() {
        "Pit Box".into()
    } else {
        name.into()
    }
}

/// Importe un dossier non reconnu comme « autre mod » (§7.3) : stocké tel
/// quel dans la bibliothèque, jamais perdu. Idempotent (ignore si déjà connu).
///
/// One exception: an id known **without its files** (ESPACE§5.6) gets them
/// back, in the same row — name, note, priority and attachment kept. The id
/// comes from the archive's name, so the same archive finds the same row.
pub fn import_other(
    conn: &Connection,
    library: &Path,
    source_name: &str,
    root: &Path,
    copy: bool,
    mode: ExtractionMode,
) -> Option<OtherImported> {
    let id = other_id(source_name);
    match overlay::get_other_mod(conn, &id) {
        Ok(Some(row)) if row.is_skeleton() => return refill(conn, library, row, root, copy, mode),
        Ok(Some(_)) => return None,
        Ok(None) => {}
        Err(e) => {
            log::warn!("import_other {id}: base not read: {e}");
            return None;
        }
    }
    let dest = library.join("others").join(&id);
    // Seul appelant en `BesideMod` (§4.5.2) : un « autre mod » est par
    // construction ce qui était livré à côté des mods reconnus — racine
    // d'archive ou reste ramassé par le balayage (§7.3). Un document isolé
    // y est bien une annexe, contrairement au même fichier trouvé dans un
    // dossier de mod.
    let res_dir = resources::resources_dir_for(library, "others", &[&id]);
    let resources_extracted =
        resources::file_mod(root, &dest, &res_dir, mode, !copy, resources::Source::BesideMod).ok()?;
    relocate_driver_models(&dest);
    relocate_bare_wardrobe(&dest);
    overlay::insert_other_mod(
        conn,
        &id,
        &crate::libpath::to_relative(Some(library), &dest),
        Some(source_name),
        &Local::now().to_rfc3339(),
    )
    .ok()?;
    Some(OtherImported {
        // Relues sur l'arbre rangé, donc **après** le déplacement des
        // mannequins : un `.kn5` nu compte comme pilote, ce qu'il n'était pas
        // encore une ligne plus haut.
        categories: categories_of(&relative_files(&dest)),
        id,
        resources_extracted,
        optional: false,
        game_files_replaced: 0,
        rehydrated: false,
        updated: false,
        already_here: false,
    })
}

/// Files an "other" mod its `pitbox.json` declares (PITBOX§6.2), from `root`.
/// The same identifier gets the new files in its own row, on or off as it was;
/// anything else is added, beside one of the same name. Laid in the game at
/// once unless it is an option or replaces files of the game: those wait for
/// the user's answer, in the report.
pub fn import_declared(
    conn: &Connection,
    cfg: &AppConfig,
    library: &Path,
    item: &crate::share::Item,
    root: &Path,
    copy: bool,
    mode: ExtractionMode,
) -> Result<OtherImported, String> {
    let text = |e: rusqlite::Error| e.to_string();
    let stored = |row: &OtherModRow| crate::libpath::resolve(Some(library), &row.library_path);
    let same_files = |row: &OtherModRow| {
        stored(row).is_some_and(|d| matches!(crate::identity::content_differs(root, &d), Ok(false)))
    };
    let here = |row: OtherModRow, updated: bool| {
        overlay::learn_about(conn, EntityKind::Other, &row.id, item);
        OtherImported {
            categories: stored(&row)
                .map(|d| categories_of(&relative_files(&d)))
                .unwrap_or_default(),
            id: row.id,
            resources_extracted: 0,
            optional: false,
            game_files_replaced: 0,
            rehydrated: false,
            updated,
            already_here: !updated,
        }
    };

    let known = match overlay::known_as(conn, EntityKind::Other, item).map_err(text)? {
        Some(id) => overlay::get_other_mod(conn, &id).map_err(text)?,
        None => None,
    };
    let base = other_id(&item.name);
    let mut name = base.clone();
    if let Some(row) = known {
        if row.is_skeleton() {
            name = row.id;
        } else if same_files(&row) {
            return Ok(here(row, false));
        } else {
            let dest = stored(&row).ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
            // Out of the game before its files go: they are what proves the
            // laid ones ours.
            if row.is_active {
                deactivate_other(conn, cfg, &row.id)?;
            }
            // Counted once it is out: its own files are not the game's.
            let accepted = replaced_in_game(conn, cfg, &dest);
            let replaced = replaced_in_game(conn, cfg, root);
            let res_dir = resources::resources_dir_for(library, "others", &[&row.id]);
            let swapped = crate::layers::swap_folder(library, &dest, !copy, || {
                resources::file_mod(root, &dest, &res_dir, mode, !copy, resources::Source::BesideMod).map(|_| ())
            });
            drop_manifest(&dest);
            if swapped.is_ok() {
                if let Err(e) = overlay::mark_other_refilled(conn, &row.id, &Local::now().to_rfc3339()) {
                    log::warn!("date of the new files of {}: {e}", row.id);
                }
            }
            // More of the game replaced than before: asked in the report first.
            let ask = row.is_active && !replaced.is_subset(&accepted) && swapped.is_ok();
            if row.is_active && !ask {
                activate_other(conn, cfg, &row.id)?;
            }
            swapped?;
            return Ok(OtherImported {
                optional: ask,
                game_files_replaced: if ask { replaced.len() } else { 0 },
                ..here(row, true)
            });
        }
    } else {
        // The name may be taken by another work, which stays.
        let mut n = 2;
        loop {
            let id = other_id(&name);
            match overlay::get_other_mod(conn, &id).map_err(text)? {
                Some(row) if row.is_skeleton() => break,
                Some(row) if same_files(&row) => return Ok(here(row, false)),
                // Windows ignores the case the base does not: the folder too.
                None if !library.join("others").join(&id).exists() => break,
                _ => {}
            }
            name = format!("{base} ({n})");
            n += 1;
        }
    }

    let replaced = game_files_replaced(conn, cfg, root);
    let mut other =
        import_other(conn, library, &name, root, copy, mode).ok_or(crate::errors::NOTHING_TO_IMPORT_IN_ARCHIVE)?;
    drop_manifest(&library.join("others").join(&other.id));
    overlay::learn_about(conn, EntityKind::Other, &other.id, item);
    other.game_files_replaced = replaced;
    other.optional = item.optional || replaced > 0;
    if !other.optional {
        if let Err(e) = activate_other(conn, cfg, &other.id) {
            log::warn!("auto_activate_other {}: {e}", other.id);
        }
    }
    Ok(other)
}

/// An "other" mod alone in its archive sits at the root, beside the manifest:
/// the library copy must not carry it into the game.
fn drop_manifest(dir: &Path) {
    let path = dir.join(crate::share::MANIFEST);
    if path.is_file() {
        if let Err(e) = std::fs::remove_file(&path) {
            log::warn!("others: {} not removed: {e}", path.display());
        }
    }
}

/// The files of an "other" mod in the showcase come back into its folder,
/// which held only the manifest (ESPACE§5.6), and the row reads complete
/// again. The folder is the row's own, never one derived anew: the export may
/// have stored it under another path than the import would choose today.
fn refill(
    conn: &Connection,
    library: &Path,
    row: OtherModRow,
    root: &Path,
    copy: bool,
    mode: ExtractionMode,
) -> Option<OtherImported> {
    let dest = crate::libpath::resolve(Some(library), &row.library_path)?;
    // A stored path is a library path: anything else is not ours to empty.
    if !dest.starts_with(library) {
        log::warn!("import_other {}: folder outside the library, not refilled", row.id);
        return None;
    }
    let manifest = crate::skeleton::read_manifest(&dest);
    if dest.exists() {
        if let Err(e) = std::fs::remove_dir_all(&dest) {
            log::warn!("import_other {}: {} not emptied: {e}", row.id, dest.display());
            return None;
        }
    }
    let res_dir = resources::resources_dir_for(library, "others", &[&row.id]);
    let resources_extracted =
        match resources::file_mod(root, &dest, &res_dir, mode, !copy, resources::Source::BesideMod) {
            Ok(n) => n,
            Err(e) => {
                log::warn!("import_other {}: files not refilled: {e}", row.id);
                if let Some(manifest) = &manifest {
                    crate::skeleton::restore_manifest(&dest, manifest);
                }
                return None;
            }
        };
    relocate_driver_models(&dest);
    relocate_bare_wardrobe(&dest);
    if let Some(manifest) = &manifest {
        crate::skeleton::warn_missing(&row.id, &dest, manifest);
    }
    if let Err(e) = overlay::mark_other_refilled(conn, &row.id, &Local::now().to_rfc3339()) {
        log::warn!("import_other {}: not marked complete: {e}", row.id);
        return None;
    }
    Some(OtherImported {
        categories: categories_of(&relative_files(&dest)),
        id: row.id,
        resources_extracted,
        optional: false,
        game_files_replaced: 0,
        rehydrated: true,
        updated: false,
        already_here: false,
    })
}

/// Range les mannequins de pilote là où le jeu les lit.
///
/// **Pourquoi ici et pas dans l'importeur** : un dossier dont rien n'est
/// reconnu part *en bloc* dans `import_other`, sans passer par le balayage des
/// restes qui normalise les chemins. C'est le cas de tous les mods de pilote
/// distribués comme un `.kn5` nu — quatre des huit exemples réels examinés —
/// et sans cette passe ils atterrissaient à la racine, invisibles du jeu comme
/// de la galerie des corps. `import_other` est le seul entonnoir commun à
/// toutes les routes, donc c'est ici que la règle tient.
///
/// **On réorganise la copie de bibliothèque, pas le mod de l'auteur.** Ce n'est
/// pas la règle d'or n°3, qui protège le dossier d'un mod de voiture ou de
/// circuit : un « autre mod » n'a pas de dossier de mod, son arborescence
/// **est** une liste de chemins relatifs à la racine d'AC. Lui donner une
/// destination valide est exactement ce que `acpath::normalize_leftover` fait
/// déjà pour un dossier `driver/` livré à nu.
fn relocate_driver_models(dest: &Path) {
    let mut moves: Vec<(PathBuf, PathBuf)> = Vec::new();
    for entry in WalkDir::new(dest).into_iter().flatten() {
        let path = entry.path();
        if !path.is_file() || !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("kn5")) {
            continue;
        }
        let Ok(rel) = path.strip_prefix(dest) else { continue };
        // Un `.kn5` dont le chemin mène déjà dans le jeu sait où il va, et
        // l'ouvrir coûterait un parsing par modèle de voiture.
        if crate::acpath::leads_into_game(rel) {
            continue;
        }
        let Some(name) = rel.file_name() else { continue };
        if crate::driver::is_driver_model(path) {
            moves.push((path.to_path_buf(), dest.join("content").join("driver").join(name)));
        }
    }
    for (from, to) in moves {
        if let Some(parent) = to.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                log::warn!("others: {} — {e}", parent.display());
                continue;
            }
        }
        match std::fs::rename(&from, &to) {
            Ok(()) => log::info!("others: mannequin {} rangé en content/driver", to.display()),
            Err(e) => log::warn!("others: {} non rangé — {e}", from.display()),
        }
    }
}

/// Moves a bare `texture/` holding crew or driver outfits to `content/texture/`,
/// where AC reads it. Same funnel as [`relocate_driver_models`]: a folder sent
/// whole to `import_other` never meets the leftover pass that would have
/// prefixed it (`acpath::normalize_leftover`).
fn relocate_bare_wardrobe(dest: &Path) {
    let from = dest.join("texture");
    let Some(rel) = crate::acpath::normalize_leftover(Path::new("texture"), &from) else {
        return;
    };
    let to = dest.join(rel);
    // Never merged into an existing `content/texture/`: one tree, one place.
    if to.exists() {
        log::warn!("others: {} left bare, {} already exists", from.display(), to.display());
        return;
    }
    if let Err(e) = std::fs::create_dir_all(dest.join("content")).and_then(|()| std::fs::rename(&from, &to)) {
        log::warn!("others: {} not moved to content/texture — {e}", from.display());
    }
}

/// Combien de fichiers du **jeu de base** cet arbre remplacerait s'il était posé.
///
/// « Du jeu de base » = le chemin existe déjà dans AC, aucun mod ne le réclame
/// (§4.5.4) et ce n'est pas un exemplaire qu'on a soi-même posé. C'est la
/// mesure du **rayon d'action**, et c'est elle qui distingue un mod qui
/// s'installe chez lui d'un mod qui s'installe chez les autres : un fichier
/// ajouté ne coûte rien à personne, un fichier remplacé change le jeu pour
/// toutes les voitures et toutes les sessions.
///
/// Les chemins qui ne mènent nulle part dans le jeu (§4.5.3) ne comptent pas :
/// ils ne seront pas posés, ils ne remplacent donc rien. D'où la traversée de
/// l'emballage de l'auteur, comme partout ailleurs : mesuré depuis la racine
/// d'extraction, un composant livré dans un dossier à son nom ne présenterait
/// **aucun** chemin de jeu et serait donc compté à zéro — soit exactement
/// l'inverse de ce que ce décompte doit détecter.
pub fn game_files_replaced(conn: &Connection, cfg: &AppConfig, dir: &Path) -> usize {
    replaced_in_game(conn, cfg, dir).len()
}

/// Those files, by their path in the game.
fn replaced_in_game(conn: &Connection, cfg: &AppConfig, dir: &Path) -> std::collections::HashSet<PathBuf> {
    let Some(ac) = cfg.ac_install_path.as_ref() else {
        return Default::default();
    };
    let dir = &crate::acpath::effective_root(dir);
    WalkDir::new(dir)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| {
            let rel = e.path().strip_prefix(dir).ok()?;
            let target = ac.join(rel);
            (crate::acpath::is_ac_relative(rel) && target.exists()).then_some(target)
        })
        .filter(|target| {
            // Réclamé par un mod, ou déjà remplacé par nous : l'original est
            // déjà sous notre garde, ce n'est plus « du jeu de base ».
            let claimed = overlay::extra_claimants(conn, &target.to_string_lossy())
                .map(|c| !c.is_empty())
                .unwrap_or(false);
            !claimed && !crate::gamebackup::is_replaced(conn, target)
        })
        .collect()
}

/// Chemins relatifs de tous les fichiers stockés d'un mod « autre », comptés
/// depuis la racine réelle de la livraison — emballage de l'auteur traversé
/// ([`crate::acpath::effective_root`]).
///
/// Traverser **ici**, et pas seulement à l'import, soigne les entrées déjà en
/// bibliothèque : celles importées avant le correctif ont l'emballage figé dans
/// leur arbre stocké, et rien ne les répare puisqu'un « autre mod » ne connaît
/// pas la mise à jour (§7.3) — réimporter une archive déjà connue est ignoré en
/// silence. Sans ça, il faudrait supprimer et réimporter chaque entrée, archive
/// source en main.
fn relative_files(dir: &Path) -> HashSet<PathBuf> {
    let root = crate::acpath::effective_root(dir);
    WalkDir::new(&root)
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.path().strip_prefix(&root).ok().map(|p| p.to_path_buf()))
        .collect()
}

/// What an "other" mod in the showcase held, read from its manifest
/// (ESPACE§5.6), in [`relative_files`] form: its zones of the game and its
/// attachment are deduced from these paths, and a mannequin stays a
/// mannequin without its `.kn5`.
///
/// The author's wrapper is crossed the way [`crate::acpath::effective_root`]
/// crosses it on disk: a level made of a single folder that does not lead into
/// the game.
fn listed_files(dir: &Path) -> HashSet<PathBuf> {
    let Some(manifest) = crate::skeleton::read_manifest(dir) else {
        return HashSet::new();
    };
    let mut paths: Vec<PathBuf> = manifest.removed.iter().map(|f| PathBuf::from(&f.path)).collect();
    while let Some(first) = paths.first().and_then(|p| p.components().next()) {
        let first = first.as_os_str().to_os_string();
        let wrapped = paths
            .iter()
            .all(|p| p.components().count() > 1 && p.components().next().map(|c| c.as_os_str()) == Some(&*first));
        if !wrapped || crate::acpath::leads_into_game(Path::new(&first)) {
            break;
        }
        paths = paths.iter().map(|p| p.components().skip(1).collect()).collect();
    }
    paths.into_iter().collect()
}

/// The files of an "other" mod, on disk or, without its files, as its manifest
/// lists them.
fn files_of(row: &OtherModRow, dir: &Path) -> HashSet<PathBuf> {
    if row.is_skeleton() {
        listed_files(dir)
    } else {
        relative_files(dir)
    }
}

/// Tab order of the "other mods" screen (§7.3). Every id here has a
/// `others.cat.<id>` label in both locales; [`OTHER_CATEGORY`] closes the list
/// and holds whatever no rule matched.
///
/// Kept apart from [`CATEGORY_RULES`] on purpose: the rules are ordered by
/// **specificity** (a matching concern), the tabs by what the user looks for
/// first (a design concern). A test checks the two lists still name the same
/// categories.
pub const CATEGORY_ORDER: &[&str] = &[
    "extension",
    "weather",
    "gui",
    "driver",
    "textures",
    "objects3d",
    "fonts",
    "ppfilters",
    "showrooms",
    OTHER_CATEGORY,
];

/// Catch-all category: a mod whose files match no rule — and a mod with no
/// stored file at all, which happens for a delivery that went entirely to
/// resources (§4.5.2, the `_RSS_Settings` case in [`folder_path`]).
pub const OTHER_CATEGORY: &str = "other";

/// Path prefixes per category, **most specific first**: the first rule a file
/// matches wins. That order is what makes `extension/textures/` a texture mod
/// rather than a CSP one, both prefixes being a legitimate match.
///
/// Prefixes are lowercase, compared segment by segment against a lowercased
/// path — AC ships `content/objects3D` with a capital D and mod authors do not
/// reproduce it reliably. `*` matches exactly one segment, whatever it is.
const CATEGORY_RULES: &[(&str, &[&str])] = &[
    ("fonts", &["content", "fonts"]),
    ("driver", &["content", "driver"]),
    ("textures", &["content", "texture"]),
    ("textures", &["extension", "textures"]),
    ("objects3d", &["content", "objects3d"]),
    ("showrooms", &["content", "showroom"]),
    ("weather", &["content", "weather"]),
    ("gui", &["content", "gui"]),
    ("ppfilters", &["system", "cfg", "ppfilters"]),
    // Le dossier `extension/` **d'une voiture ou d'un circuit** : une config
    // CSP qui ne vaut que pour ce contenu-là. Elle n'était couverte par aucune
    // règle — la dernière ne parle que du `extension/` de la racine d'AC — et
    // ces mods tombaient donc dans « autre », c'est-à-dire « non reconnu »
    // (signalé : les configs qui baissent le volume d'un mod de son, qui sont
    // le cas le plus courant).
    ("extension", &["content", "cars", "*", "extension"]),
    ("extension", &["content", "tracks", "*", "extension"]),
    ("extension", &["extension"]),
];

/// Category of a single file, from its path relative to the AC root.
fn category_of(rel: &Path) -> &'static str {
    let segs: Vec<String> = rel
        .components()
        .filter_map(|c| c.as_os_str().to_str())
        .map(|s| s.to_ascii_lowercase())
        .collect();
    CATEGORY_RULES
        .iter()
        // `>` and not `>=`: the prefix alone is the folder, never a file in it.
        .find(|(_, prefix)| {
            segs.len() > prefix.len() && segs.iter().zip(prefix.iter()).all(|(a, b)| *b == "*" || a == b)
        })
        .map(|(cat, _)| *cat)
        .unwrap_or(OTHER_CATEGORY)
}

/// Every category a mod touches, in [`CATEGORY_ORDER`], never empty.
///
/// A mod is listed under **all** of its categories rather than a dominant one.
/// A pack shipping both fonts and a GUI skin is two different things to look
/// for, and filing it under the bigger half is what sends the user back to the
/// file explorer to find the other one. The screen shows the full list on each
/// row, so a mod met twice is recognizable as the same mod.
fn categories_of(files: &HashSet<PathBuf>) -> Vec<String> {
    let found: HashSet<&str> = files.iter().map(|f| category_of(f)).collect();
    let mut cats: Vec<String> = CATEGORY_ORDER
        .iter()
        .filter(|c| found.contains(*c))
        .map(|c| (*c).to_string())
        .collect();
    if cats.is_empty() {
        cats.push(OTHER_CATEGORY.to_string());
    }
    cats
}

#[derive(Debug, Clone, Serialize)]
pub struct ConflictInfo {
    pub other_id: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct OtherModCard {
    #[serde(flatten)]
    pub row: OtherModRow,
    /// Autres mods « autres » partageant au moins un chemin de fichier (§7.3).
    pub conflicts: Vec<ConflictInfo>,
    /// Fichiers visant une zone qu'un outil externe synchronise
    /// ([`crate::acpath::is_externally_managed`]) — `extension/config/*/loaded/`,
    /// vao-patches. Même signalement que dans « Ajouts au jeu » (§4.5.5) : les
    /// deux mécanismes de pose posent dans le même jeu, il n'y a pas de raison
    /// qu'un seul des deux prévienne. Un pack multi-mods qui livre des configs
    /// CSP que rien ne rattache atterrit précisément ici (§7.3).
    pub externally_managed: usize,
    /// Onglets sous lesquels ce mod se range ([`categories_of`]) — plusieurs
    /// quand il touche plusieurs zones du jeu, jamais vide.
    pub categories: Vec<String>,
    /// Chemins réellement posés dans le jeu, **relatifs à la racine d'AC**
    /// (§11) : `content/driver/ada.kn5`, `extension/config/…`. Ce sont les
    /// mêmes que `row.junctions`, débarrassés du chemin d'installation — celui
    /// de l'utilisateur ne dit rien et prend toute la largeur.
    ///
    /// Vide quand rien n'est posé : mod désactivé, ou copie plus ancienne que
    /// ce qui tourne déjà (règle d'or n°5), ce qui est un cas réel et pas une
    /// anomalie.
    pub placed: Vec<PlacedPath>,
    /// Fichiers stockés dans le dossier du mod. **Zéro** est un cas réel et
    /// fréquent : une livraison partie tout entière en ressources (§4.5.2) —
    /// une notice, un manuel — dont la ligne subsiste pour que ces ressources
    /// restent atteignables. Ce n'est pas un mod non reconnu, c'est un
    /// document.
    pub file_count: usize,
    /// Sur quoi il se greffe et ce qu'il fait (REFONTE§2), **recalculé** à
    /// chaque listage : le parcours de fichiers est déjà fait juste au-dessus
    /// pour les conflits, donc la déduction est gratuite — et elle ne peut pas
    /// être périmée, ce qu'une colonne stockée ne garantirait pas.
    pub attachment: crate::attach::Attachment,
}

/// One path an "other" mod laid in the game, relative to the AC root.
#[derive(Debug, Clone, Serialize)]
pub struct PlacedPath {
    pub path: String,
    /// Files below it when it is a whole folder, laid as one junction.
    pub folder_files: Option<usize>,
}

/// `laid` as the sheet shows it; `mine` is what the mod stores, relative to
/// the game too.
fn placed_path(ac: &Path, laid: &str, mine: &HashSet<PathBuf>) -> PlacedPath {
    let laid = Path::new(laid);
    let rel = laid.strip_prefix(ac).unwrap_or(laid);
    let below = mine.iter().filter(|f| f.as_path() != rel && f.starts_with(rel)).count();
    PlacedPath {
        path: rel.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/"),
        folder_files: (below > 0).then_some(below),
    }
}

/// Liste les mods « autres » avec les conflits de fichiers détectés entre eux.
///
/// The base lock is held only while the base is read: the listing walks every
/// file of every mod (conflicts, attachment), and it is asked for at every
/// start - the rail's alert dots. A command needing the base waited for the
/// whole walk.
pub fn list_others_shared(db: &overlay::Db, cfg: &AppConfig) -> Result<Vec<OtherModCard>, String> {
    let (rows, index) = {
        let conn = db.0.lock().map_err(|e| e.to_string())?;
        others_base(&conn).map_err(|e| e.to_string())?
    };
    Ok(others_from_disk(cfg, rows, &index))
}

/// What `list_others` reads from the base: the rows, and the index of the
/// library their attachment is deduced against.
pub(crate) fn others_base(
    conn: &Connection,
) -> rusqlite::Result<(Vec<overlay::OtherModRow>, crate::attach::EntityIndex)> {
    let rows = overlay::list_other_mods(conn)?;
    // Index construit UNE fois : la déduction interroge la bibliothèque une
    // fois par chemin de chaque mod, et la rebâtir à chaque appel est ce qui
    // transformerait un calcul gratuit en calcul lent.
    let index = crate::attach::EntityIndex::build(conn)?;
    Ok((rows, index))
}

/// The rest of `list_others`, from the files alone - no connection at hand.
pub(crate) fn others_from_disk(
    cfg: &AppConfig,
    rows: Vec<overlay::OtherModRow>,
    index: &crate::attach::EntityIndex,
) -> Vec<OtherModCard> {
    let files: Vec<(String, HashSet<PathBuf>)> = rows
        .iter()
        .map(|r| {
            let files = crate::libpath::resolve(cfg.library_path.as_deref(), &r.library_path)
                .map(|dir| files_of(r, &dir))
                .unwrap_or_default();
            (r.id.clone(), files)
        })
        .collect();
    // A mod without its files lays nothing (ESPACE§5.6): it is in conflict
    // with no one, and no one with it.
    let freed: HashSet<String> = rows.iter().filter(|r| r.is_skeleton()).map(|r| r.id.clone()).collect();

    rows.into_iter()
        .map(|row| {
            let mine = files.iter().find(|(id, _)| *id == row.id).map(|(_, f)| f);
            let conflicts = mine
                .filter(|_| !row.is_skeleton())
                .map(|mine| {
                    files
                        .iter()
                        .filter(|(id, _)| *id != row.id && !freed.contains(id))
                        .filter_map(|(id, f)| {
                            let n = mine.intersection(f).count();
                            (n > 0).then(|| ConflictInfo {
                                other_id: id.clone(),
                                count: n,
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            let externally_managed = mine
                .map(|f| f.iter().filter(|p| crate::acpath::is_externally_managed(p)).count())
                .unwrap_or(0);
            let categories = mine
                .map(categories_of)
                .unwrap_or_else(|| vec![OTHER_CATEGORY.to_string()]);
            let paths: Vec<PathBuf> = mine.map(|f| f.iter().cloned().collect()).unwrap_or_default();
            let attachment = crate::attach::attachment_of(
                index,
                &row.id,
                row.source_archive.as_deref(),
                &paths,
                &categories,
                row.attachment_user.as_deref(),
            );
            let placed = cfg
                .ac_install_path
                .as_ref()
                .map(|ac| {
                    row.junctions
                        .iter()
                        .map(|j| match mine {
                            Some(mine) => placed_path(ac, j, mine),
                            None => placed_path(ac, j, &HashSet::new()),
                        })
                        .collect()
                })
                .unwrap_or_default();
            OtherModCard {
                row,
                conflicts,
                externally_managed,
                categories,
                placed,
                file_count: mine.map(|f| f.len()).unwrap_or(0),
                attachment,
            }
        })
        .collect()
}

/// Corrige à la main le rattachement d'un mod « autre » (REFONTE§2.3). Chaîne vide =
/// revenir à la déduction.
pub fn set_attachment(conn: &Connection, id: &str, target: Option<&str>) -> Result<(), String> {
    let cleaned = target.map(str::trim).filter(|s| !s.is_empty());
    let n = conn
        .execute(
            "UPDATE other_mods SET attachment_user = ?2 WHERE id = ?1",
            rusqlite::params![id, cleaned],
        )
        .map_err(|e| e.to_string())?;
    if n == 0 {
        return Err(crate::errors::MOD_NOT_FOUND.to_string());
    }
    Ok(())
}

/// Dossier de bibliothèque d'un mod « autre », résolu depuis l'overlay — le
/// pendant de `library::folder_path` pour ce type d'entrée.
///
/// **Le dossier de contenu peut ne pas exister**, et l'entrée est valide quand
/// même : `import_other` range en `BesideMod` (§4.5.2), donc une livraison
/// réduite à un document part **entièrement** en ressources et ne crée jamais
/// `<lib>/others/<id>/`. Cas réel, l'archive `_RSS_Settings` : son
/// `READ ME.pdf` de racine, que rien ne rattachait à l'app livrée à côté,
/// devenait une entrée « autre mod » dont « ouvrir le dossier » répondait
/// « mod introuvable » — alors que le PDF était bel et bien en bibliothèque,
/// sous `resources/others/<id>/`.
///
/// On rend donc le dossier de contenu s'il existe, le dossier ressources
/// sinon. L'erreur reste réservée au cas où **aucun des deux** n'est là :
/// celui-là est une vraie perte.
pub fn folder_path(conn: &Connection, cfg: &AppConfig, id: &str) -> Result<PathBuf, String> {
    let m = overlay::get_other_mod(conn, id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::MOD_UNKNOWN)?;
    let library = cfg.library_path.as_deref();
    crate::libpath::resolve(library, &m.library_path)
        .filter(|d| d.is_dir())
        .or_else(|| library.map(|l| resources::resources_dir_for(l, "others", &[id])))
        .filter(|d| d.is_dir())
        .ok_or_else(|| crate::errors::MOD_NOT_FOUND.to_string())
}

/// Dossier des ressources d'un « autre mod » (§4.5.2) : mêmes annexes qu'un
/// mod voiture/circuit ou une app, mais un « autre mod » n'a pas de dossier
/// de mod dont dériver `origin` — toutes ses ressources viennent de
/// `resources/others/<id>/` (`import_other` les y range en `BesideMod`).
pub fn resources_dir(conn: &Connection, cfg: &AppConfig, id: &str) -> Result<PathBuf, String> {
    overlay::get_other_mod(conn, id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::MOD_UNKNOWN)?;
    let library = cfg.library_path.as_ref().ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    Ok(resources::resources_dir_for(library, "others", &[id]))
}

pub fn set_priority(conn: &Connection, id: &str, priority: bool) -> Result<(), String> {
    overlay::set_other_priority(conn, id, priority).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Serialize)]
pub struct ActivateOtherResult {
    pub junctions: usize,
    pub warnings: Vec<String>,
}

/// What laying an "other" mod carries down its tree: the mod, where it goes,
/// and what it has laid or had to leave so far.
struct Placement<'a> {
    conn: &'a Connection,
    cfg: &'a AppConfig,
    /// The stored tree's root: what a path is relative to in the game.
    root: &'a Path,
    ac: &'a Path,
    mine_id: &'a str,
    mine_priority: bool,
    others: &'a [OtherModRow],
    junctions: Vec<String>,
    warnings: Vec<String>,
}

impl Placement<'_> {
    /// Pose une jonction à `current`'s enfants, en descendant tant que
    /// l'emplacement AC correspondant existe déjà (vrai dossier). S'arrête et
    /// jonctionne dès qu'un emplacement est libre. Un fichier isolé dont le
    /// dossier parent existe déjà réellement est posé par lien fichier ; s'il vise
    /// un fichier déjà présent, il le **remplace après sauvegarde** (§4.5.4) — et
    /// seulement si son exemplaire est plus récent.
    fn place(&mut self, current: &Path) {
        let Ok(entries) = std::fs::read_dir(current) else {
            return;
        };
        for e in entries.flatten() {
            let p = e.path();
            let Ok(rel) = p.strip_prefix(self.root) else { continue };
            // Même refus que pour les ajouts au jeu (§4.5.3) : un « autre mod »
            // dont le chemin n'est pas un chemin de jeu reste en bibliothèque
            // plutôt que d'être jonctionné à la racine de l'install.
            //
            // Le test diffère selon qu'on regarde un dossier ou un fichier. En
            // descendant, `content` seul est un début de chemin valide alors que
            // ce n'en est pas encore un ; un fichier, lui, doit désigner un chemin
            // complet — d'où `leads_into_game` d'un côté, `is_ac_relative` de
            // l'autre.
            let acceptable = if p.is_dir() {
                crate::acpath::leads_into_game(rel)
            } else {
                crate::acpath::is_ac_relative(rel)
            };
            if !acceptable {
                log::warn!("place {}: {} is not an AC path, skipped", self.mine_id, rel.display());
                self.warnings
                    .push(format!("{} : hors chemin de jeu, non posé", rel.display()));
                continue;
            }
            let target = self.ac.join(rel);
            if p.is_dir() {
                self.place_dir(&p, rel, &target);
            } else {
                self.place_file(&p, rel, &target);
            }
        }
    }

    /// Fichier isolé : posé par lien fichier si son dossier parent existe déjà
    /// (vrai dossier ou tout juste jonctionné). Un fichier déjà présent à cet
    /// emplacement n'est plus sauté en silence — il est remplacé après
    /// sauvegarde de l'original (§4.5.4), sous la même condition que partout
    /// ailleurs : seul un exemplaire plus récent prend la place de ce qui tourne
    /// déjà.
    fn place_file(&mut self, src: &Path, rel: &Path, target: &Path) {
        let mine_id = self.mine_id;
        if !target.parent().is_some_and(|p| p.exists()) {
            log::warn!(
                "place {mine_id} {}: parent dir missing at {}",
                rel.display(),
                target.display()
            );
            self.warnings
                .push(format!("{} : dossier parent introuvable", rel.display()));
            return;
        }
        // Laid by this mod already (a profile applied over an active one): the
        // same file reads as "not older" below, and leaving it out of the list
        // would leave it in the game for good.
        let mine = self
            .others
            .iter()
            .any(|o| o.id == mine_id && o.is_active && o.junctions.iter().any(|j| Path::new(j) == target));
        if mine && crate::extras::is_still_ours(src, target) {
            self.record(Ok(()), rel, target);
            return;
        }
        if target.exists() {
            // Même exception qu'aux ajouts au jeu (§4.6ter) : une pose que
            // l'utilisateur a explicitement autorisée ne se laisse pas
            // refuser par une date. La sauvegarde, elle, reste obligatoire.
            let forced = overlay::is_forced_extra(self.conn, mine_id, &target.to_string_lossy());
            if !forced && !crate::gamebackup::is_newer(src, target) {
                log::warn!(
                    "place {mine_id} {}: target exists and is not older, left alone",
                    rel.display()
                );
                return;
            }
            // `protect` refuse s'il n'a pas pu sécuriser l'original : alors
            // on ne touche à rien, plutôt que d'altérer sans filet.
            if !crate::gamebackup::protect(self.conn, self.cfg, target) {
                self.warnings
                    .push(format!("{} : sauvegarde impossible, non remplacé", rel.display()));
                return;
            }
            if let Err(e) = std::fs::remove_file(target) {
                log::warn!("place {mine_id} {}: {e}", rel.display());
                return;
            }
        }
        let laid = activation::create_file_link(target, src);
        self.record(laid, rel, target);
    }

    /// A folder: a junction where the game has nothing, the priority settling
    /// a place another "other" mod holds (§7.3), and a real folder never
    /// touched — the descent goes on below it.
    fn place_dir(&mut self, src: &Path, rel: &Path, target: &Path) {
        if !target.exists() {
            let laid = activation::create_junction(target, src);
            self.record(laid, rel, target);
        } else if activation::is_junction(target) {
            // Emplacement déjà pris par un autre mod « autre » actif : la
            // priorité tranche (le mod prioritaire gagne, §7.3).
            let holder = self
                .others
                .iter()
                .find(|o| o.id != self.mine_id && o.is_active && o.junctions.iter().any(|j| Path::new(j) == target));
            let take = holder.map(|h| self.mine_priority || !h.is_priority).unwrap_or(true);
            if take {
                let _ = activation::remove_junction(target);
                let laid = activation::create_junction(target, src);
                self.record(laid, rel, target);
            } else {
                self.warnings
                    .push(format!("{} : emplacement pris par un mod prioritaire", rel.display()));
            }
        } else {
            // Vrai dossier existant, jamais touché (garde-fou) : on essaie de
            // se glisser plus profond, dans un sous-dossier qui n'existe pas.
            self.place(src);
        }
    }

    /// What a link attempt leaves: the path to remove at deactivation, or why
    /// it could not be laid.
    fn record(&mut self, laid: Result<(), String>, rel: &Path, target: &Path) {
        match laid {
            Ok(()) => self.junctions.push(target.to_string_lossy().into_owned()),
            Err(err) => self.warnings.push(format!("{} : {err}", rel.display())),
        }
    }
}

/// Active un mod « autre » par junction (§7.3). Best-effort et partiel par
/// nature : ce qui ne peut pas être posé sans toucher un vrai dossier ou un
/// fichier isolé existant est simplement signalé, pas forcé.
pub fn activate_other(conn: &Connection, cfg: &AppConfig, id: &str) -> Result<ActivateOtherResult, String> {
    let m = overlay::get_other_mod(conn, id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::MOD_UNKNOWN)?;
    // Without its files (ESPACE§5.6), there is nothing to lay.
    if m.is_skeleton() {
        return Err(crate::errors::CONTENT_FREED.into());
    }
    let ac = cfg.ac_install_path.as_ref().ok_or(crate::errors::AC_NOT_CONFIGURED)?;
    let others = overlay::list_other_mods(conn).map_err(|e| e.to_string())?;

    // Emballage de l'auteur traversé, même raison que `relative_files` : les
    // entrées importées avant le correctif le portent encore dans leur arbre
    // stocké, et `place` refuserait tout (`NFS_…` n'est pas un chemin de jeu).
    let src = crate::libpath::resolve(cfg.library_path.as_deref(), &m.library_path)
        .map(|d| crate::acpath::effective_root(&d))
        .ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    let mut placement = Placement {
        conn,
        cfg,
        root: &src,
        ac,
        mine_id: id,
        mine_priority: m.is_priority,
        others: &others,
        junctions: Vec::new(),
        warnings: Vec::new(),
    };
    placement.place(&src);
    let Placement {
        junctions, warnings, ..
    } = placement;

    overlay::set_other_active(conn, id, true, &junctions).map_err(|e| e.to_string())?;
    Ok(ActivateOtherResult {
        junctions: junctions.len(),
        warnings,
    })
}

/// Désactive un mod « autre » : retire exactement ce qui a été posé à sa
/// dernière activation.
///
/// What cannot be taken out (a file the game holds open) stays on record and
/// the mod stays active: a hardlink forgotten here reads as a game file, and
/// nothing would ever remove it.
pub fn deactivate_other(conn: &Connection, cfg: &AppConfig, id: &str) -> Result<(), String> {
    let m = overlay::get_other_mod(conn, id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::MOD_UNKNOWN)?;
    let root = crate::libpath::resolve(cfg.library_path.as_deref(), &m.library_path)
        .map(|d| crate::acpath::effective_root(&d));
    let mut left = Vec::new();
    for j in &m.junctions {
        let path = Path::new(j);
        if let Err(e) = take_back(cfg, root.as_deref(), path) {
            log::warn!("take_back {}: {e}", path.display());
            left.push(j.clone());
            continue;
        }
        // Si ce chemin était un fichier du jeu que ce mod avait remplacé,
        // l'original revient (§4.5.4). No-op sur une simple addition.
        crate::gamebackup::restore(conn, path);
    }
    if !left.is_empty() {
        overlay::set_other_active(conn, id, true, &left).map_err(|e| e.to_string())?;
        return Err(crate::errors::LAID_FILE_IN_USE.into());
    }
    overlay::set_other_active(conn, id, false, &[]).map_err(|e| e.to_string())
}

/// Takes one laid path out of the game. A link proves itself
/// (`remove_junction`); a hardlinked or copied file reads as any game file, so
/// it goes only while it still is the library's (`extras::is_still_ours`):
/// rewritten since by another tool, it stays, and that is no error.
fn take_back(cfg: &AppConfig, root: Option<&Path>, path: &Path) -> Result<(), String> {
    if activation::is_junction(path) {
        return activation::remove_junction(path);
    }
    if !path.is_file() {
        return Ok(());
    }
    let source = cfg
        .ac_install_path
        .as_ref()
        .and_then(|ac| path.strip_prefix(ac).ok())
        .zip(root)
        .map(|(rel, root)| root.join(rel));
    if !source.is_some_and(|src| crate::extras::is_still_ours(&src, path)) {
        log::warn!("take_back {}: no longer the mod's file, left alone", path.display());
        return Ok(());
    }
    std::fs::remove_file(path).map_err(|e| e.to_string())
}

/// Supprime un mod « autre » : désactive (retire ses jonctions) puis efface
/// ses fichiers stockés et son entrée overlay.
pub fn delete_other(conn: &Connection, cfg: &AppConfig, id: &str) -> Result<(), String> {
    let m = overlay::get_other_mod(conn, id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::MOD_UNKNOWN)?;
    // Not deleted while one of its files is stuck in the game: the library
    // copy is what proves that file ours.
    deactivate_other(conn, cfg, id)?;
    if let Some(dir) = crate::libpath::resolve(cfg.library_path.as_deref(), &m.library_path) {
        let _ = std::fs::remove_dir_all(dir);
    }
    overlay::delete_other_mod(conn, id).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The listing on a plain connection - `list_others_shared`, lock aside.
    fn list_others(conn: &Connection, cfg: &AppConfig) -> rusqlite::Result<Vec<OtherModCard>> {
        let (rows, index) = others_base(conn)?;
        Ok(others_from_disk(cfg, rows, &index))
    }

    /// REFONTE§11: a folder laid as one junction says how many files it brings.
    /// Listed like a file, `textures` read as if nothing in it had been taken.
    #[test]
    fn a_folder_laid_as_one_link_says_how_many_files_it_brings() {
        let mine: HashSet<PathBuf> = [
            "extension/a.ini",
            "extension/textures/1.dds",
            "extension/textures/sub/2.dds",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        let ac = Path::new("C:/ac");
        let of = |p: &str| placed_path(ac, &ac.join(p).to_string_lossy(), &mine);
        assert_eq!(of("extension/textures").folder_files, Some(2), "every file below it");
        assert_eq!(of("extension/a.ini").folder_files, None, "a file is a file");
        assert_eq!(
            of("extension/textures").path,
            "extension/textures",
            "relative to the game"
        );
    }

    /// Règle : un `.kn5` qui a déjà une destination dans le jeu n'est pas
    /// déplacé — et n'est même pas ouvert, ce qui évite un parsing par modèle
    /// de voiture sur un pack qui en contient dix.
    #[test]
    fn a_model_already_bound_for_the_game_is_not_relocated() {
        let base = crate::testutil::temp_dir("others-relocate-bound");
        let kept = base.join("content").join("cars").join("x").join("model.kn5");
        std::fs::create_dir_all(kept.parent().unwrap()).expect("arbo");
        std::fs::write(&kept, b"x").expect("écriture");

        relocate_driver_models(&base);

        assert!(kept.is_file(), "le modèle de la voiture n'a pas bougé");
        assert!(
            !base.join("content").join("driver").exists(),
            "et aucun dossier de pilote n'a été inventé"
        );
    }

    /// §4.6: a bare `texture/` of outfits sent whole as an "other mod" lands
    /// in `content/texture/`; a `texture/` holding anything else stays put.
    #[test]
    fn a_bare_wardrobe_folder_moves_to_content_texture() {
        let base = crate::testutil::temp_dir("others-relocate-wardrobe");
        std::fs::create_dir_all(base.join("texture").join("crew_brand").join("mnba")).unwrap();

        relocate_bare_wardrobe(&base);

        assert!(
            base.join("content")
                .join("texture")
                .join("crew_brand")
                .join("mnba")
                .is_dir(),
            "the outfit is where AC reads it"
        );
        assert!(!base.join("texture").exists(), "nothing left at the root");

        let other = crate::testutil::temp_dir("others-relocate-texture-other");
        std::fs::create_dir_all(other.join("texture").join("something")).unwrap();
        relocate_bare_wardrobe(&other);
        assert!(
            other.join("texture").join("something").is_dir(),
            "not an outfit, not moved"
        );
    }

    /// Règle : un `.kn5` isolé qui n'est pas un mannequin reste où il est.
    /// C'est la moitié qui protège — sans elle, tout `.kn5` traînant à la
    /// racine d'un « autre mod » partirait dans `content/driver`.
    #[test]
    fn a_loose_model_that_is_not_a_driver_stays_put() {
        let base = crate::testutil::temp_dir("others-relocate-loose");
        let loose = base.join("something.kn5");
        std::fs::write(&loose, b"not a kn5 at all").expect("écriture");

        relocate_driver_models(&base);

        assert!(loose.is_file(), "illisible, donc pas un mannequin, donc intouché");
    }

    fn make_tree(root: &Path, files: &[&str]) {
        for f in files {
            let p = root.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, b"x").unwrap();
        }
    }

    #[test]
    fn every_rule_category_is_a_tab_and_every_tab_has_a_rule() {
        // Les deux listes sont séparées (ordre de spécificité vs ordre des
        // onglets) : ce test est ce qui les empêche de diverger — une règle
        // dont la catégorie n'a pas d'onglet range des mods dans le vide.
        for (cat, _) in CATEGORY_RULES {
            assert!(CATEGORY_ORDER.contains(cat), "{cat} : règle sans onglet");
        }
        for cat in CATEGORY_ORDER {
            assert!(
                *cat == OTHER_CATEGORY || CATEGORY_RULES.iter().any(|(c, _)| c == cat),
                "{cat} : onglet qu'aucune règle n'alimente"
            );
        }
    }

    #[test]
    fn a_file_falls_in_the_most_specific_category_that_matches_it() {
        // `extension/textures/` est réclamé par deux règles ; la plus précise
        // gagne, sinon toute texture CSP passerait pour une config CSP.
        assert_eq!(category_of(Path::new("extension/textures/lut.dds")), "textures");
        assert_eq!(category_of(Path::new("extension/config/cars/x.ini")), "extension");

        assert_eq!(category_of(Path::new("content/fonts/aria.txt")), "fonts");
        assert_eq!(category_of(Path::new("content/driver/driver_501.kn5")), "driver");
        assert_eq!(category_of(Path::new("content/texture/sky.dds")), "textures");
        assert_eq!(category_of(Path::new("content/weather/sol/x.ini")), "weather");
        assert_eq!(category_of(Path::new("system/cfg/ppfilters/natural.ini")), "ppfilters");

        // AC écrit `objects3D` avec une majuscule, les auteurs de mods pas
        // toujours : la comparaison est insensible à la casse.
        assert_eq!(category_of(Path::new("content/objects3D/pitcrew.kn5")), "objects3d");
        assert_eq!(category_of(Path::new("content/objects3d/pitcrew.kn5")), "objects3d");

        // Le préfixe seul désigne le dossier, jamais un fichier dedans.
        assert_eq!(category_of(Path::new("content/fonts")), OTHER_CATEGORY);
        // Hors chemin de jeu (§4.5.3) : rangé, listé, mais dans « Autres ».
        assert_eq!(category_of(Path::new("MODS/patch/readme.txt")), OTHER_CATEGORY);
    }

    #[test]
    fn a_mod_is_listed_under_every_zone_it_touches() {
        // Un pack qui livre polices ET interface se cherche des deux côtés :
        // le ranger sous sa moitié la plus grosse perdrait l'autre.
        let files: HashSet<PathBuf> = ["content/gui/flags/fr.png", "content/fonts/aria.txt"]
            .iter()
            .map(PathBuf::from)
            .collect();
        assert_eq!(
            categories_of(&files),
            vec!["gui".to_string(), "fonts".to_string()],
            "les deux zones, dans l'ordre des onglets"
        );

        // Une livraison partie entièrement en ressources n'a aucun fichier
        // stocké (§4.5.2) — elle reste listée, sous « Autres ».
        assert_eq!(categories_of(&HashSet::new()), vec![OTHER_CATEGORY.to_string()]);

        // Le dossier `extension/` d'UNE VOITURE est une config CSP, pas un
        // mod non reconnu : c'est le cas des configs qui baissent le volume
        // d'un mod de son, signalé à l'usage.
        let per_car: HashSet<PathBuf> = ["content/cars/ks_lamborghini_huracan_performante/extension/ext_config.ini"]
            .iter()
            .map(PathBuf::from)
            .collect();
        assert_eq!(categories_of(&per_car), vec!["extension".to_string()]);
        let per_track: HashSet<PathBuf> = ["content/tracks/la_canyons/extension/ext_config.ini"]
            .iter()
            .map(PathBuf::from)
            .collect();
        assert_eq!(categories_of(&per_track), vec!["extension".to_string()]);
        // Le joker ne mange pas une voiture entière pour autant : un fichier
        // posé DANS la voiture mais hors de son `extension/` n'est pas une
        // config.
        let skin: HashSet<PathBuf> = ["content/cars/ks_alfa_giulia_qv/skins/chp_unit_118/livery.png"]
            .iter()
            .map(PathBuf::from)
            .collect();
        assert_eq!(categories_of(&skin), vec![OTHER_CATEGORY.to_string()]);
    }

    #[test]
    fn other_id_keeps_the_leftover_label_and_strips_only_archive_extensions() {
        // Bug réel (§7.3) : `other_id` découpait au dernier point via
        // `Path::file_stem`, donc `<archive>.rar__<label>` perdait son label —
        // tous les restes d'une archive partageaient un id et s'annulaient.
        assert_eq!(
            other_id("RSS_Lanzo.rar__content\\driver"),
            "RSS_Lanzo.rar__content_driver",
            "le label du reste survit, séparateurs assainis"
        );
        assert_ne!(
            other_id("RSS_Lanzo.rar__content\\driver"),
            other_id("RSS_Lanzo.rar__system"),
            "deux restes de la même archive ne partagent jamais un id"
        );
        assert_ne!(
            other_id("Pack.rar__driver"),
            other_id("Pack.rar__content\\driver"),
            "deux restes homonymes dans des dossiers différents restent distincts"
        );

        // Extension d'archive : retirée (nom d'archive nu passé par l'import).
        assert_eq!(other_id("MyShaderMod.zip"), "MyShaderMod");
        assert_eq!(other_id("Pack.7z"), "Pack");
        assert_eq!(other_id("Pack.RAR"), "Pack", "insensible à la casse");

        // Toute autre extension appartient au nom : un dossier `mod.v2` ne
        // devient pas `mod`, deux versions ne se confondent pas.
        assert_eq!(other_id("mod.v2"), "mod.v2");
        assert_eq!(other_id("Settings_24-10-25"), "Settings_24-10-25");
        assert_ne!(other_id("mod.v2"), other_id("mod.v3"));
    }

    #[test]
    fn an_other_mod_replaces_a_game_file_and_gives_it_back() {
        // §4.5.4 : un mod « autre » qui vise un fichier existant du jeu ne doit
        // plus être sauté en silence — c'est ce qui installait à moitié les
        // mods façon CMRT (`content/gui/…`) sans que rien ne le dise. L'original
        // part en sauvegarde et revient à la désactivation.
        let base = crate::testutil::temp_dir("other-replace");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        // `content/gui/` existe déjà côté AC, avec un fichier Kunos dedans.
        let kunos = ac.join("content").join("gui").join("logo.png");
        std::fs::create_dir_all(kunos.parent().unwrap()).unwrap();
        std::fs::write(&kunos, b"KUNOS-LOGO").unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };

        let src = base.join("src").join("HudMod");
        make_tree(&src, &["content/gui/logo.png"]);
        std::fs::write(src.join("content").join("gui").join("logo.png"), b"MOD-LOGO").unwrap();
        // L'exemplaire du mod doit être le plus récent pour prendre la place.
        let t = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
        std::fs::File::options()
            .write(true)
            .open(src.join("content").join("gui").join("logo.png"))
            .unwrap()
            .set_modified(t)
            .unwrap();

        import_other(&conn, &library, "HudMod.zip", &src, true, ExtractionMode::InfoOnly).unwrap();
        let res = activate_other(&conn, &cfg, "HudMod").unwrap();
        assert_eq!(res.junctions, 1, "le fichier est bien posé");
        assert_eq!(std::fs::read(&kunos).unwrap(), b"MOD-LOGO", "le mod prend la place");
        assert!(
            crate::gamebackup::is_replaced(&conn, &kunos),
            "et le remplacement est tracé, pas silencieux"
        );

        deactivate_other(&conn, &cfg, "HudMod").unwrap();
        assert_eq!(
            std::fs::read(&kunos).unwrap(),
            b"KUNOS-LOGO",
            "l'original du jeu revient à la désactivation"
        );
        assert!(!crate::gamebackup::is_replaced(&conn, &kunos));
    }

    #[test]
    fn an_older_other_mod_file_leaves_the_game_file_alone() {
        // Même arbitrage par date que partout : un exemplaire plus ancien ne
        // déloge pas ce qui tourne déjà, et ne crée aucune sauvegarde inutile.
        let base = crate::testutil::temp_dir("other-older");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        let kunos = ac.join("content").join("gui").join("logo.png");
        std::fs::create_dir_all(kunos.parent().unwrap()).unwrap();
        std::fs::write(&kunos, b"RECENT").unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };

        let src = base.join("src").join("OldHud");
        make_tree(&src, &["content/gui/logo.png"]);
        let t = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        std::fs::File::options()
            .write(true)
            .open(src.join("content").join("gui").join("logo.png"))
            .unwrap()
            .set_modified(t)
            .unwrap();

        import_other(&conn, &library, "OldHud.zip", &src, true, ExtractionMode::InfoOnly).unwrap();
        let res = activate_other(&conn, &cfg, "OldHud").unwrap();
        assert_eq!(res.junctions, 0, "rien posé : l'exemplaire du mod est plus ancien");
        assert_eq!(std::fs::read(&kunos).unwrap(), b"RECENT", "fichier du jeu intact");
        assert!(
            !crate::gamebackup::is_replaced(&conn, &kunos),
            "aucune sauvegarde inutile"
        );
    }

    /// Rule (§4.6ter): a placement the user explicitly authorised is not
    /// refused by a date — an older file of the mod does replace the game's —
    /// but the backup stays mandatory, and the original comes back.
    #[test]
    fn a_forced_file_replaces_even_a_newer_game_file_and_gives_it_back() {
        let base = crate::testutil::temp_dir("other-forced");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        let kunos = ac.join("content").join("gui").join("logo.png");
        std::fs::create_dir_all(kunos.parent().unwrap()).unwrap();
        std::fs::write(&kunos, b"RECENT").unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };

        let src = base.join("src").join("OldHud");
        make_tree(&src, &["content/gui/logo.png"]);
        std::fs::write(src.join("content").join("gui").join("logo.png"), b"MOD-LOGO").unwrap();
        let t = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        std::fs::File::options()
            .write(true)
            .open(src.join("content").join("gui").join("logo.png"))
            .unwrap()
            .set_modified(t)
            .unwrap();

        import_other(&conn, &library, "OldHud.zip", &src, true, ExtractionMode::InfoOnly).unwrap();
        overlay::mark_forced_extra(&conn, "OldHud", &kunos.to_string_lossy()).unwrap();
        let res = activate_other(&conn, &cfg, "OldHud").unwrap();
        assert_eq!(res.junctions, 1, "forced: laid despite being older");
        assert_eq!(
            std::fs::read(&kunos).unwrap(),
            b"MOD-LOGO",
            "the mod's file is in place"
        );
        assert!(
            crate::gamebackup::is_replaced(&conn, &kunos),
            "the original went to the backup first"
        );

        deactivate_other(&conn, &cfg, "OldHud").unwrap();
        assert_eq!(std::fs::read(&kunos).unwrap(), b"RECENT", "the game's file comes back");
    }

    /// Rule (§4.5.3): what is not a game path stays in the library instead of
    /// being laid at the root of the install — a folder as well as a file —
    /// and says so, while the rest of the mod is still laid.
    #[test]
    fn what_is_not_a_game_path_is_reported_and_never_laid_at_the_install_root() {
        let base = crate::testutil::temp_dir("other-not-game-path");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content").join("gui").join("flags")).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };

        let src = base.join("src").join("Flags");
        make_tree(&src, &["content/gui/flags/new_flag.png"]);
        import_other(&conn, &library, "Flags.zip", &src, true, ExtractionMode::InfoOnly).unwrap();
        // Entries imported before the import learnt to sort them out still
        // carry such things in their stored tree.
        let row = overlay::get_other_mod(&conn, "Flags").unwrap().unwrap();
        let stored = crate::libpath::resolve(Some(&library), &row.library_path).unwrap();
        make_tree(&stored, &["stray/notes.txt"]);

        let res = activate_other(&conn, &cfg, "Flags").unwrap();
        assert_eq!(res.junctions, 1, "the game file is laid all the same");
        assert!(
            ac.join("content/gui/flags/new_flag.png").is_file(),
            "the legit file reached the game"
        );
        assert!(!ac.join("stray").exists(), "nothing laid at the install root");
        assert_eq!(
            res.warnings.len(),
            1,
            "the refused folder is reported: {:?}",
            res.warnings
        );
    }

    #[test]
    fn import_and_activate_new_gap() {
        let base = crate::testutil::temp_dir("other");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(&ac).unwrap();
        // AC déjà installé, avec sa propre arborescence extension/config/tracks/
        // (comme une vraie install CSP) — seul le sous-dossier "newtrack" manque.
        std::fs::create_dir_all(ac.join("extension").join("config").join("tracks")).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };

        // Mod « autre » : un nouveau sous-dossier de config CSP inexistant côté AC.
        let src = base.join("src").join("MyShaderMod");
        make_tree(&src, &["extension/config/tracks/newtrack/track.ini"]);

        let imported = import_other(&conn, &library, "MyShaderMod.zip", &src, true, ExtractionMode::InfoOnly).unwrap();
        assert_eq!(imported.id, "MyShaderMod");
        assert!(overlay::other_exists(&conn, "MyShaderMod").unwrap());

        let res = activate_other(&conn, &cfg, "MyShaderMod").unwrap();
        assert_eq!(
            res.junctions, 1,
            "un seul dossier à jonctionner (le plus haut gap libre)"
        );
        assert!(res.warnings.is_empty());
        assert!(activation::is_junction(
            &ac.join("extension").join("config").join("tracks").join("newtrack")
        ));
        assert!(
            ac.join("extension/config/tracks/newtrack/track.ini").is_file(),
            "contenu visible via la jonction"
        );

        deactivate_other(&conn, &cfg, "MyShaderMod").unwrap();
        assert!(!ac
            .join("extension")
            .join("config")
            .join("tracks")
            .join("newtrack")
            .exists());
    }

    /// A mod laying one file, `content/gui/flags/new_flag.png`, active.
    fn flag_mod(base: &Path) -> (Connection, AppConfig, PathBuf) {
        let (library, ac) = (base.join("library"), base.join("ac"));
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content/gui/flags")).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let src = base.join("src").join("Flags");
        make_tree(&src, &["content/gui/flags/new_flag.png"]);
        import_other(&conn, &library, "Flags.zip", &src, true, ExtractionMode::InfoOnly).unwrap();
        activate_other(&conn, &cfg, "Flags").unwrap();
        let laid = ac.join("content").join("gui").join("flags").join("new_flag.png");
        assert!(laid.is_file(), "precondition: laid");
        (conn, cfg, laid)
    }

    /// Golden rule 5: a laid file another tool rewrote since is no longer
    /// ours to delete.
    #[test]
    fn a_laid_file_rewritten_by_another_tool_stays_at_deactivation() {
        let base = crate::testutil::temp_dir("other-rewritten");
        let (conn, cfg, laid) = flag_mod(&base);
        std::fs::remove_file(&laid).unwrap();
        std::fs::write(&laid, b"written by someone else").unwrap();

        deactivate_other(&conn, &cfg, "Flags").unwrap();
        assert_eq!(std::fs::read(&laid).unwrap(), b"written by someone else");
    }

    /// A file the game holds open cannot go: the mod stays active with that
    /// file on record, its library copy kept, and a later try takes it out.
    #[cfg(windows)]
    #[test]
    fn a_file_held_open_stays_on_record() {
        use std::os::windows::fs::OpenOptionsExt;
        let base = crate::testutil::temp_dir("other-held");
        let (conn, cfg, laid) = flag_mod(&base);
        // share_mode without FILE_SHARE_DELETE, as a game reading it.
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&laid)
            .unwrap();

        assert_eq!(
            delete_other(&conn, &cfg, "Flags").unwrap_err(),
            crate::errors::LAID_FILE_IN_USE
        );
        let row = overlay::get_other_mod(&conn, "Flags").unwrap().unwrap();
        assert!(row.is_active && row.junctions.len() == 1, "still on record");

        drop(held);
        deactivate_other(&conn, &cfg, "Flags").unwrap();
        assert!(!laid.exists(), "gone once released");
    }

    /// Activated again while active (a profile applied): the file stays
    /// known, or nothing would ever take it out of the game.
    #[test]
    fn a_file_laid_twice_still_comes_off() {
        let base = crate::testutil::temp_dir("other-twice");
        let (conn, cfg, laid) = flag_mod(&base);
        activate_other(&conn, &cfg, "Flags").unwrap();

        deactivate_other(&conn, &cfg, "Flags").unwrap();
        assert!(!laid.exists(), "taken out of the game");
        assert!(
            base.join("library/others/Flags/content/gui/flags/new_flag.png")
                .is_file(),
            "the library keeps its file"
        );
    }

    #[test]
    fn isolated_file_added_to_existing_real_folder_via_file_link() {
        // Cas réel (mods style CMRT) : le mod n'ajoute qu'un fichier dans un
        // dossier qui existe déjà côté AC (ex. content/gui/flags/) — jamais
        // un "gap" (le dossier existe), donc avant ce correctif silencieusement
        // ignoré (warning, jamais posé) même sans rien écraser.
        let base = crate::testutil::temp_dir("other-file-link");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        // Dossier AC déjà réel, avec un fichier stock existant à côté.
        std::fs::create_dir_all(ac.join("content").join("gui").join("flags")).unwrap();
        std::fs::write(
            ac.join("content").join("gui").join("flags").join("checkered.png"),
            b"STOCK",
        )
        .unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };

        // Mod « autre » : un seul nouveau fichier, pure addition, rien d'écrasé.
        let src = base.join("src").join("CMRT_Flags");
        make_tree(&src, &["content/gui/flags/new_flag.png"]);

        import_other(&conn, &library, "CMRT_Flags.zip", &src, true, ExtractionMode::InfoOnly).unwrap();
        let res = activate_other(&conn, &cfg, "CMRT_Flags").unwrap();
        assert_eq!(res.junctions, 1, "le fichier isolé est posé, pas seulement signalé");
        assert!(res.warnings.is_empty(), "pas de warning : pure addition");

        let target = ac.join("content").join("gui").join("flags").join("new_flag.png");
        assert!(
            !activation::is_junction(&target),
            "posé en hardlink, sans mode développeur"
        );
        assert_eq!(std::fs::read(&target).unwrap(), b"x", "contenu visible via le lien");

        // Le fichier stock existant, lui, n'a jamais été touché.
        assert_eq!(
            std::fs::read(ac.join("content").join("gui").join("flags").join("checkered.png")).unwrap(),
            b"STOCK"
        );

        deactivate_other(&conn, &cfg, "CMRT_Flags").unwrap();
        assert!(!target.exists(), "lien retiré à la désactivation");
        assert!(
            ac.join("content")
                .join("gui")
                .join("flags")
                .join("checkered.png")
                .is_file(),
            "fichier stock toujours intact après désactivation"
        );
    }

    #[test]
    fn priority_wins_shared_gap() {
        let base = crate::testutil::temp_dir("other-prio");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(&ac).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };

        let src_a = base.join("src").join("ModA");
        make_tree(&src_a, &["extension/config/tracks/shared/track.ini"]);
        std::fs::write(src_a.join("extension/config/tracks/shared/track.ini"), b"A").unwrap();
        let src_b = base.join("src").join("ModB");
        make_tree(&src_b, &["extension/config/tracks/shared/track.ini"]);
        std::fs::write(src_b.join("extension/config/tracks/shared/track.ini"), b"B").unwrap();

        import_other(&conn, &library, "ModA.zip", &src_a, true, ExtractionMode::InfoOnly).unwrap();
        import_other(&conn, &library, "ModB.zip", &src_b, true, ExtractionMode::InfoOnly).unwrap();
        overlay::set_other_priority(&conn, "ModB", true).unwrap();

        activate_other(&conn, &cfg, "ModA").unwrap();
        let target = ac.join("extension").join("config").join("tracks").join("shared");
        assert_eq!(std::fs::read_to_string(target.join("track.ini")).unwrap(), "A");

        // ModB (prioritaire) prend le dessus sur l'emplacement disputé.
        let res_b = activate_other(&conn, &cfg, "ModB").unwrap();
        assert_eq!(res_b.junctions, 1);
        assert_eq!(std::fs::read_to_string(target.join("track.ini")).unwrap(), "B");

        // ModA (non prioritaire) ne peut pas reprendre l'emplacement à ModB.
        let res_a2 = activate_other(&conn, &cfg, "ModA").unwrap();
        assert_eq!(res_a2.junctions, 0);
        assert!(!res_a2.warnings.is_empty());
        assert_eq!(
            std::fs::read_to_string(target.join("track.ini")).unwrap(),
            "B",
            "ModB garde la main"
        );
    }

    #[test]
    fn conflict_detection_between_others() {
        let base = crate::testutil::temp_dir("other-conflict");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();

        let src_a = base.join("src").join("ModA");
        make_tree(&src_a, &["extension/config/x.ini", "extension/config/only_a.ini"]);
        let src_b = base.join("src").join("ModB");
        make_tree(&src_b, &["extension/config/x.ini"]);

        import_other(&conn, &library, "ModA.zip", &src_a, true, ExtractionMode::InfoOnly).unwrap();
        import_other(&conn, &library, "ModB.zip", &src_b, true, ExtractionMode::InfoOnly).unwrap();

        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let cards = list_others(&conn, &cfg).unwrap();
        let a = cards.iter().find(|c| c.row.id == "ModA").unwrap();
        assert_eq!(a.conflicts.len(), 1);
        assert_eq!(a.conflicts[0].other_id, "ModB");
        assert_eq!(a.conflicts[0].count, 1, "un seul fichier commun (x.ini)");
    }

    /// The listing behind `list_other_mods` reads the base first, then walks
    /// the files with the lock released: it must build exactly the cards of a
    /// listing on a plain connection - conflicts included, which compare the
    /// mods' files.
    #[test]
    fn listing_on_the_shared_base_matches_listing_on_a_connection() {
        let base = crate::testutil::temp_dir("others-shared");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let src_a = base.join("src").join("ModA");
        make_tree(&src_a, &["extension/config/x.ini", "extension/config/only_a.ini"]);
        let src_b = base.join("src").join("ModB");
        make_tree(&src_b, &["extension/config/x.ini"]);
        import_other(&conn, &library, "ModA.zip", &src_a, true, ExtractionMode::InfoOnly).unwrap();
        import_other(&conn, &library, "ModB.zip", &src_b, true, ExtractionMode::InfoOnly).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };

        let expected = serde_json::to_value(list_others(&conn, &cfg).unwrap()).unwrap();
        let db = overlay::Db(std::sync::Mutex::new(conn));
        let shared = serde_json::to_value(list_others_shared(&db, &cfg).unwrap()).unwrap();
        assert_eq!(shared.as_array().map(Vec::len), Some(2), "both mods listed");
        assert_eq!(shared, expected, "same cards, conflicts included");
    }

    #[test]
    fn others_report_files_landing_in_cm_managed_folders() {
        // §4.5.3/§7.3 : un pack multi-mods dont les configs CSP ne se rattachent
        // à aucune voiture atterrit en « autre mod ». Le signalement « zone
        // Content Manager » ne peut donc pas vivre seulement dans « Ajouts au
        // jeu » — les deux mécanismes posent dans le même jeu.
        let base = crate::testutil::temp_dir("other-managed");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();

        let src = base.join("src").join("Pack");
        make_tree(
            &src,
            &[
                "extension/config/tracks/loaded/spa.ini",
                "extension/vao-patches/spa.vao-patch",
                // Hors zone auto-gérée : appartient bien au mod.
                "content/fonts/pack.png",
            ],
        );
        import_other(&conn, &library, "Pack.zip", &src, true, ExtractionMode::InfoOnly).unwrap();

        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let card = list_others(&conn, &cfg)
            .unwrap()
            .into_iter()
            .find(|c| c.row.id == "Pack")
            .unwrap();
        assert_eq!(
            card.externally_managed, 2,
            "la config et le vao-patch sont comptés, pas la font"
        );
    }

    #[test]
    fn an_entry_wrapped_by_its_author_still_reaches_the_game() {
        // Bug réel (NFS Tournament, A3DR Porsche) : l'archive emballe tout dans
        // un dossier à son nom. Les voitures étaient importées — `modscan`
        // descend l'emballage — mais `content/texture` et `content/fonts`
        // gardaient le segment et `place` les refusait, à juste titre. Les
        // fichiers restaient en bibliothèque sans jamais atteindre AC.
        //
        // Traversé à l'activation et pas seulement à l'import : une entrée déjà
        // en bibliothèque ne se répare pas autrement (§7.3, pas de mise à jour
        // d'un « autre mod » — un réimport est ignoré en silence).
        let base = crate::testutil::temp_dir("other-wrapped");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(ac.join("content").join("texture")).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();

        // Tel que l'ancien import l'a rangé : emballage inclus.
        let stored = library.join("others").join("NFS_Pack.7z__NFS_Pack_content_texture");
        make_tree(&stored, &["NFS_Pack/content/texture/crew_brand/logo.dds"]);
        overlay::insert_other_mod(
            &conn,
            "NFS_Pack.7z__NFS_Pack_content_texture",
            &crate::libpath::to_relative(Some(&library), &stored),
            Some("NFS_Pack.7z"),
            "2026-08-16T00:32:21+02:00",
        )
        .unwrap();

        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        activate_other(&conn, &cfg, "NFS_Pack.7z__NFS_Pack_content_texture").unwrap();

        assert!(
            ac.join("content").join("texture").join("crew_brand").exists(),
            "le dossier arrive à sa vraie place, sans le segment d'emballage"
        );
        assert!(
            !ac.join("NFS_Pack").exists(),
            "et rien ne se déverse à la racine de l'install"
        );

        // Les chemins comptés (conflits, zone CM) partent eux aussi de la vraie
        // racine, sinon ils ne ressembleraient à aucun chemin de jeu.
        let files = relative_files(&stored);
        assert!(
            files.contains(
                &PathBuf::from("content")
                    .join("texture")
                    .join("crew_brand")
                    .join("logo.dds")
            ),
            "chemin relatif compté depuis la racine réelle"
        );
    }

    #[test]
    fn folder_path_resolves_the_library_folder_of_an_other_mod() {
        // Le bouton « ouvrir le dossier » résout côté Rust, jamais depuis un
        // chemin reçu du front — c'est ce qui permet de garder fermé le scope
        // ACL du plugin `opener`.
        let base = crate::testutil::temp_dir("other-folder");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();

        let src = base.join("src").join("ShaderMod");
        make_tree(&src, &["system/shaders/x.fx"]);
        import_other(&conn, &library, "ShaderMod.zip", &src, true, ExtractionMode::InfoOnly).unwrap();

        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        assert_eq!(
            folder_path(&conn, &cfg, "ShaderMod").unwrap(),
            library.join("others").join("ShaderMod"),
            "le dossier de bibliothèque du mod"
        );
        assert!(
            folder_path(&conn, &cfg, "does_not_exist").is_err(),
            "un id inconnu ne renvoie pas un chemin inventé"
        );
    }

    #[test]
    fn folder_path_falls_back_to_resources_when_everything_went_there() {
        // Bug réel (`_RSS_Settings`) : une livraison réduite à un document part
        // entièrement en ressources (§4.5.2, rangement `BesideMod`), donc
        // `<lib>/others/<id>/` n'est jamais créé. « Ouvrir le dossier »
        // répondait « mod introuvable » alors que le PDF était en bibliothèque.
        let base = crate::testutil::temp_dir("other-folder-res");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();

        let src = base.join("src").join("JustAPdf");
        make_tree(&src, &["READ ME.pdf"]);
        import_other(&conn, &library, "JustAPdf.rar", &src, true, ExtractionMode::InfoOnly).unwrap();

        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        assert!(
            !library.join("others").join("JustAPdf").is_dir(),
            "rien n'est allé dans le dossier de contenu : tout était une annexe"
        );
        assert_eq!(
            folder_path(&conn, &cfg, "JustAPdf").unwrap(),
            resources::resources_dir_for(&library, "others", &["JustAPdf"]),
            "on ouvre le dossier ressources, là où le document est réellement"
        );
    }

    /// A library with two "other" mods aiming at the same file, the driver
    /// one wrapped in its author's folder, and an AC install.
    fn two_others(tag: &str) -> (crate::testutil::TempDir, std::path::PathBuf, Connection, AppConfig) {
        let base = crate::testutil::temp_dir(tag);
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(&ac).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac),
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let doll = base.join("src").join("Dolls");
        make_tree(&doll, &["Dolls v2/content/driver/ada.kn5"]);
        import_other(&conn, &library, "Dolls.7z", &doll, true, ExtractionMode::InfoOnly).unwrap();
        let rival = base.join("src").join("Rival");
        make_tree(&rival, &["content/driver/ada.kn5"]);
        import_other(&conn, &library, "Rival.7z", &rival, true, ExtractionMode::InfoOnly).unwrap();
        (base, library, conn, cfg)
    }

    /// Rule (ESPACE§5.6): an "other" mod without its files is listed as it was
    /// — its zones of the game read from its manifest, so a mannequin stays a
    /// mannequin —, lays nothing, and so conflicts with no one.
    #[test]
    fn an_other_mod_without_its_files_keeps_its_zones_and_conflicts_with_no_one() {
        let (_base, library, conn, cfg) = two_others("other-freed");
        let before = list_others(&conn, &cfg).unwrap();
        assert!(
            before.iter().all(|c| c.conflicts.len() == 1),
            "fixture: the two mods aim at the same mannequin"
        );
        crate::testutil::free_addon(
            &conn,
            "other_mods",
            "Dolls",
            &library.join("others").join("Dolls"),
            Some("Dolls.7z"),
        );

        let cards = list_others(&conn, &cfg).unwrap();
        let dolls = cards.iter().find(|c| c.row.id == "Dolls").unwrap();
        assert!(dolls.row.is_skeleton(), "the row says it has no files");
        assert_eq!(
            dolls.categories,
            vec!["driver"],
            "the manifest still says what it is, wrapper crossed"
        );
        assert_eq!(dolls.file_count, 1, "its files are counted from the manifest");
        assert!(dolls.conflicts.is_empty(), "a mod without files conflicts with no one");
        let rival = cards.iter().find(|c| c.row.id == "Rival").unwrap();
        assert!(rival.conflicts.is_empty(), "and no one conflicts with it");

        assert_eq!(
            activate_other(&conn, &cfg, "Dolls").err().as_deref(),
            Some(crate::errors::CONTENT_FREED),
            "nothing to lay: the guard refuses"
        );
        assert!(!overlay::get_other_mod(&conn, "Dolls").unwrap().unwrap().is_active);
    }

    /// Rule (ESPACE§5.6): importing the same archive again brings the files
    /// back into the same row — name, note and priority kept — instead of
    /// being ignored as an id already known.
    #[test]
    fn reimporting_its_archive_brings_an_other_mod_back_in_its_row() {
        let (base, library, conn, cfg) = two_others("other-refill");
        use crate::usermeta::{set_display_name, set_note, EntityKind};
        set_display_name(&conn, EntityKind::Other, "Dolls", Some("Ada")).unwrap();
        set_note(&conn, EntityKind::Other, "Dolls", Some("the good one")).unwrap();
        set_priority(&conn, "Dolls", true).unwrap();
        let folder = library.join("others").join("Dolls");
        crate::testutil::free_addon(&conn, "other_mods", "Dolls", &folder, Some("Dolls.7z"));
        let first = overlay::get_other_mod(&conn, "Dolls").unwrap().unwrap().imported_at;

        let back = import_other(
            &conn,
            &library,
            "Dolls.7z",
            &base.join("src").join("Dolls"),
            true,
            ExtractionMode::InfoOnly,
        )
        .expect("an id known without its files is not ignored");
        assert!(back.rehydrated, "the report says the files came back");
        assert_eq!(back.categories, vec!["driver"]);

        let row = overlay::get_other_mod(&conn, "Dolls").unwrap().unwrap();
        assert!(!row.is_skeleton(), "complete again");
        assert_eq!(row.display_name_user.as_deref(), Some("Ada"), "its name survived");
        assert_eq!(row.notes_user.as_deref(), Some("the good one"), "its note survived");
        assert!(row.is_priority, "its priority survived");
        assert!(row.imported_at > first, "dated from the files it just got (§7bis)");
        assert!(
            !folder.join(crate::skeleton::MANIFEST_NAME).exists(),
            "the manifest leaves with the state it described"
        );
        assert!(
            relative_files(&folder).contains(Path::new("content/driver/ada.kn5")),
            "the mannequin is back where the game reads it"
        );
        assert!(activate_other(&conn, &cfg, "Dolls").is_ok(), "and it can be laid again");
        assert!(
            import_other(
                &conn,
                &library,
                "Dolls.7z",
                &base.join("src").join("Dolls"),
                true,
                ExtractionMode::InfoOnly
            )
            .is_none(),
            "a complete mod imported again is still ignored (§7.3)"
        );
    }
}
