//! The survey (the "relevé", REGLES§14 and TAXO): the real engine run on a
//! real library, read-only, written to one JSON file the user can send.
//!
//! What it is for: improving the rules catalogue shipped with Pit Box from
//! libraries larger than the developer's - which tags no rule knows, which
//! cars no family takes, which countries have no flag, how brands are
//! spelled, what the logos look like (the baked-background threshold is
//! checked on it) - and the user's own curation, which is exactly what
//! `rules-tool promote` turns into catalogue.
//!
//! **Anonymous by construction**, because it is meant to be sent - by the
//! user, or by contributors, and the repository is public: mod ids and the
//! metadata mods publish (name, brand, class, country, tags), never a path,
//! never an author, never a note or a tag typed by the user. The file is
//! written where the user chooses, and sent by him; nothing leaves on its own.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rusqlite::Connection;
use serde::Serialize;

use crate::config::AppConfig;
use crate::rules::Rules;

pub const FORMAT: u32 = 1;

/// What the mod's own file says.
#[derive(Debug, Serialize)]
pub struct FromFile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    pub tags: Vec<String>,
}

/// One mod: its file, and what the rules made of it.
#[derive(Debug, Serialize)]
pub struct ModLine {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub file: FromFile,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// A car's class (an id of the catalogue), or a track's categories.
    pub categories: Vec<String>,
    /// A car's class is a guess from power and weight, "to confirm"
    /// (SPEC-classes.md section 6, step 4).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub class_deduced: bool,
    /// Cars only: the families its tags reach (INDEX§6.1).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub families: Vec<String>,
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub specs: BTreeMap<&'static str, String>,
    /// Raw tags no rule recognised.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unrecognized: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Count {
    pub value: String,
    pub mods: usize,
}

#[derive(Debug, Serialize)]
pub struct BrandLine {
    pub name: String,
    pub cars: usize,
    /// Every spelling its cars' files use, when more than the name itself.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub spellings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct LogoVariantLine {
    pub background: crate::logos::Background,
    pub width: u32,
    pub height: u32,
    pub cars: usize,
}

#[derive(Debug, Serialize)]
pub struct LogoLine {
    pub brand: String,
    pub variants: Vec<LogoVariantLine>,
}

/// What to look at first.
#[derive(Debug, Serialize)]
pub struct Summary {
    pub cars: usize,
    pub tracks: usize,
    /// Cars no family takes (INDEX§6.1).
    pub unclassified_cars: Vec<String>,
    /// Raw tags no rule recognises, by number of mods, most seen first.
    pub unrecognized_tags: Vec<Count>,
    /// Countries the game has no flag for; `None` when the game's table could
    /// not be read (no install configured), rather than every country.
    pub countries_without_flag: Option<Vec<Count>>,
    pub brands: Vec<BrandLine>,
}

#[derive(Debug, Serialize)]
pub struct Survey {
    pub pitbox_survey: u32,
    pub app_version: String,
    pub catalog_version: String,
    /// When it was made, in UTC - no time zone, which would say where.
    pub generated_at: String,
    /// `library` (Pit Box's) or `folder` (a folder of mods read in place).
    pub source: &'static str,
    pub summary: Summary,
    pub cars: Vec<ModLine>,
    pub tracks: Vec<ModLine>,
    pub logos: Vec<LogoLine>,
    /// The user's decisions on the rules - his curation, what the catalogue
    /// can take in (`rules_share::export`, the same content as an export).
    pub decisions: crate::rules_share::RulesExport,
}

fn counts(map: BTreeMap<String, usize>) -> Vec<Count> {
    let mut v: Vec<Count> = map.into_iter().map(|(value, mods)| Count { value, mods }).collect();
    v.sort_by(|a, b| b.mods.cmp(&a.mods).then_with(|| a.value.cmp(&b.value)));
    v
}

/// One mod as the survey reads it: what its file says, and what the rules
/// make of it. Where it comes from - the library, or a folder - is the
/// caller's business; the survey is assembled the same way.
pub struct Surveyed {
    pub id: String,
    pub is_car: bool,
    pub ui: crate::uijson::UiInfo,
    pub h: crate::rules::Harmonized,
}

