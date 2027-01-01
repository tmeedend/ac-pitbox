//! A car, a track, or what attaches to one, out of the library and into an
//! archive (PITBOX§5.9, PITBOX§5.11, PITBOX§7.1): where its files are, where
//! they go in the game, and what its line of the manifest says.
//!
//! A mod alone, or with its layers and the rest as extras, makes a plain
//! `.zip`; the mods a `.pitbox` carries are written by the same code. Read in
//! two steps: [`locate`] under the base's lock, the files after it is
//! released — a mod weighs gigabytes.

use std::io::Read;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::Serialize;
use walkdir::WalkDir;

use super::mods::Carry;
use super::{Body, Item, Kind, Original, Outgoing, Requires, Translations};
use crate::config::AppConfig;
use crate::extras::OwnerKind;
use crate::layers::HostKind;
use crate::modscan::ModKind;
use crate::overlay::{self, ContentAbout};
use crate::usermeta::EntityKind;

/// Where the extras of an archive go, each in a folder of its own.
const OPTIONS: &str = "Options/";

/// Something of the library that can travel, as the base places it.
#[derive(Debug, Clone)]
pub struct Part {
    pub entity: EntityKind,
    /// Its id in the library.
    pub id: String,
    pub kind: Kind,
    pub name: String,
    /// What the manifest will say of it; prefills the export dialog.
    pub about: ContentAbout,
    /// What its description was translated into.
    translations: Option<Translations>,
    /// Off in the library: proposed as an option.
    pub active: bool,
    /// Its place in the game, `content/tracks/spa/`; empty for an "other" mod.
    inner: String,
    /// `None` when it has no files (in the showcase).
    folder: Option<PathBuf>,
    /// The mod's game additions (§4.5.3), laid from the root of the game.
    extras: Option<PathBuf>,
    /// The car's own `sfx/` while a sound mod is on: `folder` holds the
    /// mod's, which is not the car's to hand on.
    original_sfx: Option<PathBuf>,
    /// The folders of the added track skins that are on: their files are
    /// copied into the track's `skins/default/` (§8), and are not the track's.
    laid_skins: Vec<PathBuf>,
}

/// Something an export could not bring along, for the dialog to say.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Warning {
    /// `share.warn.<key>` on the front.
    pub key: &'static str,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportReport {
    pub archive: String,
    /// What the archive holds: each component, then the files beside the mod.
    pub included: Vec<String>,
    pub warnings: Vec<Warning>,
}

fn db(e: rusqlite::Error) -> String {
    e.to_string()
}

fn not_exportable() -> String {
    crate::errors::SHARE_NOT_EXPORTABLE.into()
}

/// The car or track `id` as the base knows it, for what attaches to it. One
/// the library does not hold is told as the file it came from told it.
fn original(conn: &Connection, kind: Kind, id: &str, said: Option<Original>) -> Result<Original, String> {
    let Some(m) = overlay::get_mod(conn, id).map_err(db)? else {
        return Ok(said.filter(|o| o.id == id).unwrap_or_else(|| Original {
            kind,
            id: id.to_string(),
            name: id.to_string(),
            author: None,
            version: None,
            url: None,
        }));
    };
    let about = overlay::content_about(conn, EntityKind::Mod, id).map_err(db)?.about;
    let version = active_version(conn, &m)?;
    Ok(Original {
        kind,
        id: id.to_string(),
        author: about.author.or_else(|| version.as_ref().and_then(|v| v.author.clone())),
        version: version.and_then(|v| v.version_label).or(about.version),
        url: about.page_url.or_else(|| super::web_address(m.source_url)),
        name: m.display_name.unwrap_or_else(|| id.to_string()),
    })
}

fn active_version(conn: &Connection, m: &overlay::ModRow) -> Result<Option<overlay::VersionRow>, String> {
    match &m.active_version_id {
        Some(v) => overlay::get_version(conn, v).map_err(db),
        None => Ok(None),
    }
}

/// The translations of the text `m` gives today; `None` without any. The
/// user's own text is not one of them, and stays here.
fn translations(conn: &Connection, cfg: &AppConfig, m: &overlay::ModRow) -> Result<Option<Translations>, String> {
    let rows = overlay::description_translations(conn, &m.id_interne).map_err(db)?;
    if rows.is_empty() {
        return Ok(None);
    }
    let native = crate::library::native_description(conn, cfg, m);
    let texts = overlay::standing_translations(&rows, native.as_deref());
    Ok(native
        .filter(|_| !texts.is_empty())
        .map(|source| Translations { source, texts }))
}

