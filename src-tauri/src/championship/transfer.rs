//! The Championships part of a `.pitbox` archive (CHAMP§12): every season
//! with its results and penalties, the teams and the user's rulesets they
//! use, and the weather plans they reference — without which the import
//! would fall back on the simple weather everywhere (METEO§12).
//!
//! It travels as one JSON file and one image per picture, beside the base
//! rather than in it, so an archive with only this part checked holds no
//! library at all. What leaves are references: tracks, cars and liveries by
//! their ids, resolved against the other machine's library on arrival.

use std::collections::BTreeSet;
use std::path::Path;

use pitbox_championship::conditions::WeatherChoice;
use pitbox_championship::model::{Championship, Penalty, Team};
use pitbox_championship::ruleset::Ruleset;
use pitbox_weather::plan::{PlanOrigin, WeatherPlan};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::overlay::{self, StoredResult};

/// Inside the part's folder of the zip.
pub const BUNDLE_FILE: &str = "championships.json";
const IMAGES: &str = "images/";
const LOGOS: &str = "logos/";
const VERSION: u32 = 1;

/// Files of the part: `(name inside the part, bytes)`.
pub type PartFiles = Vec<(String, Vec<u8>)>;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Season {
    pub(super) championship: Championship,
    #[serde(default)]
    pub(super) results: Vec<StoredResult>,
    #[serde(default)]
    pub(super) penalties: Vec<Penalty>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Bundle {
    #[serde(default)]
    version: u32,
    #[serde(default)]
    seasons: Vec<Season>,
    #[serde(default)]
    teams: Vec<Team>,
    #[serde(default)]
    rulesets: Vec<Ruleset>,
    #[serde(default)]
    weather_plans: Vec<WeatherPlan>,
}

/// What a season's music becomes on its way out (CHAMP§14.6, §16.10): its
/// sources, paths of this machine, are replaced by their hints.
pub(super) struct MusicSides {
    links: std::collections::BTreeMap<std::path::PathBuf, String>,
    /// Read at the first source met: most seasons have none, and listing the
    /// Steam libraries reads the disk.
    steam: std::cell::OnceCell<Vec<crate::music::steam::Soundtrack>>,
}

/// The slots of a season's music (`ChampionshipMusic` of the frontend).
const MUSIC_SLOTS: [&str; 4] = ["season", "race_day", "result", "title"];

impl MusicSides {
    pub(super) fn read(config_dir: &Path) -> Self {
        let links = std::fs::read_to_string(config_dir.join("music.json"))
            .map(|raw| crate::music::config::parse_with_migration(&raw).links)
            .unwrap_or_default();
        Self {
            links,
            steam: std::cell::OnceCell::new(),
        }
    }

    pub(super) fn to_hints(&self, c: &mut Championship) {
        let Some(serde_json::Value::Object(music)) = c.settings.music.as_mut() else {
            return;
        };
        for slot in MUSIC_SLOTS {
            let Some(serde_json::Value::Object(s)) = music.get_mut(slot) else {
                continue;
            };
            let Some(source) = s.get("source").and_then(|v| v.as_str()).map(std::path::PathBuf::from) else {
                continue;
            };
            let steam = self.steam.get_or_init(crate::music::steam::list);
            let hint = crate::music::hint::of_source(&source, &self.links, steam);
            match serde_json::to_value(hint) {
                Ok(h) => {
                    s.insert("hint".into(), h);
                }
                Err(err) => log::warn!("championship: music hint not written ({err})"),
            }
            s.insert("source".into(), serde_json::Value::Null);
        }
    }
}

/// The plans a season names, at any level.
pub(super) fn plan_ids(c: &Championship) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    plans_mut(&mut c.clone(), |id, _| {
        ids.insert(id.clone());
    });
    ids
}

/// Every plan a season names, at any level, as `(id, name)` to rewrite.
pub(super) fn plans_mut(c: &mut Championship, mut f: impl FnMut(&mut String, &mut String)) {
    let mut visit = |w: &mut WeatherChoice| {
        if let WeatherChoice::Plan { id, name } = w {
            f(id, name);
        }
    };
    visit(&mut c.settings.conditions.weather);
    for r in &mut c.rounds {
        if let Some(w) = r.overrides.weather.as_mut() {
            visit(w);
        }
        for day in r.days.values_mut() {
            if let Some(w) = day.weather.as_mut() {
                visit(w);
            }
        }
    }
}

