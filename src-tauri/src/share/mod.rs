//! The `.pitbox` file (PITBOX§): a zip whose manifest, `pitbox.json`, says
//! exactly what it holds — a championship, a ruleset, a grid, mods, the whole
//! library… — each item in a folder of its own.
//!
//! This module is the container: the manifest, writing a file, opening one
//! and refusing it cleanly. What an item holds, and how it lands, belongs to
//! its domain; [`land`] only hands each item to it. The library is an item
//! like the others, but it never travels with any other and keeps its own
//! journey (`transfer`, EXPORT§): [`open`] tells it apart.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub mod land;
pub mod mods;
#[cfg(test)]
mod tests;

/// The container's format: an older Pit Box refuses a newer one rather than
/// half-reading it. What an item holds is versioned by the item (PITBOX§3).
pub const FORMAT: u32 = 1;
pub const MANIFEST: &str = "pitbox.json";
const ITEMS: &str = "items/";
/// An item's own description, in its folder.
pub const ITEM_FILE: &str = "item.json";

/// What an item is. An unknown kind is read, then refused (PITBOX§4): a file
/// from a newer Pit Box says so instead of failing to parse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// The whole library (EXPORT§): alone in its file, never with another item.
    Library,
    Championship,
    Ruleset,
    WeatherPlan,
    /// The user's decisions on the classification rules (REGLES§9).
    Rules,
    /// A saved grid of opponents (SESSION§5).
    Grid,
    /// A saved session, a Content Manager preset of ours (SESSION§3.6).
    Session,
    /// A named set of active mods (§7).
    Profile,
    /// A grid thumbnail preset of the user's (GRILLE§5.6).
    ThumbPreset,
    /// A mod's own folder, carried only with its sharer's consent (PITBOX§5.9).
    Car,
    Track,
    #[serde(other)]
    Unknown,
}

impl Kind {
    /// The newest version of the item this build reads; `None` for a kind it
    /// does not know.
    fn version(self) -> Option<u32> {
        match self {
            Kind::Unknown => None,
            _ => Some(1),
        }
    }

    fn folder_name(self) -> &'static str {
        match self {
            Kind::Library => "library",
            Kind::Championship => "championship",
            Kind::Ruleset => "ruleset",
            Kind::WeatherPlan => "weather_plan",
            Kind::Rules => "rules",
            Kind::Grid => "grid",
            Kind::Session => "session",
            Kind::Profile => "profile",
            Kind::ThumbPreset => "thumb_preset",
            Kind::Car => "car",
            Kind::Track => "track",
            Kind::Unknown => "unknown",
        }
    }
}

/// An item of this file, by kind and id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemRef {
    pub kind: Kind,
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarNeed {
    pub id: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skins: Vec<String>,
}

/// The cars of `pairs` (car, skin), one need per car with its skins sorted.
pub fn car_needs<'a>(pairs: impl IntoIterator<Item = (&'a str, Option<&'a str>)>) -> Vec<CarNeed> {
    let mut cars: std::collections::BTreeMap<&str, std::collections::BTreeSet<&str>> = Default::default();
    for (car, skin) in pairs {
        cars.entry(car).or_default().extend(skin);
    }
    cars.into_iter()
        .map(|(id, skins)| CarNeed {
            id: id.into(),
            skins: skins.into_iter().map(String::from).collect(),
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackNeed {
    pub id: String,
    #[serde(default)]
    pub layout: Option<String>,
}

/// What an item needs to work (PITBOX§2): the mods it uses, declared whether
/// or not they travel too; built-in rulesets by id; other items of the same
/// file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Requires {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cars: Vec<CarNeed>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tracks: Vec<TrackNeed>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rulesets: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<ItemRef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub kind: Kind,
    pub id: String,
    pub name: String,
    pub version: u32,
    /// The item's folder in the zip, `items/<kind>-<id>/`.
    pub path: String,
    #[serde(default)]
    pub requires: Requires,
}

/// `pitbox.json`, at the root of the zip.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    /// Which Pit Box wrote it: told, never checked — the items carry their
    /// own versions.
    pub app_version: String,
    pub exported_at: String,
    pub items: Vec<Item>,
}

