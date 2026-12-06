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

/// A mod as the base places it: read under the lock, its files looked at
/// after it is released — a mod weighs gigabytes, and the base must not wait
/// for them.
pub struct Located {
    id: String,
    /// Its kind as an item, its name, and its folder when it has its files;
    /// `None` for a mod the library does not hold.
    found: Option<(Kind, String, Option<PathBuf>)>,
}

/// Where each of `ids` is.
pub fn locate(conn: &Connection, library: Option<&Path>, ids: &[String]) -> Result<Vec<Located>, String> {
    let mut out = Vec::new();
    for id in ids {
        let found = match overlay::get_mod(conn, id).map_err(db)? {
            None => None,
            Some(m) => {
                let kind = match ModKind::from_column(&m.kind) {
                    ModKind::Track => Kind::Track,
                    _ => Kind::Car,
                };
                let folder = overlay::active_library_path(conn, id)
                    .map_err(db)?
                    .and_then(|stored| crate::libpath::resolve(library, &stored));
                let name = m.display_name_user.or(m.display_name).unwrap_or_else(|| id.to_string());
                Some((kind, name, folder))
            }
        };
        out.push(Located { id: id.clone(), found });
    }
    Ok(out)
}

/// The folder of a located mod, if its files are there: not in the showcase.
fn files_here(folder: &Option<PathBuf>) -> Option<&Path> {
    folder
        .as_deref()
        .filter(|dir| dir.is_dir() && crate::skeleton::read_manifest(dir).is_none())
}

/// What each mod would be, carried.
pub fn candidates(located: &[Located]) -> Vec<Candidate> {
    located
        .iter()
        .map(|l| match &l.found {
            None => Candidate {
                kind: Kind::Car,
                id: l.id.clone(),
                name: l.id.clone(),
                carry: Carry::NotHere,
                bytes: 0,
            },
            Some((kind, name, folder)) => {
                let (carry, bytes) = match files_here(folder) {
                    None => (Carry::NoFiles, 0),
                    Some(dir) if is_protected(dir) => (Carry::Protected, 0),
                    Some(dir) => (
                        Carry::Yes,
                        files_of(dir)
                            .filter_map(|(p, _)| p.metadata().ok())
                            .map(|m| m.len())
                            .sum(),
                    ),
                };
                Candidate {
                    kind: *kind,
                    id: l.id.clone(),
                    name: name.clone(),
                    carry,
                    bytes,
                }
            }
        })
        .collect()
}

