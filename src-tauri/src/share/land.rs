//! Each item to and from its domain: what an export request puts in a file
//! (PITBOX§7), and where each item of a file lands (PITBOX§6), every body
//! read and checked before anything is written.

use std::path::Path;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{mods, Kind, Landed, Outgoing, Package};

/// Where the items come from and land.
pub struct Context<'a> {
    pub conn: &'a Connection,
    pub config_dir: &'a Path,
    pub cfg: &'a crate::config::AppConfig,
    /// Our folder of saved sessions, beside Content Manager's presets.
    pub sessions_dir: &'a Path,
    pub catalog: &'a crate::rules::Rules,
}

/// What the user asked to export, from the screen where it lives.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Request {
    Championship {
        id: String,
        with_results: bool,
    },
    Ruleset {
        id: String,
    },
    WeatherPlan {
        id: String,
    },
    Grid {
        name: String,
    },
    /// One of our session presets, by its path.
    Session {
        path: String,
    },
    Profile {
        id: String,
    },
    ThumbPreset {
        id: String,
    },
}

/// The items of `req`, without the mods.
fn items_of(ctx: &Context, req: &Request) -> Result<Vec<Outgoing>, String> {
    let dir = ctx.config_dir;
    Ok(match req {
        Request::Championship { id, with_results } => {
            crate::championship::share::export_championship(ctx.conn, dir, id, *with_results)?
        }
        Request::Ruleset { id } => crate::championship::share::export_ruleset(ctx.conn, id)?,
        Request::WeatherPlan { id } => crate::championship::share::export_weather_plan(dir, id)?,
        Request::Grid { name } => vec![crate::saved_grids::export_item(dir, name)?],
        Request::Session { path } => vec![crate::sessionpreset::export_item(Path::new(path))?],
        Request::Profile { id } => vec![crate::profiles::export_item(ctx.conn, id)?],
        Request::ThumbPreset { id } => vec![crate::thumb_presets::export_item(dir, id)?],
    })
}

/// The mods the items of `req` need, as the base places them: what the
/// export dialog offers to carry (PITBOX§5.9). `mods::candidates` looks at
/// their files once the base is let go.
pub fn needs(ctx: &Context, req: &Request) -> Result<Vec<mods::Located>, String> {
    let mut ids: Vec<String> = Vec::new();
    for o in items_of(ctx, req)? {
        let r = &o.item.requires;
        ids.extend(
            r.cars
                .iter()
                .map(|c| c.id.clone())
                .chain(r.tracks.iter().map(|t| t.id.clone())),
        );
    }
    let mut seen = std::collections::HashSet::new();
    ids.retain(|id| seen.insert(id.clone()));
    mods::locate(ctx.conn, ctx.cfg, &ids)
}

/// An export read from the base, to write once the base is let go: the mods
/// it carries weigh gigabytes.
pub struct Prepared {
    items: Vec<Outgoing>,
    carried: Vec<mods::Located>,
}

/// `req` and the mods `carried`, read from the base.
pub fn prepare(ctx: &Context, req: &Request, carried: &[String]) -> Result<Prepared, String> {
    Ok(Prepared {
        items: items_of(ctx, req)?,
        carried: mods::locate(ctx.conn, ctx.cfg, carried)?,
    })
}

impl Prepared {
    /// Writes the export into a new `.pitbox` at `path`.
    pub fn write(self, cfg: &crate::config::AppConfig, path: &Path, app_version: &str) -> Result<(), String> {
        let mut items = self.items;
        items.extend(mods::export_items(cfg, &self.carried)?);
        super::write(path, app_version, items)
    }
}

/// What an import did, and what is left to the frontend.
#[derive(Debug, Serialize)]
pub struct Imported {
    pub landed: Vec<Landed>,
    /// The mods to import from their waiting folder (PITBOX§5.9).
    pub mod_folders: Vec<String>,
    /// The thumbnail presets to add to the user's (PITBOX§5.8).
    pub thumb_presets: Vec<Value>,
}

