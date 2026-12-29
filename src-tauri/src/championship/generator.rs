//! The cars an entry list is drawn from (CHAMP§7.1): the generator a
//! championship keeps beside its list, so the grid can be drawn again after
//! the pool changed, and corrected by hand without losing the generator. The
//! draw itself is the front's, one for the creation wizard and the season
//! (`drawField`, `fieldDraw.ts`).
//!
//! The modes are Content Manager's: one car, the player's brand and class,
//! its category, or a set chosen by hand.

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

    /// CHAMP§7.1: the player's brand and class, and no other.
    #[test]
    fn a_brand_and_class_pool_leaves_the_other_brands_out() {
        let g = Generator {
            mode: PoolMode::SameBrandClass,
            opponents: 3,
            player_car: "f1".into(),
            player_skin: None,
        };
        assert_eq!(pool_ids(&g, &cars()), ["f1", "f2"], "no Porsche");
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
}
