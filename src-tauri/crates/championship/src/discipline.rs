//! The disciplines and their built-in rulesets (DISC§1), read from the
//! embedded data (`data/*.json`, sources at its head): Grand Prix, one per
//! real season (DISC§9); One-make Cup, one per cup format (DISC§10); GT, one
//! per championship format (DISC§11).

use std::sync::OnceLock;

use serde::Deserialize;

use crate::ruleset::{Half, Judged, Recommended, Retained, Ruleset, TeamScoring, BUILTIN_PREFIX};

pub const GRAND_PRIX: &str = "grand_prix";
pub const ONE_MAKE_CUP: &str = "one_make_cup";
pub const GT: &str = "gt";

const GRAND_PRIX_DATA: &str = include_str!("../data/grand-prix.json");
const ONE_MAKE_CUP_DATA: &str = include_str!("../data/one-make-cup.json");
const GT_DATA: &str = include_str!("../data/gt.json");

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
    points: Vec<f64>,
    sprint_points: Vec<f64>,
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

/// One cup format of the One-make Cup data (DISC§10): its sources are the
/// topic of its own id.
#[derive(Deserialize)]
struct CupFormat {
    id: String,
    points: Vec<f64>,
    #[serde(default)]
    points_by_race: Vec<Vec<f64>>,
    #[serde(default)]
    qualifying_points: u32,
    #[serde(default)]
    round_fastest_lap_points: u32,
    #[serde(default)]
    fastest_lap_points: u32,
    #[serde(default)]
    most_laps_led_points: u32,
    recommended: Recommended,
    judged: Judged,
    unjudged: Vec<String>,
    car_families: Vec<String>,
}

#[derive(Deserialize)]
struct CupData {
    sources: std::collections::BTreeMap<String, Vec<String>>,
    formats: Vec<CupFormat>,
}

fn cup_ruleset(f: CupFormat, sources: &std::collections::BTreeMap<String, Vec<String>>) -> Ruleset {
    Ruleset {
        id: format!("{BUILTIN_PREFIX}cup-{}", f.id),
        // The screen names it from its variant, in the player's language;
        // this English one is what the connector and a copy start from.
        name: format!("One-make Cup — {}", f.id.replace('_', " ")),
        sources: sources.get(&f.id).cloned().unwrap_or_default(),
        points: f.points,
        points_by_race: f.points_by_race,
        qualifying_points: f.qualifying_points,
        round_fastest_lap_points: f.round_fastest_lap_points,
        fastest_lap_points: f.fastest_lap_points,
        most_laps_led_points: f.most_laps_led_points,
        builtin: true,
        discipline: Some(ONE_MAKE_CUP.into()),
        variant: Some(f.id),
        car_families: f.car_families,
        recommended: Some(f.recommended),
        judged: f.judged,
        unjudged: f.unjudged,
        ..Ruleset::default()
    }
}

/// One GT format (DISC§11), written in the ruleset's own vocabulary.
#[derive(Deserialize)]
struct GtFormat {
    id: String,
    points: Vec<f64>,
    #[serde(default)]
    qualifying_points: u32,
    crew: crate::ruleset::CrewSize,
    #[serde(default)]
    qualifying_by_driver: bool,
    #[serde(default)]
    events: Vec<crate::ruleset::EventScale>,
    recommended: Recommended,
    judged: Judged,
    unjudged: Vec<String>,
}

#[derive(Deserialize)]
struct GtData {
    sources: std::collections::BTreeMap<String, Vec<String>>,
    categories: Vec<crate::classes::DriverCategory>,
    car_classes: Vec<crate::classes::CarClass>,
    overall_classification: bool,
    formats: Vec<GtFormat>,
}

fn gt_ruleset(f: GtFormat, data: &GtData) -> Ruleset {
    Ruleset {
        id: format!("{BUILTIN_PREFIX}gt-{}", f.id),
        // Named on screen from its variant, as a cup format.
        name: format!("GT — {}", f.id),
        sources: data.sources.values().flatten().cloned().collect(),
        points: f.points,
        qualifying_points: f.qualifying_points,
        crew: Some(f.crew),
        qualifying_by_driver: f.qualifying_by_driver,
        events: f.events,
        categories: data.categories.clone(),
        car_classes: data.car_classes.clone(),
        overall_classification: data.overall_classification,
        car_families: vec!["gt".into()],
        builtin: true,
        discipline: Some(GT.into()),
        variant: Some(f.id),
        recommended: Some(f.recommended),
        judged: f.judged,
        unjudged: f.unjudged,
        ..Ruleset::default()
    }
}

