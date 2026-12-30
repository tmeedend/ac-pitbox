//! What an archive holds: what its `pitbox.json` declares (PITBOX§6.2), and
//! for everything else what the scan recognises.
//!
//! A declared item is taken at its word on what it is and what it attaches
//! to: none of the guesses made for an archive without a manifest apply to
//! it. What the manifest does not name — the modder added a file by hand — is
//! scanned as ever, so nothing is lost for lack of a line.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use super::bulk::BulkAddon;
use super::ArchiveResult;
use crate::config::AppConfig;
use crate::modscan::{self, FoundApp, FoundMod, FoundSub, ModKind};
use crate::resources::ExtractionMode;
use crate::share::{self, Item, Kind};

/// How many wrapping folders are crossed to find the manifest: an archive
/// packed again by hand often gains one.
const MAX_WRAPPERS: usize = 3;

/// The items of the manifest, each with its folder.
#[derive(Default)]
pub(super) struct Guide {
    manifest: Option<PathBuf>,
    items: Vec<(Item, PathBuf)>,
}

#[derive(Default)]
pub(super) struct Scan {
    /// Cars, tracks, and layers declared or not: what `process_found` files.
    pub found: Vec<FoundMod>,
    pub subs: Vec<FoundSub>,
    pub apps: Vec<FoundApp>,
    guide: Guide,
}

fn kind_of(kind: Kind) -> ModKind {
    match kind {
        Kind::Track => ModKind::Track,
        _ => ModKind::Car,
    }
}

impl Guide {
    /// An error key when the manifest says this Pit Box must not import the
    /// archive: nothing of it is written then. A `pitbox.json` that is not
    /// one of ours is a file like any other.
    fn read(root: &Path) -> Result<Self, String> {
        let Some(base) = manifest_folder(root) else {
            return Ok(Self::default());
        };
        let path = base.join(share::MANIFEST);
        let Some(manifest) = std::fs::read_to_string(&path)
            .ok()
            .as_deref()
            .and_then(share::parse_manifest)
        else {
            log::warn!("{}: not a Pit Box manifest, ignored", path.display());
            return Ok(Self::default());
        };
        if let Some(key) = share::refusal(&manifest) {
            return Err(key.into());
        }
        // A championship or a grid goes through its own import, which knows
        // where to put it.
        if manifest.items.iter().any(|i| !i.in_game_layout()) {
            return Err(crate::errors::ARCHIVE_IS_PITBOX.into());
        }
        let mut items: Vec<(Item, PathBuf)> = manifest
            .items
            .into_iter()
            .map(|i| {
                let dir = i
                    .path
                    .split('/')
                    .filter(|s| !s.is_empty())
                    .fold(base.clone(), |d, s| d.join(s));
                (i, dir)
            })
            .filter(|(i, dir)| {
                let there = dir.is_dir();
                if !there {
                    log::warn!("{}: {} is listed but not there", path.display(), i.path);
                }
                there
            })
            .collect();
        // What attaches comes after what it attaches to.
        items.sort_by_key(|(i, _)| !matches!(i.kind, Kind::Car | Kind::Track));
        Ok(Self {
            manifest: Some(path),
            items,
        })
    }
}

fn manifest_folder(root: &Path) -> Option<PathBuf> {
    let mut dir = root.to_path_buf();
    for _ in 0..=MAX_WRAPPERS {
        if dir.join(share::MANIFEST).is_file() {
            return Some(dir);
        }
        let mut entries = std::fs::read_dir(&dir).ok()?.flatten();
        let only = entries.next().filter(|_| entries.next().is_none())?.path();
        if !only.is_dir() {
            return None;
        }
        dir = only;
    }
    None
}

