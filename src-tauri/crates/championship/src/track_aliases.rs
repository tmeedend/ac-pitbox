//! The other names of a real circuit (CHAMP§14.1bis), shipped data
//! (`data/track_aliases.json`): how the creation wizard finds a round's
//! circuit installed under a name the source does not use (Losail for
//! Lusail). The matching itself is the wizard's (`wizard.ts`).

use std::collections::BTreeMap;

use serde::Deserialize;

const DATA: &str = include_str!("../data/track_aliases.json");

#[derive(Deserialize)]
struct Data {
    aliases: BTreeMap<String, Vec<String>>,
}

/// A real circuit's name, as a shipped calendar gives it → its other names.
pub fn track_aliases() -> BTreeMap<String, Vec<String>> {
    serde_json::from_str::<Data>(DATA)
        .expect("data/track_aliases.json is checked by its tests")
        .aliases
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
}
