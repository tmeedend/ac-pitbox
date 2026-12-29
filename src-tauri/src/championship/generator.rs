//! The entry list drawn from the library (CHAMP§7.1): the generator a
//! championship keeps beside its list, so the grid can be drawn again after
//! the pool changed, and corrected by hand without losing the generator.
//!
//! The modes are Content Manager's: one car, the player's brand and class,
//! its category, or a set chosen by hand. Names stay `Auto` — the game takes
//! each livery's driver — since Pit Box has no pool of names of its own.

use pitbox_championship::model::Entry;
use serde::{Deserialize, Serialize};

use super::library::CarLabel;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PoolMode {
    /// Every opponent in the player's car.
    SameCar,
    /// The player's brand and class.
    SameBrandClass,
    /// The player's class (stored as `same_category`, from when it was the
    /// `#` category of the library).
    SameCategory,
    Manual {
        car_ids: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Generator {
    pub mode: PoolMode,
    pub opponents: u32,
    pub player_car: String,
    #[serde(default)]
    pub player_skin: Option<String>,
}

/// The cars a mode draws from, among `cars` (id → label).
pub fn pool<'a>(g: &Generator, cars: &'a [(String, CarLabel)]) -> Vec<&'a (String, CarLabel)> {
    let player = cars
        .iter()
        .find(|(id, _)| id.eq_ignore_ascii_case(&g.player_car))
        .map(|(_, c)| c);
    let same = |a: &Option<String>, b: Option<&Option<String>>| matches!((a, b), (Some(a), Some(Some(b))) if a.eq_ignore_ascii_case(b));
    // A chosen pool is drawn from in the order it lists its cars.
    if let PoolMode::Manual { car_ids } = &g.mode {
        let mut seen = std::collections::HashSet::new();
        return car_ids
            .iter()
            .filter(|x| seen.insert(x.to_ascii_lowercase()))
            .filter_map(|x| cars.iter().find(|(id, _)| x.eq_ignore_ascii_case(id)))
            .collect();
    }
    cars.iter()
        .filter(|(id, c)| match &g.mode {
            PoolMode::SameCar => id.eq_ignore_ascii_case(&g.player_car),
            PoolMode::SameBrandClass => {
                same(&c.brand, player.map(|p| &p.brand)) && same(&c.car_class, player.map(|p| &p.car_class))
            }
            PoolMode::SameCategory => same(&c.class_id, player.map(|p| &p.class_id)),
            PoolMode::Manual { .. } => false,
        })
        .collect()
}

/// The ids of the cars a generator draws from: what the creation wizard
/// shows before it creates anything (CHAMP§14.1bis).
pub fn pool_ids(g: &Generator, cars: &[(String, CarLabel)]) -> Vec<String> {
    pool(g, cars).into_iter().map(|(id, _)| id.clone()).collect()
}