/// The part's files: `(name inside the part, bytes)`, and how many seasons.
pub fn export(conn: &Connection, config_dir: &Path) -> Result<(PartFiles, usize), String> {
    let e = |e: rusqlite::Error| e.to_string();
    let mut files = Vec::new();
    let mut bundle = Bundle {
        version: VERSION,
        ..Default::default()
    };
    let mut plans = BTreeSet::new();
    let mut rulesets = BTreeSet::new();
    let music = MusicSides::read(config_dir);
    for s in overlay::list_championships(conn).map_err(e)? {
        let mut c = super::load(conn, &s.id)?;
        music.to_hints(&mut c);
        plans.extend(plan_ids(&c));
        rulesets.insert(c.ruleset_id.clone());
        if let Some(img) = overlay::championship_image(conn, &c.id).map_err(e)? {
            files.push((format!("{IMAGES}{}.jpg", c.id), img));
        }
        // The tie to this machine's history stays here (RESULTAT§12).
        let results = overlay::list_championship_results(conn, &c.id)
            .map_err(e)?
            .into_iter()
            .map(|r| StoredResult { session_id: None, ..r })
            .collect();
        let penalties = overlay::list_championship_penalties(conn, &c.id).map_err(e)?;
        bundle.seasons.push(Season {
            championship: c,
            results,
            penalties,
        });
    }
    for t in overlay::list_teams(conn).map_err(e)? {
        if let Some(logo) = overlay::team_logo(conn, &t.id).map_err(e)? {
            files.push((format!("{LOGOS}{}.png", t.id), logo));
        }
        bundle.teams.push(t);
    }
    bundle.rulesets = overlay::list_user_rulesets(conn)
        .map_err(e)?
        .into_iter()
        .filter(|r| rulesets.contains(&r.id))
        .collect();
    // Pit Box's own plans only: a Pure plan is a file of Pure's folder.
    bundle.weather_plans = crate::weather::plans::list(config_dir)
        .into_iter()
        .filter(|p| matches!(p.origin, PlanOrigin::PitBox) && plans.contains(&p.id.0))
        .collect();
    let count = bundle.seasons.len();
    let json = serde_json::to_vec_pretty(&bundle).map_err(|e| e.to_string())?;
    files.insert(0, (BUNDLE_FILE.to_string(), json));
    Ok((files, count))
}

/// What the part's import did.
#[derive(Debug, Default, Clone, PartialEq, Serialize)]
pub struct Merged {
    pub added: usize,
    /// Seasons already here, by id: this machine's are kept.
    pub kept: usize,
    pub plans: usize,
}

