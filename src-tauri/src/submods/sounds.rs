//! Engine sound mods (§8.3): which car a sound targets, its import, and the
//! exclusive swap of the car's `sfx/` — the original is backed up once and
//! restored, never destroyed.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use super::{
    destination, gated, host_exists, parent_subdir, record_sub, try_redeploy_host, SubGate, SubImported, SubProgress,
};
use crate::config::AppConfig;
use crate::modscan::FoundSub;
use crate::resources::{self, ExtractionMode};
use crate::{archive, overlay};

/// Tente d'identifier la voiture ciblée par un mod de son quand la détection
/// par arborescence (modscan) retombe sur le dossier générique "sfx" (nom de
/// dossier standard AC, `content/cars/<id>/sfx`, jamais un nom de voiture) :
/// l'id d'une voiture connue apparaît-il, seul, dans le nom d'archive/dossier
/// importé (souvent explicite, ex. « Sound - <id> by <auteur> ») ?
fn guess_sound_parent(conn: &Connection, source_name: &str) -> Option<String> {
    let lower = source_name.to_lowercase();
    let cars: Vec<String> = overlay::list_mods(conn)
        .ok()?
        .into_iter()
        .filter(|m| m.kind == "Car")
        .map(|m| m.id_interne)
        .collect();

    // 1. L'id complet d'une voiture apparaît tel quel dans le nom source.
    let mut direct = cars.iter().filter(|id| lower.contains(id.to_lowercase().as_str()));
    if let Some(first) = direct.next() {
        return direct.next().is_none().then(|| first.clone());
    }

    // 2. Repli : le nom source ne reprend souvent que le modèle, pas le
    //   préfixe marque de l'id (ex. « 312T_amafmod » pour un id du genre
    //   « ferrari_312t ») — un segment (séparé par « _ ») du nom source
    //   retrouvé tel quel comme segment de l'id suffit, à condition d'être
    //   assez long pour ne pas matcher au hasard (ex. pas juste "v2"/"by").
    let source_segments: Vec<&str> = lower.split('_').filter(|s| s.len() >= 3).collect();
    let mut fuzzy = cars.iter().filter(|id| {
        let id_lower = id.to_lowercase();
        id_lower.split('_').any(|seg| source_segments.contains(&seg))
    });
    let first = fuzzy.next()?;
    fuzzy.next().is_none().then(|| first.clone())
}

/// Le dossier nomme-t-il une voiture connue de la base ?
fn is_known_car(conn: &Connection, id: &str) -> bool {
    overlay::get_mod(conn, id)
        .ok()
        .flatten()
        .is_some_and(|m| m.kind == "Car")
}

/// Le nom d'un `.bank` sans son extension, s'il y en a un dans le dossier.
///
/// **AC nomme toujours le bank d'après la voiture** — `content/cars/<id>/sfx/<id>.bank` —
/// et c'est ainsi que le moteur audio le trouve. Vérifié sur les 296 voitures
/// du corpus de référence qui en ont un : **296 sur 296**. C'est donc le
/// signal le plus sûr dont on dispose pour savoir ce qu'un mod de son vise,
/// bien plus que le nom de l'archive.
fn bank_stem(dir: &Path) -> Option<String> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|e| e.path().extension().is_some_and(|ext| ext.eq_ignore_ascii_case("bank")))
        .and_then(|e| e.path().file_stem().map(|s| s.to_string_lossy().into_owned()))
}

/// Un identifiant qui a la forme d'un id AC : un mot composé, pas un nom
/// générique. Écarte les `car.bank` / `sound.bank` que certains packs livrent,
/// dont le nom ne désigne rien.
fn looks_like_ac_id(name: &str) -> bool {
    name.len() >= 5 && name.contains('_')
}

/// À quelle voiture rattacher un mod de son.
///
/// `modscan` ne remonte jamais au-delà du dossier qui contient directement les
/// `.bank`/`GUIDs.txt` : son `parent_id` vaut donc presque toujours "sfx"
/// (convention AC) ou le nom du dossier importé, et **aucun des deux n'est un
/// identifiant**. Quatre sources, de la plus sûre à la plus faible :
///
/// 1. le dossier lui-même nomme une voiture connue — un pack de la forme
///    `<id>/` sans sous-dossier `sfx` ;
/// 2. le **dossier parent** en nomme une : c'est la forme canonique
///    `content/cars/<id>/sfx/`, où l'identifiant est écrit dans le chemin et
///    où il n'y a rien à deviner ;
/// 3. le **nom du bank**, quand il nomme une voiture connue (296/296 dans le
///    corpus, voir [`bank_stem`]) ;
/// 4. le nom de l'archive, par [`guess_sound_parent`].
///
/// Faute de tout cela, le nom du bank s'il a la forme d'un id AC — il désigne
/// la voiture que le mod vise, même si elle n'est pas installée, ce qui range
/// le mod au bon endroit pour le jour où elle le sera — et sinon le nom de
/// l'archive, faute de mieux.
///
/// **Bug réel** que les règles 2 et 3 corrigent : un mod livré en
/// `SCIBSOUND_Ford_GT40_1.1/content/cars/ks_ford_gt40/sfx/` atterrissait sous
/// « SCIBSOUND_Ford_GT40_1.1 ». La devinette sur le nom d'archive ne pouvait
/// pas aboutir — le nom ne contient pas `ks_ford_gt40`, seulement `ford`, qui
/// désigne tout autant les cinq Mustang de la bibliothèque, donc ambiguïté et
/// abandon. L'identifiant était pourtant écrit deux fois dans l'archive.
pub(super) fn resolve_sound_parent(conn: &Connection, sub: &FoundSub, source_name: &str) -> String {
    if is_known_car(conn, &sub.parent_id) {
        return sub.parent_id.clone();
    }
    let parent_dir = sub
        .dir
        .parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned());
    if let Some(name) = parent_dir.filter(|n| is_known_car(conn, n)) {
        return name;
    }
    let stem = bank_stem(&sub.dir);
    if let Some(name) = stem.clone().filter(|n| is_known_car(conn, n)) {
        return name;
    }
    if let Some(guessed) = guess_sound_parent(conn, source_name) {
        return guessed;
    }
    stem.filter(|n| looks_like_ac_id(n))
        .unwrap_or_else(|| source_name.to_string())
}

/// Range en ressources les fichiers posés à côté du dossier de son.
///
/// Renvoie le nombre de fichiers rangés. Best-effort et journalisé : un fichier
/// annexe qu'on n'arrive pas à copier ne doit pas faire échouer l'import du son
/// lui-même, mais il ne doit pas non plus disparaître en silence.
///
/// En mode « Aucun », rien n'est copié — c'est la définition du mode (§11) : les
/// annexes restent dans la source.
fn sweep_pack_annexes(sub: &FoundSub, res_dir: &Path, mode: ExtractionMode) -> usize {
    if mode == ExtractionMode::None {
        return 0;
    }
    let Some(root) = sub.extra_root.as_deref() else {
        return 0;
    };
    let Ok(entries) = std::fs::read_dir(root) else {
        return 0;
    };
    let mut done = 0;
    for entry in entries.flatten() {
        let src = entry.path();
        if src.is_dir() {
            continue;
        }
        let Some(name) = src.file_name() else { continue };
        if std::fs::create_dir_all(res_dir).is_err() {
            continue;
        }
        match std::fs::copy(&src, res_dir.join(name)) {
            Ok(_) => done += 1,
            Err(e) => log::warn!("annexe de mod de son non rangée ({}): {e}", src.display()),
        }
    }
    done
}

