//! A car or a track carried in a `.pitbox` (PITBOX§5.9): the mod's own
//! folder, as the library holds its active version, at its place in the game
//! with what it needs beside it (`pack`). Carried only when the sharer said
//! so, mod by mod, and never a protected one.
//!
//! On arrival a mod already in the library is never replaced: it is "already
//! here", whatever its version. One that is not is extracted to a folder of
//! `app_config_dir`, with a manifest of its own, and handed to the ordinary
//! import (§4) — so an embedded mod lands exactly as its archive would, with
//! the same rules and the same report.

use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use super::pack::{self, Part};
use super::{plain_id, Item, Kind, Landed, Manifest, Outcome, Outgoing, Package};
use crate::config::AppConfig;
use crate::overlay;
use crate::usermeta::EntityKind;

/// Where the extracted mods wait for the import, in `app_config_dir`.
pub const WAITING_DIR: &str = "share-imports";

/// `item.json` of a mod of a version 1 file: the folder beside it says the rest.
#[derive(Debug, Deserialize)]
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

/// A mod as the base places it: read under the lock, its files looked at
/// after it is released. `None` for one the library does not hold.
pub struct Located {
    id: String,
    found: Option<Part>,
}

/// Where each of `ids` is.
pub fn locate(conn: &Connection, cfg: &AppConfig, ids: &[String]) -> Result<Vec<Located>, String> {
    ids.iter()
        .map(|id| {
            let here = overlay::mod_exists(conn, id).map_err(db)?;
            Ok(Located {
                id: id.clone(),
                found: here.then(|| pack::locate(conn, cfg, EntityKind::Mod, id)).transpose()?,
            })
        })
        .collect()
}

/// What each mod would be, carried.
pub fn candidates(located: &[Located]) -> Vec<Candidate> {
    located
        .iter()
        .map(|l| {
            let (carry, bytes) = l.found.as_ref().map_or((Carry::NotHere, 0), Part::check);
            Candidate {
                kind: l.found.as_ref().map_or(Kind::Car, |p| p.kind),
                id: l.id.clone(),
                name: l.found.as_ref().map_or_else(|| l.id.clone(), |p| p.name.clone()),
                carry,
                bytes,
            }
        })
        .collect()
}

/// The located mods as items, their files read from the disk as the zip is
/// written. One that cannot travel refuses the whole export: the dialog only
/// offers those that can.
pub fn export_items(cfg: &AppConfig, located: &[Located]) -> Result<Vec<Outgoing>, String> {
    located
        .iter()
        .map(|l| {
            let part = l.found.as_ref().ok_or(crate::errors::SHARE_NOT_EXPORTABLE)?;
            Ok(part.outgoing(cfg, "", false)?.0)
        })
        .collect()
}

/// A mod of the file the library lacks, to extract once the base is let go.
pub struct Pending {
    item: Item,
    id: String,
}

/// Decides the file's content items (PITBOX§6, PITBOX§5.9): the cars and
/// tracks already in the library stay as they are, the rest is left to
/// [`extract_all`] and to the import.
pub fn decide(conn: &Connection, pkg: &mut Package, items: &[Item]) -> Result<(Vec<Landed>, Vec<Pending>), String> {
    let mut landed = Vec::new();
    let mut pending = Vec::new();
    for item in items {
        let id = if item.in_game_layout() {
            item.id.clone()
        } else {
            pkg.body::<ModItem>(item)?.id
        };
        if !plain_id(&id) {
            return Err(crate::errors::SHARE_NOT_A_PITBOX.into());
        }
        if matches!(item.kind, Kind::Car | Kind::Track) && overlay::mod_exists(conn, &id).map_err(db)? {
            landed.push(Landed {
                kind: item.kind,
                id,
                name: item.name.clone(),
                outcome: Outcome::AlreadyHere,
            });
        } else {
            pending.push(Pending { item: item.clone(), id });
        }
    }
    Ok((landed, pending))
}