/// The survey of the library: every mod of it, and its cars' badges.
pub fn build(conn: &Connection, cfg: &AppConfig, rules: &Rules, dir: &Path) -> rusqlite::Result<Survey> {
    let mods = crate::overlay::list_mods(conn)?
        .into_iter()
        .filter_map(|m| {
            let (ui, h) = crate::harmonize::read_and_compute(conn, cfg, rules, &m)?;
            Some(Surveyed {
                is_car: m.kind != "Track",
                id: m.id_interne,
                ui,
                h,
            })
        })
        .collect();
    let badges = crate::library::car_badges(conn, cfg, &rules.brand_aliases)?;
    Ok(assemble(mods, &badges, rules, dir, "library"))
}

/// The survey of a folder of mods Pit Box does not hold - a Mod Organizer
/// `mods` folder, one sub-folder per mod, or any archive of extracted mods.
/// Read-only: nothing is imported, copied or written. The cars and tracks are
/// found the way a bulk import finds them (`modscan::scan`), wherever each
/// mod nests them; the same car shipped by two folders counts once.
///
/// The case/accent folding of brands uses the spellings this machine's
/// library elected (`brands.rs`) - on a machine without one, variants of case
/// stay apart in the survey. It changes nothing to the rules the survey
/// feeds, which are decided by name.
pub fn build_from_folder(root: &Path, rules: &Rules, dir: &Path) -> Survey {
    use crate::modscan::ModKind;
    let mut found = crate::modscan::scan(root);
    found.sort_by(|a, b| a.dir.cmp(&b.dir));
    let mut seen = BTreeSet::new();
    let (mut mods, mut badges) = (Vec::new(), Vec::new());
    for f in found {
        let Some(id) = f.dir.file_name().and_then(|n| n.to_str()).map(str::to_string) else {
            continue;
        };
        let is_car = f.kind == ModKind::Car;
        if !seen.insert((is_car, id.clone())) {
            continue;
        }
        let ui = match f.kind {
            ModKind::Car => crate::uijson::read_car(&f.dir),
            ModKind::Track => crate::uijson::read_track(&f.dir),
        }
        .unwrap_or_default();
        let class = ui.class.clone().unwrap_or_default();
        let name = ui.name.clone().unwrap_or_else(|| id.clone());
        let h = crate::harmonize::compute(
            rules,
            f.kind,
            &ui.tags,
            &name,
            &class,
            crate::harmonize::FileValues {
                car_id: &id,
                country: ui.country.as_deref(),
                brand: ui.brand.as_deref(),
                year: ui.year,
                bhp: crate::techsheet::ui::power_bhp(ui.bhp.as_deref()),
                weight_kg: crate::techsheet::ui::weight_kg(ui.weight.as_deref()),
                layouts: &ui.layouts,
            },
        );
        if is_car {
            if let (Some(brand), Some(path)) = (&h.brand, crate::inspect::brand_badge(&f.dir)) {
                badges.push(crate::logos::CarBadge {
                    car: id.clone(),
                    declared: ui
                        .brand
                        .as_deref()
                        .is_none_or(|raw| crate::brands::declares(raw, brand, &rules.brand_aliases)),
                    brand: brand.clone(),
                    path,
                });
            }
        }
        mods.push(Surveyed { id, is_car, ui, h });
    }
    assemble(mods, &badges, rules, dir, "folder")
}

/// What tells a known tag, a flag, a family - read once for the whole survey.
struct Known {
    families: BTreeMap<String, String>,
    /// Tags the engine drops ON PURPOSE, not for want of a rule: the two class
    /// values (the `class` field carries them) and the country tags, which
    /// only speak when the file declares no country. Counted, they buried the
    /// tags the catalogue could learn - measured on the dev library: `street`
    /// 167, `race` 107, `japan` 52 at the top of the list.
    dropped: BTreeSet<String>,
    /// The game's countries, `None` when its table could not be read.
    flags: Option<BTreeSet<String>>,
}

impl Known {
    fn new(rules: &Rules) -> Self {
        Known {
            families: pitbox_catalog::taxonomy::lookup(&rules.car.category_families),
            dropped: ["street", "race"]
                .into_iter()
                .map(str::to_string)
                .chain(rules.car.extraction_country.map.keys().cloned())
                .collect(),
            flags: crate::nationalities::with_known(|k| {
                (!k.is_empty()).then(|| k.iter().map(|n| n.name.clone()).collect())
            }),
        }
    }

    fn family_of(&self, tag: &str) -> Option<&String> {
        self.families.get(&pitbox_catalog::taxonomy::family_tag(tag))
    }