/// A new entry list: the player first, then `opponents` cars taken round the
/// pool, each car's liveries in turn — the player's own livery left to it. A
/// car whose liveries are all out is passed over while another has some left:
/// no livery comes back before every one has been out.
/// Teams, ballast and restrictor start empty: the hierarchy spreads them.
pub fn generate(g: &Generator, cars: &[(String, CarLabel)], new_id: &mut dyn FnMut() -> String) -> Vec<Entry> {
    let blank = |id: String, car: &str, skin: Option<String>, player: bool| Entry {
        id,
        is_player: player,
        driver_name: String::new(),
        nationality: None,
        car_id: car.to_string(),
        skin,
        team_id: None,
        ballast: 0,
        restrictor: 0,
        ai_level: None,
        aggression: None,
        hand_edited: Vec::new(),
        car_class: None,
        category: None,
        crew: Vec::new(),
        guest: false,
    };
    let mut out = vec![blank(new_id(), &g.player_car, g.player_skin.clone(), true)];
    let pool = pool(g, cars);
    if pool.is_empty() {
        return out;
    }
    let skins: Vec<Vec<&String>> = pool
        .iter()
        .map(|(id, car)| {
            let own = id.eq_ignore_ascii_case(&g.player_car);
            car.skins
                .iter()
                .filter(|s| !(own && Some(*s) == g.player_skin.as_ref()))
                .collect()
        })
        .collect();
    // A car without a livery to give still counts for one place.
    let places = |k: usize| skins[k].len().max(1);
    let mut used: Vec<usize> = vec![0; pool.len()];
    let mut at = 0;
    for _ in 0..g.opponents {
        let mut round = (0..pool.len()).map(|o| (at + o) % pool.len());
        // Every livery is out: a new round, from the pool's first car.
        let k = round.find(|&k| used[k] < places(k)).unwrap_or_else(|| {
            used.fill(0);
            0
        });
        let skin = skins[k].get(used[k]).map(|s| s.to_string());
        used[k] += 1;
        at = (k + 1) % pool.len();
        out.push(blank(new_id(), &pool[k].0, skin, false));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car(brand: &str, class: &str, skins: &[&str]) -> CarLabel {
        CarLabel {
            name: brand.into(),
            brand: Some(brand.into()),
            car_class: Some(class.into()),
            class_id: Some("gt3".into()),
            skins: skins.iter().map(|s| s.to_string()).collect(),
        }
    }

    fn cars() -> Vec<(String, CarLabel)> {
        vec![
            ("f1".into(), car("Ferrari", "gt3", &["red", "yellow"])),
            ("f2".into(), car("Ferrari", "gt3", &["blue"])),
            ("p1".into(), car("Porsche", "gt3", &["white"])),
        ]
    }

    /// CHAMP§7.1: the brand-and-class pool, round the cars, each car's
    /// liveries in turn, the player's livery left to the player.
    #[test]
    fn opponents_go_round_the_pool_and_its_liveries() {
        let g = Generator {
            mode: PoolMode::SameBrandClass,
            opponents: 3,
            player_car: "f1".into(),
            player_skin: Some("red".into()),
        };
        let mut n = 0;
        let entries = generate(&g, &cars(), &mut || {
            n += 1;
            format!("e{n}")
        });
        let got: Vec<(&str, Option<&str>)> = entries.iter().map(|e| (e.car_id.as_str(), e.skin.as_deref())).collect();
        assert_eq!(
            got,
            [
                ("f1", Some("red")),
                ("f1", Some("yellow")),
                ("f2", Some("blue")),
                ("f1", Some("yellow")),
            ],
            "no Porsche; the player's red never given to an opponent"
        );
        assert!(entries[0].is_player);
    }

    /// CHAMP§7.1: a pool of few cars and many liveries fills the field without
    /// showing one livery twice, whichever car runs out first.
    #[test]
    fn no_livery_comes_back_before_every_one_has_been_out() {
        let lib = vec![
            ("a".into(), car("A", "f1", &["a1"])),
            ("b".into(), car("B", "f1", &["b1", "b2", "b3"])),
            ("c".into(), car("C", "f1", &["c1", "c2"])),
        ];
        let g = Generator {
            mode: PoolMode::Manual {
                car_ids: vec!["a".into(), "b".into(), "c".into()],
            },
            opponents: 7,
            player_car: "me".into(),
            player_skin: None,
        };
        let entries = generate(&g, &lib, &mut || "x".into());
        let got: Vec<&str> = entries[1..].iter().filter_map(|e| e.skin.as_deref()).collect();
        assert_eq!(
            got,
            ["a1", "b1", "c1", "b2", "c2", "b3", "a1"],
            "six liveries for six cars, then a second round"
        );
    }

    /// CHAMP§7.1: the first cars of a chosen pool are the first drawn — the
    /// wizard lists those closest to the season's year first.
    #[test]
    fn a_chosen_pool_is_drawn_in_its_own_order() {
        let g = Generator {
            mode: PoolMode::Manual {
                car_ids: vec!["p1".into(), "F1".into(), "p1".into(), "gone".into()],
            },
            opponents: 1,
            player_car: "f2".into(),
            player_skin: None,
        };
        assert_eq!(
            pool_ids(&g, &cars()),
            ["p1", "f1"],
            "as listed, each once, a missing car left out"
        );
        assert_eq!(generate(&g, &cars(), &mut || "x".into())[1].car_id, "p1");
    }

    /// CHAMP§14.1bis, the Grand Prix 2021 case: no suggested car installed,
    /// the player's car has no class, so its class's pool is empty — what the
    /// wizard must say before creating a field of one.
    #[test]
    fn a_player_car_without_a_class_draws_no_one_from_its_class() {
        let mut lib = cars();
        lib.push((
            "f1_2021".into(),
            CarLabel {
                class_id: None,
                ..car("Mercedes", "race", &["44"])
            },
        ));
        let g = Generator {
            mode: PoolMode::SameCategory,
            opponents: 9,
            player_car: "f1_2021".into(),
            player_skin: None,
        };
        assert!(pool_ids(&g, &lib).is_empty(), "nothing shares a missing category");
        let manual = Generator {
            mode: PoolMode::Manual {
                car_ids: vec!["p1".into()],
            },
            ..g
        };
        assert_eq!(pool_ids(&manual, &lib), ["p1"], "a chosen pool is the cars chosen");
    }

    /// An empty pool gives the player alone, never a grid drawn from the whole library.
    #[test]
    fn an_empty_pool_gives_the_player_alone() {
        let g = Generator {
            mode: PoolMode::Manual { car_ids: vec![] },
            opponents: 10,
            player_car: "f1".into(),
            player_skin: None,
        };
        assert_eq!(generate(&g, &cars(), &mut || "x".into()).len(), 1);
    }
}
