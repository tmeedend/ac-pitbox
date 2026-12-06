//! A Content Manager championship read into a draft (CHAMP§11.8): the
//! `.champ`, its sidecar `.champ.json` and its image `.champ.jpg` beside it.
//! Nothing is corrected: what does not resolve goes to the report.

use std::path::Path;

use pitbox_championship::champ::{self, ImportReport};
use pitbox_championship::ruleset::Ruleset;
use rusqlite::Connection;
use serde::Serialize;

use super::library::AppLibrary;
use crate::config::AppConfig;
use crate::overlay;

#[derive(Debug, Clone, Serialize)]
pub struct Imported {
    pub championship_id: String,
    pub name: String,
    pub report: ImportReport,
}

/// The sibling of `<name>.champ` with `suffix` appended (`.json`, `.jpg`).
fn sibling(path: &Path, suffix: &str) -> std::path::PathBuf {
    let mut s = path.as_os_str().to_os_string();
    s.push(suffix);
    s.into()
}

/// The image cut by `previewCrop` (`x,y,w,h`, deduced from the corpus,
/// CHAMP§16), re-encoded as JPEG. A crop that does not fit keeps the whole
/// image; an image that does not read is left out — it is not blocking.
fn cropped_image(bytes: &[u8], crop: Option<[u32; 4]>) -> Option<Vec<u8>> {
    let img = image::load_from_memory(bytes)
        .inspect_err(|e| log::warn!("championship: image unreadable, left out ({e})"))
        .ok()?;
    let img = match crop {
        Some([x, y, w, h]) if w > 0 && h > 0 && x + w <= img.width() && y + h <= img.height() => {
            img.crop_imm(x, y, w, h)
        }
        _ => img,
    };
    let mut out = std::io::Cursor::new(Vec::new());
    img.to_rgb8()
        .write_to(&mut out, image::ImageFormat::Jpeg)
        .inspect_err(|e| log::warn!("championship: image not re-encoded, left out ({e})"))
        .ok()?;
    Some(out.into_inner())
}

/// The ruleset of the scale read: one of the user's that is that very scale,
/// else a new one named after the championship — the scale kept as written,
/// never normalised (CHAMP§9.2). Never a built-in season: it would bring rules
/// the file does not say, its retained results first (DISC§4.1).
fn ruleset_for(conn: &Connection, name: &str, points: Vec<u32>, pole: u32, fastest: u32) -> Result<String, String> {
    let points: Vec<f64> = points.into_iter().map(f64::from).collect();
    let same = |r: &Ruleset| r.points == points && r.pole_points == pole && r.fastest_lap_points == fastest;
    if let Some(r) = super::rulesets(conn)?
        .into_iter()
        .find(|r| !r.builtin && same(r) && r.sprint_points.is_empty())
    {
        return Ok(r.id);
    }
    let r = Ruleset {
        id: super::new_id("rs"),
        name: name.to_string(),
        points,
        sprint_points: Vec::new(),
        participation_points: 0,
        pole_points: pole,
        fastest_lap_points: fastest,
        ..Ruleset::default()
    };
    overlay::save_user_ruleset(conn, &r, &super::now()).map_err(|e| e.to_string())?;
    Ok(r.id)
}

