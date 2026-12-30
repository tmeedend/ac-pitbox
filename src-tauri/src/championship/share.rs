//! A championship, a ruleset and a weather plan as items of a `.pitbox`
//! (PITBOX§5). The season leaves with the user's ruleset and Pit Box plans it
//! uses, each an item of its own; the cars and tracks it races are declared
//! in its `requires`, never carried.
//!
//! On arrival nothing is ever replaced (PITBOX§6): an item already here
//! identical is left as it is, one that differs under the same id arrives as
//! a copy, with new ids and a numbered name, and the file's references to it
//! follow the copy.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use pitbox_championship::model::{ChampionshipState, Team};
use pitbox_championship::ruleset::{Ruleset, BUILTIN_PREFIX};
use pitbox_weather::plan::{PlanOrigin, WeatherPlan, WeatherPlanId};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use super::transfer::{plan_ids, plans_mut, MusicSides, Season};
use crate::overlay::{self, ProposedSource, StoredResult};
use crate::share::{car_needs, Item, ItemRef, Kind, Landed, Outcome, Outgoing, Package, TrackNeed};

const IMAGE: &str = "image.jpg";
const LOGOS: &str = "logos/";

/// `item.json` of a championship.
#[derive(Debug, Serialize, Deserialize)]
struct SeasonItem {
    #[serde(flatten)]
    season: Season,
    /// Whether the season left with its results and penalties. Without them
    /// it leaves as a draft, a season to play (PITBOX§5.1).
    #[serde(default)]
    with_results: bool,
    /// The teams it enters, their logos beside, under `logos/`.
    #[serde(default)]
    teams: Vec<Team>,
    /// Where to find what it lacks, as proposed (MCP§8).
    #[serde(default)]
    sources: Vec<ProposedSource>,
}

fn db(e: rusqlite::Error) -> String {
    e.to_string()
}

/// The season as it leaves this machine: music as hints, no tie to its
/// history (CHAMP§12), and as a draft when its results stay here.
fn season_item(conn: &Connection, music: &MusicSides, id: &str, with_results: bool) -> Result<SeasonItem, String> {
    let mut c = super::load(conn, id)?;
    music.to_hints(&mut c);
    let (results, penalties) = if with_results {
        let results = overlay::list_championship_results(conn, id)
            .map_err(db)?
            .into_iter()
            .map(|r| StoredResult { session_id: None, ..r })
            .collect();
        (results, overlay::list_championship_penalties(conn, id).map_err(db)?)
    } else {
        c.state = ChampionshipState::Draft;
        (Vec::new(), Vec::new())
    };
    let entered: BTreeSet<String> = c
        .team_ids
        .iter()
        .cloned()
        .chain(c.entries.iter().filter_map(|e| e.team_id.clone()))
        .collect();
    let teams = overlay::list_teams(conn)
        .map_err(db)?
        .into_iter()
        .filter(|t| entered.contains(&t.id))
        .collect();
    let sources = overlay::championship_sources(conn, id).map_err(db)?;
    Ok(SeasonItem {
        season: Season {
            championship: c,
            results,
            penalties,
        },
        with_results,
        teams,
        sources,
    })
}

fn user_ruleset(conn: &Connection, id: &str) -> Result<Option<Ruleset>, String> {
    Ok(overlay::list_user_rulesets(conn)
        .map_err(db)?
        .into_iter()
        .find(|r| r.id == id))
}

fn ruleset_item(r: &Ruleset) -> Result<Outgoing, String> {
    Outgoing::new(Kind::Ruleset, &r.id, &r.name, r)
}