/// Brings in every item of `pkg` but the mods the library lacks, which are
/// returned for [`extract_mods`] once the base is let go. A library or an
/// unknown kind has no business here: `open` sends the first to its own
/// dialog, `read` refuses the second.
pub fn import(ctx: &Context, pkg: &mut Package) -> Result<(Imported, Vec<mods::Pending>), String> {
    let items = pkg.manifest.items.clone();
    let of =
        |kinds: &[Kind]| -> Vec<super::Item> { items.iter().filter(|i| kinds.contains(&i.kind)).cloned().collect() };
    if !of(&[Kind::Library, Kind::Unknown]).is_empty() {
        return Err(crate::errors::SHARE_NOT_A_PITBOX.into());
    }
    let mut grids = Vec::new();
    for i in of(&[Kind::Grid]) {
        grids.push(pkg.body::<Value>(&i)?);
    }
    let mut sessions = Vec::new();
    for i in of(&[Kind::Session]) {
        sessions.push(pkg.body::<crate::sessionpreset::SessionItem>(&i)?);
    }
    let mut profiles = Vec::new();
    for i in of(&[Kind::Profile]) {
        profiles.push((i.id.clone(), i.name.clone(), pkg.body(&i)?));
    }
    let mut thumbs = Vec::new();
    for i in of(&[Kind::ThumbPreset]) {
        thumbs.push(pkg.body::<Value>(&i)?);
    }
    let mut rules = Vec::new();
    for i in of(&[Kind::Rules]) {
        rules.push(pkg.body::<crate::rules_share::RulesExport>(&i)?);
    }

    let mut landed = crate::championship::share::import(ctx.conn, ctx.config_dir, pkg)?;
    for r in rules {
        crate::rules_share::merge(ctx.config_dir, ctx.catalog, r)?;
        landed.push(Landed {
            kind: Kind::Rules,
            id: crate::rules_share::ITEM_ID.into(),
            name: String::new(),
            outcome: super::Outcome::Merged,
        });
    }
    landed.extend(crate::saved_grids::land(ctx.config_dir, grids)?);
    landed.extend(crate::sessionpreset::land(ctx.sessions_dir, sessions)?);
    landed.extend(crate::profiles::land(ctx.conn, profiles)?);
    let (thumb_landed, thumb_presets) = crate::thumb_presets::land(ctx.config_dir, thumbs);
    landed.extend(thumb_landed);
    // The mods last: nothing is extracted for an import that failed before.
    let (here, pending) = mods::decide(
        ctx.conn,
        pkg,
        &items
            .iter()
            .filter(|i| i.kind.is_content())
            .cloned()
            .collect::<Vec<_>>(),
    )?;
    landed.extend(here);
    let imported = Imported {
        landed,
        mod_folders: Vec::new(),
        thumb_presets,
    };
    Ok((imported, pending))
}