/// Extracts the `pending` mods under `waiting`, for the import to take: each
/// as an archive of its own would be, extracted, its manifest included.
pub fn extract_all(
    pkg: &mut Package,
    pending: &[Pending],
    waiting: &Path,
) -> Result<(Vec<Landed>, Vec<PathBuf>), String> {
    let mut landed = Vec::new();
    let mut folders = Vec::new();
    for p in pending {
        let item = &p.item;
        let name = pack::file_name(if item.in_game_layout() { &item.name } else { &p.id });
        let dest = waiting.join(uuid::Uuid::new_v4().simple().to_string()).join(name);
        if item.in_game_layout() {
            extract(pkg, &dest, |entry| {
                let own = entry.starts_with(&item.path) && !(item.path.is_empty() && entry.starts_with(super::ITEMS));
                (own || item.also.iter().any(|a| a == entry)).then(|| entry.to_string())
            })?;
            let alone = Manifest {
                items: vec![item.clone()],
                ..pkg.manifest.clone()
            };
            let raw = serde_json::to_vec_pretty(&alone).map_err(|e| e.to_string())?;
            let path = dest.join(super::MANIFEST);
            std::fs::create_dir_all(&dest)
                .and_then(|()| std::fs::write(&path, raw))
                .map_err(|e| format!("{}: {e}", path.display()))?;
        } else {
            let prefix = format!("{}{}/", item.path, p.id);
            extract(pkg, &dest, |entry| entry.strip_prefix(&prefix).map(str::to_string))?;
        }
        folders.push(dest);
        landed.push(Landed {
            kind: item.kind,
            id: p.id.clone(),
            name: item.name.clone(),
            outcome: Outcome::Added,
        });
    }
    Ok((landed, folders))
}

/// Every entry `place` gives a path to, at that path in `dest`, streamed: a
/// mod weighs gigabytes.
fn extract(pkg: &mut Package, dest: &Path, place: impl Fn(&str) -> Option<String>) -> Result<(), String> {
    for i in 0..pkg.zip.len() {
        let mut entry = pkg.zip.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = place(entry.name()) else {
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

    pub(in crate::share) fn library_at(library: &Path) -> AppConfig {
        AppConfig {
            library_path: Some(library.to_path_buf()),
            ..Default::default()
        }
    }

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
        let cfg = library_at(&library);
        car(&a, &library, "open_car", b"sc6969 model");
        car(&a, &library, "locked_car", b"\x00\x01encrypted");

        let ids = ["open_car".to_string(), "locked_car".to_string(), "ghost".to_string()];
        let found = candidates(&locate(&a, &cfg, &ids).unwrap());
        let carry: Vec<Carry> = found.iter().map(|c| c.carry).collect();
        assert_eq!(carry, [Carry::Yes, Carry::Protected, Carry::NotHere]);
        assert!(found[0].bytes > 0, "its weight is told");
        assert!(
            export_items(&cfg, &locate(&a, &cfg, &ids[1..2]).unwrap()).is_err(),
            "never a protected mod"
        );

        let file = base.join("car.pitbox");
        let open = export_items(&cfg, &locate(&a, &cfg, &ids[..1]).unwrap()).unwrap();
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
        let placed = folders[0].join("content").join("cars").join("open_car");
        assert!(placed.join("data").join("car.ini").is_file(), "{:?}", folders[0]);
        assert!(placed.join("open_car.kn5").is_file());
        let raw = std::fs::read_to_string(folders[0].join(super::super::MANIFEST)).unwrap();
        let alone = super::super::parse_manifest(&raw).unwrap();
        assert_eq!(alone.items, items, "its own manifest goes with it, for the import");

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

    /// PITBOX§3: a file written before mods were laid out as the game is still
    /// lands, as the mod's own folder.
    #[test]
    fn a_mod_of_an_older_pitbox_still_lands() {
        use std::io::Write;
        let base = crate::testutil::temp_dir("share-v1");
        let file = base.join("old.pitbox");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&file).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        for (name, body) in [
            (
                "pitbox.json",
                r#"{"format":1,"app_version":"0.12.0","exported_at":"","items":[
                    {"kind":"car","id":"my.car","name":"My car","version":1,"path":"items/car-my_car/"}]}"#,
            ),
            ("items/car-my_car/item.json", r#"{"id":"my.car"}"#),
            ("items/car-my_car/my.car/data/car.ini", "[INFO]"),
        ] {
            zip.start_file(name, options).unwrap();
            zip.write_all(body.as_bytes()).unwrap();
        }
        zip.finish().unwrap();

        let conn = overlay::open(&base.join("b.sqlite")).unwrap();
        let mut pkg = super::super::read(&file).unwrap();
        let items = pkg.manifest.items.clone();
        let (_, pending) = decide(&conn, &mut pkg, &items).unwrap();
        let (landed, folders) = extract_all(&mut pkg, &pending, &base.join(WAITING_DIR)).unwrap();
        assert_eq!(landed[0].id, "my.car");
        assert!(folders[0].ends_with("my.car"), "{:?}", folders[0]);
        assert!(folders[0].join("data").join("car.ini").is_file());
    }
}