/// The located mods as items, their files read from the disk as the zip is
/// written. One that cannot travel refuses the whole export: the dialog only
/// offers those that can.
pub fn export_items(located: &[Located]) -> Result<Vec<Outgoing>, String> {
    let refused = || crate::errors::SHARE_NOT_EXPORTABLE.to_string();
    let mut out = Vec::new();
    for l in located {
        let (kind, name, folder) = l.found.as_ref().ok_or_else(refused)?;
        let folder = files_here(folder)
            .filter(|dir| !is_protected(dir))
            .ok_or_else(refused)?;
        let id = &l.id;
        let mut o = Outgoing::new(*kind, id, name, &ModItem { id: id.clone() })?;
        for (path, rel) in files_of(folder) {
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

/// A mod of the file the library lacks, to extract once the base is let go.
pub struct Pending {
    item: Item,
    id: String,
}

/// Decides the file's mods (PITBOX§6, PITBOX§5.9): those already in the
/// library stay as they are, the others are left to [`extract_all`].
pub fn decide(conn: &Connection, pkg: &mut Package, items: &[Item]) -> Result<(Vec<Landed>, Vec<Pending>), String> {
    let mut landed = Vec::new();
    let mut pending = Vec::new();
    for item in items {
        let body: ModItem = pkg.body(item)?;
        if !plain_id(&body.id) {
            return Err(crate::errors::SHARE_NOT_A_PITBOX.into());
        }
        if overlay::get_mod(conn, &body.id).map_err(db)?.is_some() {
            landed.push(Landed {
                kind: item.kind,
                id: body.id,
                name: item.name.clone(),
                outcome: Outcome::AlreadyHere,
            });
        } else {
            pending.push(Pending {
                item: item.clone(),
                id: body.id,
            });
        }
    }
    Ok((landed, pending))
}

/// Extracts the `pending` mods under `waiting`, for the import to take.
pub fn extract_all(
    pkg: &mut Package,
    pending: &[Pending],
    waiting: &Path,
) -> Result<(Vec<Landed>, Vec<PathBuf>), String> {
    let mut landed = Vec::new();
    let mut folders = Vec::new();
    for p in pending {
        let dest = waiting.join(uuid::Uuid::new_v4().simple().to_string()).join(&p.id);
        extract(pkg, &format!("{}{}/", p.item.path, p.id), &dest)?;
        folders.push(dest);
        landed.push(Landed {
            kind: p.item.kind,
            id: p.id.clone(),
            name: p.item.name.clone(),
            outcome: Outcome::Added,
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
pub(super) mod tests {
    use super::*;

    pub(in crate::share) fn car(conn: &Connection, library: &Path, id: &str, magic: &[u8]) {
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
        let found = candidates(&locate(&a, Some(&library), &ids).unwrap());
        let carry: Vec<Carry> = found.iter().map(|c| c.carry).collect();
        assert_eq!(carry, [Carry::Yes, Carry::Protected, Carry::NotHere]);
        assert!(found[0].bytes > 0, "its weight is told");
        assert!(
            export_items(&locate(&a, Some(&library), &ids[1..2]).unwrap()).is_err(),
            "never a protected mod"
        );

        let file = base.join("car.pitbox");
        let open = export_items(&locate(&a, Some(&library), &ids[..1]).unwrap()).unwrap();
        super::super::write(&file, "1.0.0", open).unwrap();
        let mut pkg = super::super::read(&file).unwrap();
        let items = pkg.manifest.items.clone();
        assert_eq!(items[0].kind, Kind::Car);

        let waiting = base.join(WAITING_DIR);
        let (landed, pending) = decide(&a, &mut pkg, &items).unwrap();
        assert_eq!(
            (landed[0].outcome, pending.len()),
            (Outcome::AlreadyHere, 0),
            "the library keeps its own"
        );

        let b = overlay::open(&base.join("b.sqlite")).unwrap();
        let (here, pending) = decide(&b, &mut pkg, &items).unwrap();
        assert!(here.is_empty());
        let (landed, folders) = extract_all(&mut pkg, &pending, &waiting).unwrap();
        assert_eq!(landed[0].outcome, Outcome::Added);
        assert!(folders[0].ends_with("open_car"), "the mod's own folder, for the import");
        assert!(folders[0].join("data").join("car.ini").is_file(), "{:?}", folders[0]);
        assert!(folders[0].join("open_car.kn5").is_file());

        clear_waiting(&waiting);
        assert!(!waiting.exists(), "the waiting folder is emptied");
    }

    /// PITBOX§4: an entry that would climb out of its mod's folder refuses
    /// the extraction, and nothing lands outside the waiting folder.
    #[test]
    fn an_entry_climbing_out_of_its_mod_is_refused() {
        use std::io::Write;
        let base = crate::testutil::temp_dir("share-mods-climb");
        let file = base.join("evil.pitbox");
        let manifest = serde_json::json!({
            "format": 1, "app_version": "1", "exported_at": "",
            "items": [{ "kind": "car", "id": "x", "name": "X", "version": 1, "path": "items/car-x/" }]
        });
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&file).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        for (name, bytes) in [
            (super::super::MANIFEST, manifest.to_string().into_bytes()),
            ("items/car-x/item.json", br#"{"id":"x"}"#.to_vec()),
            ("items/car-x/x/../../evil.txt", b"evil".to_vec()),
        ] {
            zip.start_file(name, opts).unwrap();
            zip.write_all(&bytes).unwrap();
        }
        zip.finish().unwrap();

        let conn = overlay::open(&base.join("b.sqlite")).unwrap();
        let mut pkg = super::super::read(&file).unwrap();
        let items = pkg.manifest.items.clone();
        let (_, pending) = decide(&conn, &mut pkg, &items).unwrap();
        let waiting = base.join(WAITING_DIR);
        assert_eq!(
            extract_all(&mut pkg, &pending, &waiting).err().as_deref(),
            Some(crate::errors::SHARE_NOT_A_PITBOX)
        );
        assert!(
            !base.join("evil.txt").exists() && !waiting.join("evil.txt").exists(),
            "nothing climbed out"
        );
    }
}