/// Reads `path` (a `.champ`) and stores it as a draft.
pub fn import_file(conn: &Connection, cfg: &AppConfig, path: &Path) -> Result<Imported, String> {
    let champ_json = crate::uijson::read_text_lossy(path).ok_or(crate::errors::CHAMPIONSHIP_NOT_A_CHAMP)?;
    let sidecar = crate::uijson::read_text_lossy(&sibling(path, ".json"));
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let lib = AppLibrary::new(conn, cfg);
    let read = champ::import(
        &champ_json,
        sidecar.as_deref(),
        &stem,
        &lib,
        &mut || super::new_id("x"),
        &mut super::new_seed,
    )
    .map_err(|e| {
        log::warn!("championship: {} not read ({e})", path.display());
        crate::errors::CHAMPIONSHIP_NOT_A_CHAMP.to_string()
    })?;
    let mut c = read.championship;
    c.ruleset_id = ruleset_for(conn, &c.name, read.points, read.pole_points, read.fastest_lap_points)?;
    overlay::save_championship(conn, &c, &super::now()).map_err(|e| e.to_string())?;
    if let Ok(bytes) = std::fs::read(sibling(path, ".jpg")) {
        if let Some(img) = cropped_image(&bytes, read.crop) {
            overlay::set_championship_image(conn, &c.id, Some(&img)).map_err(|e| e.to_string())?;
        }
    }
    Ok(Imported {
        championship_id: c.id,
        name: c.name,
        report: read.report,
    })
}

/// An image chosen by the user for a championship or a team's logo, made
/// small enough to live in the base.
pub fn image_file(path: &Path, max_side: u32) -> Result<Vec<u8>, String> {
    let img = image::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let img = if img.width().max(img.height()) > max_side {
        img.resize(max_side, max_side, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CHAMP§11.2, CHAMP§11.8: the three files of the corpus's shape become a
    /// draft with its image and a ruleset of its own scale; a scale equal to a
    /// built-in one reuses it.
    #[test]
    fn a_champ_file_becomes_a_draft_with_its_image_and_scale() {
        let base = crate::testutil::temp_dir("champ-import");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let file = base.join("A season.champ");
        std::fs::write(
            &file,
            r#"{"name": "A season", "rules": {"practice": 0, "qualifying": 10, "points": [9, 6, 4, 3, 2, 1, 0]},
                "opponents": [{"name": "PLAYER", "car": "car_a", "skin": "1"}],
                "rounds": [{"track": "spa", "laps": 5, "weather": 3}]}"#,
        )
        .unwrap();
        std::fs::write(
            sibling(&file, ".json"),
            r#"{"previewCrop": "0,0,2,2", "rounds": [{"track": "spa", "laps": 5, "weather": "3_clear"}]}"#,
        )
        .unwrap();
        let mut png = std::io::Cursor::new(Vec::new());
        image::RgbImage::new(4, 3)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        std::fs::write(sibling(&file, ".jpg"), png.into_inner()).unwrap();

        let imported = import_file(&conn, &AppConfig::default(), &file).expect("reads");
        let c = overlay::load_championship(&conn, &imported.championship_id)
            .unwrap()
            .unwrap();
        assert_eq!(c.name, "A season");
        assert_eq!(c.state, pitbox_championship::model::ChampionshipState::Draft);
        assert_eq!(c.rounds.len(), 1);
        let kinds: Vec<_> = c.settings.format.iter().map(|s| s.kind).collect();
        assert_eq!(kinds.len(), 2, "no practice minutes, no practice: {kinds:?}");
        let r = super::super::ruleset_of(&conn, &c.ruleset_id);
        assert_eq!(
            r.points,
            vec![9.0, 6.0, 4.0, 3.0, 2.0, 1.0, 0.0],
            "kept with its trailing zero"
        );
        assert!(!r.builtin, "not the historic scale: one more entry");
        let img = overlay::championship_image(&conn, &c.id).unwrap().expect("an image");
        let decoded = image::load_from_memory(&img).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (2, 2), "cropped by previewCrop");
        assert!(imported.report.tracks_missing.len() == 1, "no library here");

        // The same scale again: the user's ruleset is reused, never a built-in
        // season with the same scale (DISC§4.1).
        let again = ruleset_for(&conn, "x", vec![9, 6, 4, 3, 2, 1, 0], 0, 0).unwrap();
        assert_eq!(again, c.ruleset_id, "the user's ruleset is reused");
        let historic = ruleset_for(&conn, "y", vec![9, 6, 4, 3, 2, 1], 0, 0).unwrap();
        assert!(!historic.starts_with("builtin-"), "not a Grand Prix season: {historic}");
    }
}
