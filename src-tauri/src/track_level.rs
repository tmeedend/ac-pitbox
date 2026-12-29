//! What a track's layouts say about it (SPEC-classes.md section 10): whether
//! `circuit` is deserved when the track also carries a type that excludes it,
//! and the level of a track - International, National or Club.
//!
//! Pure: the layouts are read by `uijson::read_layouts`, the result is laid in
//! `rules::apply_track` (the type) and `harmonize::compute` (the level).
//! Thresholds were measured on the reference library (149 tracks, 392
//! layouts), see section 10.2.

use std::collections::BTreeSet;

use serde::Serialize;

/// What one layout's `ui_track.json` says, once read.
#[derive(Debug, Clone, Default, Serialize)]
pub struct LayoutFacts {
    /// Its folder, empty for a track without layouts.
    pub id: String,
    pub name: String,
    pub length_m: Option<f64>,
    pub pit_boxes: Option<u32>,
}

/// The types that say a track is not a closed circuit. An author who tags a
/// mountain road `circuit` as well says "a place to drive", not "a circuit":
/// 28 of the 149 tracks of the reference library do (section 10.1).
pub const EXCLUSION_TYPES: [&str; 5] = ["touge", "freeroam", "hillclimb", "rally", "a2b"];

/// Types that give no level: a stage, a road, a drag strip has no grade.
const NO_LEVEL: [&str; 6] = ["touge", "freeroam", "hillclimb", "rally", "a2b", "drag"];

fn bare(tag: &str) -> String {
    tag.trim().trim_start_matches('#').to_lowercase()
}

fn has_any(tags: &BTreeSet<String>, wanted: &[&str]) -> bool {
    tags.iter().any(|t| wanted.contains(&bare(t).as_str()))
}

/// Words a layout name uses to say it is a closed circuit...
const CIRCUIT_WORDS: [&str; 5] = ["circuit", "raceway", "speedway", "autodrome", "grand prix"];
/// ...and words that say it is not, whatever else the name holds
/// ("Ebisu Circuit (Touge course)").
const NOT_CIRCUIT_WORDS: [&str; 11] = [
    "touge",
    "freeroam",
    "free roam",
    "hillclimb",
    "hill climb",
    "rally",
    "stage",
    "traffic",
    "pursuit",
    "tourist",
    "downhill",
];

/// A layout proves `circuit` by its name. **Not by its pit slots**: they were
/// measured, and the non-circuits of the reference library have 16 to 107
/// (a freeroam map 75, a highway 107), the real circuits 18 to 60 - a
/// threshold separates nothing.
pub fn circuit_proved(layouts: &[LayoutFacts]) -> bool {
    layouts.iter().any(|l| {
        let name = l.name.to_lowercase();
        CIRCUIT_WORDS.iter().any(|w| name.contains(w)) && !NOT_CIRCUIT_WORDS.iter().any(|w| name.contains(w))
    })
}

/// Whether `circuit` stays among the tags of a track: nothing excludes it, or a
/// layout proves it.
pub fn keeps_circuit(tags: &BTreeSet<String>, layouts: &[LayoutFacts]) -> bool {
    !has_any(tags, &EXCLUSION_TYPES) || circuit_proved(layouts)
}

/// A track's level, from its largest layout (section 10.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    International,
    National,
    Club,
}

impl Level {
    pub fn id(self) -> &'static str {
        match self {
            Level::International => "international",
            Level::National => "national",
            Level::Club => "club",
        }
    }
}

/// International from 4 km with room for 16 cars, Club under 2.5 km or under 12
/// places, National between. Read in metres and places of the **largest
/// layout** (the longest); its places are the most any layout declares, since
/// the pit lane belongs to the track and a short layout of the same mod often
/// declares fewer (Heartland: 8 on its autocross, 30 on its grand prix).
const INTERNATIONAL_M: f64 = 4000.0;
const CLUB_M: f64 = 2500.0;
const INTERNATIONAL_PITS: u32 = 16;
const CLUB_PITS: u32 = 12;