/// A file of an item on its way out: in memory, or read from the disk as it
/// is written — a mod weighs gigabytes.
pub enum Body {
    Bytes(Vec<u8>),
    Disk(PathBuf),
}

impl From<Vec<u8>> for Body {
    fn from(bytes: Vec<u8>) -> Self {
        Body::Bytes(bytes)
    }
}

/// An item on its way out: its line of the manifest (its `path` set by
/// [`write`]) and its files, by name inside its folder, `item.json` first.
pub struct Outgoing {
    pub item: Item,
    pub files: Vec<(String, Body)>,
}

impl Outgoing {
    /// An item whose description is `body`, at the newest version this build
    /// writes.
    pub fn new(kind: Kind, id: &str, name: &str, body: &impl Serialize) -> Result<Self, String> {
        Ok(Self {
            item: Item {
                kind,
                id: id.to_string(),
                name: name.to_string(),
                version: kind.version().unwrap_or(1),
                path: String::new(),
                requires: Requires::default(),
            },
            files: vec![(
                ITEM_FILE.to_string(),
                serde_json::to_vec_pretty(body).map_err(|e| e.to_string())?.into(),
            )],
        })
    }
}

#[cfg(test)]
impl Outgoing {
    /// `item.json`, read back as `T`.
    pub fn body<T: serde::de::DeserializeOwned>(&self) -> T {
        match &self.files[0].1 {
            Body::Bytes(b) => serde_json::from_slice(b).expect("item.json"),
            Body::Disk(_) => panic!("item.json is written from memory"),
        }
    }
}

/// An id as a folder name: anything but `[A-Za-z0-9_-]` becomes `_`, so no
/// id can make a path climb out of `items/`.
fn safe(id: &str) -> String {
    id.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// The folder of an item in the zip, `items/<kind>-<id>/` (PITBOX§3).
pub fn item_folder(kind: Kind, id: &str) -> String {
    format!("{ITEMS}{}-{}/", kind.folder_name(), safe(id))
}

/// What became of an item of the file (PITBOX§6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Added,
    /// The same item, identical, was here: nothing changed.
    AlreadyHere,
    /// The same id, different here: it arrived as a copy.
    Copied,
    /// Merged into what is here, which keeps its own decisions (the rules).
    Merged,
}

/// An item as it is here now: its id and name of this machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Landed {
    pub kind: Kind,
    pub id: String,
    pub name: String,
    pub outcome: Outcome,
}

/// Writes `items` into a new `.pitbox` at `path`. Written beside it first
/// and renamed at the end: a failure never leaves half a file under the name
/// the user chose.
pub fn write(path: &Path, app_version: &str, items: Vec<Outgoing>) -> Result<(), String> {
    let partial = path.with_extension("pitbox-partial");
    if let Err(e) = write_zip(&partial, app_version, items) {
        if let Err(rm) = std::fs::remove_file(&partial) {
            log::warn!("share: partial file {} not removed: {rm}", partial.display());
        }
        return Err(e);
    }
    std::fs::rename(&partial, path).map_err(|e| format!("{}: {e}", path.display()))
}