#[allow(clippy::too_many_arguments)]
pub(super) fn import_sound(
    conn: &Connection,
    library: &Path,
    source_name: &str,
    sub: &FoundSub,
    copy: bool,
    mode: ExtractionMode,
    gate: &SubGate,
    out: &mut Vec<SubImported>,
    progress: &mut SubProgress,
) {
    progress.step(&sub.parent_id);
    let parent = resolve_sound_parent(conn, sub, source_name);
    // Le **nom affiché** du mod, qui est une autre question que son parent : le
    // nom du dossier ne vaut que s'il dit quelque chose. "sfx" ne dit rien, et
    // un dossier qui porte l'id de la voiture non plus — deux mods de son pour
    // la même voiture s'appelleraient alors pareil. Dans ces deux cas le nom de
    // l'archive est le seul libellé lisible.
    let dir_name = sub
        .dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = if dir_name.is_empty() || dir_name.eq_ignore_ascii_case("sfx") || dir_name == parent {
        source_name.to_string()
    } else {
        dir_name
    };

    // Déjà là et complet : rien à faire. En vitrine : il revient dans sa
    // propre ligne (ESPACE§7.5).
    let new_dest = library.join("sounds").join(&parent).join(&name);
    let Some((dest, freed)) = destination(conn, library, "SOUND", &parent, &name, new_dest) else {
        return;
    };

    // Voiture absente et pas encore tranché (§4.3bis) : rien n'est écrit, on
    // demande — même règle que pour une livrée et pour une couche sans sa base.
    if gated(conn, gate, &parent, &name) {
        out.push(SubImported {
            change: super::SubChange::Added,
            sub_type: "SOUND".into(),
            parent_id: parent,
            name,
            projected: false,
            warning: None,
            parent_known: false,
            awaiting_decision: true,
            resources_extracted: 0,
        });
        return;
    }

    // Fichiers annexes (§4.5.2) redirigés à part (GUIDs.txt reste toujours du
    // contenu, voir resources::classify — jamais confondu avec une annexe).
    let res_dir = resources::resources_dir_for(library, "sounds", &[&parent, &name]);
    let resources_extracted =
        match resources::file_mod(&sub.dir, &dest, &res_dir, mode, !copy, resources::Source::ModFolder) {
            Ok(n) => n,
            Err(err) => {
                out.push(SubImported {
                    change: super::SubChange::Added,
                    sub_type: "SOUND".into(),
                    parent_known: host_exists(conn, &parent),
                    awaiting_decision: false,
                    parent_id: parent,
                    name,
                    projected: false,
                    warning: Some(format!("stockage : {err}")),
                    resources_extracted: 0,
                });
                return;
            }
        };

    // Ce qui était livré **à côté** du dossier de son lui appartient : notice,
    // changelog, capture. À ce niveau — un dossier qui ne contient qu'un `sfx/`
    // — un fichier isolé est de la documentation, AC n'y lit rien ; il part donc
    // en ressource sans tri par extension. Une ressource n'est jamais déployée,
    // donc rien ne peut atterrir dans le jeu par ce chemin.
    let resources_extracted = resources_extracted + sweep_pack_annexes(sub, &res_dir, mode);

    let stored = crate::libpath::to_relative(Some(library), &dest);
    record_sub(conn, freed.as_deref(), "SOUND", &parent, &name, &stored, source_name);
    out.push(SubImported {
        change: super::SubChange::Added,
        sub_type: "SOUND".into(),
        parent_known: host_exists(conn, &parent),
        awaiting_decision: false,
        parent_id: parent,
        name,
        projected: false,
        warning: None,
        resources_extracted,
    });
}

// --- Bascule exclusive du son (§8.3) ------------------------------------
//
// The swap rewrites the `sfx/` of ONE folder - the active version's, for a
// managed car - while the active sound is recorded per car. Hence the rule
// that keeps the two in step: only the active version carries a sound mod,
// and the original kept aside is that version's own, taken when it leaves
// its stock sound. A car that changes version takes the mod off the version
// it leaves first (`leave_version`). Before that rule, an update laid its own
// sound under a screen still saying "mod on", and "stock sound" then wrote
// the previous version's original into it, destroying the one it shipped
// with (real bug, 2026-11-29).

/// A sound mod taken off its car because the car changed version (§8.3):
/// what a report says, and what "lay it again" needs.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct SoundOff {
    pub sub_id: String,
    pub name: String,
}

impl From<overlay::SubModRow> for SoundOff {
    fn from(sub: overlay::SubModRow) -> Self {
        SoundOff {
            name: sub.display_name_user.unwrap_or(sub.name),
            sub_id: sub.id,
        }
    }
}

/// The sound mod on for `parent_id`, named as a report names it.
pub(crate) fn sound_on(conn: &Connection, parent_id: &str) -> Option<SoundOff> {
    active_sound(conn, parent_id).map(SoundOff::from)
}

/// The sound mod the base says is on for `parent_id`. A base that cannot be
/// read answers "none", logged: every caller then leaves the files as they are.
fn active_sound(conn: &Connection, parent_id: &str) -> Option<overlay::SubModRow> {
    overlay::list_subs_for_parent(conn, parent_id)
        .map_err(|e| log::warn!("sounds of {parent_id} not listed: {e}"))
        .ok()?
        .into_iter()
        .find(|s| s.sub_type == "SOUND" && s.is_active)
}

/// The sound mod of `parent_id` whose files `dir` holds, byte for byte. Sizes
/// are compared first (`identity::content_differs`): an original sound costs a
/// walk of the folders, only a folder that really holds a mod is read.
fn sound_mod_held_by(conn: &Connection, cfg: &AppConfig, parent_id: &str, dir: &Path) -> Option<String> {
    if !dir.is_dir() {
        return None;
    }
    overlay::list_subs_for_parent(conn, parent_id)
        .ok()?
        .into_iter()
        .filter(|s| s.sub_type == "SOUND" && !s.is_skeleton())
        .find(|s| {
            crate::libpath::resolve(cfg.library_path.as_deref(), &s.library_path)
                .is_some_and(|stored| crate::identity::content_differs(dir, &stored).is_ok_and(|differs| !differs))
        })
        .map(|s| s.id)
}

/// The `sfx/` folders of the complete versions of a managed car, active one
/// included.
fn version_sfx_dirs(conn: &Connection, cfg: &AppConfig, parent_id: &str) -> Vec<(String, PathBuf)> {
    overlay::get_versions(conn, parent_id)
        .map_err(|e| log::warn!("versions of {parent_id} not listed: {e}"))
        .unwrap_or_default()
        .into_iter()
        .filter(|v| !v.is_skeleton())
        .filter_map(|v| {
            crate::libpath::resolve(cfg.library_path.as_deref(), &v.library_path).map(|dir| (v.id, dir.join("sfx")))
        })
        .collect()
}

/// Takes the sound mod off the active version before the car leaves it -
/// another version made active, or this one's files laid again (§8.3). The
/// version gets its own sound back, and the mod is off: what the caller
/// reports, and lays again if the user asks. `None` when no sound was on.
///
/// Never fails: the car changes version either way. If the original cannot be
/// put back, the base still says the mod is off - the version coming in
/// plays its own sound - and the version left, still holding the mod's
/// files, is what the startup net puts right (`settle_sound_versions`).
pub(crate) fn leave_version(conn: &Connection, cfg: &AppConfig, parent_id: &str) -> Option<SoundOff> {
    let off = sound_on(conn, parent_id)?;
    if let Err(e) = put_original_back(conn, cfg, parent_id) {
        log::warn!(
            "sound {} taken off {parent_id}: original not put back - {e}",
            off.sub_id
        );
        if let Err(e) = overlay::set_active_sound(conn, parent_id, None) {
            log::warn!("sound {} of {parent_id} still recorded as on: {e}", off.sub_id);
        }
    }
    Some(off)
}

