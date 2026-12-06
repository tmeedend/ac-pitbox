//! The car class of each entry of a multiclass season, deduced from its car
//! in the library when the entry does not set one (CHAMP§7.3).

use std::collections::BTreeMap;

use pitbox_championship::classes::deduce_car_class;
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
        .filter_map(|e| {
            let row = overlay::get_mod(conn, &e.car_id)
                .inspect_err(|err| log::warn!("championship: car {} unreadable ({err})", e.car_id))
                .ok()
                .flatten()?;
            let tags: Vec<String> = [row.tags_from_mod, row.tags_from_rule, row.tags_manual].concat();
            deduce_car_class(&ruleset.car_classes, row.category.as_deref(), &tags)
                .map(|c| (e.id.clone(), c.to_string()))
        })
        .collect()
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