/// Whether a track with these categories has a level at all: it carries a type,
/// and none of the types that give no grade (a stage, a road, a drag strip).
/// Read on the categories **as shown**, the user's decision laid on: a track
/// the user filed under `freeroam` has no level, whatever the rules computed.
pub fn is_graded(categories: &[String]) -> bool {
    let cats: BTreeSet<String> = categories.iter().cloned().collect();
    !cats.is_empty() && !has_any(&cats, &NO_LEVEL)
}

/// The level the layouts alone give, which is what the base stores: whether the
/// track is graded depends on its categories as shown ([`is_graded`], applied
/// when a row is read), so a decision of the user's needs no recomputation.
pub fn layout_level(layouts: &[LayoutFacts]) -> Option<Level> {
    let length = layouts
        .iter()
        .filter_map(|l| l.length_m)
        .fold(None, |a: Option<f64>, m| Some(a.map_or(m, |a| a.max(m))))?;
    let pits = layouts.iter().filter_map(|l| l.pit_boxes).max().unwrap_or(0);
    Some(if length < CLUB_M || pits < CLUB_PITS {
        Level::Club
    } else if length >= INTERNATIONAL_M && pits >= INTERNATIONAL_PITS {
        Level::International
    } else {
        Level::National
    })
}

/// The length of a layout in metres, from the string `ui_track.json` holds.
/// Authors write `4300m`, `6.213km`, `4.300` (thousands), `3.671 m`, `1km`,
/// `5,5km`, `1.350 Miles`, `6460m / 4,014mi`, or a bare `5200`; a bare number
/// under 100 is kilometres.
pub fn length_metres(raw: &str) -> Option<f64> {
    let s = raw.trim().to_lowercase();
    let end = s
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ','))
        .unwrap_or(s.len());
    let (num, unit) = (&s[..end], s[end..].trim_start());
    if num.is_empty() {
        return None;
    }
    let decimal = || num.replace(',', ".").parse::<f64>().ok();
    let thousands = {
        let parts: Vec<&str> = num.split(['.', ',']).collect();
        parts.len() > 1 && !parts[0].is_empty() && parts[0].len() <= 3 && parts[1..].iter().all(|p| p.len() == 3)
    };
    if unit.starts_with("km") {
        decimal().map(|n| n * 1000.0)
    } else if unit.starts_with("mi") {
        decimal().map(|n| n * 1609.344)
    } else if thousands {
        num.replace(['.', ','], "").parse().ok()
    } else {
        let n = decimal()?;
        Some(if unit.is_empty() && n < 100.0 { n * 1000.0 } else { n })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(name: &str, length_m: f64, pit_boxes: u32) -> LayoutFacts {
        LayoutFacts {
            id: String::new(),
            name: name.into(),
            length_m: Some(length_m),
            pit_boxes: Some(pit_boxes),
        }
    }
    fn tags(list: &[&str]) -> BTreeSet<String> {
        list.iter().map(|t| t.to_string()).collect()
    }
    fn cats(list: &[&str]) -> Vec<String> {
        list.iter().map(|t| t.to_string()).collect()
    }

    // SPEC-classes.md 10.2: the lengths as the mods of the reference library
    // write them.
    #[test]
    fn a_length_is_read_as_the_author_wrote_it() {
        for (raw, metres) in [
            ("4300m", 4300.0),
            (" 4300m", 4300.0),
            ("6.213km", 6213.0),
            ("6.299m", 6299.0),
            ("4.300", 4300.0),
            ("3.671 m", 3671.0),
            ("1km", 1000.0),
            ("5,5km", 5500.0),
            ("39.4 km", 39400.0),
            ("2.170 m", 2170.0),
            ("3.602", 3602.0),
            ("5200", 5200.0),
            ("8500 M", 8500.0),
            ("6460m / 4,014mi", 6460.0),
        ] {
            assert_eq!(length_metres(raw), Some(metres), "{raw}");
        }
        assert_eq!(
            length_metres("1.350 Miles").map(|m| m.round()),
            Some(2173.0),
            "miles are not thousands"
        );
        assert_eq!(
            length_metres("4.5"),
            Some(4500.0),
            "a bare number under 100 is kilometres"
        );
        assert_eq!(length_metres("long"), None, "no number, no length");
    }

    // SPEC-classes.md 10.1: Aspertsham, Mulholland, the stages - a mountain road
    // tagged `circuit` by its author is not a circuit.
    #[test]
    fn an_excluded_track_loses_circuit_unless_a_layout_proves_it() {
        let road = [layout("Mulholland Drive", 1900.0, 21)];
        assert!(
            !keeps_circuit(&tags(&["hillclimb", "circuit"]), &road),
            "a road tagged circuit"
        );
        assert!(
            keeps_circuit(&tags(&["circuit", "drift"]), &road),
            "nothing excludes it"
        );
        let both = [layout("Mixed Stage", 7000.0, 16), layout("Mini Circuit", 3668.0, 16)];
        assert!(
            keeps_circuit(&tags(&["#rally", "#circuit"]), &both),
            "a layout that is a circuit by name"
        );
    }

    // Ebisu Circuit (Touge course) says circuit and touge in one name.
    #[test]
    fn a_name_that_says_touge_does_not_prove_a_circuit() {
        assert!(!circuit_proved(&[layout("Ebisu Circuit (Touge course)", 1200.0, 20)]));
        assert!(
            !circuit_proved(&[layout("LAC - Freeroam", 42408.0, 75)]),
            "75 places prove nothing"
        );
        assert!(circuit_proved(&[layout("Dubai Autodrome Club", 2460.0, 60)]));
    }

    // SPEC-classes.md 10.2, the measured thresholds.
    #[test]
    fn the_level_comes_from_the_largest_layout() {
        let level = |l: &[LayoutFacts]| layout_level(l).map(Level::id);
        assert_eq!(level(&[layout("Spa", 7004.0, 24)]), Some("international"));
        assert_eq!(level(&[layout("Zandvoort", 4307.0, 18)]), Some("international"));
        assert_eq!(
            level(&[layout("Brands Hatch Indy", 1929.0, 24), layout("GP", 3908.0, 24)]),
            Some("national")
        );
        assert_eq!(level(&[layout("Magione", 2507.0, 18)]), Some("national"));
        assert_eq!(
            level(&[layout("Mallory Park", 2172.0, 36)]),
            Some("club"),
            "under 2.5 km"
        );
        assert_eq!(level(&[layout("Small", 5000.0, 8)]), Some("club"), "under 12 places");
        assert_eq!(
            level(&[layout("Long", 5000.0, 14)]),
            Some("national"),
            "room for fewer than 16"
        );
        assert_eq!(level(&[]), None, "no layout, no level");
    }

    // The pit lane is the track's: a short layout of the same mod declaring
    // fewer places does not lower the level of the grand prix.
    #[test]
    fn the_places_are_the_most_any_layout_declares() {
        let heartland = [layout("Grand Prix", 3855.0, 30), layout("Autocross A", 4023.0, 8)];
        assert_eq!(layout_level(&heartland).map(Level::id), Some("international"));
    }

    #[test]
    fn a_stage_a_drag_strip_or_a_track_without_type_is_not_graded() {
        assert!(!is_graded(&cats(&["#rally"])), "a stage");
        assert!(!is_graded(&cats(&["#drag"])), "a drag strip");
        assert!(
            !is_graded(&cats(&["#circuit", "#freeroam"])),
            "a type that excludes it, even beside circuit"
        );
        assert!(!is_graded(&cats(&[])), "no type");
        assert!(is_graded(&cats(&["#circuit"])), "a circuit");
    }
}