/// Switches a sound mod on: the car's `sfx/` really is replaced by the mod's
/// files (exclusive swap). The active version's own sound is **put aside**
/// when the car leaves its stock sound, to come back to - never destroyed
/// for good (§8.3).
pub fn activate_sound(conn: &Connection, cfg: &AppConfig, sub_id: &str) -> Result<(), String> {
    let sub = overlay::get_sub_mod(conn, sub_id)
        .map_err(|e| e.to_string())?
        .ok_or(crate::errors::SOUND_NOT_FOUND)?;
    if sub.sub_type != "SOUND" {
        return Err(crate::errors::NOT_A_SOUND_MOD.into());
    }
    // A sound in the showcase has no bank left to lay (ESPACE§5.4).
    if sub.is_skeleton() {
        return Err(crate::errors::CONTENT_FREED.into());
    }
    // The car's own `sfx/` is gone with its files (ESPACE R5): nothing to
    // back up, nothing to switch.
    crate::skeleton::guard_mod(conn, &sub.parent_id)?;
    let sfx = parent_subdir(conn, cfg, &sub.parent_id, "sfx").ok_or(crate::errors::TARGET_CAR_UNKNOWN)?;
    let backup = sound_backup_dir(cfg, &sub.parent_id)?;
    // An interrupted swap may have set the car's `sfx/` aside: put it back
    // before the first backup reads it, or the backup would be of nothing.
    settle_leftovers(&sfx)?;
    keep_original_aside(conn, cfg, &sub.parent_id, &sfx, &backup)?;

    let sound_dir = crate::libpath::resolve(cfg.library_path.as_deref(), &sub.library_path)
        .ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    swap_sfx(&sfx, &sound_dir, || {
        overlay::set_active_sound(conn, &sub.parent_id, Some(sub_id)).map_err(|e| e.to_string())
    })?;
    // The game's `content/cars/<id>` is a hardlink mirror of the library
    // folder just rewritten: its names still hold the OLD sound until the car
    // is laid again (real bug — "active" on screen, stock sound in game).
    try_redeploy_host(conn, cfg, &sub.parent_id)
}

/// Puts the active version's own `sfx/` aside, before a mod replaces it.
///
/// Taken afresh each time the car leaves its stock sound: a copy kept from an
/// earlier version would come back into this one on "stock sound" (§8.3).
/// Three cases leave whatever is already aside untouched, copying nothing:
/// - a sound mod is already on: `sfx/` holds that mod, not the original;
/// - `sfx/` holds a sound mod while the base says none (left so by a version
///   of the app before the rule): taken as the original, it would replace
///   the real one for good;
/// - another version of the car still holds a mod's files: what is aside may
///   be the only copy of ITS original, which the startup net could not place
///   (`settle_sound_versions`).
fn keep_original_aside(
    conn: &Connection,
    cfg: &AppConfig,
    parent_id: &str,
    sfx: &Path,
    backup: &Path,
) -> Result<(), String> {
    if active_sound(conn, parent_id).is_some() {
        return Ok(());
    }
    if let Some(held) = sound_mod_held_by(conn, cfg, parent_id, sfx) {
        log::warn!("sound of {parent_id}: sfx/ holds the mod {held} while none is on, not kept as the original");
        return Ok(());
    }
    if backup.exists() {
        let elsewhere = version_sfx_dirs(conn, cfg, parent_id)
            .into_iter()
            .filter(|(_, dir)| dir != sfx)
            .any(|(_, dir)| sound_mod_held_by(conn, cfg, parent_id, &dir).is_some());
        if elsewhere {
            log::warn!("sound of {parent_id}: another version holds a sound mod, the original aside is left as it is");
            return Ok(());
        }
        std::fs::remove_dir_all(backup).map_err(|e| format!("original sound kept aside: {e}"))?;
    }
    std::fs::create_dir_all(backup).map_err(|e| e.to_string())?;
    if sfx.is_dir() {
        archive::copy_dir(sfx, backup).map_err(|e| format!("original sound put aside: {e}"))?;
    }
    Ok(())
}

/// Restaure le son d'origine d'une voiture (désactive le mod de son actif).
pub fn restore_sound(conn: &Connection, cfg: &AppConfig, parent_id: &str) -> Result<(), String> {
    put_original_back(conn, cfg, parent_id)?;
    // Same gap as on activation, the other way round.
    try_redeploy_host(conn, cfg, parent_id)
}

/// Puts the active version's own sound back into its `sfx/`, the mod off.
///
/// Files move only while a mod is on: with none, `sfx/` already is the
/// original, and a copy an earlier version left aside would overwrite it
/// (§8.3). Once back, the copy aside goes - it is in `sfx/` again, and left
/// there it would pass for the next version's.
fn put_original_back(conn: &Connection, cfg: &AppConfig, parent_id: &str) -> Result<(), String> {
    let record = || overlay::set_active_sound(conn, parent_id, None).map_err(|e| e.to_string());
    if active_sound(conn, parent_id).is_none() {
        return record();
    }
    let backup = sound_backup_dir(cfg, parent_id)?;
    if !backup.is_dir() {
        log::warn!("sound of {parent_id} switched off with no original aside: sfx/ keeps the mod's files");
        return record();
    }
    let sfx = parent_subdir(conn, cfg, parent_id, "sfx").ok_or(crate::errors::TARGET_CAR_UNKNOWN)?;
    swap_sfx(&sfx, &backup, record)?;
    if let Err(e) = std::fs::remove_dir_all(&backup) {
        log::warn!("original sound of {parent_id} back in place, its copy aside left: {e}");
    }
    Ok(())
}

/// `<lib>/sounds/<parent>/__original__`: the active version's own sound, put
/// aside **while a sound mod is on** (§8.3). Outside that time, what lies
/// there (left by a version of the app before the rule) is not the original
/// and is not read - the `sfx/` is. `pub(crate)` for the game folder screen,
/// which names it for a sound on.
pub(crate) fn sound_backup_dir(cfg: &AppConfig, parent_id: &str) -> Result<PathBuf, String> {
    let lib = cfg.library_path.as_ref().ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    Ok(lib.join("sounds").join(parent_id).join("__original__"))
}

/// The car's own `sfx/`, kept apart, **while a sound mod is switched on**: the
/// car's `sfx/` then holds the mod's files, and this is what the car was
/// imported with - what a re-import is compared with (SPEC §4.1). `None` when
/// no sound is on (the `sfx/` is the car's own), or when the car's sounds
/// cannot be listed (logged: the comparison then reads the `sfx/` as it is).
pub(crate) fn original_sfx_while_a_sound_is_on(conn: &Connection, cfg: &AppConfig, parent_id: &str) -> Option<PathBuf> {
    let subs = overlay::list_subs_for_parent(conn, parent_id)
        .map_err(|e| log::warn!("sounds of {parent_id} not listed, its sfx/ is read as it is: {e}"))
        .ok()?;
    if !subs.iter().any(|s| s.sub_type == "SOUND" && s.is_active) {
        return None;
    }
    sound_backup_dir(cfg, parent_id).ok()
}

// --- One-move swap, and its recovery (§8.3) -----------------------------
//
// A stock car's `sfx/` is the GAME's own folder (golden rule 5). Emptying it
// and then copying the new sound into it left a window where an app killed in
// between left the car silent, with nothing to put it right but the user's
// own "stock sound". So the new sound is prepared beside it, then swapped in
// with two renames, and the base is written between the swap and the
// clean-up: a transient folder still there at startup means a swap that did
// not finish, and `recover_interrupted_swaps` lays again what the base says.
//
// Not `gamebackup.rs`, on purpose (2026-10-14, docs/CHANTIERS.md, "Son d'une
// voiture Kunos"): its startup sweep restores every backup no mod claims, and
// an active sound would have to become a third claimant, with the "stock"
// audition and the game folder screen moved over too. The original stays in
// `sound_backup_dir`, as before.

/// The incoming sound, prepared beside `sfx/`. Ours by name: neither AC nor
/// CM writes it.
const SFX_INCOMING: &str = "sfx.pitbox-new";
/// The outgoing sound, between the two renames and the clean-up.
const SFX_OUTGOING: &str = "sfx.pitbox-old";

fn transient(sfx: &Path, name: &str) -> PathBuf {
    sfx.with_file_name(name)
}

/// Replaces `sfx` by a copy of `src` in one move, calling `record` once the
/// new sound is in place and before the outgoing one is deleted. `sfx` is
/// always a real folder (a car's `sfx/`), never a junction.
fn swap_sfx(sfx: &Path, src: &Path, record: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    settle_leftovers(sfx)?;
    let incoming = transient(sfx, SFX_INCOMING);
    let outgoing = transient(sfx, SFX_OUTGOING);
    if let Err(e) = archive::copy_dir(src, &incoming) {
        let _ = std::fs::remove_dir_all(&incoming);
        return Err(format!("sound copy: {e}"));
    }
    if sfx.exists() {
        if let Err(e) = std::fs::rename(sfx, &outgoing) {
            let _ = std::fs::remove_dir_all(&incoming);
            return Err(format!("setting {} aside: {e}", sfx.display()));
        }
    }
    if let Err(e) = std::fs::rename(&incoming, sfx) {
        // Put the outgoing sound back: the car must not stay without one.
        if outgoing.exists() {
            if let Err(back) = std::fs::rename(&outgoing, sfx) {
                log::warn!("sound swap {}: outgoing not put back — {back}", sfx.display());
            }
        }
        return Err(format!("laying the sound in {}: {e}", sfx.display()));
    }
    record()?;
    if outgoing.exists() {
        if let Err(e) = std::fs::remove_dir_all(&outgoing) {
            // Harmless to the game, which reads `sfx/` only; the next swap or
            // startup clears it.
            log::warn!("sound swap {}: outgoing left — {e}", outgoing.display());
        }
    }
    Ok(())
}

