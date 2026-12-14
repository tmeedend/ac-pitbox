//! What goes with each discipline (CHAMP§14.1bis): the track categories and
//! level and the catalogue's car classes the creation wizard proposes, shipped
//! data (`data/fits.json`), never written in a screen. The matching itself is
//! the wizard's (`wizard.ts`), on the library's cards.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

const DATA: &str = include_str!("../data/fits.json");

/// What one discipline accepts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fit {
    /// Track categories (`#circuit`), as the library tags tracks.
    pub tracks: Vec<String>,
    /// Ids of the catalogue's car classes (`gt3`, SPEC-classes.md §7).
    pub classes: Vec<String>,
    /// The lowest track level proposed (`international`, `national`, `club`):
    /// a track of a lower level is left out, one with no level (a circuit the
    /// library cannot grade) stays. `None` accepts every level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_track_level: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fits {
    /// A track carrying one of these is never proposed.
    pub excluded_track_categories: Vec<String>,
    /// These name a layout of a real circuit: the track stays when it also
    /// carries an accepted category, the layout goes by its name.
    pub layout_only_categories: Vec<String>,
    /// A layout or a track whose name holds one of these is never proposed.
    pub excluded_words: Vec<String>,
    pub disciplines: BTreeMap<String, Fit>,
}

/// The shipped table.
pub fn fits() -> Fits {
    serde_json::from_str(DATA).expect("data/fits.json is checked by its tests")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discipline;

    #[test]
    fn every_discipline_says_what_goes_with_it() {
        let f = fits();
        for d in discipline::ALL {
            let fit = f.disciplines.get(d).unwrap_or_else(|| panic!("{d} has no fit"));
            assert!(!fit.tracks.is_empty(), "{d} accepts no track");
            assert!(!fit.classes.is_empty(), "{d} accepts no car");
        }
    }

    #[test]
    fn no_discipline_accepts_a_category_ruled_out_everywhere() {
        let f = fits();
        for (d, fit) in &f.disciplines {
            for c in &fit.tracks {
                assert!(
                    !f.excluded_track_categories.contains(c) && !f.layout_only_categories.contains(c),
                    "{d} accepts {c}, which is ruled out"
                );
            }
        }
    }

    #[test]
    fn the_categories_ruled_out_are_the_ones_the_instruction_names() {
        let f = fits();
        for c in [
            "#drift",
            "#touge",
            "#freeroam",
            "#a2b",
            "#rally",
            "#hillclimb",
            "#drag",
            "#test",
        ] {
            assert!(
                f.excluded_track_categories
                    .iter()
                    .chain(&f.layout_only_categories)
                    .any(|x| x == c),
                "{c} must be ruled out"
            );
        }
    }
}