/// Every built-in ruleset, read once: the Grand Prix seasons, then the cup
/// formats, then the GT ones.
pub fn rulesets() -> &'static [Ruleset] {
    static ALL: OnceLock<Vec<Ruleset>> = OnceLock::new();
    ALL.get_or_init(|| {
        let data: Data = serde_json::from_str(GRAND_PRIX_DATA).expect("the Grand Prix data is valid");
        let mut sources: Vec<String> = data.sources.into_values().flatten().collect();
        // A source cited under two topics is listed once.
        let mut seen = std::collections::HashSet::new();
        sources.retain(|s| seen.insert(s.clone()));
        let cups: CupData = serde_json::from_str(ONE_MAKE_CUP_DATA).expect("the One-make Cup data is valid");
        let mut gt: GtData = serde_json::from_str(GT_DATA).expect("the GT data is valid");
        let gt_formats = std::mem::take(&mut gt.formats);
        data.seasons
            .into_iter()
            .map(|s| ruleset(s, &sources))
            .chain(cups.formats.into_iter().map(|f| cup_ruleset(f, &cups.sources)))
            .chain(gt_formats.into_iter().map(|f| gt_ruleset(f, &gt)))
            .collect()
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

    /// DISC§10: the five cup formats, each with its own sources and the
    /// rules that set it apart.
    #[test]
    fn the_cup_formats_are_shipped_with_their_rules() {
        let cups: Vec<&Ruleset> = rulesets()
            .iter()
            .filter(|r| r.discipline.as_deref() == Some(ONE_MAKE_CUP))
            .collect();
        assert_eq!(cups.len(), 5, "one per format");
        assert!(
            cups.iter().all(|r| !r.sources.is_empty() && r.season.is_none()),
            "sourced, no season"
        );
        let c = |v: &str| builtin_by_id(&format!("builtin-cup-{v}")).unwrap();
        assert_eq!(
            c("drawn_reverse_grid").points_by_race[0][0],
            12.0,
            "race 1 of a double header"
        );
        assert_eq!(c("drawn_reverse_grid").round_fastest_lap_points, 1);
        assert_eq!(c("points_for_all").most_laps_led_points, 10);
        assert!(c("mandatory_stop").judged.mandatory_stop);
        assert_eq!(
            c("mandatory_stop").car_families,
            ["cup", "gt"],
            "the shipped Huracán ST is a GT"
        );
        assert!(
            cups.iter().all(|r| r
                .recommended
                .as_ref()
                .is_some_and(|a| { crate::recommended::ADVISED_FORMATS.contains(&a.format.as_str()) })),
            "every advised weekend is one the season knows"
        );
    }

    /// DISC§11: the two GT formats, their classes and categories, and the
    /// rules each event of the endurance season sets apart — judged at the
    /// share of the race the player runs.
    #[test]
    fn the_gt_formats_are_shipped_with_their_events() {
        let g = |v: &str| builtin_by_id(&format!("builtin-gt-{v}")).unwrap();
        let sprint = g("sprint");
        assert_eq!(sprint.points[0], 16.5, "half points kept");
        assert_eq!(sprint.crew.map(|c| (c.min, c.max)), Some((2, 2)));
        assert_eq!(sprint.categories.len(), 4, "Pro to Bronze");
        assert_eq!(sprint.car_classes[0].id, "gt3");
        assert_eq!(sprint.judged.params.stop_min_category.as_deref(), Some("bronze"));
        let endurance = g("endurance");
        assert!(endurance.qualifying_by_driver, "one qualifying per driver");
        assert_eq!(
            endurance.recommended.as_ref().unwrap().grid(),
            crate::grid::GridRule::AverageOfQualifying
        );
        let h24 = endurance.judged_for(Some("24h"));
        assert_eq!(h24.params.stop_from_minute, Some(660), "the 24 h window");
        assert_eq!(h24.params.max_stint_minutes, Some(60), "its own stint");
        assert!(
            !endurance.judged_for(Some("6h")).mandatory_stop,
            "the 6 h has no stop of its own"
        );
        assert_eq!(
            endurance.judged_for(None).params.stop_count,
            Some(2),
            "outside its events, as a 3 h"
        );
        assert_eq!(endurance.reference_minutes(Some("24h")), Some(1440));
        assert_eq!(endurance.reference_minutes(None), Some(180), "the advised race");
        let mut s = crate::stewarding::sanctions(&h24, None);
        s.fit(60.0 / 1440.0);
        let stop = s.mandatory_stop.unwrap();
        assert_eq!(
            (stop.from_ms, stop.to_ms),
            (1_650_000, 3_300_000),
            "minutes 27.5 to 55 of an hour"
        );
        assert_eq!(stop.min_ms, 300_000, "a time in the pit lane does not shrink");
        assert_eq!(
            s.driving.unwrap().max_stint_ms,
            Some(150_000),
            "60 min of 24 h is 2.5 min of 1 h"
        );
        assert!(
            rulesets()
                .iter()
                .filter(|r| r.discipline.as_deref() == Some(GT))
                .all(|r| crate::recommended::ADVISED_FORMATS.contains(&r.recommended.as_ref().unwrap().format.as_str())),
            "every advised weekend is one the season knows"
        );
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
        assert_eq!(s(2021).sprint_points, [3.0, 2.0, 1.0]);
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
