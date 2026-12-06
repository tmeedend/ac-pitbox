//! A car or a track carried in a `.pitbox` (PITBOX§5.9): the mod's own
//! folder, as the library holds its active version, under `<id>/` in the
//! item's folder. Carried only when the sharer said so, mod by mod, and never
//! a protected one.
//!
//! On arrival a mod already in the library is never replaced: it is "already
//! here", whatever its version. One that is not is extracted to a folder of
//! `app_config_dir` and handed to the ordinary import (§4), which moves it
//! into the library — so an embedded mod lands exactly as a dropped folder
//! would, with the same rules and the same report.

use std::io::Read;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

use super::{Body, Item, Kind, Landed, Outcome, Outgoing, Package};
use crate::modscan::ModKind;
use crate::overlay;

/// Where the extracted mods wait for the import, in `app_config_dir`.
pub const WAITING_DIR: &str = "share-imports";

/// `item.json` of a mod: the folder beside it says the rest.
#[derive(Debug, Serialize, Deserialize)]
struct ModItem {
    id: String,
}

/// Whether a mod of the library can travel, and if not why.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Carry {
    Yes,
    /// A model is encrypted: its author did not mean it to be handed on.
    Protected,
    /// In the showcase, or its folder is gone: nothing to carry.
    NoFiles,
    /// Not in the library at all.
    NotHere,
}

/// A mod an export could carry, as the dialog lists it.
#[derive(Debug, Clone, Serialize)]
pub struct Candidate {
    pub kind: Kind,
    pub id: String,
    pub name: String,
    pub carry: Carry,
    pub bytes: u64,
}

fn db(e: rusqlite::Error) -> String {
    e.to_string()
}

/// A model whose first bytes are not the format's magic is encrypted
/// (kn5-format.md): the CSP protection some authors put on their mods.
fn is_protected(folder: &Path) -> bool {
    files_of(folder).any(|(path, _)| {
        path.extension().is_some_and(|x| x.eq_ignore_ascii_case("kn5")) && {
            let mut magic = [0u8; 6];
            std::fs::File::open(&path)
                .and_then(|mut f| f.read_exact(&mut magic))
                .map_or(true, |()| &magic != b"sc6969")
        }
    })
}

/// The files under `folder`, with their path relative to it.
fn files_of(folder: &Path) -> impl Iterator<Item = (PathBuf, PathBuf)> + '_ {
    WalkDir::new(folder)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter_map(move |e| {
            let rel = e.path().strip_prefix(folder).ok()?.to_path_buf();
            Some((e.into_path(), rel))
        })
}

/// The mod's kind as an item, its name, and its folder with its files.
fn locate(
    conn: &Connection,
    library: Option<&Path>,
    id: &str,
) -> Result<Option<(Kind, String, Option<PathBuf>)>, String> {
    let Some(m) = overlay::get_mod(conn, id).map_err(db)? else {
        return Ok(None);
    };
    let kind = match ModKind::from_column(&m.kind) {
        ModKind::Track => Kind::Track,
        _ => Kind::Car,
    };
    let folder = overlay::active_library_path(conn, id)
        .map_err(db)?
        .and_then(|stored| crate::libpath::resolve(library, &stored))
        .filter(|dir| dir.is_dir() && crate::skeleton::read_manifest(dir).is_none());
    let name = m.display_name_user.or(m.display_name).unwrap_or_else(|| id.to_string());
    Ok(Some((kind, name, folder)))
}

/// What each of `ids` would be, carried.
pub fn candidates(conn: &Connection, library: Option<&Path>, ids: &[String]) -> Result<Vec<Candidate>, String> {
    let mut out = Vec::new();
    for id in ids {
        let c = match locate(conn, library, id)? {
            None => Candidate {
                kind: Kind::Car,
                id: id.clone(),
                name: id.clone(),
                carry: Carry::NotHere,
                bytes: 0,
            },
            Some((kind, name, folder)) => {
                let (carry, bytes) = match folder {
                    None => (Carry::NoFiles, 0),
                    Some(dir) if is_protected(&dir) => (Carry::Protected, 0),
                    Some(dir) => (
                        Carry::Yes,
                        files_of(&dir)
                            .filter_map(|(p, _)| p.metadata().ok())
                            .map(|m| m.len())
                            .sum(),
                    ),
                };
                Candidate {
                    kind,
                    id: id.clone(),
                    name,
                    carry,
                    bytes,
                }
            }
        };
        out.push(c);
    }
    Ok(out)
}

/// The mods `ids` as items, their files read from the disk as the zip is
/// written. One that cannot travel refuses the whole export: the dialog only
/// offers those that can.
pub fn export_items(conn: &Connection, library: Option<&Path>, ids: &[String]) -> Result<Vec<Outgoing>, String> {
    let refused = || crate::errors::SHARE_NOT_EXPORTABLE.to_string();
    let mut out = Vec::new();
    for id in ids {
        let (kind, name, folder) = locate(conn, library, id)?.ok_or_else(refused)?;
        let folder = folder.filter(|dir| !is_protected(dir)).ok_or_else(refused)?;
        let mut o = Outgoing::new(kind, id, &name, &ModItem { id: id.clone() })?;
        for (path, rel) in files_of(&folder) {
            let rel = rel.to_string_lossy().replace('\\', "/");
            o.files.push((format!("{id}/{rel}"), Body::Disk(path)));
        }
        out.push(o);
    }
    Ok(out)
}

/// A mod id is a folder name of `content/`: nothing that could climb out.
fn plain_id(id: &str) -> bool {
    !id.is_empty() && id != "." && id != ".." && !id.contains(['/', '\\', ':'])
}