/// `spa2022.rar` → `spa2022`: an archive's name without what makes it one.
fn without_archive_ext(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((stem, ext))
            if !stem.is_empty()
                && crate::importer::NESTED_ARCHIVE_EXTS
                    .iter()
                    .any(|a| a.eq_ignore_ascii_case(ext)) =>
        {
            stem
        }
        _ => name,
    }
}

/// Where `id` is. An error for what has no place in an archive: an app and its
/// layers, a skin delivered with its mod.
pub fn locate(conn: &Connection, cfg: &AppConfig, entity: EntityKind, id: &str) -> Result<Part, String> {
    let library = cfg.library_path.as_deref();
    let about = overlay::content_about(conn, entity, id).map_err(db)?;
    let stored = |path: &str, freed: bool| (!freed).then(|| crate::libpath::resolve(library, path)).flatten();
    let part = |kind, name, inner, folder, about, active| Part {
        entity,
        id: id.to_string(),
        kind,
        name,
        about,
        translations: None,
        active,
        inner,
        folder,
        extras: None,
        original_sfx: None,
        laid_skins: Vec::new(),
    };
    match entity {
        EntityKind::App => Err(not_exportable()),
        EntityKind::Mod => {
            let m = overlay::get_mod(conn, id)
                .map_err(db)?
                .ok_or(crate::errors::MOD_NOT_FOUND)?;
            let version = active_version(conn, &m)?;
            let (kind, owner, seg) = match ModKind::from_column(&m.kind) {
                ModKind::Track => (Kind::Track, OwnerKind::Track, "tracks"),
                ModKind::Car => (Kind::Car, OwnerKind::Car, "cars"),
            };
            let mut about = about;
            if let Some(v) = &version {
                about.about.author = about.about.author.or_else(|| v.author.clone());
                // The files first: what was said may be of an earlier version.
                about.about.version = v.version_label.clone().or(about.about.version);
            }
            about.about.page_url = about
                .about
                .page_url
                .or_else(|| super::web_address(m.source_url.clone()));
            let folder = version.and_then(|v| stored(&v.library_path, v.is_skeleton()));
            let translations = translations(conn, cfg, &m)?;
            let name = m.display_name_user.or(m.display_name).unwrap_or_else(|| id.to_string());
            Ok(Part {
                translations,
                extras: library.map(|l| crate::extras::library_copy(l, owner, id, Path::new(""))),
                original_sfx: crate::submods::original_sfx_while_a_sound_is_on(conn, cfg, id),
                laid_skins: overlay::list_subs_for_parent(conn, id)
                    .map_err(db)?
                    .iter()
                    .filter(|s| s.sub_type == "TRACK_SKIN" && s.is_active && s.removable)
                    .filter_map(|s| stored(&s.library_path, s.is_skeleton()))
                    .collect(),
                ..part(kind, name, format!("content/{seg}/{id}/"), folder, about, true)
            })
        }
        EntityKind::Layer => {
            let l = overlay::get_layer(conn, id)
                .map_err(db)?
                .ok_or(crate::errors::LAYER_NOT_FOUND)?;
            let (host, seg) = match HostKind::parse(&l.parent_kind) {
                HostKind::Car => (Kind::Car, "cars"),
                HostKind::Track => (Kind::Track, "tracks"),
                HostKind::App => return Err(not_exportable()),
            };
            let name = l
                .display_name_user
                .clone()
                .unwrap_or_else(|| without_archive_ext(l.source_archive.as_deref().unwrap_or(&l.name)).to_string());
            let about = ContentAbout {
                original: Some(original(conn, host, &l.parent_id, about.original)?),
                ..about
            };
            let inner = format!("content/{seg}/{}/", l.parent_id);
            let folder = stored(&l.library_path, l.is_skeleton());
            Ok(part(Kind::Layer, name, inner, folder, about, l.is_active))
        }
        EntityKind::SubMod => {
            let s = overlay::get_sub_mod(conn, id)
                .map_err(db)?
                .ok_or(crate::errors::SUB_MOD_NOT_FOUND)?;
            if !s.removable {
                return Err(not_exportable());
            }
            let (kind, host, inner) = match s.sub_type.as_str() {
                "SOUND" => (Kind::Sound, Kind::Car, format!("content/cars/{}/sfx/", s.parent_id)),
                "TRACK_SKIN" => (
                    Kind::Skin,
                    Kind::Track,
                    format!("content/tracks/{}/skins/cm_skins/{}/", s.parent_id, s.name),
                ),
                _ => (
                    Kind::Skin,
                    Kind::Car,
                    format!("content/cars/{}/skins/{}/", s.parent_id, s.name),
                ),
            };
            let mut about = about;
            about.about.author = s.author.clone().or(about.about.author);
            about.original = Some(original(conn, host, &s.parent_id, about.original)?);
            let folder = stored(&s.library_path, s.is_skeleton());
            let name = s.display_name_user.unwrap_or(s.name);
            Ok(part(kind, name, inner, folder, about, true))
        }
        EntityKind::Other => {
            let o = overlay::get_other_mod(conn, id)
                .map_err(db)?
                .ok_or(crate::errors::MOD_NOT_FOUND)?;
            // Its author's wrapping folder is not a path of the game.
            let folder = stored(&o.library_path, o.is_skeleton()).map(|d| crate::acpath::effective_root(&d));
            let name = o.display_name_user.unwrap_or_else(|| id.to_string());
            Ok(part(Kind::Other, name, String::new(), folder, about, o.is_active))
        }
    }
}