/// The items of one championship: the season first, then the user's ruleset
/// and the Pit Box plans it names (PITBOX§5.1).
pub fn export_championship(
    conn: &Connection,
    config_dir: &Path,
    id: &str,
    with_results: bool,
) -> Result<Vec<Outgoing>, String> {
    let s = season_item(conn, &MusicSides::read(config_dir), id, with_results)?;
    let c = &s.season.championship;
    let mut season = Outgoing::new(Kind::Championship, &c.id, &c.name, &s)?;
    if let Some(img) = overlay::championship_image(conn, id).map_err(db)? {
        season.files.push((IMAGE.into(), img.into()));
    }
    for t in &s.teams {
        if let Some(logo) = overlay::team_logo(conn, &t.id).map_err(db)? {
            season.files.push((format!("{LOGOS}{}.png", t.id), logo.into()));
        }
    }
    let mut out = Vec::new();
    let req = &mut season.item.requires;
    req.cars = car_needs(c.entries.iter().map(|e| (e.car_id.as_str(), e.skin.as_deref())));
    let tracks: BTreeSet<(&str, Option<&str>)> = c
        .rounds
        .iter()
        .map(|r| (r.track_id.as_str(), r.track_layout.as_deref()))
        .collect();
    req.tracks = tracks
        .into_iter()
        .map(|(id, layout)| TrackNeed {
            id: id.into(),
            layout: layout.map(String::from),
        })
        .collect();
    if c.ruleset_id.starts_with(BUILTIN_PREFIX) {
        req.rulesets.push(c.ruleset_id.clone());
    } else if let Some(r) = user_ruleset(conn, &c.ruleset_id)? {
        req.items.push(ItemRef {
            kind: Kind::Ruleset,
            id: r.id.clone(),
        });
        out.push(ruleset_item(&r)?);
    }
    // A ruleset gone from here leaves nothing: the other machine falls back on
    // the default, as this one does (`ruleset_of`).
    let named = plan_ids(c);
    for p in crate::weather::plans::list(config_dir)
        .into_iter()
        .filter(|p| matches!(p.origin, PlanOrigin::PitBox) && named.contains(&p.id.0))
    {
        req.items.push(ItemRef {
            kind: Kind::WeatherPlan,
            id: p.id.0.clone(),
        });
        out.push(Outgoing::new(Kind::WeatherPlan, &p.id.0, &p.name, &p)?);
    }
    out.insert(0, season);
    Ok(out)
}

/// One of the user's rulesets, alone. A built-in one is never exported: every
/// Pit Box has it already.
pub fn export_ruleset(conn: &Connection, id: &str) -> Result<Vec<Outgoing>, String> {
    let r = user_ruleset(conn, id)?.ok_or_else(|| crate::errors::SHARE_NOT_EXPORTABLE.to_string())?;
    Ok(vec![ruleset_item(&r)?])
}

/// One of the user's Pit Box weather plans, alone (PITBOX§5.3). A Pure plan
/// is a file of Pure's and stays here.
pub fn export_weather_plan(config_dir: &Path, id: &str) -> Result<Vec<Outgoing>, String> {
    let p = crate::weather::plans::list(config_dir)
        .into_iter()
        .find(|p| p.id.0 == id && matches!(p.origin, PlanOrigin::PitBox))
        .ok_or_else(|| crate::errors::SHARE_NOT_EXPORTABLE.to_string())?;
    Ok(vec![Outgoing::new(Kind::WeatherPlan, &p.id.0, &p.name, &p)?])
}

/// A season decided, ready to write.
struct Arriving {
    item: SeasonItem,
    outcome: Outcome,
    image: Option<Vec<u8>>,
}

fn same_plan(a: &WeatherPlan, b: &WeatherPlan) -> bool {
    // Who proposed it is this machine's affair (MCP§9), not the plan's.
    WeatherPlan {
        proposed_by: None,
        ..a.clone()
    } == WeatherPlan {
        proposed_by: None,
        ..b.clone()
    }
}

