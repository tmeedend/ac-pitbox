//! The disciplines and their built-in rulesets (DISC§1), read from the
//! embedded data (`data/*.json`, sources at its head): Grand Prix, one per
//! real season (DISC§9); One-make Cup, one per cup format (DISC§10); GT, one
//! per championship format (DISC§11); endurance prototypes, one per current
//! championship and one per Group C season (DISC§12); Touring, one per real
//! season and the American muscle cars (DISC§13); Formula feeder series, one per tier
//! and per historic period of regulations (DISC§14); American open-wheel
//! (DISC§15); stock car, the short oval and one per period (DISC§16); historic
//! sports prototypes, one per period of the makes' championship and the
//! Can-Am (DISC§17); karting, the international format and the one-make
//! one (DISC§18).

use std::sync::OnceLock;

use serde::Deserialize;

use crate::ruleset::{Half, Judged, Recommended, Retained, Ruleset, TeamScoring, BUILTIN_PREFIX};

pub const GRAND_PRIX: &str = "grand_prix";
pub const ONE_MAKE_CUP: &str = "one_make_cup";
pub const GT: &str = "gt";
pub const PROTOTYPES: &str = "prototypes";
/// The variant of a Group C season, beside the current formats' ids.
pub const GROUP_C: &str = "group_c";
pub const TOURING: &str = "touring";
/// The variant of a British Super Touring season (DISC§13).
pub const SUPER_TOURING: &str = "super_touring";
pub const FORMULA: &str = "formula";
/// What the variants of the German seasons start with: one per era (DISC§13).
pub const GERMAN: &str = "german_";
pub const AMERICAN_OPENWHEEL: &str = "american_openwheel";
pub const STOCK_CAR: &str = "stock_car";
pub const SPORT_PROTOTYPES: &str = "sport_prototypes";
pub const KARTING: &str = "karting";
/// Every discipline a ruleset can belong to (DISC§1), as the AI connector
/// offers them.
pub const ALL: [&str; 10] = [
    GRAND_PRIX,
    ONE_MAKE_CUP,
    GT,
    PROTOTYPES,
    TOURING,
    FORMULA,
    AMERICAN_OPENWHEEL,
    STOCK_CAR,
    SPORT_PROTOTYPES,
    KARTING,
];

const GRAND_PRIX_DATA: &str = include_str!("../data/grand-prix.json");
const ONE_MAKE_CUP_DATA: &str = include_str!("../data/one-make-cup.json");
const GT_DATA: &str = include_str!("../data/gt.json");
const PROTOTYPES_DATA: &str = include_str!("../data/prototypes.json");
const TOURING_DATA: &str = include_str!("../data/touring.json");
const FORMULA_DATA: &str = include_str!("../data/formula.json");
const AMERICAN_OPENWHEEL_DATA: &str = include_str!("../data/american-openwheel.json");
const STOCK_CAR_DATA: &str = include_str!("../data/stock-car.json");
const SPORT_PROTOTYPES_DATA: &str = include_str!("../data/sport-prototypes.json");
const KARTING_DATA: &str = include_str!("../data/karting.json");

#[derive(Deserialize)]
struct Data {
    /// Source addresses by topic, which every season of the file cites; a
    /// key that is a year is that season's alone (its real season, CHAMP§7).
    sources: std::collections::BTreeMap<String, Vec<String>>,
    sanctions: SeasonSanctions,
    seasons: Vec<Season>,
}

/// How each period of a discipline sanctioned, and the events apart
/// (DISC§6.6).
#[derive(Deserialize)]
struct SeasonSanctions {
    periods: Vec<PeriodRow>,
    #[serde(default)]
    exceptions: Vec<PeriodException>,
}

#[derive(Deserialize)]
struct PeriodRow {
    from: u16,
    to: u16,
    /// The series ran a safety car (Touring; the Grand Prix's is by season).
    #[serde(default)]
    safety_car: bool,
    #[serde(flatten)]
    period: crate::stewarding::Period,
}

#[derive(Deserialize)]
struct PeriodException {
    season: u16,
    pit_lane_from_round: u32,
}

impl SeasonSanctions {
    fn row(&self, year: u16) -> Option<&PeriodRow> {
        self.periods.iter().find(|p| (p.from..=p.to).contains(&year))
    }

