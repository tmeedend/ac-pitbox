//! The other names of a real circuit (CHAMP§14.1bis), shipped data
//! (`data/track_aliases.json`): how the creation wizard finds a round's
//! circuit installed under a name the source does not use (Losail for
//! Lusail), or under the name its mod's creator gave it (`mod_names`: VRC's
//! Alabama Racing Course). The matching itself is the wizard's (`wizard.ts`);
//! both kinds reach it as one table.

use std::collections::BTreeMap;

use serde::Deserialize;

const DATA: &str = include_str!("../data/track_aliases.json");

#[derive(Deserialize)]
struct Data {
    aliases: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    mod_names: BTreeMap<String, Vec<ModName>>,
}

/// The name a mod's creator gave to his reproduction of a real circuit, and
/// where he says so: no entry without its creator and its source.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ModName {
    name: String,
    creator: String,
    source: String,
}

fn merged(data: &str) -> BTreeMap<String, Vec<String>> {
    let data: Data = serde_json::from_str(data).expect("data/track_aliases.json is checked by its tests");
    let mut all = data.aliases;
    for (track, names) in data.mod_names {
        // The data is embedded: an entry without its creator or its source
        // stops at load, as a shipped real field naming a missing class does.
        for n in &names {
            assert!(
                !n.creator.trim().is_empty() && n.source.starts_with("https://"),
                "{track} / {}: a mod name needs its creator and its source",
                n.name
            );
        }
        all.entry(track).or_default().extend(names.into_iter().map(|n| n.name));
    }
    all
}

/// A real circuit's name, as a shipped calendar gives it → its other names,
/// real ones then the names mods give it.
pub fn track_aliases() -> BTreeMap<String, Vec<String>> {
    merged(DATA)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An alias keyed by a name no shipped calendar uses would never be read.
    #[test]
    fn every_alias_names_a_circuit_of_a_shipped_real_calendar() {
        let named: std::collections::BTreeSet<String> = crate::discipline::rulesets()
            .iter()
            .filter_map(|r| r.real.as_ref())
            .flat_map(|real| real.calendar.iter().map(|c| c.track.clone()))
            .collect();
        for (track, names) in track_aliases() {
            assert!(named.contains(&track), "{track}: in no shipped calendar");
            assert!(!names.is_empty(), "{track}: no other name");
        }
    }

    /// CHAMP§14.1bis: a mod name is the creator's own word on his mod; its
    /// creator and source are checked when the table is read (`merged`).
    #[test]
    fn every_mod_name_names_a_circuit_of_a_shipped_calendar() {
        let data: Data = serde_json::from_str(DATA).unwrap();
        let named: std::collections::BTreeSet<String> = crate::discipline::rulesets()
            .iter()
            .filter_map(|r| r.real.as_ref())
            .flat_map(|real| real.calendar.iter().map(|c| c.track.clone()))
            .collect();
        for (track, names) in &data.mod_names {
            assert!(named.contains(track), "{track}: in no shipped calendar");
            assert!(
                names.iter().all(|n| !n.name.trim().is_empty()),
                "{track}: unnamed entry"
            );
        }
    }

    #[test]
    fn a_mod_name_reaches_the_table_beside_the_real_aliases() {
        let json = r#"{
            "aliases": { "Barber Motorsports Park": ["Barber"], "Circuit of the Americas": ["COTA"] },
            "mod_names": { "Barber Motorsports Park": [
                { "name": "Alabama Racing Course", "creator": "A creator", "source": "https://example.test/alabama" }
            ] }
        }"#;
        let all = merged(json);
        assert_eq!(all["Barber Motorsports Park"], ["Barber", "Alabama Racing Course"]);
        assert_eq!(
            all["Circuit of the Americas"],
            ["COTA"],
            "a circuit with no mod name is as before"
        );
        assert!(
            std::panic::catch_unwind(|| merged(
                r#"{ "aliases": {}, "mod_names": { "T": [{ "name": "N", "creator": "C", "source": "" }] } }"#
            ))
            .is_err(),
            "an entry without a source is refused at load"
        );
        assert_eq!(
            merged(r#"{ "aliases": { "X": ["Y"] } }"#)["X"],
            ["Y"],
            "a file without `mod_names` reads as before"
        );
    }
}