/// The files under `folder`, with their path relative to it, `/`-separated.
/// Links are not followed: a skin laid by junction belongs to its own row.
fn files_of(folder: &Path) -> impl Iterator<Item = (String, PathBuf)> + '_ {
    WalkDir::new(folder)
        .into_iter()
        .filter_map(|e| {
            e.inspect_err(|e| log::warn!("share: {} not read: {e}", folder.display()))
                .ok()
        })
        .filter(|e| e.file_type().is_file())
        .filter_map(move |e| {
            let rel = e.path().strip_prefix(folder).ok()?.to_string_lossy().replace('\\', "/");
            Some((rel, e.into_path()))
        })
}

/// A model whose first bytes are not the format's magic is encrypted
/// (kn5-format.md): the CSP protection some authors put on their mods.
fn is_protected_model(path: &Path) -> bool {
    path.extension().is_some_and(|x| x.eq_ignore_ascii_case("kn5")) && {
        let mut magic = [0u8; 6];
        std::fs::File::open(path)
            .and_then(|mut f| f.read_exact(&mut magic))
            .map_or(true, |()| &magic != b"sc6969")
    }
}

#[cfg(test)]
impl Part {
    /// A sound mod is on and the car's own is nowhere.
    pub(crate) fn lose_original_sound(&mut self) {
        self.original_sfx = Some(PathBuf::from("gone"));
    }
}

impl Part {
    /// Its own files, by their path inside its folder; `None` without them.
    fn files(&self) -> Option<Vec<(String, PathBuf)>> {
        let folder = self
            .folder
            .as_deref()
            .filter(|dir| dir.is_dir() && crate::skeleton::read_manifest(dir).is_none())?;
        let mut files: Vec<_> = files_of(folder)
            .filter(|(rel, _)| !(self.original_sfx.is_some() && under(rel, "sfx/")))
            .filter(|(rel, _)| {
                !(under(rel, "skins/default/")
                    && self
                        .laid_skins
                        .iter()
                        .any(|skin| skin.join(&rel["skins/default/".len()..]).is_file()))
            })
            // A manifest of an earlier trip: ours says it all again.
            .filter(|(rel, _)| !(self.inner.is_empty() && rel == super::MANIFEST))
            .collect();
        if let Some(sfx) = &self.original_sfx {
            files.extend(files_of(sfx).map(|(rel, p)| (format!("sfx/{rel}"), p)));
        }
        Some(files)
    }

    /// What the user says of it, and the identifier it keeps from then on.
    pub fn identify(&mut self, about: super::About) {
        self.about.about = about.cleaned();
        if self.entity != EntityKind::Mod && self.about.uid.is_none() {
            self.about.uid = Some(uuid::Uuid::new_v4().to_string());
        }
    }

    /// Keeps what was said, for the next export to propose it again. A skin or
    /// a sound has its author on its own sheet: said here, it is said there.
    pub fn remember(&self, conn: &Connection) -> rusqlite::Result<()> {
        if self.entity == EntityKind::SubMod {
            overlay::set_sub_author(conn, &self.id, self.about.about.author.as_deref())?;
        }
        overlay::set_content_about(conn, self.entity, &self.id, &self.about)
    }

    /// Whether it can travel, and what it weighs.
    pub fn check(&self) -> (Carry, u64) {
        match self.files() {
            None => (Carry::NoFiles, 0),
            Some(files) if files.iter().any(|(_, p)| is_protected_model(p)) => (Carry::Protected, 0),
            Some(files) => (
                Carry::Yes,
                files
                    .iter()
                    .filter_map(|(_, p)| p.metadata().ok())
                    .map(|m| m.len())
                    .sum(),
            ),
        }
    }