/// Brings the file's mods in (PITBOX§6, §5.9): those already in the library
/// stay as they are; the others are extracted under `waiting` and returned,
/// for the import to take.
pub fn land(
    conn: &Connection,
    pkg: &mut Package,
    items: &[Item],
    waiting: &Path,
) -> Result<(Vec<Landed>, Vec<PathBuf>), String> {
    let mut landed = Vec::new();
    let mut folders = Vec::new();
    for item in items {
        let body: ModItem = pkg.body(item)?;
        if !plain_id(&body.id) {
            return Err(crate::errors::SHARE_NOT_A_PITBOX.into());
        }
        let outcome = if overlay::get_mod(conn, &body.id).map_err(db)?.is_some() {
            Outcome::AlreadyHere
        } else {
            let dest = waiting.join(uuid::Uuid::new_v4().simple().to_string()).join(&body.id);
            extract(pkg, &format!("{}{}/", item.path, body.id), &dest)?;
            folders.push(dest);
            Outcome::Added
        };
        landed.push(Landed {
            kind: item.kind,
            id: body.id,
            name: item.name.clone(),
            outcome,
        });
    }
    Ok((landed, folders))
}

/// Every entry under `prefix` into `dest`, streamed: a mod weighs gigabytes.
fn extract(pkg: &mut Package, prefix: &str, dest: &Path) -> Result<(), String> {
    for i in 0..pkg.zip.len() {
        let mut entry = pkg.zip.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = entry.name().strip_prefix(prefix).map(str::to_string) else {
            continue;
        };
        // `enclosed_name` refuses an entry that climbs out of the zip.
        if entry.is_dir() || rel.is_empty() || entry.enclosed_name().is_none() {
            continue;
        }
        let target = dest.join(&rel);
        if !target.starts_with(dest) || rel.split('/').any(|part| part == "..") {
            return Err(crate::errors::SHARE_NOT_A_PITBOX.into());
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let mut out = std::fs::File::create(&target).map_err(|e| format!("{}: {e}", target.display()))?;
        std::io::copy(&mut entry, &mut out).map_err(|e| format!("{}: {e}", target.display()))?;
    }
    Ok(())
}

/// Empties the waiting folder of earlier imports: what the import took is
/// gone from it already, what remains was refused and stays in no one's way.
pub fn clear_waiting(waiting: &Path) {
    if waiting.is_dir() {
        if let Err(e) = std::fs::remove_dir_all(waiting) {
            log::warn!("share: {} not emptied ({e})", waiting.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car(conn: &Connection, library: &Path, id: &str, magic: &[u8]) {
        let dir = library.join("cars").join(id).join("v1");
        std::fs::create_dir_all(dir.join("data")).unwrap();
        std::fs::write(dir.join("data").join("car.ini"), b"[INFO]").unwrap();
        std::fs::write(dir.join(format!("{id}.kn5")), magic).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(conn, id, "Car", Some("B"), Some("A car"), "h", None, &now).unwrap();
        let stored = format!("cars/{id}/v1");
        overlay::insert_version(
            conn,
            &format!("{id}-v1"),
            id,
            Some("1.0"),
            None,
            &now,
            &stored,
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(conn, id, &format!("{id}-v1")).unwrap();
    }

    /// PITBOX§5.9: a mod travels whole from its library folder, a protected
    /// one never; on arrival one already in the library stays as it is, and
    /// one that is not is extracted for the import, file for file.
    #[test]
    fn a_mod_travels_whole_unless_protected_and_never_replaces_one() {
        let base = crate::testutil::temp_dir("share-mods");
        let library = base.join("library");
        let a = overlay::open(&base.join("a.sqlite")).unwrap();
        car(&a, &library, "open_car", b"sc6969 model");
        car(&a, &library, "locked_car", b"\x00\x01encrypted");

        let ids = ["open_car".to_string(), "locked_car".to_string(), "ghost".to_string()];
        let found = candidates(&a, Some(&library), &ids).unwrap();
        let carry: Vec<Carry> = found.iter().map(|c| c.carry).collect();
        assert_eq!(carry, [Carry::Yes, Carry::Protected, Carry::NotHere]);
        assert!(found[0].bytes > 0, "its weight is told");
        assert!(
            export_items(&a, Some(&library), &ids[1..2]).is_err(),
            "never a protected mod"
        );

        let file = base.join("car.pitbox");
        super::super::write(&file, "1.0.0", export_items(&a, Some(&library), &ids[..1]).unwrap()).unwrap();
        let mut pkg = super::super::read(&file).unwrap();
        let items = pkg.manifest.items.clone();
        assert_eq!(items[0].kind, Kind::Car);

        let waiting = base.join(WAITING_DIR);
        let (landed, folders) = land(&a, &mut pkg, &items, &waiting).unwrap();
        assert_eq!(
            (landed[0].outcome, folders.len()),
            (Outcome::AlreadyHere, 0),
            "the library keeps its own"
        );

        let b = overlay::open(&base.join("b.sqlite")).unwrap();
        let (landed, folders) = land(&b, &mut pkg, &items, &waiting).unwrap();
        assert_eq!(landed[0].outcome, Outcome::Added);
        assert!(folders[0].ends_with("open_car"), "the mod's own folder, for the import");
        assert!(folders[0].join("data").join("car.ini").is_file(), "{:?}", folders[0]);
        assert!(folders[0].join("open_car.kn5").is_file());

        clear_waiting(&waiting);
        assert!(!waiting.exists(), "the waiting folder is emptied");
    }
}
