//! Watching the Downloads folder while a list of links sends the user to the
//! browser (§4.8): the archive the browser drops there is offered for import.
//!
//! **Polling, on purpose.** The frontend asks every 2 seconds, and only while
//! a watch is on — started by an "Open" of the list, stopped with it. One
//! listing of one folder, names and sizes, without going down into it: far
//! cheaper than it sounds, and nothing to tear down when the app closes.
//! `ReadDirectoryChangesW` would wake on every temporary file a browser
//! writes and still need the size check below; a crate for it would be a
//! dependency for a folder looked at a few minutes a month.
//!
//! **Arrived means finished.** Browsers write under a temporary name
//! (`.crdownload`, `.part`) and rename at the end, but not all of them, and a
//! copy into the folder is written in place: an archive counts only once its
//! size has not moved between two looks. What was there when the watch
//! started is never offered.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::Serialize;

/// An archive the browser finished writing.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Arrived {
    pub path: String,
    pub name: String,
    /// The site the browser got it from (`Zone.Identifier`), to tie it to
    /// the address that was opened.
    pub site: Option<String>,
}

/// One watch of one folder.
#[derive(Debug)]
pub struct Watch {
    dir: PathBuf,
    /// Names already there or already offered: never offered (again).
    seen: HashSet<String>,
    /// Archives seen growing: name → size at the last look.
    growing: HashMap<String, u64>,
}

impl Watch {
    /// Starts watching `dir`: everything in it now is left alone.
    pub fn start(dir: PathBuf) -> Self {
        let seen = listing(&dir).into_iter().map(|(name, _)| name).collect();
        Self {
            dir,
            seen,
            growing: HashMap::new(),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Looks at the folder once; returns the archives that arrived since the
    /// last look.
    pub fn poll(&mut self) -> Vec<Arrived> {
        let listing = listing(&self.dir);
        self.step(listing)
            .into_iter()
            .map(|name| {
                let path = self.dir.join(&name);
                Arrived {
                    site: crate::archive::read_origin(&path).and_then(|o| o.site),
                    path: path.to_string_lossy().into_owned(),
                    name,
                }
            })
            .collect()
    }

    /// The decision, without the disk: given the folder's archives now, the
    /// names that arrived.
    fn step(&mut self, listing: Vec<(String, u64)>) -> Vec<String> {
        let mut arrived = Vec::new();
        let mut growing = HashMap::new();
        for (name, size) in listing {
            if self.seen.contains(&name) || !is_archive(&name) {
                continue;
            }
            if size > 0 && self.growing.get(&name) == Some(&size) {
                self.seen.insert(name.clone());
                arrived.push(name);
            } else {
                growing.insert(name, size);
            }
        }
        // A file gone between two looks (renamed, deleted) is forgotten.
        self.growing = growing;
        arrived
    }
}

fn is_archive(name: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, ext)| ["zip", "7z", "rar"].iter().any(|a| a.eq_ignore_ascii_case(ext)))
}

/// The files directly in `dir`, with their sizes. Folders and links are left
/// out; an unreadable folder is an empty one.
fn listing(dir: &Path) -> Vec<(String, u64)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| Some((e.file_name().into_string().ok()?, e.metadata().ok()?.len())))
        .collect()
}

/// The user's Downloads folder, where Windows says it is (it can be moved).
pub fn downloads_dir() -> Option<PathBuf> {
    dirs::download_dir().filter(|d| d.is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rule (§4.8): an archive counts once its size has stopped moving, and
    /// only once; what was there at the start, or is no archive, never does.
    #[test]
    fn an_archive_arrives_once_its_size_stops_moving() {
        let base = crate::testutil::temp_dir("downloads-watch");
        std::fs::write(base.join("old.zip"), b"PK").unwrap();
        let mut watch = Watch::start(base.to_path_buf());

        let mut look = |list: &[(&str, u64)]| watch.step(list.iter().map(|(n, s)| (n.to_string(), *s)).collect());
        assert!(
            look(&[("old.zip", 2), ("car.7z", 100)]).is_empty(),
            "first seen: maybe still writing"
        );
        assert!(look(&[("old.zip", 2), ("car.7z", 500)]).is_empty(), "still growing");
        assert_eq!(
            look(&[("old.zip", 2), ("car.7z", 500)]),
            vec!["car.7z"],
            "stopped: arrived"
        );
        assert!(look(&[("old.zip", 2), ("car.7z", 500)]).is_empty(), "offered once");
        assert!(look(&[("notes.pdf", 9)]).is_empty());
        assert!(look(&[("notes.pdf", 9)]).is_empty(), "not an archive");
        assert!(look(&[("x.zip.crdownload", 9)]).is_empty());
        assert!(
            look(&[("x.zip.crdownload", 9)]).is_empty(),
            "a browser's temporary name"
        );
        assert!(look(&[("empty.rar", 0)]).is_empty());
        assert!(
            look(&[("empty.rar", 0)]).is_empty(),
            "an empty file is not an archive yet"
        );
    }

    /// Rule (§4.8): the watch reads the real folder, one level only.
    #[test]
    fn the_watch_reads_the_folder_one_level_deep() {
        let base = crate::testutil::temp_dir("downloads-watch-disk");
        let mut watch = Watch::start(base.to_path_buf());
        std::fs::create_dir(base.join("sub")).unwrap();
        std::fs::write(base.join("sub/inner.zip"), b"PK").unwrap();
        std::fs::write(base.join("track.zip"), b"PK\x03\x04").unwrap();
        assert!(watch.poll().is_empty());
        let arrived = watch.poll();
        assert_eq!(arrived.len(), 1, "a sub-folder is not looked into: {arrived:?}");
        assert_eq!(arrived[0].name, "track.zip");
        assert!(arrived[0].path.ends_with("track.zip"));
    }
}