fn write_zip(path: &Path, app_version: &str, items: Vec<Outgoing>) -> Result<(), String> {
    let mut manifest = Manifest {
        format: FORMAT,
        app_version: app_version.to_string(),
        exported_at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        items: Vec::new(),
    };
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut zip = zip::ZipWriter::new(std::io::BufWriter::new(file));
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let err = |e: zip::result::ZipError| e.to_string();
    for mut o in items {
        o.item.path = item_folder(o.item.kind, &o.item.id);
        for (name, body) in &o.files {
            let entry = format!("{}{name}", o.item.path);
            match body {
                Body::Bytes(bytes) => {
                    zip.start_file(entry, options).map_err(err)?;
                    zip.write_all(bytes).map_err(|e| e.to_string())?;
                }
                Body::Disk(file) => {
                    let mut f = std::fs::File::open(file).map_err(|e| format!("{}: {e}", file.display()))?;
                    let big = f.metadata().map(|m| m.len() >= u64::from(u32::MAX)).unwrap_or(true);
                    zip.start_file(entry, options.large_file(big)).map_err(err)?;
                    std::io::copy(&mut f, &mut zip).map_err(|e| format!("{}: {e}", file.display()))?;
                }
            }
        }
        manifest.items.push(o.item);
    }
    zip.start_file(MANIFEST, options).map_err(err)?;
    zip.write_all(&serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    zip.finish().map_err(err)?.flush().map_err(|e| e.to_string())
}

pub(crate) type Archive = zip::ZipArchive<std::io::BufReader<std::fs::File>>;

/// What a `.pitbox` turned out to be.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "container", rename_all = "snake_case")]
pub enum Opened {
    /// The library (EXPORT§): its own dialog takes it from here.
    Library,
    /// Items, with the refusal (an error key) that keeps them out, if any.
    Items {
        manifest: Manifest,
        refusal: Option<&'static str>,
    },
}

/// A `.pitbox` of items, open and accepted.
pub struct Package {
    zip: Archive,
    pub manifest: Manifest,
}

impl Package {
    /// A file of `item`'s folder, whole; `None` when it is not there.
    pub fn file(&mut self, item: &Item, name: &str) -> Option<Vec<u8>> {
        let mut entry = self.zip.by_name(&format!("{}{name}", item.path)).ok()?;
        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .inspect_err(|e| log::warn!("share: {}{name} unreadable ({e})", item.path))
            .ok()?;
        Some(bytes)
    }

    /// `item.json` of `item`, read as `T`.
    pub fn body<T: serde::de::DeserializeOwned>(&mut self, item: &Item) -> Result<T, String> {
        let raw = self
            .file(item, ITEM_FILE)
            .ok_or_else(|| crate::errors::SHARE_NOT_A_PITBOX.to_string())?;
        serde_json::from_slice(&raw).map_err(|e| format!("{}{ITEM_FILE}: {e}", item.path))
    }
}

pub(crate) fn read_manifest(zip: &mut Archive) -> Option<Manifest> {
    let mut raw = String::new();
    zip.by_name(MANIFEST).ok()?.read_to_string(&mut raw).ok()?;
    serde_json::from_str(&raw).ok()
}

/// Why a manifest cannot be imported here (PITBOX§4), as an error key.
pub(crate) fn refusal(m: &Manifest) -> Option<&'static str> {
    let unreadable = m.items.iter().any(|i| i.kind.version().is_none_or(|v| i.version > v));
    if m.format > FORMAT || unreadable {
        return Some(crate::errors::SHARE_TOO_NEW);
    }
    // An item's folder is ours to name: one that does not have that form was
    // not written by Pit Box.
    if m.items.iter().any(|i| {
        let rest = i.path.strip_prefix(ITEMS).unwrap_or("..");
        !rest.ends_with('/') || rest.contains("..") || rest[..rest.len() - 1].contains(['/', '\\'])
    }) {
        return Some(crate::errors::SHARE_NOT_A_PITBOX);
    }
    None
}

fn open_zip(path: &Path) -> Result<Archive, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    zip::ZipArchive::new(std::io::BufReader::new(file)).map_err(|_| crate::errors::SHARE_NOT_A_PITBOX.to_string())
}

/// Reads what `path` is, writing nothing.
pub fn open(path: &Path) -> Result<Opened, String> {
    let mut zip = open_zip(path)?;
    let manifest = read_manifest(&mut zip).ok_or_else(|| crate::errors::SHARE_NOT_A_PITBOX.to_string())?;
    if manifest.items.iter().any(|i| i.kind == Kind::Library) {
        return Ok(Opened::Library);
    }
    let refusal = refusal(&manifest);
    Ok(Opened::Items { manifest, refusal })
}

/// Opens a `.pitbox` of items to import it; any refusal is the error.
pub fn read(path: &Path) -> Result<Package, String> {
    let mut zip = open_zip(path)?;
    let manifest = read_manifest(&mut zip).ok_or_else(|| crate::errors::SHARE_NOT_A_PITBOX.to_string())?;
    if let Some(key) = refusal(&manifest) {
        return Err(key.into());
    }
    Ok(Package { zip, manifest })
}