/// Clears what an interrupted swap left beside `sfx`: the outgoing sound goes
/// back when `sfx` is missing, and both transient folders go.
fn settle_leftovers(sfx: &Path) -> Result<(), String> {
    let incoming = transient(sfx, SFX_INCOMING);
    let outgoing = transient(sfx, SFX_OUTGOING);
    if !sfx.exists() && outgoing.is_dir() {
        std::fs::rename(&outgoing, sfx).map_err(|e| format!("putting {} back: {e}", sfx.display()))?;
    }
    for dir in [incoming, outgoing] {
        if dir.exists() {
            std::fs::remove_dir_all(&dir).map_err(|e| format!("clearing {}: {e}", dir.display()))?;
        }
    }
    Ok(())
}

/// Startup safety net: a car whose sound swap did not finish gets the sound
/// the base says it has — the active sound mod, or the original when none is.
/// A managed car is laid again in the game, its `sfx/` being the library's.
/// Returns how many cars were put right.
pub fn recover_interrupted_swaps(conn: &Connection, cfg: &AppConfig) -> usize {
    let subs = match overlay::list_subs_by_type(conn, "SOUND") {
        Ok(subs) => subs,
        Err(e) => {
            log::warn!("sound recovery: cannot list the sounds — {e}");
            return 0;
        }
    };
    let mut parents: Vec<&str> = subs.iter().map(|s| s.parent_id.as_str()).collect();
    parents.dedup();
    let mut recovered = 0;
    for parent in parents {
        let Some(sfx) = parent_subdir(conn, cfg, parent, "sfx") else {
            continue;
        };
        if !transient(&sfx, SFX_INCOMING).exists() && !transient(&sfx, SFX_OUTGOING).exists() {
            continue;
        }
        let active = subs.iter().find(|s| s.parent_id == parent && s.is_active);
        let source = match active {
            Some(sub) => crate::libpath::resolve(cfg.library_path.as_deref(), &sub.library_path),
            None => sound_backup_dir(cfg, parent).ok().filter(|b| b.is_dir()),
        };
        let result = match source {
            Some(src) => swap_sfx(&sfx, &src, || Ok(())),
            None => settle_leftovers(&sfx),
        };
        match result {
            Ok(()) => {
                log::warn!("sound recovery: interrupted swap of {parent} finished");
                super::redeploy_host(conn, cfg, parent);
                recovered += 1;
            }
            Err(e) => log::warn!("sound recovery {parent}: {e}"),
        }
    }
    recovered
}

/// Startup net for the cars a version of the app before the per-version rule
/// left out of step (§8.3). Returns how many cars it changed.
///
/// Only what can be put right without a doubt is: the rest is logged and
/// left as it is - a wrong original laid with confidence would be worse than
/// the state found, and "Reinstall from the archive" exists for it.
pub fn settle_sound_versions(conn: &Connection, cfg: &AppConfig) -> usize {
    let subs = match overlay::list_subs_by_type(conn, "SOUND") {
        Ok(subs) => subs,
        Err(e) => {
            log::warn!("sound versions: cannot list the sounds - {e}");
            return 0;
        }
    };
    let parents: std::collections::BTreeSet<&str> = subs.iter().map(|s| s.parent_id.as_str()).collect();
    parents
        .into_iter()
        .filter(|parent| settle_car_sound(conn, cfg, parent))
        .count()
}

/// [`settle_sound_versions`] for one managed car: whether it changed anything.
fn settle_car_sound(conn: &Connection, cfg: &AppConfig, parent_id: &str) -> bool {
    let managed = overlay::get_mod(conn, parent_id)
        .ok()
        .flatten()
        .is_some_and(|m| !m.is_stock && !m.showcase);
    if !managed {
        return false;
    }
    match turn_off_a_sound_not_in_place(conn, cfg, parent_id) {
        // In step, or unreadable: nothing more to look at.
        None => false,
        Some(turned_off) => give_a_left_version_its_sound_back(conn, cfg, parent_id) || turned_off,
    }
}

/// Step 1 of [`settle_car_sound`]: a sound announced on that the active
/// version does not hold - an update laid its own sound over it. The base
/// follows the disk, which is what the game plays. Paths and sizes only,
/// cheap at every start; a same-sized other sound passes for the mod, and
/// nothing changes.
///
/// `Some(true)`: turned off; `Some(false)`: no sound was on; `None`: the
/// sound on is in place, or could not be checked - the car is left as it is.
fn turn_off_a_sound_not_in_place(conn: &Connection, cfg: &AppConfig, parent_id: &str) -> Option<bool> {
    let Some(on) = active_sound(conn, parent_id) else {
        return Some(false);
    };
    let sfx = parent_subdir(conn, cfg, parent_id, "sfx")?;
    let stored = crate::libpath::resolve(cfg.library_path.as_deref(), &on.library_path)?;
    if on.is_skeleton() {
        return None;
    }
    match crate::identity::listing_differs(&sfx, &stored) {
        Ok(false) => None,
        Ok(true) => {
            if let Err(e) = overlay::set_active_sound(conn, parent_id, None) {
                log::warn!("sound versions {parent_id}: {e}");
                return None;
            }
            log::warn!(
                "sound versions: {} was not in {parent_id}'s active version, now off",
                on.id
            );
            Some(true)
        }
        Err(e) => {
            log::warn!("sound versions {parent_id}: {e}");
            None
        }
    }
}