    fn safety_car(&self, year: u16) -> bool {
        self.row(year).is_some_and(|r| r.safety_car)
    }

    /// What a series with no sanctions sourced of its own takes for `year`
    /// (DISC§6.6): the Grand Prix's period, every value marked as not sourced
    /// for that series. The Monaco exception is the Grand Prix's alone.
    fn default_of(&self, year: u16) -> Option<crate::stewarding::Period> {
        use crate::stewarding::Cell;
        let mut period = self.row(year)?.period;
        let mut unsourced: Vec<Cell> = period.unsourced.into();
        unsourced.extend([
            Cell::JumpStart,
            Cell::PitLane,
            Cell::PitLaneFine,
            Cell::TrackLimits,
            Cell::LatePenalty,
            Cell::SafetyCarPass,
            Cell::BlackFlag,
        ]);
        period.unsourced = unsourced.into();
        Some(period)
    }

    fn of(&self, year: u16) -> Option<crate::stewarding::Period> {
        let mut period = self.row(year)?.period;
        if let Some(e) = self.exceptions.iter().find(|e| e.season == year) {
            period.pit_lane_from_round = Some(e.pit_lane_from_round);
        }
        Some(period)
    }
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
    last_round_factor: f64,
    recommended: Recommended,
    judged: Judged,
    unjudged: Vec<String>,
    #[serde(default)]
    has_note: bool,
    #[serde(default)]
    suggested_cars: Vec<crate::ruleset::SuggestedCar>,
    /// The fuel of every car for the race, when limited (DISC§12.3).
    #[serde(default)]
    fuel: Vec<crate::ruleset::FuelAllocation>,
    #[serde(default)]
    one_lap: Option<crate::one_lap::OneLapRules>,
    /// Its real weekend, field and calendar, when sourced (CHAMP§7).
    #[serde(default)]
    real: Option<crate::ruleset::RealSeason>,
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

fn ruleset(s: Season, sources: &[String], period: Option<crate::stewarding::Period>) -> Ruleset {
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
            makes_title: false,
        },
        builtin: true,
        discipline: Some(GRAND_PRIX.into()),
        season: Some(s.year),
        era: Some(s.era),
        has_note: s.has_note,
        recommended: Some(s.recommended),
        judged: Judged { period, ..s.judged },
        unjudged: s.unjudged,
        suggested_cars: s.suggested_cars,
        fuel: s.fuel,
        sources: sources.to_vec(),
        one_lap: s.one_lap,
        real: s.real,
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
    /// Past seasons, written as rulesets: the variant names the series, each
    /// cites its own sources.
    #[serde(default)]
    seasons: Vec<Ruleset>,
}