/// Brings the file's championships, rulesets and weather plans in (PITBOX§6);
/// the other kinds are left to their own domains. Everything is read before
/// anything lands; the plans are written first, then the base in one savepoint, and a
/// failure there takes back the plans written.
pub fn import(conn: &Connection, config_dir: &Path, pkg: &mut Package) -> Result<Vec<Landed>, String> {
    let items: Vec<Item> = pkg.manifest.items.clone();
    let mut plans = Vec::new();
    let mut rulesets = Vec::new();
    let mut seasons = Vec::new();
    for item in &items {
        match item.kind {
            Kind::WeatherPlan => plans.push(pkg.body::<WeatherPlan>(item)?),
            Kind::Ruleset => rulesets.push(pkg.body::<Ruleset>(item)?),
            Kind::Championship => seasons.push((item.clone(), pkg.body::<SeasonItem>(item)?)),
            _ => {}
        }
    }
    let mut landed = Vec::new();
    let now = super::now();

    // Plans: files of `app_config_dir`, written first so a copy has its id.
    let here_plans = crate::weather::plans::list(config_dir);
    let mut plan_map: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut written_plans = Vec::new();
    for mut p in plans {
        let old = p.id.0.clone();
        p.origin = PlanOrigin::PitBox;
        let outcome = match here_plans.iter().find(|h| h.id == p.id) {
            Some(h) if same_plan(h, &p) => Outcome::AlreadyHere,
            Some(_) => {
                p.id = WeatherPlanId(String::new());
                p.name =
                    crate::naming::numbered(&p.name, |n| here_plans.iter().any(|h| h.name.eq_ignore_ascii_case(n)));
                Outcome::Copied
            }
            None => Outcome::Added,
        };
        if outcome != Outcome::AlreadyHere {
            p = crate::weather::plans::save(config_dir, p)?;
            written_plans.push(p.id.0.clone());
        }
        plan_map.insert(old, (p.id.0.clone(), p.name.clone()));
        landed.push(Landed {
            kind: Kind::WeatherPlan,
            id: p.id.0,
            name: p.name,
            outcome,
        });
    }

    let result = land_in_base(conn, config_dir, pkg, rulesets, seasons, &plan_map, &now);
    match result {
        Ok(mut more) => {
            more.append(&mut landed);
            Ok(more)
        }
        Err(e) => {
            for id in written_plans {
                if let Err(err) = crate::weather::plans::delete(config_dir, &id) {
                    log::warn!("share: plan {id} not taken back ({err})");
                }
            }
            Err(e)
        }
    }
}

/// Rulesets, teams and seasons: decided first, then written in one savepoint.
fn land_in_base(
    conn: &Connection,
    config_dir: &Path,
    pkg: &mut Package,
    rulesets: Vec<Ruleset>,
    seasons: Vec<(Item, SeasonItem)>,
    plan_map: &BTreeMap<String, (String, String)>,
    now: &str,
) -> Result<Vec<Landed>, String> {
    let mut landed = Vec::new();
    let (ruleset_map, new_rulesets) = decide_rulesets(conn, rulesets, &mut landed)?;
    let mut teams = Teams {
        here: overlay::list_teams(conn).map_err(db)?,
        map: BTreeMap::new(),
        new: Vec::new(),
    };
    let music = MusicSides::read(config_dir);
    let mut names: Vec<String> = overlay::list_championships(conn)
        .map_err(db)?
        .into_iter()
        .map(|s| s.name)
        .collect();
    let mut arriving = Vec::new();
    for (item, mut s) in seasons {
        teams.decide(conn, pkg, &item, &mut s)?;
        let c = &mut s.season.championship;
        if let Some(here) = ruleset_map.get(&c.ruleset_id) {
            c.ruleset_id.clone_from(here);
        }
        plans_mut(c, |id, name| {
            if let Some((here_id, here_name)) = plan_map.get(id) {
                id.clone_from(here_id);
                name.clone_from(here_name);
            }
        });
        let (id, name) = (c.id.clone(), c.name.clone());
        let outcome = if overlay::load_championship(conn, &id).map_err(db)?.is_some() {
            let local = season_item(conn, &music, &id, s.with_results)?;
            if local.season == s.season {
                Outcome::AlreadyHere
            } else {
                let name = crate::naming::numbered(&name, |n| names.iter().any(|x| x == n));
                as_copy(&mut s.season, &name);
                Outcome::Copied
            }
        } else {
            Outcome::Added
        };
        let c = &s.season.championship;
        names.push(c.name.clone());
        landed.push(Landed {
            kind: Kind::Championship,
            id: c.id.clone(),
            name: c.name.clone(),
            outcome,
        });
        let image = pkg.file(&item, IMAGE);
        arriving.push(Arriving {
            item: s,
            outcome,
            image,
        });
    }
    overlay::in_savepoint(conn, || write_base(conn, &new_rulesets, &teams.new, &arriving, now)).map_err(db)?;
    Ok(landed)
}