/// Step 2 of [`settle_car_sound`], with no sound on: a version that still
/// holds a mod's files was left so by a version change, and gets back the
/// original kept aside - but only if that copy can be nobody else's. One
/// version holding a mod (two: which one was it taken from?), the copy not
/// itself a mod, and not the sound of another version (then it may be that
/// version's). Whether it put one right.
fn give_a_left_version_its_sound_back(conn: &Connection, cfg: &AppConfig, parent_id: &str) -> bool {
    let versions = version_sfx_dirs(conn, cfg, parent_id);
    let holders: Vec<&(String, PathBuf)> = versions
        .iter()
        .filter(|(_, dir)| sound_mod_held_by(conn, cfg, parent_id, dir).is_some())
        .collect();
    let [(holder_id, holder_sfx)] = holders.as_slice() else {
        if !holders.is_empty() {
            log::warn!("sound versions {parent_id}: several versions hold a sound mod, left as they are");
        }
        return false;
    };
    let active = overlay::get_mod(conn, parent_id)
        .ok()
        .flatten()
        .and_then(|m| m.active_version_id);
    let Some(backup) = sound_backup_dir(cfg, parent_id).ok().filter(|b| b.is_dir()) else {
        // Not worth a line at every start for the active version: its own
        // sound may simply be stored as a mod too (an archive shipping the
        // stock sound) - nothing to put right then.
        if active.as_deref() != Some(holder_id.as_str()) {
            log::warn!("sound versions {parent_id}: a version holds a sound mod, no original aside to put back");
        }
        return false;
    };
    let claimed = sound_mod_held_by(conn, cfg, parent_id, &backup).is_some()
        || versions.iter().any(|(_, dir)| {
            dir != holder_sfx && dir.is_dir() && crate::identity::content_differs(&backup, dir).is_ok_and(|d| !d)
        });
    if claimed {
        log::warn!("sound versions {parent_id}: the original aside may be another version's, left as it is");
        return false;
    }
    if let Err(e) = swap_sfx(holder_sfx, &backup, || Ok(())) {
        log::warn!("sound versions {parent_id}: {e}");
        return false;
    }
    if let Err(e) = std::fs::remove_dir_all(&backup) {
        log::warn!("sound versions {parent_id}: original back in place, its copy aside left - {e}");
    }
    log::warn!("sound versions: version {holder_id} of {parent_id} got its own sound back");
    if active.as_deref() == Some(holder_id.as_str()) {
        super::redeploy_host(conn, cfg, parent_id);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modscan;
    use crate::submods::import_subs;
    use chrono::Local;
    /// A managed car `snd_car` (version `v1`, original sound in its `sfx/`)
    /// and a sound mod `s1` for it, stored apart in the library. The AC
    /// install is configured, the car is not deployed.
    fn car_with_sound(tag: &str) -> (crate::testutil::TempDir, PathBuf, Connection, AppConfig) {
        let base = crate::testutil::temp_dir(tag);
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(base.join("ac")),
            ..Default::default()
        };
        let now = Local::now().to_rfc3339();

        let carv = library.join("cars").join("snd_car").join("v1");
        let sfx = carv.join("sfx");
        std::fs::create_dir_all(&sfx).unwrap();
        std::fs::write(sfx.join("GUIDs.txt"), b"ORIG").unwrap();
        std::fs::write(sfx.join("car.bank"), b"ORIGBANK").unwrap();
        overlay::upsert_mod(&conn, "snd_car", "Car", Some("B"), Some("Snd"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "v1",
            "snd_car",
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
        overlay::set_active_version(&conn, "snd_car", "v1").unwrap();

        let snd = library.join("sounds").join("snd_car").join("v8");
        std::fs::create_dir_all(&snd).unwrap();
        std::fs::write(snd.join("GUIDs.txt"), b"MOD").unwrap();
        std::fs::write(snd.join("car.bank"), b"MODBANK").unwrap();
        overlay::insert_sub_mod(
            &conn,
            "s1",
            "SOUND",
            "snd_car",
            "v8",
            &snd.to_string_lossy(),
            None,
            &now,
        )
        .unwrap();
        (base, library, conn, cfg)
    }

    #[test]
    fn sound_swap_and_restore() {
        let (_base, library, conn, cfg) = car_with_sound("snd");
        let sfx = library.join("cars").join("snd_car").join("v1").join("sfx");

        // Activation : sfx remplacé, original sauvegardé, sub actif.
        activate_sound(&conn, &cfg, "s1").unwrap();
        assert_eq!(std::fs::read_to_string(sfx.join("GUIDs.txt")).unwrap(), "MOD");
        assert_eq!(
            std::fs::read_to_string(
                library
                    .join("sounds")
                    .join("snd_car")
                    .join("__original__")
                    .join("GUIDs.txt")
            )
            .unwrap(),
            "ORIG"
        );
        assert!(overlay::get_sub_mod(&conn, "s1").unwrap().unwrap().is_active);

        // Restauration : son d'origine revenu, sub inactif.
        restore_sound(&conn, &cfg, "snd_car").unwrap();
        assert_eq!(std::fs::read_to_string(sfx.join("GUIDs.txt")).unwrap(), "ORIG");
        assert!(!overlay::get_sub_mod(&conn, "s1").unwrap().unwrap().is_active);
    }

    // Real bug (§8.3): the swap rewrote the car's `sfx/` in the library, but
    // `content/cars/<id>` is laid by hardlinks — its files are other names for
    // the ORIGINAL data, which deleting the library's names does not touch.
    // The screen said "active", the game kept playing the stock sound until
    // the car happened to be deployed again. The game must hear the switch at
    // once, both ways.
    #[test]
    fn a_deployed_car_plays_the_sound_switched_on_and_off() {
        let (base, _library, conn, cfg) = car_with_sound("sndgame");
        crate::activation::activate(&conn, &cfg, "snd_car", None).unwrap();
        let bank = base
            .join("ac")
            .join("content")
            .join("cars")
            .join("snd_car")
            .join("sfx")
            .join("car.bank");
        assert_eq!(
            std::fs::read_to_string(&bank).unwrap(),
            "ORIGBANK",
            "the car is in the game"
        );

        activate_sound(&conn, &cfg, "s1").unwrap();
        assert_eq!(
            std::fs::read_to_string(&bank).unwrap(),
            "MODBANK",
            "the game plays the mod's sound as soon as it is active"
        );

        restore_sound(&conn, &cfg, "snd_car").unwrap();
        assert_eq!(
            std::fs::read_to_string(&bank).unwrap(),
            "ORIGBANK",
            "the game plays the stock sound again as soon as it is restored"
        );
    }

    // The other side of the same rule: a car that is not in the game stays
    // out of it — switching its sound must not deploy it.
    #[test]
    fn switching_the_sound_of_an_inactive_car_does_not_deploy_it() {
        let (base, _library, conn, cfg) = car_with_sound("sndoff");
        activate_sound(&conn, &cfg, "s1").unwrap();
        restore_sound(&conn, &cfg, "snd_car").unwrap();
        assert!(
            !base.join("ac").join("content").join("cars").join("snd_car").exists(),
            "an inactive car stays out of content/"
        );
    }

    /// A stock car `ks_snd` living in the game's own `content/cars/`, with
    /// its original sound, and a sound mod `s1` for it in the library.
    /// Returns the game's `sfx/` folder.
    fn stock_car_with_sound(tag: &str) -> (crate::testutil::TempDir, PathBuf, Connection, AppConfig) {
        let base = crate::testutil::temp_dir(tag);
        let library = base.join("library");
        let sfx = base.join("ac").join("content").join("cars").join("ks_snd").join("sfx");
        std::fs::create_dir_all(&sfx).unwrap();
        std::fs::write(sfx.join("GUIDs.txt"), b"ORIG").unwrap();
        std::fs::write(sfx.join("ks_snd.bank"), b"ORIGBANK").unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(base.join("ac")),
            ..Default::default()
        };
        let now = Local::now().to_rfc3339();
        overlay::upsert_stock_mod(&conn, "ks_snd", "Car", None, Some("Snd"), &now, false).unwrap();
        let snd = library.join("sounds").join("ks_snd").join("v8");
        std::fs::create_dir_all(&snd).unwrap();
        std::fs::write(snd.join("GUIDs.txt"), b"MOD").unwrap();
        std::fs::write(snd.join("ks_snd.bank"), b"MODBANK").unwrap();
        overlay::insert_sub_mod(&conn, "s1", "SOUND", "ks_snd", "v8", &snd.to_string_lossy(), None, &now).unwrap();
        (base, sfx, conn, cfg)
    }

    // §8.3: a stock car's `sfx/` is the game's own folder. The swap writes
    // there, the original kept aside once, and comes back on restore.
    #[test]
    fn a_stock_car_plays_the_sound_switched_on_and_off() {
        let (_base, sfx, conn, cfg) = stock_car_with_sound("sndstock");
        activate_sound(&conn, &cfg, "s1").unwrap();
        assert_eq!(
            std::fs::read_to_string(sfx.join("ks_snd.bank")).unwrap(),
            "MODBANK",
            "mod laid in the game"
        );
        restore_sound(&conn, &cfg, "ks_snd").unwrap();
        assert_eq!(
            std::fs::read_to_string(sfx.join("ks_snd.bank")).unwrap(),
            "ORIGBANK",
            "original back"
        );
        assert_eq!(
            std::fs::read_to_string(sfx.join("GUIDs.txt")).unwrap(),
            "ORIG",
            "original back, whole"
        );
    }

    /// The game's `sfx/` holds exactly these files, and nothing was left beside it.
    fn assert_sound(sfx: &Path, bank: &str, why: &str) {
        assert_eq!(std::fs::read_to_string(sfx.join("ks_snd.bank")).unwrap(), bank, "{why}");
        assert!(!transient(sfx, SFX_INCOMING).exists(), "{why}: no incoming folder left");
        assert!(!transient(sfx, SFX_OUTGOING).exists(), "{why}: no outgoing folder left");
    }

    // An app killed after the incoming sound was prepared, the car's `sfx/`
    // already set aside, and the base not yet written: the startup net lays
    // what the base says — here, still the original.
    #[test]
    fn a_swap_killed_halfway_gives_the_car_back_the_sound_of_the_base() {
        let (_base, sfx, conn, cfg) = stock_car_with_sound("sndkill");
        activate_sound(&conn, &cfg, "s1").unwrap();
        restore_sound(&conn, &cfg, "ks_snd").unwrap(); // the original is back, nothing aside

        // The state a kill leaves between the two renames.
        std::fs::rename(&sfx, transient(&sfx, SFX_OUTGOING)).unwrap();
        let incoming = transient(&sfx, SFX_INCOMING);
        std::fs::create_dir_all(&incoming).unwrap();
        std::fs::write(incoming.join("ks_snd.bank"), b"MODB").unwrap(); // half copied
        assert!(!sfx.exists(), "the car has no sound at this point");

        assert_eq!(recover_interrupted_swaps(&conn, &cfg), 1, "one car put right");
        assert_sound(&sfx, "ORIGBANK", "no sound active in the base: the original");
    }

    // Killed after the new sound went in and the base was written, before the
    // clean-up: the mod stays, and only the leftover goes.
    #[test]
    fn a_swap_killed_before_its_clean_up_keeps_the_sound_of_the_base() {
        let (_base, sfx, conn, cfg) = stock_car_with_sound("sndkill2");
        activate_sound(&conn, &cfg, "s1").unwrap();
        let outgoing = transient(&sfx, SFX_OUTGOING);
        std::fs::create_dir_all(&outgoing).unwrap();
        std::fs::write(outgoing.join("ks_snd.bank"), b"ORIGBANK").unwrap();

        assert_eq!(recover_interrupted_swaps(&conn, &cfg), 1, "one car put right");
        assert_sound(&sfx, "MODBANK", "the mod is active in the base");
    }

    // Without any leftover, the net touches nothing: a startup must not
    // rewrite every car's sound.
    #[test]
    fn a_finished_swap_is_left_alone_at_startup() {
        let (_base, sfx, conn, cfg) = stock_car_with_sound("sndclean");
        activate_sound(&conn, &cfg, "s1").unwrap();
        std::fs::write(sfx.join("ks_snd.bank"), b"EDITED").unwrap();
        assert_eq!(recover_interrupted_swaps(&conn, &cfg), 0, "nothing to put right");
        assert_eq!(
            std::fs::read_to_string(sfx.join("ks_snd.bank")).unwrap(),
            "EDITED",
            "untouched"
        );
    }

    // Without a copy kept aside, nothing can be laid: the outgoing sound, the
    // only one there is, goes back in place rather than be cleared away.
    #[test]
    fn without_a_kept_original_the_outgoing_sound_goes_back() {
        let (_base, sfx, conn, cfg) = stock_car_with_sound("sndnoback");
        std::fs::rename(&sfx, transient(&sfx, SFX_OUTGOING)).unwrap();
        std::fs::create_dir_all(transient(&sfx, SFX_INCOMING)).unwrap();
        assert_eq!(recover_interrupted_swaps(&conn, &cfg), 1, "one car put right");
        assert_sound(&sfx, "ORIGBANK", "the outgoing sound is the car's");
    }

    /// Adds version `v2` of `snd_car`, its own sound in its `sfx/`, made
    /// active. Returns its `sfx/`.
    fn second_version(conn: &Connection, library: &Path) -> PathBuf {
        let carv = library.join("cars").join("snd_car").join("v2");
        let sfx = carv.join("sfx");
        std::fs::create_dir_all(&sfx).unwrap();
        std::fs::write(sfx.join("GUIDs.txt"), b"V2").unwrap();
        std::fs::write(sfx.join("car.bank"), b"V2BANK, ANOTHER LENGTH").unwrap();
        let now = Local::now().to_rfc3339();
        overlay::insert_version(
            conn,
            "v2",
            "snd_car",
            Some("2.0"),
            None,
            &now,
            &carv.to_string_lossy(),
            None,
            "sig2",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(conn, "snd_car", "v2").unwrap();
        sfx
    }

    fn bank(sfx: &Path) -> String {
        std::fs::read_to_string(sfx.join("car.bank")).unwrap()
    }

    fn is_on(conn: &Connection) -> bool {
        overlay::get_sub_mod(conn, "s1").unwrap().unwrap().is_active
    }

    // §8.3, the state an update left with the app before the per-version
    // rule: the mod on 1.0, then 2.0 laid with its own sound while the base
    // still said the mod was on. At the next start, the base follows the disk
    // and 1.0 gets back the original kept aside - which was 1.0's.
    #[test]
    fn the_startup_net_puts_right_a_sound_left_on_the_version_before() {
        let (_base, library, conn, cfg) = car_with_sound("sndsettle");
        let v1 = library.join("cars").join("snd_car").join("v1").join("sfx");
        activate_sound(&conn, &cfg, "s1").unwrap();
        let v2 = second_version(&conn, &library);
        assert_eq!(bank(&v1), "MODBANK", "precondition: 1.0 holds the mod");

        assert_eq!(settle_sound_versions(&conn, &cfg), 1, "one car put right");
        assert!(!is_on(&conn), "the base says what plays: 2.0's own sound");
        assert_eq!(bank(&v2), "V2BANK, ANOTHER LENGTH", "2.0 untouched");
        assert_eq!(bank(&v1), "ORIGBANK", "1.0 got its own sound back");
        assert!(
            !sound_backup_dir(&cfg, "snd_car").unwrap().exists(),
            "nothing left aside"
        );
        assert_eq!(
            settle_sound_versions(&conn, &cfg),
            0,
            "and the next start finds nothing"
        );
    }

    // The copy aside equals the sound of another version: it may be that
    // version's, not the one holding the mod. Nothing is laid on a guess.
    #[test]
    fn the_startup_net_lays_no_original_it_cannot_be_sure_of() {
        let (_base, library, conn, cfg) = car_with_sound("sndsettle2");
        let v1 = library.join("cars").join("snd_car").join("v1").join("sfx");
        activate_sound(&conn, &cfg, "s1").unwrap();
        let v2 = second_version(&conn, &library);
        overlay::set_active_sound(&conn, "snd_car", None).unwrap();
        let backup = sound_backup_dir(&cfg, "snd_car").unwrap();
        archive::copy_dir(&v2, &backup.with_file_name("copy")).unwrap();
        std::fs::remove_dir_all(&backup).unwrap();
        std::fs::rename(backup.with_file_name("copy"), &backup).unwrap();

        assert_eq!(settle_sound_versions(&conn, &cfg), 0, "nothing changed");
        assert_eq!(bank(&v1), "MODBANK", "1.0 left as it is");
        assert!(backup.is_dir(), "the copy aside kept");
    }

    // A car whose sound is on where it should be is left alone at every start.
    #[test]
    fn the_startup_net_leaves_a_car_in_step_alone() {
        let (_base, library, conn, cfg) = car_with_sound("sndsettle3");
        activate_sound(&conn, &cfg, "s1").unwrap();
        assert_eq!(settle_sound_versions(&conn, &cfg), 0, "nothing to put right");
        assert!(is_on(&conn), "the sound stays on");
        let v1 = library.join("cars").join("snd_car").join("v1").join("sfx");
        assert_eq!(bank(&v1), "MODBANK", "and in place");
    }

    // A copy left aside by an earlier version, with no mod on, is not the
    // original: switching a mod on takes the active version's own sound
    // instead, and "stock sound" gives that one back.
    #[test]
    fn a_copy_left_aside_by_an_earlier_version_is_not_taken_for_the_original() {
        let (_base, library, conn, cfg) = car_with_sound("sndstale");
        activate_sound(&conn, &cfg, "s1").unwrap();
        restore_sound(&conn, &cfg, "snd_car").unwrap();
        // What the app before the rule left: the copy aside, kept forever.
        let backup = sound_backup_dir(&cfg, "snd_car").unwrap();
        let v1 = library.join("cars").join("snd_car").join("v1").join("sfx");
        archive::copy_dir(&v1, &backup).unwrap();
        let v2 = second_version(&conn, &library);

        activate_sound(&conn, &cfg, "s1").unwrap();
        assert_eq!(bank(&v2), "MODBANK", "the mod is laid on 2.0");
        restore_sound(&conn, &cfg, "snd_car").unwrap();
        assert_eq!(bank(&v2), "V2BANK, ANOTHER LENGTH", "2.0's own sound, not 1.0's");
        assert_eq!(bank(&v1), "ORIGBANK", "1.0 untouched");
    }

    /// Fabrique un décor : bibliothèque, base, et les voitures données.
    fn sound_fixture(tag: &str, cars: &[&str]) -> (crate::testutil::TempDir, PathBuf, Connection, AppConfig) {
        let base = crate::testutil::temp_dir(tag);
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let now = Local::now().to_rfc3339();
        for car in cars {
            overlay::upsert_mod(&conn, car, "Car", None, Some(car), "h", None, &now).unwrap();
        }
        (base, library, conn, cfg)
    }

    /// Les cinq Ford de la bibliothèque de l'utilisateur : c'est leur présence
    /// qui rendait la devinette par nom d'archive ambiguë, donc inopérante.
    const FORDS: &[&str] = &[
        "ks_ford_gt40",
        "ford_mustang_boss_302",
        "ford_mustang_boss_429",
        "ks_ford_escort_mk1",
        "ks_ford_mustang_2015",
    ];

    /// Bug réel (`SCIBSOUND_Ford_GT40_1.1`) : l'archive livre l'arborescence de
    /// jeu complète, donc l'identifiant est **écrit dans le chemin**, et le mod
    /// atterrissait quand même sous le nom de l'archive. La devinette sur ce nom
    /// ne pouvait pas trancher — « Ford » désigne cinq voitures ici.
    #[test]
    fn sound_parent_read_from_the_game_path() {
        let (base, library, conn, cfg) = sound_fixture("sndpath", FORDS);
        let archive_name = "SCIBSOUND_Ford_GT40_1.1";
        let sfx = base
            .join("src")
            .join(archive_name)
            .join("content")
            .join("cars")
            .join("ks_ford_gt40")
            .join("sfx");
        std::fs::create_dir_all(&sfx).unwrap();
        std::fs::write(sfx.join("GUIDs.txt"), b"X").unwrap();
        std::fs::write(sfx.join("ks_ford_gt40.bank"), b"Y").unwrap();

        let subs = modscan::scan_subs(&base.join("src").join(archive_name));
        assert_eq!(subs.len(), 1, "un seul son détecté");
        assert_eq!(subs[0].parent_id, "sfx", "modscan seul ne voit que le nom du dossier");

        let res = import_subs(
            &conn,
            &cfg,
            &library,
            archive_name,
            &subs,
            true,
            ExtractionMode::InfoOnly,
        );
        assert_eq!(res.len(), 1);
        assert_eq!(
            res[0].parent_id, "ks_ford_gt40",
            "la voiture est lue dans le chemin, pas devinée"
        );
        assert_eq!(res[0].name, archive_name, "nom lisible, pas « sfx »");
    }

    /// Bug réel (`FordGT40_SoundmodV097_AmplifiedNL`) : rien dans le chemin, un
    /// simple `sfx/` à la racine du pack. Mais AC nomme toujours le bank d'après
    /// la voiture — 296 sur 296 dans le corpus — et c'est ce qui tranche.
    #[test]
    fn sound_parent_read_from_the_bank_filename() {
        let (base, library, conn, cfg) = sound_fixture("sndbank", FORDS);
        let archive_name = "FordGT40_SoundmodV097_AmplifiedNL";
        let src = base.join("src").join(archive_name);
        let sfx = src.join("sfx");
        std::fs::create_dir_all(&sfx).unwrap();
        std::fs::write(sfx.join("GUIDs.txt"), b"X").unwrap();
        std::fs::write(sfx.join("ks_ford_gt40.bank"), b"Y").unwrap();

        let subs = modscan::scan_subs(&src);
        let res = import_subs(
            &conn,
            &cfg,
            &library,
            archive_name,
            &subs,
            true,
            ExtractionMode::InfoOnly,
        );
        assert_eq!(res.len(), 1);
        assert_eq!(
            res[0].parent_id, "ks_ford_gt40",
            "la voiture est lue dans le nom du bank"
        );
    }

    /// Un bank au nom générique ne doit **pas** l'emporter : « car » ne désigne
    /// rien, et la devinette sur le nom d'archive reste alors le bon recours.
    /// C'est exactement la forme du test `sound_parent_guessed_from_archive_name`
    /// juste au-dessus, qui ne doit pas régresser.
    #[test]
    fn generic_bank_name_never_wins_over_the_archive_name() {
        let (base, library, conn, cfg) = sound_fixture("sndgeneric", &["ks_lamborghini_huracan_performante"]);
        let archive_name = "Sound - ks_lamborghini_huracan_performante by Marti";
        let src = base.join("src").join(archive_name);
        let sfx = src.join("sfx");
        std::fs::create_dir_all(&sfx).unwrap();
        std::fs::write(sfx.join("GUIDs.txt"), b"X").unwrap();
        std::fs::write(sfx.join("car.bank"), b"Y").unwrap();

        let subs = modscan::scan_subs(&src);
        let res = import_subs(
            &conn,
            &cfg,
            &library,
            archive_name,
            &subs,
            true,
            ExtractionMode::InfoOnly,
        );
        assert_eq!(
            res[0].parent_id, "ks_lamborghini_huracan_performante",
            "« car » ne nomme rien, le nom d'archive reprend la main"
        );
    }

    /// Une voiture que l'utilisateur n'a pas installée : le mod se range quand
    /// même sous l'identifiant que le bank vise, prêt pour le jour où elle le
    /// sera, plutôt que sous un nom d'archive qui ne se rattachera jamais.
    #[test]
    fn sound_for_an_absent_car_is_filed_under_the_id_its_bank_targets() {
        let (base, library, conn, cfg) = sound_fixture("sndabsent", &[]);
        let archive_name = "SomeSoundPack v3";
        let src = base.join("src").join(archive_name);
        let sfx = src.join("sfx");
        std::fs::create_dir_all(&sfx).unwrap();
        std::fs::write(sfx.join("GUIDs.txt"), b"X").unwrap();
        std::fs::write(sfx.join("ks_ford_gt40.bank"), b"Y").unwrap();

        let subs = modscan::scan_subs(&src);
        let res = import_subs(
            &conn,
            &cfg,
            &library,
            archive_name,
            &subs,
            true,
            ExtractionMode::InfoOnly,
        );
        assert_eq!(res[0].parent_id, "ks_ford_gt40", "l'id visé par le bank");
    }

    /// Bug réel : le `ReadMe.txt` livré à côté du `sfx/` n'avait aucun
    /// propriétaire possible et devenait un « autre mod » à lui tout seul, dont
    /// l'unique fichier partait ensuite en ressources. Il appartient au son.
    #[test]
    fn a_file_beside_the_sound_folder_becomes_its_resource() {
        let (base, library, conn, cfg) = sound_fixture("sndannexe", FORDS);
        let archive_name = "FordGT40_SoundmodV097_AmplifiedNL";
        let src = base.join("src").join(archive_name);
        let sfx = src.join("sfx");
        std::fs::create_dir_all(&sfx).unwrap();
        std::fs::write(sfx.join("GUIDs.txt"), b"X").unwrap();
        std::fs::write(sfx.join("ks_ford_gt40.bank"), b"Y").unwrap();
        std::fs::write(src.join("ReadMe.txt"), b"notice").unwrap();

        let subs = modscan::scan_subs(&src);
        assert_eq!(
            subs[0].extra_root.as_deref(),
            Some(src.as_path()),
            "le dossier du pack est déclaré, donc consommé : plus d'« autre mod »"
        );

        let res = import_subs(
            &conn,
            &cfg,
            &library,
            archive_name,
            &subs,
            true,
            ExtractionMode::InfoOnly,
        );
        assert_eq!(res[0].resources_extracted, 1, "la notice est comptée");
        let stored =
            resources::resources_dir_for(&library, "sounds", &["ks_ford_gt40", archive_name]).join("ReadMe.txt");
        assert!(stored.is_file(), "la notice est rangée dans les ressources du son");
    }

    /// Le garde-fou : sous `content/cars/<id>/`, les voisins du `sfx/` sont le
    /// contenu de la voiture. Les avaler comme annexes du son sortirait des
    /// fichiers du mod — très exactement la règle d'or n°3.
    #[test]
    fn car_content_beside_sfx_is_never_taken_for_a_sound_annexe() {
        let (base, _library, _conn, _cfg) = sound_fixture("sndguard", FORDS);
        let car = base
            .join("src")
            .join("SCIBSOUND_Ford_GT40_1.1")
            .join("content")
            .join("cars")
            .join("ks_ford_gt40");
        let sfx = car.join("sfx");
        std::fs::create_dir_all(&sfx).unwrap();
        std::fs::write(sfx.join("GUIDs.txt"), b"X").unwrap();
        std::fs::write(sfx.join("ks_ford_gt40.bank"), b"Y").unwrap();
        std::fs::write(car.join("data.acd"), b"contenu voiture").unwrap();

        let subs = modscan::scan_subs(&base.join("src").join("SCIBSOUND_Ford_GT40_1.1"));
        assert_eq!(subs.len(), 1, "un seul son");
        assert!(
            subs[0].extra_root.is_none(),
            "sous content/cars/<id>/, rien n'est une annexe du son"
        );
    }

    /// Un dossier qui livre autre chose à côté du son n'est pas son emballage :
    /// rien ne dit alors que ce qui l'entoure revient au son.
    #[test]
    fn a_pack_with_another_folder_is_not_a_sound_wrapper() {
        let (base, _library, _conn, _cfg) = sound_fixture("sndmixed", FORDS);
        let src = base.join("src").join("MixedPack");
        let sfx = src.join("sfx");
        std::fs::create_dir_all(&sfx).unwrap();
        std::fs::write(sfx.join("GUIDs.txt"), b"X").unwrap();
        std::fs::write(sfx.join("ks_ford_gt40.bank"), b"Y").unwrap();
        std::fs::create_dir_all(src.join("autre_chose")).unwrap();

        let subs = modscan::scan_subs(&src);
        let sound = subs.iter().find(|s| matches!(s.kind, modscan::SubKind::Sound)).unwrap();
        assert!(sound.extra_root.is_none(), "un second dossier annule l'emballage");
    }

    #[test]
    fn sound_parent_guessed_from_archive_name() {
        // Cas réel : dossier de son nommé comme l'archive, fichiers sous un
        // sous-dossier "sfx" (convention standard AC) — modscan ne peut pas en
        // déduire la voiture cible, seul le nom d'archive/dossier le peut.
        let base = crate::testutil::temp_dir("sndguess");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let now = Local::now().to_rfc3339();

        overlay::upsert_mod(
            &conn,
            "ks_lamborghini_huracan_performante",
            "Car",
            Some("Lamborghini"),
            Some("Huracan Performante"),
            "h",
            None,
            &now,
        )
        .unwrap();

        let archive_name = "Sound - ks_lamborghini_huracan_performante by Marti";
        let src = base.join("src").join(archive_name);
        let sfx = src.join("sfx");
        std::fs::create_dir_all(&sfx).unwrap();
        std::fs::write(sfx.join("GUIDs.txt"), b"X").unwrap();
        std::fs::write(sfx.join("car.bank"), b"Y").unwrap();

        let subs = modscan::scan_subs(&src);
        assert_eq!(subs.len(), 1);
        assert_eq!(
            subs[0].parent_id, "sfx",
            "modscan seul retombe sur le nom générique du dossier"
        );

        let res = import_subs(
            &conn,
            &cfg,
            &library,
            archive_name,
            &subs,
            true,
            ExtractionMode::InfoOnly,
        );
        assert_eq!(res.len(), 1);
        assert_eq!(
            res[0].parent_id, "ks_lamborghini_huracan_performante",
            "voiture retrouvée dans le nom d'archive"
        );
        assert_eq!(res[0].name, archive_name, "nom lisible, pas « sfx »");
    }

    #[test]
    fn sound_parent_guessed_when_bank_files_sit_directly_in_the_dropped_folder() {
        // Bug réel : certains packs posent GUIDs.txt/.bank directement dans le
        // dossier importé, sans sous-dossier sfx/ intermédiaire. `modscan`
        // retombe alors sur le nom de CE dossier comme `parent_id` (ici
        // « 312T_amafmod ») — aussi peu identifiant que "sfx", mais différent
        // de "sfx" au sens strict, donc pas rattrapé par un simple test
        // littéral sur "sfx". Doit quand même déclencher la devinette.
        let base = crate::testutil::temp_dir("sndguess-nosfx");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let now = Local::now().to_rfc3339();

        overlay::upsert_mod(
            &conn,
            "ferrari_312t",
            "Car",
            Some("Ferrari"),
            Some("312T"),
            "h",
            None,
            &now,
        )
        .unwrap();

        let archive_name = "312T_amafmod";
        let src = base.join("src").join(archive_name);
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("GUIDs.txt"), b"X").unwrap();
        std::fs::write(src.join("car.bank"), b"Y").unwrap();

        let subs = modscan::scan_subs(&src);
        assert_eq!(subs.len(), 1);
        assert_eq!(
            subs[0].parent_id, archive_name,
            "modscan retombe sur le nom du dossier lui-même, pas « sfx »"
        );

        let res = import_subs(
            &conn,
            &cfg,
            &library,
            archive_name,
            &subs,
            true,
            ExtractionMode::InfoOnly,
        );
        assert_eq!(res.len(), 1);
        assert_eq!(
            res[0].parent_id, "ferrari_312t",
            "voiture retrouvée malgré un parent_id qui n'est ni « sfx » ni un id connu"
        );
    }

    #[test]
    fn sound_parent_guessed_from_model_segment_without_brand_prefix() {
        // Cas réel rapporté : le dossier de son ne reprend que le modèle
        // (« 312T_amafmod »), pas le préfixe marque de l'id de la voiture
        // (« rss_formula_1970s_312t ») — la correspondance directe (id complet
        // inclus tel quel dans le nom) échoue, il faut comparer par segment.
        let base = crate::testutil::temp_dir("sndguess-segment");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let now = Local::now().to_rfc3339();

        overlay::upsert_mod(
            &conn,
            "rss_formula_1970s_312t",
            "Car",
            Some("RSS"),
            Some("Formula 1970s 312T"),
            "h",
            None,
            &now,
        )
        .unwrap();

        let archive_name = "312T_amafmod";
        let src = base.join("src").join(archive_name);
        let sfx = src.join("sfx");
        std::fs::create_dir_all(&sfx).unwrap();
        std::fs::write(sfx.join("GUIDs.txt"), b"X").unwrap();
        std::fs::write(sfx.join("car.bank"), b"Y").unwrap();

        let subs = modscan::scan_subs(&src);
        let res = import_subs(
            &conn,
            &cfg,
            &library,
            archive_name,
            &subs,
            true,
            ExtractionMode::InfoOnly,
        );
        assert_eq!(res.len(), 1);
        assert_eq!(
            res[0].parent_id, "rss_formula_1970s_312t",
            "voiture retrouvée par segment de modèle, sans le préfixe marque"
        );
    }

    #[test]
    fn sound_parent_not_guessed_when_segment_ambiguous_between_two_cars() {
        // Deux voitures partagent un segment de modèle (ex. deux livrées/eras
        // du même châssis importées séparément) : mieux vaut ne rien deviner
        // que de rattacher au hasard à l'une des deux.
        let base = crate::testutil::temp_dir("sndguess-ambiguous");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let now = Local::now().to_rfc3339();

        overlay::upsert_mod(&conn, "team_a_312t", "Car", None, Some("A 312T"), "h", None, &now).unwrap();
        overlay::upsert_mod(&conn, "team_b_312t", "Car", None, Some("B 312T"), "h", None, &now).unwrap();

        let archive_name = "312T_amafmod";
        let src = base.join("src").join(archive_name);
        let sfx = src.join("sfx");
        std::fs::create_dir_all(&sfx).unwrap();
        std::fs::write(sfx.join("GUIDs.txt"), b"X").unwrap();
        std::fs::write(sfx.join("car.bank"), b"Y").unwrap();

        let subs = modscan::scan_subs(&src);
        let res = import_subs(
            &conn,
            &cfg,
            &library,
            archive_name,
            &subs,
            true,
            ExtractionMode::InfoOnly,
        );
        assert_eq!(res.len(), 1);
        assert_eq!(
            res[0].parent_id, archive_name,
            "ambigu : nom d'archive brut, pas de choix au hasard"
        );
    }
}
