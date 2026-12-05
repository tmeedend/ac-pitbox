//! The disciplines and their seasons (DISC§1): one built-in ruleset per real
//! season, read from the embedded data (`data/*.json`, sources at its head).
//! Grand Prix only for now (DISC§9).

use std::sync::OnceLock;

use serde::Deserialize;

use crate::ruleset::{Half, Judged, Recommended, Retained, Ruleset, TeamScoring, BUILTIN_PREFIX};

pub const GRAND_PRIX: &str = "grand_prix";

const GRAND_PRIX_DATA: &str = include_str!("../data/grand-prix.json");

#[derive(Deserialize)]
struct Data {
    /// Source addresses by topic; every season of the file cites them all.
    sources: std::collections::BTreeMap<String, Vec<String>>,
    seasons: Vec<Season>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Dropped {
    All,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Kept {
    All(Dropped),
    Best { best: u32 },
    Halves { halves: [Half; 2] },
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Teams {
    None,
    BestCar,
    AllCars,
}

#[derive(Deserialize)]
struct FastestLap {
    points: u32,
    #[serde(default)]
    within: Option<u32>,
}

#[derive(Deserialize)]
struct Season {
    year: u16,
    era: String,
    races: Option<u32>,
    points: Vec<u32>,
    sprint_points: Vec<u32>,
    fastest_lap: Option<FastestLap>,
    dropped: Kept,
    teams: Teams,
    last_round_factor: u32,
    recommended: Recommended,
    judged: Judged,
    unjudged: Vec<String>,
    #[serde(default)]
    has_note: bool,
}

fn retained(kept: &Kept, races: Option<u32>) -> Retained {
    match (kept, races) {
        (Kept::All(Dropped::All), _) => Retained::All,
        (Kept::Best { best }, Some(of)) => Retained::Best { n: *best, of },
        // A season whose length is not known yet keeps everything: nothing to
        // take a share of.
        (Kept::Best { .. }, None) => Retained::All,
        (
            Kept::Halves {
                halves: [first, second],
            },
            _,
        ) => Retained::Halves {
            first: *first,
            second: *second,
        },
    }
}

fn ruleset(s: Season, sources: &[String]) -> Ruleset {
    let (fastest_lap_points, fastest_lap_within) = s.fastest_lap.map_or((0, None), |f| (f.points, f.within));
    Ruleset {
        id: format!("{BUILTIN_PREFIX}gp-{}", s.year),
        // Neutral, never a trademark (DISC§2); the screen composes its own
        // label from the discipline and the season.
        name: format!("Grand Prix {}", s.year),
        points: s.points,
        sprint_points: s.sprint_points,
        fastest_lap_points,
        fastest_lap_within,
        retained: retained(&s.dropped, s.races),
        last_round_factor: s.last_round_factor,
        team: TeamScoring {
            best_per_session: matches!(s.teams, Teams::BestCar).then_some(1),
            no_standings: matches!(s.teams, Teams::None),
        },
        builtin: true,
        discipline: Some(GRAND_PRIX.into()),
        season: Some(s.year),
        era: Some(s.era),
        has_note: s.has_note,
        recommended: Some(s.recommended),
        judged: s.judged,
        unjudged: s.unjudged,
        sources: sources.to_vec(),
        ..Ruleset::default()
    }
}

/// Every built-in ruleset, read once.
pub fn rulesets() -> &'static [Ruleset] {
    static ALL: OnceLock<Vec<Ruleset>> = OnceLock::new();
    ALL.get_or_init(|| {
        let data: Data = serde_json::from_str(GRAND_PRIX_DATA).expect("the Grand Prix data is valid");
        let mut sources: Vec<String> = data.sources.into_values().flatten().collect();
        // A source cited under two topics is listed once.
        let mut seen = std::collections::HashSet::new();
        sources.retain(|s| seen.insert(s.clone()));
        data.seasons.into_iter().map(|s| ruleset(s, &sources)).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ruleset::builtin_by_id;

    /// DISC§9: every season from 1950 to 2027, one ruleset each, in order.
    #[test]
    fn every_grand_prix_season_is_shipped() {
        let years: Vec<u16> = rulesets().iter().filter_map(|r| r.season).collect();
        assert_eq!(years.first(), Some(&1950));
        assert_eq!(years.last(), Some(&2027));
        assert_eq!(years.len(), 78, "one per season, none missing");
        assert!(years.windows(2).all(|w| w[1] == w[0] + 1), "consecutive seasons");
    }

    /// The facts that set the eras apart (DISC§9.1), read back from the data.
    #[test]
    fn the_seasons_carry_their_rules() {
        let s = |y: u16| builtin_by_id(&format!("builtin-gp-{y}")).unwrap();
        assert_eq!(s(1955).fastest_lap_points, 1, "fastest lap scores in the fifties");
        assert!(s(1955).team.no_standings, "no constructors' title before 1958");
        assert_eq!(s(1970).team.best_per_session, Some(1), "best car only until 1978");
        assert_eq!(s(1979).team.best_per_session, None, "every car from 1979");
        assert_eq!(s(2014).last_round_factor, 2, "double points at the last race");
        assert_eq!(s(2021).sprint_points, [3, 2, 1]);
        assert_eq!(s(2020).fastest_lap_within, Some(10), "fastest lap within the ten");
        assert_eq!(s(2025).fastest_lap_points, 0, "no fastest lap point from 2025");
        assert!(s(1984).judged.refuelling_banned && !s(1994).judged.refuelling_banned);
        assert!(s(2011).judged.drs_one_second && !s(2026).judged.drs_one_second);
        assert!(s(2010).unjudged.iter().any(|u| u == "safety_car"));
        assert_eq!(
            s(1990).recommended.as_ref().unwrap().grid,
            "best_of_two_qualifying",
            "two qualifying sessions until 1995"
        );
        assert_eq!(s(2027).retained, Retained::All, "a season of unknown length keeps all");
    }
}