/// Extracts the mods the library lacks into the waiting folder of
/// `config_dir`, for the frontend to import (PITBOX§5.9).
pub fn extract_mods(
    pkg: &mut Package,
    pending: &[mods::Pending],
    config_dir: &Path,
    imported: &mut Imported,
) -> Result<(), String> {
    let (landed, folders) = mods::extract_all(pkg, pending, &config_dir.join(mods::WAITING_DIR))?;
    imported.landed.extend(landed);
    imported.mod_folders = folders.iter().map(|f| f.to_string_lossy().into_owned()).collect();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlay;
    use crate::share::Outcome;

    fn grid(cars: &[&str]) -> Value {
        let opponents: Vec<Value> = cars.iter().map(|c| serde_json::json!({ "car_id": c })).collect();
        serde_json::json!({ "name": "G", "opponents": opponents })
    }

    /// PITBOX§6 and PITBOX§5.9: a file of several kinds lands each item where it
    /// belongs, and the car it carries waits for the import.
    #[test]
    fn a_mixed_file_lands_every_item() {
        let base = crate::testutil::temp_dir("share-land-mixed");
        let (here, there) = (base.join("here"), base.join("there"));
        let library = here.join("library");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(&there).unwrap();
        let a = overlay::open(&here.join("a.sqlite")).unwrap();
        mods::tests::car(&a, &library, "x", b"sc6969 model");
        let cfg = mods::tests::library_at(&library);
        crate::saved_grids::save_to(
            &crate::saved_grids::file_in(&here),
            &serde_json::json!({ "G": grid(&["x"]) }),
        )
        .unwrap();
        let catalog = crate::rules::Rules::default();
        let ctx = Context {
            conn: &a,
            config_dir: &here,
            cfg: &cfg,
            sessions_dir: &here.join("sessions"),
            catalog: &catalog,
        };
        let req = Request::Grid { name: "G".into() };
        let needs = needs(&ctx, &req).unwrap();
        assert_eq!(mods::candidates(&needs).len(), 1, "the grid's car is offered");
        let file = base.join("g.pitbox");
        prepare(&ctx, &req, &["x".into()])
            .unwrap()
            .write(&cfg, &file, "1")
            .unwrap();

        let b = overlay::open(&there.join("b.sqlite")).unwrap();
        let ctx = Context {
            conn: &b,
            config_dir: &there,
            cfg: &Default::default(),
            sessions_dir: &there.join("sessions"),
            catalog: &catalog,
        };
        let mut pkg = super::super::read(&file).unwrap();
        let (mut imported, pending) = import(&ctx, &mut pkg).unwrap();
        extract_mods(&mut pkg, &pending, &there, &mut imported).unwrap();
        let outcomes: Vec<(Kind, Outcome)> = imported.landed.iter().map(|l| (l.kind, l.outcome)).collect();
        assert_eq!(
            outcomes,
            vec![(Kind::Grid, Outcome::Added), (Kind::Car, Outcome::Added)]
        );
        assert_eq!(imported.mod_folders.len(), 1, "the car waits for the import");
        assert!(crate::saved_grids::load_from(&crate::saved_grids::file_in(&there))
            .get("G")
            .is_some());
    }

    /// PITBOX§6: an item refused stops the import before any mod is extracted.
    #[test]
    fn no_mod_is_extracted_for_a_failed_import() {
        use std::io::Write;
        let base = crate::testutil::temp_dir("share-land-failed");
        let file = base.join("bad.pitbox");
        let manifest = serde_json::json!({
            "format": 1, "app_version": "1", "exported_at": "",
            "items": [
                { "kind": "grid", "id": "G", "name": "G", "version": 1, "path": "items/grid-G/" },
                { "kind": "car", "id": "x", "name": "X", "version": 1, "path": "items/car-x/" }
            ]
        });
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&file).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        for (name, bytes) in [
            (super::super::MANIFEST, manifest.to_string().into_bytes()),
            ("items/grid-G/item.json", b"[]".to_vec()),
            ("items/car-x/item.json", br#"{"id":"x"}"#.to_vec()),
            ("items/car-x/x/data/car.ini", b"[INFO]".to_vec()),
        ] {
            zip.start_file(name, opts).unwrap();
            zip.write_all(&bytes).unwrap();
        }
        zip.finish().unwrap();

        let conn = overlay::open(&base.join("b.sqlite")).unwrap();
        let catalog = crate::rules::Rules::default();
        let ctx = Context {
            conn: &conn,
            config_dir: &base,
            cfg: &Default::default(),
            sessions_dir: &base.join("sessions"),
            catalog: &catalog,
        };
        let mut pkg = super::super::read(&file).unwrap();
        assert_eq!(
            import(&ctx, &mut pkg).err().as_deref(),
            Some(crate::errors::SHARE_NOT_A_PITBOX),
            "a grid that is not an object was not written by Pit Box"
        );
        assert!(!base.join(mods::WAITING_DIR).exists(), "nothing extracted");
    }
}