    /// One mod's line.
    fn line(&self, rules: &Rules, m: Surveyed) -> ModLine {
        let Surveyed { id, is_car, ui, h } = m;
        let country = crate::harmonize::final_country(rules, &h, ui.country.as_deref());
        // A tag a family takes is known too, rules or not: the families read a
        // car's raw tags (INDEX§6.1). Counted, `formula`, `trackday` and
        // `#vintage supercars` topped the list of the first real survey
        // while every car carrying them was already in its family.
        let unrecognized: BTreeSet<String> = h
            .unrecognized
            .iter()
            .filter(|t| {
                !self.dropped.contains(*t)
                    && !(is_car && (self.family_of(t).is_some() || crate::car_classes::is_known_tag(t)))
            })
            .cloned()
            .collect();
        // Families as the library reads them (`harmonize::family_tags`) - but
        // never from the tags the user typed: those are his.
        let families: BTreeSet<String> = if is_car {
            crate::car_classes::families(
                rules,
                crate::harmonize::family_tags(&ui.tags, &h, &[]),
                // A class "to confirm" adds no family (SPEC-classes.md section 6).
                h.class_id.as_deref().filter(|_| !h.class_deduced),
            )
            .into_iter()
            .collect()
        } else {
            BTreeSet::new()
        };
        let specs: BTreeMap<&'static str, String> = [
            ("drivetrain", &h.drivetrain),
            ("aspiration", &h.aspiration),
            ("engine_config", &h.engine_config),
            ("engine_pos", &h.engine_pos),
            ("gearbox", &h.gearbox),
        ]
        .into_iter()
        .filter_map(|(k, v)| v.clone().map(|v| (k, v)))
        .collect();
        let mut tags = h.tags_from_rule.clone();
        tags.sort();
        ModLine {
            id,
            name: ui.name,
            file: FromFile {
                brand: ui.brand,
                class: ui.class,
                country: ui.country,
                tags: ui.tags,
            },
            brand: if is_car { h.brand.clone() } else { None },
            country,
            categories: if is_car {
                h.class_id.iter().cloned().collect()
            } else {
                h.categories.clone()
            },
            class_deduced: h.class_deduced,
            families: families.into_iter().collect(),
            tags,
            specs,
            unrecognized: unrecognized.into_iter().collect(),
        }
    }

    /// What to look at first, counted over the lines.
    fn summary(&self, cars: &[ModLine], tracks: &[ModLine]) -> Summary {
        let mut unrecognized: BTreeMap<String, usize> = BTreeMap::new();
        let mut flagless: BTreeMap<String, usize> = BTreeMap::new();
        let mut brands: BTreeMap<String, (usize, BTreeSet<String>)> = BTreeMap::new();
        for l in cars.iter().chain(tracks) {
            for t in &l.unrecognized {
                *unrecognized.entry(t.clone()).or_default() += 1;
            }
            if let (Some(c), Some(known)) = (&l.country, &self.flags) {
                if !known.contains(c) {
                    *flagless.entry(c.clone()).or_default() += 1;
                }
            }
        }
        for l in cars {
            if let Some(b) = &l.brand {
                let e = brands.entry(b.clone()).or_default();
                e.0 += 1;
                if let Some(raw) = l
                    .file
                    .brand
                    .as_deref()
                    .map(str::trim)
                    .filter(|r| !r.is_empty() && r != b)
                {
                    e.1.insert(raw.to_string());
                }
            }
        }
        let mut brand_lines: Vec<BrandLine> = brands
            .into_iter()
            .map(|(name, (cars, spellings))| BrandLine {
                name,
                cars,
                spellings: spellings.into_iter().collect(),
            })
            .collect();
        brand_lines.sort_by(|a, b| b.cars.cmp(&a.cars).then_with(|| a.name.cmp(&b.name)));
        Summary {
            cars: cars.len(),
            tracks: tracks.len(),
            unclassified_cars: cars
                .iter()
                .filter(|l| l.families.is_empty())
                .map(|l| l.id.clone())
                .collect(),
            unrecognized_tags: counts(unrecognized),
            countries_without_flag: self.flags.as_ref().map(|_| counts(flagless)),
            brands: brand_lines,
        }
    }
}

/// The logo variants of each brand, without a path (TAXO§4).
fn logo_lines(badges: &[crate::logos::CarBadge], dir: &Path) -> Vec<LogoLine> {
    crate::logos::elect(badges, &crate::logos::Prefs::new(), dir)
        .into_values()
        .filter(|b| !b.variants.is_empty())
        .map(|b| LogoLine {
            brand: b.brand,
            variants: b
                .variants
                .iter()
                .map(|v| LogoVariantLine {
                    background: v.background,
                    width: v.width,
                    height: v.height,
                    cars: v.cars,
                })
                .collect(),
        })
        .collect()
}

