//! The speed NASCAR publishes for the pace car at each of its circuits
//! (DISC§6.4), shipped data (`data/caution_speeds.json`, with its sources):
//! today's, for every season. A circuit it does not name gets the app's
//! fallback, by its length (`pacing.lua`).

use std::sync::LazyLock;

use serde::Deserialize;

#[derive(Deserialize)]
struct Data {
    tracks: Vec<Track>,
}

/// `names`: what an installed track's id or name holds, letters and digits
/// alone, lower case.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Track {
    names: Vec<String>,
    mph: u32,
    #[serde(default)]
    road_course: bool,
}

static DATA: LazyLock<Data> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/caution_speeds.json")).expect("checked by the tests of this module")
});

/// A layout by one of these words is no oval: Daytona's 24 Hours, Atlanta's
/// namesake Road Atlanta.
const ROAD: [&str; 4] = ["road", "roval", "sportscar", "infield"];

fn plain(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect()
}

/// The published speed of the circuit whose id, layout and name are `texts`.
pub fn mph(texts: &[&str]) -> Option<u32> {
    let texts: Vec<String> = texts.iter().map(|t| plain(t)).collect();
    let road = texts.iter().any(|t| ROAD.iter().any(|w| t.contains(w)));
    DATA.tracks
        .iter()
        .filter(|t| t.road_course || !road)
        .find(|t| t.names.iter().any(|n| texts.iter().any(|x| x.contains(n.as_str()))))
        .map(|t| t.mph)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// DISC§6.4: every circuit of the shipped stock car calendars has its
    /// published speed, found by the name the source gives it.
    #[test]
    fn every_circuit_of_a_stock_car_calendar_has_its_speed() {
        let mut seen = 0;
        for r in crate::discipline::rulesets()
            .iter()
            .filter(|r| r.discipline.as_deref() == Some(crate::discipline::STOCK_CAR))
        {
            for c in r.real.iter().flat_map(|real| &real.calendar) {
                seen += 1;
                assert!(mph(&[&c.track]).is_some(), "{}: no speed", c.track);
            }
        }
        assert!(seen > 0, "no stock car calendar read");
    }

    #[test]
    fn an_oval_is_not_its_road_course_nor_a_namesake() {
        assert_eq!(mph(&["ks_daytona_2017", "oval", "Daytona"]), Some(70));
        assert_eq!(
            mph(&["daytona_2017", "sportscar", "Daytona"]),
            None,
            "the 24 Hours layout"
        );
        assert_eq!(mph(&["road_atlanta", "", "Road Atlanta"]), None, "not the Atlanta oval");
        assert_eq!(mph(&["charlotte", "roval", "Charlotte Roval"]), Some(45));
        assert_eq!(mph(&["cota", "", "Circuit of the Americas"]), Some(45));
        assert_eq!(mph(&["imola", "", "Imola"]), None);
    }

    #[test]
    fn the_names_are_written_as_they_are_compared() {
        for t in &DATA.tracks {
            assert!((20..=70).contains(&t.mph), "{:?}: {} mph", t.names, t.mph);
            assert!(t.names.iter().all(|n| *n == plain(n) && n.len() > 3), "{:?}", t.names);
        }
    }
}
