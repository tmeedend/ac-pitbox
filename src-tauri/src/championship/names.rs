//! The one name of each driver, on every screen and in the game (CHAMP§9.3):
//! the one typed, else the one the game gave in the launch at hand, else the
//! one the livery declares, else the car. Two drivers still named alike are
//! told apart by their livery's number, or by the livery.

use std::collections::BTreeMap;
use std::path::PathBuf;

use pitbox_championship::model::{Championship, Entry};
use rusqlite::Connection;

use super::launch::LaunchDetail;
use crate::config::AppConfig;
use crate::library::SkinInfo;
use crate::overlay;

/// Entry id → driver, crews left out. The player goes by their car when they
/// typed no name: the screens say "you" (`on_screen`).
pub(crate) fn driver_names(
    conn: &Connection,
    cfg: &AppConfig,
    champ: &Championship,
    game: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let mut cars: BTreeMap<&str, (String, Option<PathBuf>)> = BTreeMap::new();
    for e in &champ.entries {
        cars.entry(&e.car_id).or_insert_with(|| {
            let folder = crate::library::folder_path(conn, cfg, &e.car_id).ok();
            (super::car_name(conn, &e.car_id), folder)
        });
    }
    let livery = |e: &Entry| match (&cars[e.car_id.as_str()].1, &e.skin) {
        (Some(dir), Some(skin)) => crate::library::read_skin_info(&dir.join("skins").join(skin)),
        _ => SkinInfo::default(),
    };
    names(&champ.entries, game, &livery, &|e| cars[e.car_id.as_str()].0.clone())
}

fn names(
    entries: &[Entry],
    game: &BTreeMap<String, String>,
    livery: &dyn Fn(&Entry) -> SkinInfo,
    car: &dyn Fn(&Entry) -> String,
) -> BTreeMap<String, String> {
    let typed = |e: &Entry| Some(e.driver_name.trim().to_string()).filter(|n| !n.is_empty());
    let mut out: BTreeMap<String, String> = entries
        .iter()
        .map(|e| {
            let name = typed(e)
                .or_else(|| game.get(&e.id).filter(|_| !e.is_player).cloned())
                .or_else(|| livery(e).driver.filter(|_| !e.is_player))
                .unwrap_or_else(|| car(e));
            (e.id.clone(), name)
        })
        .collect();
    let mut alike: BTreeMap<String, Vec<&Entry>> = BTreeMap::new();
    for e in entries.iter().filter(|e| !e.is_player) {
        alike.entry(out[&e.id].to_lowercase()).or_default().push(e);
    }
    for group in alike.values().filter(|g| g.len() > 1) {
        let mut taken = std::collections::BTreeSet::new();
        for (i, e) in group.iter().enumerate() {
            let info = livery(e);
            let mark = [
                info.number.map(|n| format!("#{}", n.trim_start_matches('#'))),
                info.name,
                e.skin.clone(),
            ]
            .into_iter()
            .flatten()
            .find(|m| !taken.contains(m))
            .unwrap_or_else(|| format!("({})", i + 1));
            if let Some(name) = out.get_mut(&e.id) {
                *name = format!("{name} {mark}");
            }
            taken.insert(mark);
        }
    }
    out
}

/// The names as a screen writes them: a crew is one line, its drivers named
/// together. The player's own line holds their crew alone, empty without one:
/// "you" goes in front, in the screen's language.
pub(crate) fn on_screen(champ: &Championship, names: BTreeMap<String, String>) -> BTreeMap<String, String> {
    champ
        .entries
        .iter()
        .map(|e| {
            let own = names.get(&e.id).filter(|_| !e.is_player).cloned();
            let crew = e
                .crew
                .iter()
                .map(|m| m.name.trim().to_string())
                .filter(|n| !n.is_empty());
            (
                e.id.clone(),
                own.into_iter().chain(crew).collect::<Vec<_>>().join(" / "),
            )
        })
        .collect()
}