fn gt_season(r: Ruleset) -> Ruleset {
    Ruleset {
        id: format!("{BUILTIN_PREFIX}gt-{}", r.id),
        builtin: true,
        discipline: Some(GT.into()),
        car_families: vec!["gt".into()],
        ..r
    }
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

/// One endurance prototype championship (DISC§12): a current one, or a past
/// period of the world championship.
#[derive(Clone, Deserialize)]
struct ProtoFormat {
    id: String,
    #[serde(default)]
    reach: crate::ruleset::ScaleReach,
    #[serde(default)]
    suggested_cars: Vec<crate::ruleset::SuggestedCar>,
    car_classes: Vec<crate::classes::CarClass>,
    overall_classification: bool,
    points: Vec<f64>,
    #[serde(default)]
    qualifying_points: u32,
    #[serde(default)]
    qualifying_scale: Vec<f64>,
    crew: crate::ruleset::CrewSize,
    #[serde(default)]
    events: Vec<crate::ruleset::EventScale>,
    recommended: Recommended,
    judged: Judged,
    unjudged: Vec<String>,
    /// A past period's years (CHAMP§14.1bis).
    #[serde(default)]
    years: Option<[u16; 2]>,
}

/// One season of the world championship (DISC§12): what changes from year to
/// year — its scale, an event per race length run that year, its pole —
/// and its real season; the rest is the `world` format's.
#[derive(Deserialize)]
struct WorldSeason {
    year: u16,
    points: Vec<f64>,
    events: Vec<crate::ruleset::EventScale>,
    #[serde(default)]
    qualifying_points: u32,
    #[serde(default)]
    real: Option<crate::ruleset::RealSeason>,
}

#[derive(Deserialize, Default)]
struct WorldSeasons {
    seasons: Vec<WorldSeason>,
}

/// One Group C season (DISC§12): its classes are some of the data's.
#[derive(Deserialize)]
struct GroupCSeason {
    year: u16,
    race_km: u32,
    races: u32,
    points: Vec<f64>,
    #[serde(default)]
    events: Vec<crate::ruleset::EventScale>,
    dropped: Option<Best>,
    classes: Vec<String>,
    class_classifications: Vec<String>,
    fuel: Option<std::collections::BTreeMap<String, crate::ruleset::FuelAllocation>>,
    /// What the season ran, where sourced (CHAMP§7).
    #[serde(default)]
    real: Option<crate::ruleset::RealSeason>,
}

#[derive(Deserialize)]
struct Best {
    best: u32,
}

#[derive(Deserialize)]
struct GroupC {
    car_classes: Vec<crate::classes::CarClass>,
    seasons: Vec<GroupCSeason>,
}

#[derive(Deserialize)]
struct ProtoData {
    sources: std::collections::BTreeMap<String, Vec<String>>,
    categories: Vec<crate::classes::DriverCategory>,
    current: Vec<ProtoFormat>,
    /// Past periods of the world championship (DISC§12: 2014–2016).
    #[serde(default)]
    historic: Vec<ProtoFormat>,
    group_c: GroupC,
    #[serde(default)]
    world_seasons: WorldSeasons,
}

/// What every endurance prototype ruleset has (DISC§12): crews that share
/// the car, a weekend of one qualifying and a race.
fn proto_base(id: String, name: String, sources: Vec<String>) -> Ruleset {
    Ruleset {
        id,
        name,
        sources,
        builtin: true,
        discipline: Some(PROTOTYPES.into()),
        ..Ruleset::default()
    }
}

fn proto_ruleset(f: ProtoFormat, data: &ProtoData) -> Ruleset {
    // Named on screen from its variant, as a cup format.
    let base = proto_base(
        format!("{BUILTIN_PREFIX}proto-{}", f.id),
        format!("Prototypes — {}", f.id.replace('_', " ")),
        data.sources.get(&f.id).cloned().unwrap_or_default(),
    );
    Ruleset {
        points: f.points,
        reach: f.reach,
        suggested_cars: f.suggested_cars,
        qualifying_points: f.qualifying_points,
        qualifying_scale: f.qualifying_scale,
        crew: Some(f.crew),
        events: f.events,
        categories: data.categories.clone(),
        // A table per car class, none per category: each class runs its
        // own race (DISC§12).
        class_tables: Some(f.car_classes.iter().map(|c| c.id.clone()).collect()),
        car_families: vec!["prototype".into(), "gt".into()],
        car_classes: f.car_classes,
        overall_classification: f.overall_classification,
        variant: Some(f.id),
        years: f.years,
        recommended: Some(f.recommended),
        judged: f.judged,
        unjudged: f.unjudged,
        ..base
    }
}

/// The world championship's format the seasons take the rest from.
const WORLD: &str = "world";

fn world_season_ruleset(s: WorldSeason, world: &ProtoFormat, data: &ProtoData) -> Ruleset {
    let format = ProtoFormat {
        points: s.points,
        events: s.events,
        qualifying_points: s.qualifying_points,
        ..world.clone()
    };
    let own = data
        .sources
        .get(&format!("{WORLD}_{}", s.year))
        .cloned()
        .unwrap_or_default();
    let base = proto_ruleset(format, data);
    Ruleset {
        id: format!("{BUILTIN_PREFIX}proto-{WORLD}-{}", s.year),
        name: format!("Prototypes — world {}", s.year),
        sources: base.sources.iter().cloned().chain(own).collect(),
        season: Some(s.year),
        real: s.real,
        ..base
    }
}

fn group_c_ruleset(s: GroupCSeason, data: &ProtoData) -> Ruleset {
    let base = proto_base(
        format!("{BUILTIN_PREFIX}group-c-{}", s.year),
        format!("Group C {}", s.year),
        data.sources.get(GROUP_C).cloned().unwrap_or_default(),
    );
    let fuel: Vec<crate::ruleset::FuelAllocation> = s
        .fuel
        .unwrap_or_default()
        .into_iter()
        .map(|(class, f)| crate::ruleset::FuelAllocation { class, ..f })
        .collect();
    let has_fuel = fuel.iter().any(|f| f.per_1000_km.is_some() || f.per_24h.is_some());
    // The 24 h allocation holds in a round of 24 h (DISC§12.3): a season
    // that has one gets the event, at its own scale, for a round to run it.
    let mut events = s.events;
    if fuel.iter().any(|f| f.per_24h.is_some()) && !events.iter().any(|e| e.race_minutes == Some(24 * 60)) {
        events.push(crate::ruleset::EventScale {
            id: "24h".into(),
            race_minutes: Some(24 * 60),
            ..Default::default()
        });
    }
    Ruleset {
        points: s.points,
        events,
        retained: s
            .dropped
            .map_or(Retained::All, |d| Retained::Best { n: d.best, of: s.races }),
        // Only the best-placed car of a team scored (the 90 % rule aside).
        team: TeamScoring {
            best_per_session: Some(1),
            no_standings: false,
            makes_title: false,
        },
        // Pit Box's choice: one to three drivers share a car, as in period;
        // the sources give no driving time.
        crew: Some(crate::ruleset::CrewSize { min: 1, max: 3 }),
        car_classes: data
            .group_c
            .car_classes
            .iter()
            .filter(|c| s.classes.contains(&c.id))
            .cloned()
            .collect(),
        class_tables: Some(s.class_classifications),
        fuel,
        car_families: vec!["prototype".into()],
        variant: Some(GROUP_C.into()),
        season: Some(s.year),
        recommended: Some(Recommended {
            format: "endurance".into(),
            grid: "qualifying".into(),
            race_km: Some(s.race_km),
            ..Recommended::default()
        }),
        judged: Judged {
            track_limits: true,
            jump_start: true,
            // Group C started rolling, as endurance racing still does (DISC§6.3).
            rolling_start: true,
            fuel_allocation: has_fuel,
            ..Judged::default()
        },
        unjudged: vec!["other_classes".into()],
        real: s.real,
        ..base
    }
}

/// A car the Touring data suggests, from its model year (DISC§13).
#[derive(Deserialize)]
struct DatedCar {
    year: u16,
    #[serde(flatten)]
    car: crate::ruleset::SuggestedCar,
}

/// One Touring season (DISC§13).
#[derive(Deserialize)]
struct TouringSeason {
    year: u16,
    rounds: u32,
    points: Vec<f64>,
    #[serde(default)]
    qualifying_points: u32,
    #[serde(default)]
    lap_led_points: u32,
    /// The best rounds retained; every round when absent.
    #[serde(default)]
    best: Option<u32>,
    format: String,
    /// One mandatory stop in the feature race, two tyres, 15 to 70 %.
    #[serde(default)]
    tyre_stop: bool,
    #[serde(default)]
    best_two_per_team: bool,
    /// What the season ran, where sourced (CHAMP§7).
    #[serde(default)]
    real: Option<crate::ruleset::RealSeason>,
}

#[derive(Deserialize)]
struct TouringData {
    sources: std::collections::BTreeMap<String, Vec<String>>,
    categories: Vec<crate::classes::DriverCategory>,
    suggested_years_back: u16,
    suggested_cars: Vec<DatedCar>,
    /// The Super Touring periods (DISC§6.6).
    sanctions: SeasonSanctions,
    seasons: Vec<TouringSeason>,
    german: GermanData,
    /// The American muscle cars (DISC§13.4), a ruleset as written.
    ta2: Ruleset,
}

/// A car suggested to the German seasons it names.
#[derive(Deserialize)]
struct SeasonCar {
    seasons: Vec<u16>,
    #[serde(flatten)]
    car: crate::ruleset::SuggestedCar,
}

/// One German touring season (DISC§13).
#[derive(Deserialize)]
struct GermanSeason {
    year: u16,
    era: String,
    rounds: u32,
    scale: String,
    format: String,
    /// The best rounds retained; every round when absent.
    #[serde(default)]
    best: Option<u32>,
    #[serde(default)]
    half_in_two_races: bool,
    #[serde(default)]
    best_car_per_team: bool,
    #[serde(default)]
    ballast: Option<String>,
    #[serde(default)]
    qualifying_percent: Option<u32>,
    #[serde(default)]
    unjudged: Vec<String>,
    /// What the season ran, where sourced (CHAMP§7).
    #[serde(default)]
    real: Option<crate::ruleset::RealSeason>,
}

#[derive(Deserialize)]
struct GermanData {
    sanctions: SeasonSanctions,
    sources: std::collections::BTreeMap<String, Vec<String>>,
    scales: std::collections::BTreeMap<String, Vec<f64>>,
    ballasts: std::collections::BTreeMap<String, crate::ruleset::SuccessBallast>,
    suggested_cars: Vec<SeasonCar>,
    seasons: Vec<GermanSeason>,
}

/// A season's sources, then those of the period's sanctions (DISC§6.6).
fn with_sanctions(sources: &std::collections::BTreeMap<String, Vec<String>>, year: u16) -> Vec<String> {
    let mut out = sources.get(&year.to_string()).cloned().unwrap_or_default();
    out.extend(sources.get("sanctions").into_iter().flatten().cloned());
    out
}

fn german_ruleset(s: &GermanSeason, data: &GermanData) -> Ruleset {
    let points = data.scales[&s.scale].clone();
    let half: Vec<f64> = points.iter().map(|p| p / 2.0).collect();
    Ruleset {
        id: format!("{BUILTIN_PREFIX}german-touring-{}", s.year),
        // Named on screen from its season, as a Grand Prix one.
        name: format!("German Touring {}", s.year),
        sources: with_sanctions(&data.sources, s.year),
        points_by_race: if s.half_in_two_races {
            vec![half.clone(), half]
        } else {
            Vec::new()
        },
        // The sprint of a two-stage weekend is its qualifying race.
        sprint_points: if s.format == "touring_two_stage" {
            vec![0.0]
        } else {
            Vec::new()
        },
        points,
        retained: s.best.map_or(Retained::All, |n| Retained::Best { n, of: s.rounds }),
        team: TeamScoring {
            best_per_session: s.best_car_per_team.then_some(1),
            no_standings: false,
            makes_title: false,
        },
        success_ballast: s.ballast.as_ref().map(|b| data.ballasts[b].clone()),
        car_families: vec!["touring".into()],
        suggested_cars: data
            .suggested_cars
            .iter()
            .filter(|c| c.seasons.contains(&s.year))
            .map(|c| c.car.clone())
            .collect(),
        builtin: true,
        discipline: Some(TOURING.into()),
        variant: Some(s.era.clone()),
        season: Some(s.year),
        has_note: true,
        recommended: Some(Recommended {
            format: s.format.clone(),
            grid: "qualifying".into(),
            rule_107: s.qualifying_percent.is_some(),
            qualifying_percent: s.qualifying_percent,
            ..Recommended::default()
        }),
        judged: Judged {
            track_limits: true,
            jump_start: true,
            pit_lane_speed: true,
            safety_car: data.sanctions.safety_car(s.year),
            period: data.sanctions.of(s.year),
            ..Judged::default()
        },
        unjudged: s.unjudged.clone(),
        real: s.real.clone(),
        ..Ruleset::default()
    }
}

fn touring_ruleset(s: TouringSeason, data: &TouringData) -> Ruleset {
    let stop = crate::ruleset::JudgedParams {
        stop_count: Some(1),
        stop_from_percent: Some(15),
        stop_to_percent: Some(70),
        stop_min_tyres: Some(2),
        stop_min_seconds: Some(0),
        ..Default::default()
    };
    Ruleset {
        id: format!("{BUILTIN_PREFIX}touring-{}", s.year),
        // Named on screen from its season, as a Grand Prix one.
        name: format!("Super Touring {}", s.year),
        sources: with_sanctions(&data.sources, s.year),
        points: s.points,
        qualifying_points: s.qualifying_points,
        lap_led_points: s.lap_led_points,
        retained: s.best.map_or(Retained::All, |n| Retained::Best { n, of: s.rounds }),
        team: TeamScoring {
            best_per_session: s.best_two_per_team.then_some(2),
            no_standings: false,
            makes_title: false,
        },
        categories: data.categories.clone(),
        car_families: vec!["touring".into()],
        suggested_cars: data
            .suggested_cars
            .iter()
            .filter(|c| (s.year.saturating_sub(data.suggested_years_back)..=s.year).contains(&c.year))
            .map(|c| c.car.clone())
            .collect(),
        builtin: true,
        discipline: Some(TOURING.into()),
        variant: Some(SUPER_TOURING.into()),
        season: Some(s.year),
        has_note: true,
        recommended: Some(Recommended {
            format: s.format,
            grid: "qualifying".into(),
            ..Recommended::default()
        }),
        judged: Judged {
            track_limits: true,
            jump_start: true,
            pit_lane_speed: true,
            mandatory_stop: s.tyre_stop,
            params: if s.tyre_stop { stop } else { Default::default() },
            safety_car: data.sanctions.safety_car(s.year),
            period: data.sanctions.of(s.year),
            ..Judged::default()
        },
        real: s.real,
        ..Ruleset::default()
    }
}

/// One Formula feeder format (DISC§14): a current tier, or a period of a
/// historic one.
#[derive(Deserialize)]
struct FormulaFormat {
    id: String,
    points: Vec<f64>,
    #[serde(default)]
    sprint_points: Vec<f64>,
    #[serde(default)]
    race_bonuses: Vec<crate::ruleset::RaceBonus>,
    #[serde(default)]
    fastest_lap_within: Option<u32>,
    #[serde(default)]
    fastest_lap_min_laps_percent: Option<u32>,
    /// Rookies get a table of their own, by driver category.
    #[serde(default)]
    rookies: bool,
    recommended: Recommended,
    judged: Judged,
    unjudged: Vec<String>,
    /// Keys of the data's `cars`.
    cars: Vec<String>,
    /// A historic period's years (CHAMP§14.1bis).
    #[serde(default)]
    years: Option<[u16; 2]>,
}

#[derive(Deserialize)]
struct FormulaData {
    sources: std::collections::BTreeMap<String, Vec<String>>,
    categories: Vec<crate::classes::DriverCategory>,
    cars: std::collections::BTreeMap<String, crate::ruleset::SuggestedCar>,
    formats: Vec<FormulaFormat>,
}

fn formula_ruleset(f: FormulaFormat, data: &FormulaData) -> Ruleset {
    Ruleset {
        id: format!("{BUILTIN_PREFIX}formula-{}", f.id),
        // Named on screen from its variant, as a cup format.
        name: format!("Formula — {}", f.id.replace('_', " ")),
        sources: data.sources.get(&f.id).cloned().unwrap_or_default(),
        points: f.points,
        sprint_points: f.sprint_points,
        race_bonuses: f.race_bonuses,
        fastest_lap_within: f.fastest_lap_within,
        fastest_lap_min_laps_percent: f.fastest_lap_min_laps_percent,
        categories: if f.rookies { data.categories.clone() } else { Vec::new() },
        car_families: vec!["openwheel".into()],
        suggested_cars: f.cars.iter().filter_map(|k| data.cars.get(k)).cloned().collect(),
        builtin: true,
        discipline: Some(FORMULA.into()),
        variant: Some(f.id),
        years: f.years,
        recommended: Some(f.recommended),
        judged: f.judged,
        unjudged: f.unjudged,
        ..Ruleset::default()
    }
}

/// A discipline whose data are rulesets as written (DISC§15, DISC§16): each
/// cites the sources of its own id and those under `all`.
#[derive(Deserialize)]
struct PlainData {
    sources: std::collections::BTreeMap<String, Vec<String>>,
    rulesets: Vec<Ruleset>,
    /// Real seasons attached to one of the rulesets above (CHAMP§7).
    #[serde(default)]
    seasons: Vec<DatedSeason>,
}

/// A real season of a plain discipline (DISC§15, DISC§16): it takes
/// everything from the ruleset it `inherits` — its scale, its stages, its
/// final phase — and carries only what that year changed, and its real
/// season. As a world championship season does of the `world` format
/// (`world_season_ruleset`); the factoring of the two is in CHANTIERS.
#[derive(Deserialize)]
struct DatedSeason {
    year: u16,
    /// The id, in the data, of the ruleset it takes the rest from.
    inherits: String,
    /// What the season is called in the ids and the English name.
    id: String,
    name: String,
    /// Its own variant (name, sheet) when the year differs from the
    /// inherited ruleset; else the inherited one's, which is what files the
    /// season under that period on the frieze (CHAMP§14.1bis).
    #[serde(default)]
    variant: Option<String>,
    /// The events of the year, in place of the inherited ones (DISC§15.2).
    #[serde(default)]
    events: Option<Vec<crate::ruleset::EventScale>>,
    /// Beside those of the inherited ruleset.
    #[serde(default)]
    sources: Vec<String>,
    real: crate::ruleset::RealSeason,
}

/// A dated season from the ruleset it inherits: a season of its own, its
/// years those of no period.
fn dated_ruleset(s: &DatedSeason, base: &Ruleset, prefix: &str) -> Ruleset {
    Ruleset {
        id: format!("{BUILTIN_PREFIX}{prefix}-{}", s.id),
        name: s.name.clone(),
        variant: s.variant.clone().or_else(|| base.variant.clone()),
        season: Some(s.year),
        years: None,
        events: s.events.clone().unwrap_or_else(|| base.events.clone()),
        sources: base.sources.iter().chain(&s.sources).cloned().collect(),
        real: Some(s.real.clone()),
        ..base.clone()
    }
}

fn plain_rulesets(data: &str, discipline: &str, prefix: &str) -> Vec<Ruleset> {
    let data: PlainData = serde_json::from_str(data).expect("the discipline's data is valid");
    let cited = |id: &str| -> Vec<String> {
        [id, "all"]
            .iter()
            .flat_map(|k| data.sources.get(*k).cloned().unwrap_or_default())
            .collect()
    };
    let rulesets: Vec<Ruleset> = data
        .rulesets
        .iter()
        .map(|r| plain(r.clone(), discipline, prefix, cited(&r.id)))
        .collect();
    let seasons: Vec<Ruleset> = data
        .seasons
        .iter()
        .map(|s| {
            let base = rulesets
                .iter()
                .find(|r| r.variant.as_deref() == Some(s.inherits.as_str()))
                .unwrap_or_else(|| panic!("{prefix} season {}: no ruleset {}", s.year, s.inherits));
            dated_ruleset(s, base, prefix)
        })
        .collect();
    rulesets.into_iter().chain(seasons).collect()
}

/// A ruleset of the data, built in: named on screen from its variant, its id.
fn plain(r: Ruleset, discipline: &str, prefix: &str, sources: Vec<String>) -> Ruleset {
    Ruleset {
        id: format!("{BUILTIN_PREFIX}{prefix}-{}", r.id),
        variant: Some(r.id.clone()),
        builtin: true,
        discipline: Some(discipline.into()),
        sources,
        ..r
    }
}

/// Every built-in ruleset, read once: the Grand Prix seasons, then the cup
/// formats, then the GT ones, then the endurance prototypes, then Touring,
/// then the Formula feeder series, the German seasons and the muscle cars,
/// then American open-wheel, stock car, the historic sports prototypes and
/// karting.
pub fn rulesets() -> &'static [Ruleset] {
    static ALL: OnceLock<Vec<Ruleset>> = OnceLock::new();
    ALL.get_or_init(|| checked(shipped()))
}

