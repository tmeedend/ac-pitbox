//! A skin or a sound whose `pitbox.json` says what it is and what it was made
//! for (PITBOX§6.2): filed under that host without a guess, and recognised
//! when a new version of it comes.

use std::path::Path;

use rusqlite::Connection;

use super::{destination, host_exists, record_sub, skins, sounds, track_skins, SubChange, SubImported};
use crate::config::AppConfig;
use crate::overlay::{self, SubModRow};
use crate::resources::{self, ExtractionMode, Source};
use crate::share::{Item, Kind};
use crate::usermeta::EntityKind;

/// Files `item`, whose files are in `dir`. The same files as one already here
/// change nothing; the same identifier replaces its files, in its own row and
/// as it was, on or off; anything else is added, beside one of the same name.
#[allow(clippy::too_many_arguments)]
pub fn import_declared(
    conn: &Connection,
    cfg: &AppConfig,
    library: &Path,
    source_name: &str,
    item: &Item,
    dir: &Path,
    copy: bool,
    mode: ExtractionMode,
) -> Result<SubImported, String> {
    let host = item
        .original
        .as_ref()
        .ok_or_else(|| crate::errors::SHARE_NOT_A_PITBOX.to_string())?;
    let (sub_type, root) = match (item.kind, host.kind) {
        (Kind::Sound, _) => ("SOUND", "sounds"),
        (_, Kind::Track) => ("TRACK_SKIN", "track_skins"),
        _ => ("SKIN", "skins"),
    };
    // A skin is its folder's name, for the game as for the library.
    let base = match item.kind {
        Kind::Sound => crate::share::pack::file_name(&item.name),
        _ => dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
    };
    let done = |name: &str, change| SubImported {
        sub_type: sub_type.into(),
        parent_id: host.id.clone(),
        name: name.to_string(),
        projected: false,
        warning: None,
        parent_known: host_exists(conn, &host.id),
        awaiting_decision: false,
        resources_extracted: 0,
        change,
    };
    let find = |name: &str| overlay::find_sub(conn, sub_type, &host.id, name).map_err(|e| e.to_string());
    let same_files = |row: &SubModRow| {
        crate::libpath::resolve(Some(library), &row.library_path)
            .is_some_and(|d| matches!(crate::identity::content_differs(dir, &d), Ok(false)))
    };

    let known = match overlay::known_as(conn, EntityKind::SubMod, item).map_err(|e| e.to_string())? {
        Some(id) => overlay::get_sub_mod(conn, &id)
            .map_err(|e| e.to_string())?
            .filter(|r| r.sub_type == sub_type && r.parent_id == host.id),
        None => None,
    };
    let mut name = base.clone();
    if let Some(row) = known {
        if !row.is_skeleton() {
            let change = if same_files(&row) {
                SubChange::AlreadyHere
            } else {
                replace_files(conn, cfg, library, &row, root, dir, copy, mode)?;
                SubChange::Updated
            };
            overlay::learn_about(conn, EntityKind::SubMod, &row.id, item);
            return Ok(done(&row.name, change));
        }
        name = row.name;
    } else {
        // The name may be taken by another work, which stays.
        let mut n = 2;
        loop {
            match find(&name)? {
                Some(row) if row.is_skeleton() => break,
                Some(row) if same_files(&row) => {
                    overlay::learn_about(conn, EntityKind::SubMod, &row.id, item);
                    return Ok(done(&row.name, SubChange::AlreadyHere));
                }
                // Windows ignores the case the base does not: the folder too.
                None if !library.join(root).join(&host.id).join(&name).exists() => break,
                _ => {}
            }
            name = format!("{base} ({n})");
            n += 1;
        }
    }

    let new_dest = library.join(root).join(&host.id).join(&name);
    let (dest, freed) =
        destination(conn, library, sub_type, &host.id, &name, new_dest).ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    let res_dir = resources::resources_dir_for(library, root, &[&host.id, &name]);
    let resources_extracted = resources::file_mod(dir, &dest, &res_dir, mode, !copy, Source::ModFolder)?;
    let stored = crate::libpath::to_relative(Some(library), &dest);
    record_sub(conn, freed.as_deref(), sub_type, &host.id, &name, &stored, source_name);
    if let Some(row) = find(&name)? {
        overlay::learn_about(conn, EntityKind::SubMod, &row.id, item);
    }
    let mut out = SubImported {
        resources_extracted,
        ..done(&name, SubChange::Added)
    };
    if item.kind == Kind::Skin {
        (out.projected, out.warning) = skins::project_skin(conn, cfg, &host.id, &name, &dest, host.kind == Kind::Track);
        if out.projected {
            super::redeploy_host(conn, cfg, &host.id);
        }
    }
    Ok(out)
}

/// New files for `row`, which keeps its name, notes and switch. The old ones
/// step aside until the new are in, and come back if they cannot be.
#[allow(clippy::too_many_arguments)]
fn replace_files(
    conn: &Connection,
    cfg: &AppConfig,
    library: &Path,
    row: &SubModRow,
    root: &str,
    dir: &Path,
    copy: bool,
    mode: ExtractionMode,
) -> Result<(), String> {
    let dest =
        crate::libpath::resolve(Some(library), &row.library_path).ok_or(crate::errors::LIBRARY_NOT_CONFIGURED)?;
    let res_dir = resources::resources_dir_for(library, root, &[&row.parent_id, &row.name]);
    crate::layers::swap_folder(library, &dest, !copy, || {
        resources::file_mod(dir, &dest, &res_dir, mode, !copy, Source::ModFolder).map(|_| ())
    })?;
    if let Err(e) = overlay::mark_sub_full(conn, &row.id, &row.library_path, &chrono::Local::now().to_rfc3339()) {
        log::warn!("date of the new files of {}: {e}", row.id);
    }
    // The junction of a skin leads to `dest` still; what was copied from the
    // library into the game is laid again.
    match row.sub_type.as_str() {
        "SOUND" if row.is_active => sounds::activate_sound(conn, cfg, &row.id),
        "SOUND" => Ok(()),
        "TRACK_SKIN" if row.is_active => track_skins::set_track_skin_active(conn, cfg, &row.parent_id, &row.name, true),
        _ => {
            super::redeploy_host(conn, cfg, &row.parent_id);
            Ok(())
        }
    }
}
