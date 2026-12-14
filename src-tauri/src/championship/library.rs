//! The library as a championship sees it (CHAMP§13): which tracks, layouts,
//! cars and liveries exist, how many cars a track's pits hold, and the names
//! the screens show.
//!
//! Read once per question from the base and the mods' own folders (layouts,
//! liveries, `pitboxes` of `ui_track.json` — read, never written), and cached
//! for the time of one question: a season names the same track twice.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use pitbox_championship::champ::ImportLibrary;
use pitbox_championship::validate::{CarInfo, Library, TrackInfo};
use rusqlite::Connection;
use serde::Serialize;

use crate::config::AppConfig;
use crate::overlay::{self, ModRow};

#[derive(Debug, Clone, Serialize)]
pub struct LayoutLabel {
    /// Empty for a track without layouts.
    pub id: String,
    pub name: String,
}

/// What the calendar shows of a track.
#[derive(Debug, Clone, Serialize)]
pub struct TrackLabel {
    pub name: String,
    pub country: Option<String>,
    pub layouts: Vec<LayoutLabel>,
    #[serde(skip)]
    pit_boxes: Vec<(Option<String>, u32)>,
    #[serde(skip)]
    without_ai_line: Vec<Option<String>>,
}

/// What the entry list shows of a car.
#[derive(Debug, Clone, Serialize)]
pub struct CarLabel {
    pub name: String,
    pub brand: Option<String>,
    pub car_class: Option<String>,
    /// The class the car is in (SPEC-classes.md section 6): what "the player's
    /// category" of a generator means.
    pub class_id: Option<String>,
    pub skins: Vec<String>,
}

pub struct AppLibrary<'a> {
    conn: &'a Connection,
    cfg: &'a AppConfig,
    mods: HashMap<String, ModRow>,
    tracks: RefCell<HashMap<String, Option<TrackLabel>>>,
    cars: RefCell<HashMap<String, Option<CarLabel>>>,
}

/// Whether the game finds an AI line for this layout (`""`: the track
/// without layout): its own `ai/fast_lane.ai`, or the track's. Same lookup
/// as the lap estimate (`weather::laptime`).
fn has_ai_line(track_dir: &Path, layout: &str) -> bool {
    let line = |d: &Path| d.join("ai").join("fast_lane.ai").is_file();
    (!layout.is_empty() && line(&track_dir.join(layout))) || line(track_dir)
}

/// [`has_ai_line`] over what the game receives: the base, then its active
/// layers (`compose::planned_sources`).
fn stack_has_ai_line(stack: &[PathBuf], layout: &str) -> bool {
    stack.iter().any(|d| has_ai_line(d, layout))
}

/// `pitboxes` of a `ui_track.json` file.
fn pit_boxes(ui_json: &Path) -> Option<u32> {
    crate::uijson::pit_boxes(&crate::uijson::read_ui_json(ui_json)?)
}

impl<'a> AppLibrary<'a> {
    pub fn new(conn: &'a Connection, cfg: &'a AppConfig) -> Self {
        let mods = overlay::list_mods(conn)
            .inspect_err(|e| log::warn!("championship: library unreadable ({e})"))
            .unwrap_or_default()
            .into_iter()
            .map(|m| (m.id_interne.to_lowercase(), m))
            .collect();
        Self {
            conn,
            cfg,
            mods,
            tracks: RefCell::new(HashMap::new()),
            cars: RefCell::new(HashMap::new()),
        }
    }

    fn row(&self, id: &str, kind: &str) -> Option<&ModRow> {
        self.mods.get(&id.to_lowercase()).filter(|m| m.kind == kind)
    }

    pub fn track_label(&self, id: &str) -> Option<TrackLabel> {
        if let Some(hit) = self.tracks.borrow().get(id) {
            return hit.clone();
        }
        let label = self.row(id, "Track").map(|m| self.read_track(m));
        self.tracks.borrow_mut().insert(id.to_string(), label.clone());
        label
    }

