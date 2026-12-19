//! The car class of each entry of a multiclass season, deduced from its car
//! in the library when the entry does not set one (CHAMP§7.3).

use std::collections::BTreeMap;

use pitbox_championship::classes::{deduce_car_class, CarClass, CarFacts};
use pitbox_championship::model::Championship;
use pitbox_championship::ruleset::Ruleset;
use rusqlite::Connection;

use crate::overlay;

/// The class each entry without one of its own falls in, by its car's tags
/// and family. Read every time, so that it follows the library: a car tagged
/// later moves to its class without the season being saved again.
pub fn deduced(conn: &Connection, champ: &Championship, ruleset: &Ruleset) -> BTreeMap<String, String> {
    if ruleset.car_classes.is_empty() {
        return BTreeMap::new();
    }
    champ
        .entries
        .iter()
        .filter(|e| e.car_class.is_none())
        .filter_map(|e| Some((e.id.clone(), class_of(conn, &e.car_id, &ruleset.car_classes)?)))
        .collect()
}

/// The class of each of `car_ids` that has one, by car id: what the creation
/// wizard and the generator draw each class's cars from.
pub fn of_cars(conn: &Connection, car_ids: &[String], classes: &[CarClass]) -> BTreeMap<String, String> {
    car_ids
        .iter()
        .filter_map(|id| Some((id.clone(), class_of(conn, id, classes)?)))
        .collect()
}

fn class_of(conn: &Connection, car_id: &str, classes: &[CarClass]) -> Option<String> {
    let row = overlay::get_mod(conn, car_id)
        .inspect_err(|err| log::warn!("championship: car {car_id} unreadable ({err})"))
        .ok()
        .flatten()?;
    let tags: Vec<String> = [row.tags_from_mod, row.tags_from_rule, row.tags_manual].concat();
    let car = CarFacts {
        // A class deduced from power and weight is a guess: no class to match (and
        // its family is not on the row either).
        class_id: row.class_id.as_deref().filter(|_| !row.class_deduced),
        year: row.year,
        family: row.class_family.as_deref(),
        tags: &tags,
    };
    deduce_car_class(classes, &car).map(str::to_string)
}

/// The season with every entry in its class, for the standings.
pub fn classed(champ: &Championship, deduced: &BTreeMap<String, String>) -> Championship {
    let mut c = champ.clone();
    for e in &mut c.entries {
        if e.car_class.is_none() {
            e.car_class = deduced.get(&e.id).cloned();
        }
    }
    c
}

/// The season with every entry in its class, deduced from the library now:
/// what the standings, the grid, the launch and the simulation all read.
pub fn with_deduced(conn: &Connection, champ: &Championship, ruleset: &Ruleset) -> Championship {
    classed(champ, &deduced(conn, champ, ruleset))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A class deduced from power and weight is a guess (SPEC-classes.md
    /// section 6, step 4): the car is in no championship class by it, nor by
    /// the family of that class - until the player confirms it.
    #[test]
    fn a_deduced_class_files_the_car_in_no_championship_class() {
        let dir = crate::testutil::temp_dir("champ-deduced");
        let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(&conn, "car", "Car", None, Some("car"), "h", None, &now).unwrap();
        overlay::set_class(&conn, "car", Some("road_super"), Some("road_super")).unwrap();
        overlay::set_class_deduced(&conn, "car", true).unwrap();
        // A class of the player's own: no catalogue class, one family.
        let by_family = [CarClass {
            id: "supers".into(),
            name: None,
            classes: vec![],
            years: None,
            tags: vec![],
            families: vec!["supercar".into()],
            qualifying_category: None,
            crew_requires: None,
        }];
        let ids = ["car".to_string()];
        assert!(
            of_cars(&conn, &ids, &by_family).is_empty(),
            "a guess matches nothing, whatever the class asks"
        );
        // Confirmed (a decision), the same car is in the class by its family.
        crate::categories::apply(
            &conn,
            &crate::rules::default_rules(),
            &ids,
            &crate::categories::CategoryOp::Force("road_super".into()),
        )
        .unwrap();
        assert_eq!(
            of_cars(&conn, &ids, &by_family).get("car").map(String::as_str),
            Some("supers"),
            "a confirmed class files the car by its family"
        );
    }
}