/// Each ruleset of the file against those here (PITBOX§6): the ids they take
/// here, and those to write.
fn decide_rulesets(
    conn: &Connection,
    rulesets: Vec<Ruleset>,
    landed: &mut Vec<Landed>,
) -> Result<(BTreeMap<String, String>, Vec<Ruleset>), String> {
    let here = overlay::list_user_rulesets(conn).map_err(db)?;
    let mut map = BTreeMap::new();
    let mut new = Vec::new();
    for mut r in rulesets {
        r.builtin = false;
        let old = r.id.clone();
        let outcome = match here.iter().find(|h| h.id == r.id) {
            Some(h) if *h == r => Outcome::AlreadyHere,
            Some(_) => Outcome::Copied,
            // A built-in id is never stored as the user's (CHAMP§9.1).
            None if r.id.starts_with(BUILTIN_PREFIX) || r.id.is_empty() => Outcome::Copied,
            None => Outcome::Added,
        };
        if outcome == Outcome::Copied {
            r.id = super::new_id("rs");
            r.name = crate::naming::numbered(&r.name, |n| here.iter().any(|h| h.name == n));
        }
        map.insert(old, r.id.clone());
        landed.push(Landed {
            kind: Kind::Ruleset,
            id: r.id.clone(),
            name: r.name.clone(),
            outcome,
        });
        if outcome != Outcome::AlreadyHere {
            new.push(r);
        }
    }
    Ok((map, new))
}

/// The teams of the file against those here, decided once per id for the
/// whole file.
struct Teams {
    here: Vec<Team>,
    /// Id in the file → id here.
    map: BTreeMap<String, String>,
    /// To write, with their logos.
    new: Vec<(Team, Option<Vec<u8>>)>,
}

impl Teams {
    /// Decides the season's teams — the same name, colour and logo is the
    /// team here, a difference a copy (PITBOX§6) — and points the season at
    /// them.
    fn decide(&mut self, conn: &Connection, pkg: &mut Package, item: &Item, s: &mut SeasonItem) -> Result<(), String> {
        for mut t in std::mem::take(&mut s.teams) {
            if let Some(here) = self.map.get(&t.id) {
                t.id.clone_from(here);
                s.teams.push(t);
                continue;
            }
            let logo = pkg.file(item, &format!("{LOGOS}{}.png", t.id));
            let old = t.id.clone();
            let same = match self.here.iter().find(|h| h.id == t.id) {
                Some(h) => {
                    h.name == t.name && h.color == t.color && overlay::team_logo(conn, &h.id).map_err(db)? == logo
                }
                None => {
                    self.new.push((t.clone(), logo.clone()));
                    true
                }
            };
            if !same {
                t.id = super::new_id("team");
                self.new.push((t.clone(), logo));
            }
            self.map.insert(old, t.id.clone());
            s.teams.push(t);
        }
        let c = &mut s.season.championship;
        for id in c
            .team_ids
            .iter_mut()
            .chain(c.entries.iter_mut().filter_map(|e| e.team_id.as_mut()))
        {
            if let Some(here) = self.map.get(id) {
                id.clone_from(here);
            }
        }
        Ok(())
    }
}

fn write_base(
    conn: &Connection,
    rulesets: &[Ruleset],
    teams: &[(Team, Option<Vec<u8>>)],
    arriving: &[Arriving],
    now: &str,
) -> rusqlite::Result<()> {
    for r in rulesets {
        overlay::save_user_ruleset(conn, r, now)?;
    }
    for (t, logo) in teams {
        overlay::save_team(conn, t, now)?;
        if logo.is_some() {
            overlay::set_team_logo(conn, &t.id, logo.as_deref())?;
        }
    }
    for a in arriving.iter().filter(|a| a.outcome != Outcome::AlreadyHere) {
        let s = &a.item.season;
        let id = &s.championship.id;
        overlay::save_championship(conn, &s.championship, now)?;
        if a.image.is_some() {
            overlay::set_championship_image(conn, id, a.image.as_deref())?;
        }
        overlay::insert_championship_results(conn, id, &s.results)?;
        for p in &s.penalties {
            overlay::insert_championship_penalty(conn, id, p, now)?;
        }
        overlay::set_championship_sources(conn, id, &a.item.sources)?;
    }
    Ok(())
}