/// Brings the part in: what this machine does not have comes, what it has
/// stays as it is here. `file` reads a file of the part by its name.
pub fn import(
    conn: &Connection,
    config_dir: &Path,
    file: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
) -> Result<Merged, String> {
    let Some(raw) = file(BUNDLE_FILE) else {
        return Ok(Merged::default());
    };
    let bundle: Bundle = serde_json::from_slice(&raw).map_err(|e| format!("{BUNDLE_FILE}: {e}"))?;
    let now = super::now();
    let mut merged = Merged::default();
    let e = |e: rusqlite::Error| e.to_string();
    overlay::in_savepoint(conn, || {
        let teams_here: BTreeSet<String> = overlay::list_teams(conn)?.into_iter().map(|t| t.id).collect();
        for t in &bundle.teams {
            if !teams_here.contains(&t.id) {
                overlay::save_team(conn, t, &now)?;
                if let Some(logo) = file(&format!("{LOGOS}{}.png", t.id)) {
                    overlay::set_team_logo(conn, &t.id, Some(&logo))?;
                }
            }
        }
        let rulesets_here: BTreeSet<String> = overlay::list_user_rulesets(conn)?.into_iter().map(|r| r.id).collect();
        for r in bundle.rulesets.iter().filter(|r| !rulesets_here.contains(&r.id)) {
            overlay::save_user_ruleset(conn, r, &now)?;
        }
        for s in &bundle.seasons {
            let c = &s.championship;
            if overlay::load_championship(conn, &c.id)?.is_some() {
                merged.kept += 1;
                continue;
            }
            overlay::save_championship(conn, c, &now)?;
            if let Some(img) = file(&format!("{IMAGES}{}.jpg", c.id)) {
                overlay::set_championship_image(conn, &c.id, Some(&img))?;
            }
            overlay::insert_championship_results(conn, &c.id, &s.results)?;
            for p in &s.penalties {
                overlay::insert_championship_penalty(conn, &c.id, p, &now)?;
            }
            merged.added += 1;
        }
        Ok(())
    })
    .map_err(e)?;
    // Last, once the base holds the seasons: a plan already here keeps its
    // version of this machine.
    let here: BTreeSet<String> = crate::weather::plans::list(config_dir)
        .into_iter()
        .map(|p| p.id.0)
        .collect();
    for p in bundle.weather_plans.into_iter().filter(|p| !here.contains(&p.id.0)) {
        crate::weather::plans::save(config_dir, p)?;
        merged.plans += 1;
    }
    Ok(merged)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitbox_championship::model::ChampionshipState;
    use pitbox_weather::condition::WeatherCondition;
    use pitbox_weather::plan::{PlanContent, WeatherPlanId, WeatherSlot};

    /// CHAMP§12: a season leaves with its results, penalties, team, ruleset
    /// and weather plan, comes back whole on another machine, and a season
    /// already there is kept.
    #[test]
    fn a_season_travels_with_what_it_references() {
        let a = crate::testutil::temp_dir("champ-transfer-a");
        let b = crate::testutil::temp_dir("champ-transfer-b");
        let here = overlay::open(&a.join("overlay.sqlite")).unwrap();
        let plan = crate::weather::plans::save(
            &a,
            WeatherPlan {
                id: WeatherPlanId(String::new()),
                name: "Shower".into(),
                description: None,
                origin: PlanOrigin::PitBox,
                content: PlanContent::Fixed(vec![WeatherSlot {
                    condition: WeatherCondition::Rain,
                    duration_min: 30,
                }]),
                loop_at_end: false,
                proposed_by: None,
            },
        )
        .unwrap();
        let mut c = super::super::create(&here, "Season").unwrap();
        c.settings.conditions.weather = WeatherChoice::Plan {
            id: plan.id.0.clone(),
            name: "Shower".into(),
        };
        c.state = ChampionshipState::Active;
        let mood = a.join("Mood");
        std::fs::create_dir_all(&mood).unwrap();
        std::fs::write(mood.join("t.mp3"), b"x").unwrap();
        c.settings.music = Some(serde_json::json!({ "season": { "source": mood, "hint": null } }));
        overlay::save_championship(&here, &c, "t").unwrap();
        overlay::set_championship_image(&here, &c.id, Some(b"jpeg")).unwrap();
        overlay::save_team(
            &here,
            &Team {
                id: "t1".into(),
                name: "Team".into(),
                color: "#ff0000".into(),
                has_logo: false,
            },
            "t",
        )
        .unwrap();

        let (files, count) = export(&here, &a).unwrap();
        assert_eq!(count, 1);
        let there = overlay::open(&b.join("overlay.sqlite")).unwrap();
        let mut read = |name: &str| files.iter().find(|(n, _)| n == name).map(|(_, b)| b.clone());
        let merged = import(&there, &b, &mut read).unwrap();
        assert_eq!(
            merged,
            Merged {
                added: 1,
                kept: 0,
                plans: 1
            }
        );
        let back = overlay::load_championship(&there, &c.id).unwrap().expect("arrived");
        let season = &back.settings.music.as_ref().unwrap()["season"];
        assert!(season["source"].is_null(), "no path of the other machine (§16.10)");
        assert_eq!(season["hint"]["name"], "Mood", "its mood, to find again");
        let mut expected = c.clone();
        expected.settings.music = back.settings.music.clone();
        assert_eq!(back, expected, "the season comes back whole");
        assert_eq!(
            overlay::championship_image(&there, &c.id).unwrap().as_deref(),
            Some(&b"jpeg"[..])
        );
        assert_eq!(overlay::list_teams(&there).unwrap().len(), 1);
        assert_eq!(crate::weather::plans::list(&b).len(), 1, "the plan came with it");

        let again = import(&there, &b, &mut read).unwrap();
        assert_eq!(
            again,
            Merged {
                added: 0,
                kept: 1,
                plans: 0
            },
            "nothing twice"
        );
    }
}