/// A shipped real field names only its ruleset's classes and categories: the
/// data is embedded, so a wrong one stops at load.
fn checked(rulesets: Vec<Ruleset>) -> Vec<Ruleset> {
    for r in &rulesets {
        if let Some(real) = &r.real {
            real.check_hours()
                .unwrap_or_else(|e| panic!("{}: real weekend: {e}", r.id));
        }
        if let Some(f) = r.real.as_ref().and_then(|x| x.field.as_ref()) {
            f.check(&r.car_classes, &r.categories)
                .unwrap_or_else(|e| panic!("{}: real field: {e}", r.id));
        }
    }
    rulesets
}

fn shipped() -> Vec<Ruleset> {
    let data: Data = serde_json::from_str(GRAND_PRIX_DATA).expect("the Grand Prix data is valid");
    // The topic sources every season cites, then each year's own; a
    // source cited twice is listed once.
    let is_year = |k: &str| k.parse::<u16>().is_ok();
    let unique = |list: Vec<String>| {
        let mut seen = std::collections::HashSet::new();
        list.into_iter().filter(|s| seen.insert(s.clone())).collect::<Vec<_>>()
    };
    let topics: Vec<String> = data
        .sources
        .iter()
        .filter(|(k, _)| !is_year(k))
        .flat_map(|(_, v)| v.clone())
        .collect();
    let sources_of = |year: u16| {
        let own = data.sources.get(&year.to_string()).cloned().unwrap_or_default();
        unique(topics.iter().cloned().chain(own).collect())
    };
    let cups: CupData = serde_json::from_str(ONE_MAKE_CUP_DATA).expect("the One-make Cup data is valid");
    let mut gt: GtData = serde_json::from_str(GT_DATA).expect("the GT data is valid");
    let gt_formats = std::mem::take(&mut gt.formats);
    let gt_seasons = std::mem::take(&mut gt.seasons);
    let mut proto: ProtoData = serde_json::from_str(PROTOTYPES_DATA).expect("the prototypes data is valid");
    let mut proto_formats = std::mem::take(&mut proto.current);
    proto_formats.append(&mut proto.historic);
    let group_c = std::mem::take(&mut proto.group_c.seasons);
    let world_seasons = std::mem::take(&mut proto.world_seasons.seasons);
    let world = proto_formats
        .iter()
        .find(|f| f.id == WORLD)
        .cloned()
        .expect("the world championship format is shipped");
    let mut touring: TouringData = serde_json::from_str(TOURING_DATA).expect("the Touring data is valid");
    let touring_seasons = std::mem::take(&mut touring.seasons);
    let mut formula: FormulaData = serde_json::from_str(FORMULA_DATA).expect("the Formula data is valid");
    let formula_formats = std::mem::take(&mut formula.formats);
    data.seasons
        .into_iter()
        .map(|s| {
            let sources = sources_of(s.year);
            let period = data.sanctions.of(s.year);
            ruleset(s, &sources, period)
        })
        .chain(cups.formats.into_iter().map(|f| cup_ruleset(f, &cups.sources)))
        .chain(gt_formats.into_iter().map(|f| gt_ruleset(f, &gt)))
        .chain(gt_seasons.into_iter().map(gt_season))
        .chain(proto_formats.into_iter().map(|f| proto_ruleset(f, &proto)))
        .chain(group_c.into_iter().map(|s| group_c_ruleset(s, &proto)))
        .chain(
            world_seasons
                .into_iter()
                .map(|s| world_season_ruleset(s, &world, &proto)),
        )
        .chain(touring_seasons.into_iter().map(|s| touring_ruleset(s, &touring)))
        .chain(formula_formats.into_iter().map(|f| formula_ruleset(f, &formula)))
        .chain(
            touring
                .german
                .seasons
                .iter()
                .map(|s| german_ruleset(s, &touring.german)),
        )
        .chain(std::iter::once({
            let sources = touring.sources.get("ta2").cloned().unwrap_or_default();
            plain(touring.ta2.clone(), TOURING, "touring", sources)
        }))
        .chain(plain_rulesets(AMERICAN_OPENWHEEL_DATA, AMERICAN_OPENWHEEL, "american"))
        .chain(plain_rulesets(STOCK_CAR_DATA, STOCK_CAR, "stock-car"))
        .chain(plain_rulesets(
            SPORT_PROTOTYPES_DATA,
            SPORT_PROTOTYPES,
            "sport-prototypes",
        ))
        .chain(plain_rulesets(KARTING_DATA, KARTING, "karting"))
        .map(|r| grand_prix_default(r, &data.sanctions))
        .collect()
}

/// The FIA series whose season has no sanctions of its own yet sanction by
/// the Grand Prix's period of its year, with an asterisk on each value
/// (DISC§6.6); a ruleset that carries a period of its own keeps it.
// shortcut: a ruleset over several years takes its first year's period, when
// the Grand Prix's changed within them (Group C 1982–1993 at 1991): research
// the series' own sanctions then.
fn grand_prix_default(mut r: Ruleset, sanctions: &SeasonSanctions) -> Ruleset {
    let fia = [GT, PROTOTYPES, GROUP_C, SPORT_PROTOTYPES, FORMULA];
    let year = r.season.or(r.years.map(|y| y[0]));
    if r.judged.period.is_none() && r.discipline.as_deref().is_some_and(|d| fia.contains(&d)) {
        r.judged.period = year.and_then(|y| sanctions.default_of(y));
    }
    r
}

#[cfg(test)]
mod tests;