/// The season under new ids, as « Duplicate » makes one (CHAMP§3.1), but the
/// same season still: its state, its draws, and its results and penalties
/// moved onto the new rounds and entries.
fn as_copy(s: &mut Season, name: &str) {
    let source = &s.championship;
    let mut c = pitbox_championship::copy::duplicate(source, name, &mut super::new_id, &mut super::new_seed);
    c.state = source.state;
    for (r, o) in c.rounds.iter_mut().zip(&source.rounds) {
        r.weather_seed = o.weather_seed;
    }
    let rounds: BTreeMap<String, String> = source
        .rounds
        .iter()
        .zip(&c.rounds)
        .map(|(a, b)| (a.id.clone(), b.id.clone()))
        .collect();
    let entries: BTreeMap<String, String> = source
        .entries
        .iter()
        .zip(&c.entries)
        .map(|(a, b)| (a.id.clone(), b.id.clone()))
        .collect();
    let follow = |map: &BTreeMap<String, String>, id: &mut String| {
        if let Some(new) = map.get(id) {
            id.clone_from(new);
        }
    };
    for r in &mut s.results {
        r.id = super::new_id("res");
        follow(&rounds, &mut r.line.round_id);
        follow(&entries, &mut r.line.entry_id);
    }
    for p in &mut s.penalties {
        p.id = super::new_id("pen");
        follow(&rounds, &mut p.round_id);
        follow(&entries, &mut p.entry_id);
    }
    s.championship = c;
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitbox_championship::conditions::WeatherChoice;
    use pitbox_championship::format::{SessionKind, Template};
    use pitbox_championship::model::{Championship, Entry, Penalty, PenaltyKind, PenaltySource, ResultLine, Round};
    use pitbox_weather::condition::WeatherCondition;
    use pitbox_weather::plan::{PlanContent, WeatherSlot};

    fn entry(id: &str, car: &str, team: Option<&str>) -> Entry {
        serde_json::from_value(serde_json::json!({
            "id": id, "is_player": id == "me", "car_id": car, "skin": "red", "team_id": team
        }))
        .unwrap()
    }

    fn round(id: &str, track: &str) -> Round {
        Round {
            id: id.into(),
            track_id: track.into(),
            track_layout: Some("gp".into()),
            date: Some("2026-05-01".into()),
            date_note: None,
            name: None,
            overrides: Default::default(),
            weather_seed: 7,
            real_weather: None,
            real_date: None,
            format_overridden: false,
            days: Default::default(),
            sessions: Template::GrandPrix.sessions(),
            event: None,
            teammate_qualifying: None,
            points_factor: None,
        }
    }

    /// A raced season with everything it can reference: a ruleset of the
    /// user's, a Pit Box plan, a team with its logo, a picture, a result and
    /// a penalty.
    fn raced_season(conn: &Connection, dir: &Path) -> Championship {
        let plan = crate::weather::plans::save(
            dir,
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
        // A cup format, so that what the one-make cup added travels too (DISC§10).
        let mut ruleset = pitbox_championship::ruleset::builtin_by_id("builtin-cup-mandatory_stop").unwrap();
        ruleset.points_by_race = vec![vec![12.0, 10.0], vec![10.0, 8.0]];
        ruleset.id = "rs-mine".into();
        ruleset.name = "Mine".into();
        ruleset.builtin = false;
        overlay::save_user_ruleset(conn, &ruleset, "t").unwrap();
        let team = Team {
            id: "team-1".into(),
            name: "Red".into(),
            color: "#ff0000".into(),
            has_logo: false,
        };
        overlay::save_team(conn, &team, "t").unwrap();
        overlay::set_team_logo(conn, "team-1", Some(b"png")).unwrap();

        let mut c = super::super::create(conn, "Season").unwrap();
        c.state = ChampionshipState::Active;
        c.ruleset_id = "rs-mine".into();
        c.team_ids = vec!["team-1".into()];
        c.entries = vec![entry("me", "car_a", Some("team-1")), entry("ai", "car_b", None)];
        c.rounds = vec![round("rd-1", "spa"), round("rd-2", "monza")];
        c.rounds[1].sessions = pitbox_championship::format::Template::OneMakeReverseGrid.sessions();
        c.settings.conditions.weather = WeatherChoice::Plan {
            id: plan.id.0.clone(),
            name: "Shower".into(),
        };
        overlay::save_championship(conn, &c, "t").unwrap();
        overlay::set_championship_image(conn, &c.id, Some(b"jpeg")).unwrap();
        let line = ResultLine {
            round_id: "rd-1".into(),
            session: 0,
            kind: SessionKind::Race,
            entry_id: "ai".into(),
            position: 1,
            laps: 10,
            best_lap_ms: Some(90_000),
            total_ms: 900_000,
            dnf: false,
            laps_led: 4,
            lap_ends_ms: Vec::new(),
            second_best_lap_ms: None,
            stage_laps: Vec::new(),
            absent: false,
        };
        let result = StoredResult {
            id: "res-1".into(),
            line,
            session_id: Some(42),
            launch_seed: None,
            recorded_at: "t".into(),
            simulated: false,
        };
        overlay::insert_championship_results(conn, &c.id, &[result]).unwrap();
        let penalty = Penalty {
            id: "pen-1".into(),
            entry_id: "ai".into(),
            round_id: "rd-1".into(),
            session: 0,
            kind: PenaltyKind::TimeAdded { seconds: 5 },
            reason: String::new(),
            source: PenaltySource::Manual,
        };
        overlay::insert_championship_penalty(conn, &c.id, &penalty, "t").unwrap();
        overlay::load_championship(conn, &c.id).unwrap().unwrap()
    }

    fn export_to(conn: &Connection, dir: &Path, id: &str, with_results: bool) -> std::path::PathBuf {
        let path = dir.join("season.pitbox");
        let items = export_championship(conn, dir, id, with_results).unwrap();
        crate::share::write(&path, "1.0.0", items).unwrap();
        path
    }

    fn import_from(conn: &Connection, dir: &Path, path: &Path) -> Vec<Landed> {
        let mut pkg = crate::share::read(path).unwrap();
        import(conn, dir, &mut pkg).unwrap()
    }

    fn outcomes(landed: &[Landed]) -> Vec<(Kind, Outcome)> {
        landed.iter().map(|l| (l.kind, l.outcome)).collect()
    }

    /// PITBOX§5.1, PITBOX§6: a season leaves with its ruleset and plan as
    /// items, declares the cars and tracks it needs, comes back whole on
    /// another machine — and the same file imported again changes nothing.
    #[test]
    fn a_season_goes_and_comes_back_whole() {
        let a = crate::testutil::temp_dir("share-champ-a");
        let b = crate::testutil::temp_dir("share-champ-b");
        let here = overlay::open(&a.join("overlay.sqlite")).unwrap();
        let c = raced_season(&here, &a);
        let path = export_to(&here, &a, &c.id, true);

        let pkg = crate::share::read(&path).unwrap();
        let kinds: Vec<Kind> = pkg.manifest.items.iter().map(|i| i.kind).collect();
        assert_eq!(
            kinds,
            [Kind::Championship, Kind::Ruleset, Kind::WeatherPlan],
            "season first"
        );
        let req = &pkg.manifest.items[0].requires;
        let cars: Vec<&str> = req.cars.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(cars, ["car_a", "car_b"], "the cars it races, declared");
        assert_eq!(req.cars[0].skins, ["red"]);
        assert_eq!(req.tracks.len(), 2, "the tracks it races, declared");
        assert_eq!(req.items.len(), 2, "its ruleset and plan, items of the file");

        let there = overlay::open(&b.join("overlay.sqlite")).unwrap();
        let landed = import_from(&there, &b, &path);
        assert!(landed.iter().all(|l| l.outcome == Outcome::Added), "{landed:?}");
        let back = overlay::load_championship(&there, &c.id).unwrap().expect("arrived");
        assert_eq!(back, c, "the season comes back whole, same ids");
        assert_eq!(
            overlay::list_championship_results(&there, &c.id).unwrap()[0].session_id,
            None,
            "no tie to the other machine's history (CHAMP§12)"
        );
        assert_eq!(overlay::list_championship_penalties(&there, &c.id).unwrap().len(), 1);
        assert_eq!(
            overlay::team_logo(&there, "team-1").unwrap().as_deref(),
            Some(&b"png"[..])
        );
        assert_eq!(
            overlay::championship_image(&there, &c.id).unwrap().as_deref(),
            Some(&b"jpeg"[..])
        );
        assert_eq!(
            overlay::list_championship_results(&there, &c.id).unwrap()[0]
                .line
                .laps_led,
            4,
            "laps led travel with the results"
        );
        assert_eq!(
            super::super::ruleset_of(&there, "rs-mine"),
            super::super::ruleset_of(&here, "rs-mine"),
            "the ruleset comes back whole, cup fields included"
        );
        assert_eq!(crate::weather::plans::list(&b).len(), 1, "the plan came with it");

        let again = import_from(&there, &b, &path);
        assert!(
            again.iter().all(|l| l.outcome == Outcome::AlreadyHere),
            "nothing twice: {again:?}"
        );
        assert_eq!(overlay::list_championships(&there).unwrap().len(), 1);
    }

    /// PITBOX§6: under an id already here with other content, an item arrives
    /// as a copy — numbered name, new ids, references following the copy,
    /// results moved onto its rounds — and what is here is untouched.
    #[test]
    fn a_differing_item_arrives_as_a_copy() {
        let a = crate::testutil::temp_dir("share-copy-a");
        let b = crate::testutil::temp_dir("share-copy-b");
        let here = overlay::open(&a.join("overlay.sqlite")).unwrap();
        let c = raced_season(&here, &a);
        let path = export_to(&here, &a, &c.id, true);
        let there = overlay::open(&b.join("overlay.sqlite")).unwrap();
        import_from(&there, &b, &path);
        // The other machine changes its ruleset.
        let mut mine = super::super::ruleset_of(&there, "rs-mine");
        mine.points = vec![1.0];
        overlay::save_user_ruleset(&there, &mine, "t").unwrap();

        let landed = import_from(&there, &b, &path);
        assert_eq!(
            outcomes(&landed),
            [
                (Kind::Ruleset, Outcome::Copied),
                (Kind::Championship, Outcome::Copied),
                (Kind::WeatherPlan, Outcome::AlreadyHere),
            ]
        );
        assert_eq!(
            super::super::ruleset_of(&there, "rs-mine").points,
            [1.0],
            "this machine's kept"
        );
        let rs = &landed[0];
        assert_eq!(rs.name, "Mine (2)");
        let copy = overlay::load_championship(&there, &landed[1].id).unwrap().unwrap();
        assert_eq!(copy.name, "Season (2)");
        assert_eq!(copy.ruleset_id, rs.id, "the copy uses the copied ruleset");
        assert_eq!(copy.state, ChampionshipState::Active, "the same season, still raced");
        assert_ne!(copy.rounds[0].id, "rd-1", "new round ids");
        let results = overlay::list_championship_results(&there, &copy.id).unwrap();
        assert_eq!(results[0].line.round_id, copy.rounds[0].id, "results follow the rounds");
        assert_eq!(results[0].line.entry_id, copy.entries[1].id, "and the entries");
        assert_eq!(
            overlay::list_championship_results(&there, &c.id).unwrap().len(),
            1,
            "the season here keeps its own"
        );
    }

    /// PITBOX§5.1: without its results, a season leaves as a draft to play.
    #[test]
    fn without_results_a_season_leaves_as_a_draft() {
        let a = crate::testutil::temp_dir("share-draft-a");
        let b = crate::testutil::temp_dir("share-draft-b");
        let here = overlay::open(&a.join("overlay.sqlite")).unwrap();
        let c = raced_season(&here, &a);
        let path = export_to(&here, &a, &c.id, false);
        let there = overlay::open(&b.join("overlay.sqlite")).unwrap();
        import_from(&there, &b, &path);
        let back = overlay::load_championship(&there, &c.id).unwrap().unwrap();
        assert_eq!(back.state, ChampionshipState::Draft);
        assert!(overlay::list_championship_results(&there, &c.id).unwrap().is_empty());
        assert!(overlay::list_championship_penalties(&there, &c.id).unwrap().is_empty());
    }

    /// PITBOX§5.2: a ruleset of the user's travels alone; a built-in one does
    /// not leave.
    #[test]
    fn a_ruleset_travels_alone_and_a_built_in_one_stays() {
        let a = crate::testutil::temp_dir("share-rs-a");
        let b = crate::testutil::temp_dir("share-rs-b");
        let here = overlay::open(&a.join("overlay.sqlite")).unwrap();
        raced_season(&here, &a);
        let path = a.join("rs.pitbox");
        crate::share::write(&path, "1.0.0", export_ruleset(&here, "rs-mine").unwrap()).unwrap();
        let there = overlay::open(&b.join("overlay.sqlite")).unwrap();
        assert_eq!(
            outcomes(&import_from(&there, &b, &path)),
            [(Kind::Ruleset, Outcome::Added)]
        );
        assert_eq!(
            super::super::ruleset_of(&there, "rs-mine"),
            super::super::ruleset_of(&here, "rs-mine")
        );
        let builtin = pitbox_championship::ruleset::default_id();
        assert_eq!(
            export_ruleset(&here, &builtin).err().as_deref(),
            Some(crate::errors::SHARE_NOT_EXPORTABLE)
        );
    }
}