/// The survey of a set of mods and of their cars' badges.
fn assemble(
    mods: Vec<Surveyed>,
    badges: &[crate::logos::CarBadge],
    rules: &Rules,
    dir: &Path,
    source: &'static str,
) -> Survey {
    let known = Known::new(rules);
    let (mut cars, mut tracks) = (Vec::new(), Vec::new());
    for m in mods {
        if m.is_car {
            cars.push(known.line(rules, m));
        } else {
            tracks.push(known.line(rules, m));
        }
    }
    Survey {
        pitbox_survey: FORMAT,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        catalog_version: crate::catalog_update::version_in_force(dir),
        generated_at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        source,
        summary: known.summary(&cars, &tracks),
        cars,
        tracks,
        logos: logo_lines(badges, dir),
        decisions: crate::rules_share::export(dir, &crate::rules::default_rules()),
    }
}

pub fn write(path: &Path, survey: &Survey) -> Result<(), String> {
    let json = serde_json::to_string_pretty(survey).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A library of one car, `rss_car`, whose `ui_car.json` is `ui_car`.
    fn one_car_library(base: &Path, ui_car: &str) -> (Connection, AppConfig) {
        let lib = base.join("lib");
        let dir = lib.join("cars").join("rss_car").join("v");
        std::fs::create_dir_all(dir.join("ui")).unwrap();
        std::fs::write(dir.join("ui").join("ui_car.json"), ui_car).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        crate::overlay::upsert_mod(
            &conn,
            "rss_car",
            "Car",
            Some("RSS"),
            Some("RSS Formula"),
            "h",
            None,
            &now,
        )
        .unwrap();
        crate::overlay::insert_version(
            &conn,
            "rss_car_v",
            "rss_car",
            Some("1.0"),
            None,
            &now,
            &dir.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        crate::overlay::set_active_version(&conn, "rss_car", "rss_car_v").unwrap();
        let cfg = AppConfig {
            library_path: Some(lib),
            ..Default::default()
        };
        (conn, cfg)
    }

    /// The survey says what the engine did and what it did not know - and it
    /// carries no path: it is meant to be sent, and the repository it feeds
    /// is public.
    #[test]
    fn a_survey_reports_the_unknown_and_never_a_path() {
        let base = crate::testutil::temp_dir("survey");
        let (conn, cfg) = one_car_library(
            &base,
            r#"{"name":"RSS Formula","brand":"RSS","class":"race","author":"Some One","tags":["rwd","weirdtag"]}"#,
        );

        let s = build(&conn, &cfg, &crate::rules::default_rules(), &base).unwrap();
        assert_eq!(s.summary.cars, 1);
        assert_eq!(s.source, "library");
        assert!(s.generated_at.ends_with('Z'), "a date, in UTC: {}", s.generated_at);
        assert_eq!(
            s.summary.unrecognized_tags[0].value, "weirdtag",
            "the tag no rule knows"
        );
        assert_eq!(s.cars[0].specs.get("drivetrain").map(String::as_str), Some("RWD"));
        // Its tags reach no family, and its class feeds none (TAXO§7.3): it is
        // unclassified, told apart by its class in the library's computed
        // entries rather than here.
        assert!(s.cars[0].families.is_empty(), "the class counts for no family");
        assert_eq!(s.summary.unclassified_cars.len(), 1, "the car is unclassified");

        let file = base.join("survey.json");
        write(&file, &s).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        let base_text = base.to_string_lossy().replace('\\', "\\\\");
        assert!(!text.contains(&*base_text), "no path in a survey");
        assert!(!text.contains("Some One"), "no author either");
    }

    /// A tag no rule knows but a family takes is no unknown tag: the families
    /// read raw tags. Bug of the first real survey, where `formula` came
    /// second while all its cars were open-wheelers.
    #[test]
    fn a_tag_a_family_takes_is_not_reported_unknown() {
        let base = crate::testutil::temp_dir("survey-family-tag");
        let (conn, cfg) = one_car_library(
            &base,
            r#"{"name":"Some Car","class":"race","tags":["formula","weirdtag"]}"#,
        );
        let s = build(&conn, &cfg, &crate::rules::default_rules(), &base).unwrap();
        let unknown: Vec<&str> = s.summary.unrecognized_tags.iter().map(|c| c.value.as_str()).collect();
        assert_eq!(unknown, ["weirdtag"], "`formula` belongs to the open-wheel family");
        assert!(
            s.summary.unclassified_cars.is_empty(),
            "and the car is classified by it"
        );
    }

    /// A folder of mods laid out as Mod Organizer keeps them - one folder per
    /// mod, the car or track nested at any depth - is surveyed without being
    /// imported; the same car in two mod folders counts once, and no path
    /// reaches the file.
    #[test]
    fn a_folder_of_mods_is_surveyed_as_it_is() {
        let base = crate::testutil::temp_dir("survey-folder");
        let root = base.join("mods");
        let car = |mod_dir: &str| {
            let d = root
                .join(mod_dir)
                .join("content")
                .join("cars")
                .join("rss_gtm_lanzo_v8")
                .join("ui");
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(
                d.join("ui_car.json"),
                r#"{"name":"GT-M Lanzo V8","brand":"Race Sim Studio","class":"race","tags":["gt3","weirdtag"]}"#,
            )
            .unwrap();
        };
        car("RSS GT-M Lanzo V8");
        car("RSS GT-M Lanzo V8 - older copy");
        let t = root
            .join("Some Track")
            .join("content")
            .join("tracks")
            .join("some_track")
            .join("ui");
        std::fs::create_dir_all(&t).unwrap();
        std::fs::write(
            t.join("ui_track.json"),
            r#"{"name":"Some Track","country":"USA","tags":["circuit"]}"#,
        )
        .unwrap();

        let s = build_from_folder(&root, &crate::rules::default_rules(), &base);
        assert_eq!(
            (s.summary.cars, s.summary.tracks),
            (1, 1),
            "one car, once, and the track"
        );
        assert_eq!(s.source, "folder");
        assert_eq!(s.cars[0].id, "rss_gtm_lanzo_v8");
        assert_eq!(
            s.cars[0].categories,
            ["gt3"],
            "classed by the real engine: a car lists its class"
        );
        assert_eq!(s.summary.unrecognized_tags[0].value, "weirdtag");
        assert!(root.join("RSS GT-M Lanzo V8").is_dir(), "nothing moved");

        let file = base.join("survey.json");
        write(&file, &s).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(!text.contains("RSS GT-M Lanzo V8 - older copy"), "no mod folder name");
        assert!(
            !text.contains(&*base.to_string_lossy().replace('\\', "\\\\")),
            "no path"
        );
    }

    /// The survey of this machine's library, without the application - how
    /// Claude Code on another machine produces one. Works on copies; writes
    /// to `PITBOX_SURVEY_OUT` (default: `survey.json` in the temp folder) and
    /// prints the summary.
    ///
    /// ```text
    /// cargo test --lib survey::tests::real_install_survey -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "reads the Pit Box configuration and library of this machine"]
    fn real_install_survey() {
        let src = std::env::var_os("PITBOX_CONFIG_DIR")
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("APPDATA").map(|d| Path::new(&d).join("com.pitbox.app")))
            .expect("PITBOX_CONFIG_DIR or APPDATA");
        let work = crate::testutil::temp_dir("real-survey");
        for f in [
            "config.json",
            "overlay.sqlite",
            "taxonomy.json",
            "rules-overlay.json",
            "catalog-state.json",
        ] {
            if src.join(f).is_file() {
                std::fs::copy(src.join(f), work.join(f)).unwrap();
            }
        }
        let cfg: AppConfig = serde_json::from_str(&std::fs::read_to_string(work.join("config.json")).unwrap()).unwrap();
        if let Some(root) = cfg.ac_install_path.as_deref() {
            crate::nationalities::set_known(crate::nationalities::nationalities(Path::new(root)));
        }
        let conn = crate::overlay::open(&work.join("overlay.sqlite")).unwrap();
        crate::brands::refresh_from(&conn);
        let rules = crate::rules::load_from_dir(&work);
        let t = std::time::Instant::now();
        let s = build(&conn, &cfg, &rules, &work).unwrap();
        let out = std::env::var_os("PITBOX_SURVEY_OUT")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir().join("survey.json"));
        write(&out, &s).unwrap();
        println!(
            "{} cars, {} tracks in {:?} -> {}",
            s.summary.cars,
            s.summary.tracks,
            t.elapsed(),
            out.display()
        );
        println!("unclassified cars: {}", s.summary.unclassified_cars.len());
        for c in s.summary.unrecognized_tags.iter().take(15) {
            println!("  unknown tag {:<24} {}", c.value, c.mods);
        }
        if let Some(f) = &s.summary.countries_without_flag {
            for c in f {
                println!("  no flag {:<24} {}", c.value, c.mods);
            }
        }
    }
}