impl Scan {
    pub(super) fn of(root: &Path, known_tracks: &[String]) -> Result<Self, String> {
        let guide = Guide::read(root)?;
        let mut found: Vec<FoundMod> = guide
            .items
            .iter()
            .filter_map(|(i, dir)| {
                let kind = match i.kind {
                    Kind::Car | Kind::Track => i.kind,
                    Kind::Layer => i.original.as_ref()?.kind,
                    _ => return None,
                };
                Some(FoundMod {
                    kind: kind_of(kind),
                    dir: dir.clone(),
                })
            })
            .collect();
        // Inside a declared folder, or a folder that only leads to one: the
        // `content/tracks/spa/` around a declared skin is not a patch of Spa.
        let declared = |p: &Path| guide.items.iter().any(|(_, d)| p.starts_with(d) || d.starts_with(p));
        found.extend(
            modscan::scan_with(root, known_tracks)
                .into_iter()
                .filter(|f| !declared(&f.dir)),
        );
        Ok(Self {
            found,
            subs: modscan::scan_subs(root)
                .into_iter()
                .filter(|s| !declared(&s.dir))
                .collect(),
            apps: modscan::scan_apps(root)
                .into_iter()
                .filter(|a| !declared(&a.dir))
                .collect(),
            guide,
        })
    }

    pub(super) fn is_empty(&self) -> bool {
        self.found.is_empty() && self.subs.is_empty() && self.apps.is_empty() && self.guide.items.is_empty()
    }

    /// The manifest's line on what was found at `dir`.
    pub(super) fn declared(&self, dir: &Path) -> Option<&Item> {
        self.guide.items.iter().find(|(_, d)| d == dir).map(|(i, _)| i)
    }

    /// What a decision about `fm` is keyed by: two layers of one archive share
    /// the folder name of their host.
    pub(super) fn key(&self, fm: &FoundMod, archive_name: &str) -> String {
        match self.declared(&fm.dir) {
            Some(i) if i.kind == Kind::Layer => i.id.clone(),
            _ => super::incoming_name(&fm.dir, archive_name),
        }
    }

    /// The mods of the archive, whose place says where the root of the game is
    /// and who owns what surrounds them: a declared layer is an extra.
    pub(super) fn mods(&self) -> Vec<FoundMod> {
        self.found
            .iter()
            .filter(|f| self.declared(&f.dir).is_none_or(|i| i.kind != Kind::Layer))
            .cloned()
            .collect()
    }

    /// What the manifest accounts for, that the sweep must leave alone.
    pub(super) fn consumed(&self) -> Vec<PathBuf> {
        self.guide
            .items
            .iter()
            .map(|(_, d)| d.clone())
            .chain(self.guide.manifest.clone())
            .collect()
    }

    /// What the manifest declares beside the mods, for the analysis of a batch.
    pub(super) fn addons(&self) -> impl Iterator<Item = BulkAddon> + '_ {
        self.guide.items.iter().filter_map(|(i, _)| {
            let host = || i.original.as_ref().map(|o| o.id.clone()).unwrap_or_default();
            let (kind, target) = match i.kind {
                Kind::Layer => ("layer", host()),
                Kind::Skin => ("skin", host()),
                Kind::Sound => ("sound", host()),
                Kind::Other => ("other", i.name.clone()),
                _ => return None,
            };
            Some(BulkAddon { kind, target })
        })
    }

    /// Files the declared skins, sounds and "other" mods.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn file_attached(
        &self,
        conn: &Connection,
        cfg: &AppConfig,
        library: &Path,
        source_name: &str,
        copy: bool,
        mode: ExtractionMode,
        result: &mut ArchiveResult,
    ) {
        for (item, dir) in &self.guide.items {
            let filed = match item.kind {
                Kind::Skin | Kind::Sound => {
                    crate::submods::import_declared(conn, cfg, library, source_name, item, dir, copy, mode)
                        .map(|s| result.subs.push(s))
                }
                Kind::Other => crate::others::import_declared(conn, cfg, library, item, dir, copy, mode)
                    .map(|o| result.others.push(o)),
                _ => Ok(()),
            };
            if let Err(e) = filed {
                log::warn!("import of {} ({source_name}): {e}", item.name);
                result
                    .error
                    .get_or_insert_with(String::new)
                    .push_str(&format!("{} : {e}; ", item.name));
            }
        }
    }
}