    /// Its place in the archive and its files, under `prefix`. Refused when it
    /// cannot travel: the dialogs only offer what can.
    pub(super) fn outgoing(
        &self,
        cfg: &AppConfig,
        prefix: &str,
        optional: bool,
    ) -> Result<(Outgoing, Vec<Warning>), String> {
        let files = self
            .files()
            .filter(|f| !f.iter().any(|(_, p)| is_protected_model(p)))
            .ok_or_else(not_exportable)?;
        let mut warnings = Vec::new();
        if self.original_sfx.as_ref().is_some_and(|sfx| !sfx.is_dir()) {
            warnings.push(Warning {
                key: "sound",
                name: self.name.clone(),
            });
        }
        let mut beside: Vec<(String, PathBuf)> = Vec::new();
        if let Some(extras) = self.extras.as_deref().filter(|d| d.is_dir()) {
            beside.extend(files_of(extras));
        }
        if self.kind == Kind::Car {
            if let Some(folder) = &self.folder {
                let (deps, missing) = crate::export::car_deps(cfg, folder, &self.id);
                warnings.extend(missing);
                beside.extend(deps);
            }
        }
        beside.retain(|(rel, path)| {
            let protected = is_protected_model(path);
            if protected {
                warnings.push(Warning {
                    key: "protected",
                    name: rel.clone(),
                });
            }
            !protected
        });
        let mut seen = std::collections::HashSet::new();
        beside.retain(|(rel, _)| seen.insert(rel.to_lowercase()));
        let item = Item {
            kind: self.kind,
            id: match self.entity {
                EntityKind::Mod => self.id.clone(),
                _ => self.about.uid.clone().ok_or_else(not_exportable)?,
            },
            name: self.name.clone(),
            version: self.kind.version().unwrap_or(1),
            path: format!("{prefix}{}", self.inner),
            requires: Requires::default(),
            about: self.about.about.clone(),
            original: self.about.original.clone(),
            translations: self.translations.clone(),
            optional,
            also: Vec::new(),
        };
        let files = files.into_iter().map(|(rel, p)| (rel, Body::Disk(p))).collect();
        Ok((Outgoing { item, files, beside }, warnings))
    }
}

fn under(rel: &str, folder: &str) -> bool {
    rel.get(..folder.len()).is_some_and(|p| p.eq_ignore_ascii_case(folder))
}

/// `name` as a folder or a file of Windows.
pub fn file_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| {
            if r#"\/:*?"<>|"#.contains(c) || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let clean = clean.trim().trim_end_matches(['.', ' ']);
    if clean.is_empty() { "Pit Box" } else { clean }.to_string()
}

/// Writes `parts` into a new `.zip` at `path` (PITBOX§3): the first at its
/// place in the game, each other in a folder of its own under `Options/`.
/// With each, whether it is left off on arrival.
pub fn write_archive(cfg: &AppConfig, parts: &[(Part, bool)], path: &Path) -> Result<ExportReport, String> {
    let mut report = ExportReport {
        archive: path.to_string_lossy().into_owned(),
        included: Vec::new(),
        warnings: Vec::new(),
    };
    let mut items = Vec::new();
    let mut taken = std::collections::HashSet::new();
    for (i, (part, optional)) in parts.iter().enumerate() {
        let prefix = if i == 0 {
            String::new()
        } else {
            let name = file_name(&part.name);
            let free = (1..)
                .map(|n| if n == 1 { name.clone() } else { format!("{name} ({n})") })
                .find(|n| taken.insert(n.to_lowercase()))
                .unwrap_or(name);
            format!("{OPTIONS}{free}/")
        };
        let (out, warnings) = part.outgoing(cfg, &prefix, *optional)?;
        report.included.push(part.name.clone());
        report.included.extend(out.beside.iter().map(|(rel, _)| rel.clone()));
        report.warnings.extend(warnings);
        items.push(out);
    }
    super::write(path, env!("CARGO_PKG_VERSION"), items)?;
    Ok(report)
}

/// A mod alone into `dest_dir`, under its own name and with what the library
/// knows of it: the export of a batch, where nothing is asked.
pub fn export_to_dir(conn: &Connection, cfg: &AppConfig, id: &str, dest_dir: &Path) -> Result<ExportReport, String> {
    let mut part = locate(conn, cfg, EntityKind::Mod, id)?;
    part.about.about = part.about.about.cleaned();
    match part.check().0 {
        Carry::Yes => {}
        Carry::Protected => return Err(crate::errors::SHARE_PROTECTED.into()),
        _ => return Err(crate::errors::VERSION_FILES_MISSING.into()),
    }
    let name = file_name(&part.name);
    let path = (1..)
        .map(|n| match n {
            1 => dest_dir.join(format!("{name}.zip")),
            _ => dest_dir.join(format!("{name} ({n}).zip")),
        })
        .find(|p| !p.exists())
        .ok_or_else(not_exportable)?;
    write_archive(cfg, &[(part, false)], &path)
}
