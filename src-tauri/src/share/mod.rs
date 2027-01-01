//! The `.pitbox` file (PITBOX§): a zip whose manifest, `pitbox.json`, says
//! exactly what it holds — a championship, a ruleset, a grid, mods, the whole
//! library… What only Pit Box understands has a folder of its own under
//! `items/`; what the game reads sits at its place in the game, so that an
//! archive of mods is a plain `.zip` with the same manifest (PITBOX§3).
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
pub mod pack;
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
    /// What attaches to a car or a track (PITBOX§5.11).
    Layer,
    Sound,
    Skin,
    /// An "other" mod (§7.3): files laid from the root of the game.
    Other,
    #[serde(other)]
    Unknown,
}

impl Kind {
    /// The newest version of the item this build reads; `None` for a kind it
    /// does not know.
    fn version(self) -> Option<u32> {
        match self {
            Kind::Unknown => None,
            // 1 was `items/<kind>-<id>/<id>/`, before the game's own layout.
            Kind::Car | Kind::Track => Some(2),
            _ => Some(1),
        }
    }

    /// Files the game reads, laid out as the game does (PITBOX§3) — not an
    /// object only Pit Box understands.
    pub fn is_content(self) -> bool {
        matches!(
            self,
            Kind::Car | Kind::Track | Kind::Layer | Kind::Sound | Kind::Skin | Kind::Other
        )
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
            Kind::Layer => "layer",
            Kind::Sound => "sound",
            Kind::Skin => "skin",
            Kind::Other => "other",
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

/// Who made a content item and where it lives (PITBOX§2.2).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct About {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The page of the mod, for a human.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_url: Option<String>,
    /// Where its next version is downloaded, when that is another address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_url: Option<String>,
}

impl About {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Blank fields and addresses that are not web pages dropped: they come
    /// from a file or a form, and end up behind a link.
    pub fn cleaned(self) -> Self {
        let text = |s: Option<String>| s.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        Self {
            author: text(self.author),
            version: text(self.version),
            page_url: web_address(self.page_url),
            update_url: web_address(self.update_url),
        }
    }
}

/// `raw` when it is a web page's address.
pub fn web_address(raw: Option<String>) -> Option<String> {
    raw.map(|s| s.trim().to_string())
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
}

/// A car's or a track's description in other languages (PITBOX§2.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Translations {
    /// The mod's text they were made from: they only stand for that one.
    pub source: String,
    /// Language → text; `null` when `source` already is in that language.
    pub texts: std::collections::BTreeMap<String, Option<String>>,
}

/// The car or track a layer, a sound or a skin was made for (PITBOX§2.2):
/// what to look for when it is not here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Original {
    /// `car` or `track`.
    pub kind: Kind,
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub kind: Kind,
    pub id: String,
    pub name: String,
    pub version: u32,
    /// The item's folder in the zip: `items/<kind>-<id>/`, or for a content
    /// item its place in the game, under `Options/<name>/` when it is an extra.
    pub path: String,
    #[serde(default)]
    pub requires: Requires,
    #[serde(default, skip_serializing_if = "About::is_empty")]
    pub about: About,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original: Option<Original>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translations: Option<Translations>,
    /// Filed on arrival, left off until the user turns it on.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
    /// A mod's files outside its folder (a driver, a font), from the root of
    /// the zip: they travel with it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<String>,
}

impl Item {
    /// Whether this item is laid out as the game is, rather than under `items/`.
    pub fn in_game_layout(&self) -> bool {
        self.kind.is_content() && !(matches!(self.kind, Kind::Car | Kind::Track) && self.version < 2)
    }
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
    /// The files of `item.also`, from the root of the zip.
    pub beside: Vec<(String, PathBuf)>,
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
                about: About::default(),
                original: None,
                translations: None,
                optional: false,
                also: Vec::new(),
            },
            files: vec![(
                ITEM_FILE.to_string(),
                serde_json::to_vec_pretty(body).map_err(|e| e.to_string())?.into(),
            )],
            beside: Vec::new(),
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
    // Two cars may bring the same font: one entry, or the zip refuses.
    let mut written = std::collections::HashSet::new();
    for mut o in items {
        if !o.item.kind.is_content() {
            o.item.path = item_folder(o.item.kind, &o.item.id);
        }
        let beside = o.beside.into_iter().map(|(name, path)| (name, Body::Disk(path)));
        o.item.also = beside.clone().map(|(name, _)| name).collect();
        let own = o
            .files
            .into_iter()
            .map(|(name, body)| (format!("{}{name}", o.item.path), body));
        for (entry, body) in own.chain(beside) {
            if !written.insert(entry.to_lowercase()) {
                continue;
            }
            match &body {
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

/// The manifest of an archive of mods, once it is extracted (PITBOX§6.2).
pub(crate) fn parse_manifest(raw: &str) -> Option<Manifest> {
    serde_json::from_str(raw.trim_start_matches('\u{feff}')).ok()
}

pub(crate) fn read_manifest(zip: &mut Archive) -> Option<Manifest> {
    let mut raw = String::new();
    zip.by_name(MANIFEST).ok()?.read_to_string(&mut raw).ok()?;
    parse_manifest(&raw)
}

/// A folder name of `content/`: nothing that could climb out, nor that Windows
/// would rewrite by dropping its last dots and spaces.
pub(crate) fn plain_id(id: &str) -> bool {
    !id.is_empty() && !id.ends_with(['.', ' ']) && !id.contains(['/', '\\', ':'])
}

/// Whether a content item says a path it may have (PITBOX§4): inside the zip,
/// and for a car or a track ending on its own id.
fn content_path_ok(i: &Item) -> bool {
    // The root of the zip, for an "other" mod alone in it.
    let Some(path) = i.path.strip_suffix('/') else {
        return i.path.is_empty() && i.kind == Kind::Other;
    };
    let hosted = matches!(i.kind, Kind::Layer | Kind::Sound | Kind::Skin);
    path.split('/').all(plain_id)
        && i.also.iter().all(|p| p.split('/').all(plain_id))
        && (!matches!(i.kind, Kind::Car | Kind::Track) || path.rsplit('/').next() == Some(i.id.as_str()))
        && (!hosted
            || i.original
                .as_ref()
                .is_some_and(|o| plain_id(&o.id) && matches!(o.kind, Kind::Car | Kind::Track)))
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
        if i.in_game_layout() {
            return !content_path_ok(i);
        }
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