    fn read_track(&self, m: &ModRow) -> TrackLabel {
        let detail = crate::library::track_layouts_detail(self.conn, self.cfg, m);
        let dir = crate::library::folder_path(self.conn, self.cfg, &m.id_interne).ok();
        let layouts: Vec<LayoutLabel> = if detail.layouts.is_empty() {
            dir.as_deref()
                .map(crate::inspect::track_layouts)
                .unwrap_or_default()
                .into_iter()
                .map(|id| LayoutLabel { name: id.clone(), id })
                .collect()
        } else {
            detail
                .layouts
                .iter()
                .map(|l| LayoutLabel {
                    id: l.id.clone(),
                    name: l.name.clone(),
                })
                .collect()
        };
        let without_ai_line = match dir.as_deref() {
            // A showcase track has no files left: that is its own issue.
            Some(d) if !m.showcase => {
                // Base + active layers: a layer may be what brings the line.
                let stack = match crate::compose::planned_sources(self.conn, self.cfg, &m.id_interne) {
                    Some((base, layers)) => std::iter::once(base).chain(layers).collect(),
                    None => vec![d.to_path_buf()],
                };
                layouts
                    .iter()
                    .filter(|l| !stack_has_ai_line(&stack, &l.id))
                    .map(|l| (!l.id.is_empty()).then(|| l.id.clone()))
                    .collect()
            }
            _ => Vec::new(),
        };
        let pit_boxes = dir
            .map(|d| {
                layouts
                    .iter()
                    .filter_map(|l| {
                        let ui = match l.id.as_str() {
                            "" => d.join("ui").join("ui_track.json"),
                            id => d.join("ui").join(id).join("ui_track.json"),
                        };
                        pit_boxes(&ui).map(|n| ((!l.id.is_empty()).then(|| l.id.clone()), n))
                    })
                    .collect()
            })
            .unwrap_or_default();
        TrackLabel {
            name: m.display_name.clone().unwrap_or_else(|| m.id_interne.clone()),
            country: m.country.clone(),
            layouts,
            pit_boxes,
            without_ai_line,
        }
    }

    pub fn car_label(&self, id: &str) -> Option<CarLabel> {
        if let Some(hit) = self.cars.borrow().get(id) {
            return hit.clone();
        }
        let label = self.row(id, "Car").map(|m| self.read_car(m));
        self.cars.borrow_mut().insert(id.to_string(), label.clone());
        label
    }

    fn read_car(&self, m: &ModRow) -> CarLabel {
        let mut skins = crate::library::folder_path(self.conn, self.cfg, &m.id_interne)
            .map(|d| crate::inspect::car_skins(&d))
            .unwrap_or_default();
        // Liveries installed on their own live beside the car's version.
        if let Ok(subs) = overlay::list_subs_by_type(self.conn, "SKIN") {
            for s in subs
                .into_iter()
                .filter(|s| s.parent_id.eq_ignore_ascii_case(&m.id_interne))
            {
                if !skins.iter().any(|k| k.eq_ignore_ascii_case(&s.name)) {
                    skins.push(s.name);
                }
            }
        }
        skins.sort_by_key(|s| s.to_lowercase());
        CarLabel {
            name: m.display_name.clone().unwrap_or_else(|| m.id_interne.clone()),
            brand: m.brand.clone(),
            car_class: m.car_class.clone(),
            class_id: m.class_id.clone(),
            skins,
        }
    }

    /// Every car of the library, for the entry generator (CHAMP§7.1).
    pub fn cars(&self) -> Vec<(String, CarLabel)> {
        let mut ids: Vec<String> = self
            .mods
            .values()
            .filter(|m| m.kind == "Car")
            .map(|m| m.id_interne.clone())
            .collect();
        ids.sort();
        ids.into_iter()
            .filter_map(|id| self.car_label(&id).map(|l| (id, l)))
            .collect()
    }
}

impl Library for AppLibrary<'_> {
    fn track(&self, id: &str) -> Option<TrackInfo> {
        let row = self.row(id, "Track");
        let showcase = row.is_some_and(|m| m.showcase);
        let year = row.and_then(|m| m.year);
        self.track_label(id).map(|t| TrackInfo {
            layouts: t
                .layouts
                .iter()
                .filter(|l| !l.id.is_empty())
                .map(|l| l.id.clone())
                .collect(),
            pit_boxes: t.pit_boxes,
            without_ai_line: t.without_ai_line,
            showcase,
            year,
        })
    }

    fn car(&self, id: &str) -> Option<CarInfo> {
        let showcase = self.row(id, "Car").is_some_and(|m| m.showcase);
        self.car_label(id).map(|c| CarInfo {
            skins: c.skins,
            showcase,
        })
    }
}

impl ImportLibrary for AppLibrary<'_> {
    fn track_layouts(&self, id: &str) -> Option<Vec<String>> {
        self.track(id).map(|t| t.layouts)
    }

    fn has_car(&self, id: &str) -> bool {
        self.row(id, "Car").is_some()
    }

    fn country(&self, raw: &str) -> Option<String> {
        resolve_country(raw)
    }
}

/// The game's country for what an author wrote (CHAMP§11.5): a sporting
/// code first, then the game's name once case, spaces and accents are folded,
/// or an ISO code's country. `None` when the game does not know it — the raw
/// string is kept, without a flag.
pub fn resolve_country(raw: &str) -> Option<String> {
    crate::nationalities::with_known(|known| resolve_country_in(raw, known))
}