/// Entry id → the name the game gave its driver in the recorded session `session`.
pub(crate) fn of_session(conn: &Connection, champ: &Championship, session: i64) -> BTreeMap<String, String> {
    let read = || {
        let record = overlay::get_session(conn, session).ok()??;
        let launch = overlay::get_launch(conn, record.launch_id?).ok()??;
        let detail: LaunchDetail = serde_json::from_str(launch.detail.as_deref()?).ok()?;
        let game = serde_json::from_str(&record.result).ok()?;
        Some(super::results::game_names(champ, &detail, &game))
    };
    read().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, name: &str, skin: &str) -> Entry {
        serde_json::from_value(serde_json::json!({
            "id": id, "is_player": id == "me", "driver_name": name, "car_id": "car", "skin": skin
        }))
        .unwrap()
    }

    fn livery(e: &Entry) -> SkinInfo {
        let (driver, number) = match e.skin.as_deref() {
            Some("declared") => (Some("Livery Driver"), Some("7")),
            Some("n12") => (None, Some("12")),
            Some("n12b") => (None, Some("12")),
            _ => (None, None),
        };
        SkinInfo {
            driver: driver.map(String::from),
            number: number.map(String::from),
            ..SkinInfo::default()
        }
    }

    /// CHAMP§9.3: typed, then the game's, then the livery's, then the car.
    #[test]
    fn a_driver_is_named_by_the_first_source_that_knows_one() {
        let entries = [
            entry("me", "", "declared"),
            entry("typed", " Ana ", "declared"),
            entry("game", "", "declared"),
            entry("livery", "", "declared"),
            entry("bare", " ", "none"),
        ];
        let game = [("typed", "Other"), ("game", "Game Name"), ("me", "Me")]
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .into();
        let n = names(&entries, &game, &livery, &|_| "The Car".into());
        assert_eq!(n["typed"], "Ana", "a typed name wins");
        assert_eq!(n["game"], "Game Name");
        assert_eq!(n["livery"], "Livery Driver");
        assert_eq!(n["bare"], "The Car", "never empty");
        assert_eq!(n["me"], "The Car", "the player is not the livery's driver");
    }

    /// CHAMP§9.3: no two lines read the same.
    #[test]
    fn drivers_named_alike_are_told_apart() {
        let entries = [
            entry("me", "", "red"),
            entry("a", "", "n12"),
            entry("b", "", "blue"),
            entry("c", "", "n12b"),
            entry("d", "", "blue"),
            entry("e", "Alone", "n12"),
        ];
        let n = names(&entries, &BTreeMap::new(), &livery, &|_| "Car".into());
        assert_eq!(n["a"], "Car #12", "its number");
        assert_eq!(n["b"], "Car blue", "no number: its livery");
        assert_eq!(n["c"], "Car n12b", "a number already taken: its livery");
        assert_eq!(n["d"], "Car (4)", "the same livery twice");
        assert_eq!(n["e"], "Alone", "a name of its own is left alone");
        assert_eq!(n["me"], "Car", "the player is told apart already");
    }

    /// CHAMP§9.3: a crew is one line; the player's holds their mates alone.
    #[test]
    fn a_crew_is_named_together() {
        let mut champ: Championship = serde_json::from_value(serde_json::json!({
            "id": "c", "name": "c", "ruleset_id": "r", "rounds": [], "entries": []
        }))
        .unwrap();
        champ.entries = vec![entry("me", "", ""), entry("a", "Ana", ""), entry("b", "Bob", "")];
        let mate = serde_json::json!([{ "name": "Mate" }, { "name": " " }]);
        champ.entries[0].crew = serde_json::from_value(mate.clone()).unwrap();
        champ.entries[1].crew = serde_json::from_value(mate).unwrap();
        let own = names(&champ.entries, &BTreeMap::new(), &livery, &|_| "Car".into());
        let n = on_screen(&champ, own);
        assert_eq!(
            (n["me"].as_str(), n["a"].as_str(), n["b"].as_str()),
            ("Mate", "Ana / Mate", "Bob")
        );
    }
}