/// [`resolve_country`] against an explicit game table — the testable half.
pub fn resolve_country_in(raw: &str, known: &[crate::nationalities::Nationality]) -> Option<String> {
    let raw = sporting_code(raw).unwrap_or(raw);
    crate::rules::canonical_country_in(raw, &Default::default(), known).filter(|n| known.iter().any(|k| &k.name == n))
}

/// The codes motorsport writes where ISO says something else, as found in the
/// corpus (CHAMP§11.5): `GER` is no ISO code, and `SA` — South Africa there —
/// is Saudi Arabia's ISO code, which would put the wrong flag on the driver.
/// Names are the game's table's (`ac.utils.js`).
fn sporting_code(raw: &str) -> Option<&'static str> {
    Some(match crate::rules::fold(raw).as_str() {
        "ger" => "Germany",
        "sa" | "rsa" => "South Africa",
        "sui" => "Switzerland",
        "ned" | "hol" => "Netherlands",
        "por" => "Portugal",
        "den" => "Denmark",
        "mon" => "Monaco",
        "gb" | "uk" | "great britain" => "United Kingdom",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CHAMP§11.5: the corpus's spellings, against the game's table — a
    /// sporting code never lands on the ISO country it collides with.
    #[test]
    fn corpus_nationalities_resolve_to_the_game_table() {
        let known: Vec<crate::nationalities::Nationality> = [
            ("ZAF", "South Africa", "ZA"),
            ("SAU", "Saudi Arabia", "SA"),
            ("DEU", "Germany", "DE"),
            ("NZL", "New Zealand", "NZ"),
            ("GBR", "United Kingdom", "GB"),
            ("SCT", "Scotland", ""),
            ("AUS", "Australia", "AU"),
        ]
        .into_iter()
        .map(|(code, name, iso2)| crate::nationalities::Nationality {
            code: code.into(),
            name: name.into(),
            flag: None,
            iso2: (!iso2.is_empty()).then(|| iso2.into()),
        })
        .collect();
        let resolve = |raw: &str| resolve_country_in(raw, &known);
        assert_eq!(resolve("SA").as_deref(), Some("South Africa"), "not Saudi Arabia");
        assert_eq!(resolve("GER").as_deref(), Some("Germany"));
        assert_eq!(resolve("NZ").as_deref(), Some("New Zealand"));
        assert_eq!(resolve("Great Britain").as_deref(), Some("United Kingdom"));
        assert_eq!(resolve("Scotland").as_deref(), Some("Scotland"));
        assert_eq!(resolve("aus").as_deref(), Some("Australia"));
        assert_eq!(resolve("Atlantis"), None, "unknown: no flag");
    }

    /// CHAMP§13: a layout has an AI line when its own folder or the track's
    /// holds `ai/fast_lane.ai`.
    #[test]
    fn an_ai_line_is_found_in_the_layout_or_the_track() {
        let base = crate::testutil::temp_dir("champ-ai-line");
        let line = |d: &Path| {
            std::fs::create_dir_all(d.join("ai")).unwrap();
            std::fs::write(d.join("ai").join("fast_lane.ai"), b"x").unwrap();
        };
        let own = base.join("own");
        line(&own.join("gp"));
        std::fs::create_dir_all(own.join("short")).unwrap();
        assert!(has_ai_line(&own, "gp"), "the layout's own line");
        assert!(!has_ai_line(&own, "short"), "none for this layout, none at the root");
        assert!(!has_ai_line(&own, ""), "none at the root");

        let shared = base.join("shared");
        line(&shared);
        assert!(has_ai_line(&shared, ""), "the track without layout");
        assert!(
            has_ai_line(&shared, "short"),
            "the track's line serves a layout without one"
        );
    }

    /// CHAMP§13: the line the game finds may come from an active layer. Real
    /// case: `acu_interlagos`, whose base ships an empty `ai/` and whose AI
    /// line comes with a layer — the warning said the AI could not drive it.
    #[test]
    fn an_ai_line_brought_by_a_layer_counts() {
        let base = crate::testutil::temp_dir("champ-ai-layer");
        let track = base.join("base");
        std::fs::create_dir_all(track.join("ai")).unwrap();
        let layer = base.join("layer");
        std::fs::create_dir_all(layer.join("ai")).unwrap();
        std::fs::write(layer.join("ai").join("fast_lane.ai"), b"x").unwrap();
        assert!(
            !stack_has_ai_line(std::slice::from_ref(&track), ""),
            "the base alone has none"
        );
        assert!(
            stack_has_ai_line(&[track, layer], ""),
            "the layer's line is laid in the game"
        );
    }
}
