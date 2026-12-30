//! One launch of a round, as the session the game receives (CHAMP§2, CHAMP§8.3).
//! A launch is deduced from the round's sessions (CHAMP§6) and named by its
//! first session.
//!
//! A launch becomes a Quick Drive setup: a Weekend (practice, qualifying,
//! race), a Race, or a Practice. The player's own settings — assists, damage,
//! fuel — come from the session screen's preset, handed in as `base`; what
//! the championship decides is laid on top of it.

use std::collections::BTreeMap;

use pitbox_championship::ballast::success_ballast;
use pitbox_championship::calendar;
use pitbox_championship::conditions::{Resolved, WeatherChoice};
use pitbox_championship::format::{quick_drive_shape, QuickDriveShape, SessionKind};
use pitbox_championship::grid::{built_grid, race_grid, starters, RaceGrid};
use pitbox_championship::knockout;
use pitbox_championship::model::{Championship, Entry, Penalty, ResultLine, Round, Session};
use pitbox_championship::ruleset::Ruleset;
use pitbox_championship::weekend;
use pitbox_weather::plan::{WeatherPlan, WeatherPlanId, WeatherPlanRef, WeatherSeed};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::weather;

/// What the launch journal keeps of a championship launch (RESULTAT§2), so
/// the session the game writes back finds its round and its drivers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LaunchDetail {
    pub championship_id: String,
    pub round_id: String,
    /// Entry ids in the order the cars were sent: the player first, then the
    /// opponents.
    pub entries: Vec<String>,
    /// The championship session — its rank in the round — each kind of the
    /// game's sessions stands for.
    pub sessions: Vec<(SessionKind, usize)>,
    /// Set once the ranks above are ranks in the round: an earlier version
    /// counted them in their launch, converted by the overlay's migration.
    #[serde(default)]
    pub in_round: bool,
    /// The race is a heat of another group, or a final the player did not
    /// reach (DISC§14.4), or the qualifying a stage of a knockout the player
    /// is out of (DISC§9.4): the game needs their car, but their line of that
    /// session is no result.
    #[serde(default)]
    pub player_not_starting: bool,
    /// The formation laps of a rolling start the race was lengthened by
    /// (DISC§6.3): its result drops them. Zero when the start stays standing,
    /// the Pit Box app not linked.
    #[serde(default)]
    pub formation_laps: u32,
}

/// The start stays standing when the Pit Box app will not run (DISC§6.3):
/// the race loses the formation laps it was given, and its result drops none.
/// `setup`: the launch as the game gets it; `sent`: as the journal keeps it.
pub fn keep_standing_start(detail: &mut LaunchDetail, setup: &mut crate::launch::RaceSetup, sent: &mut Value) {
    if detail.formation_laps == 0 {
        return;
    }
    setup.laps = setup.laps.saturating_sub(detail.formation_laps);
    if let Some(laps) = sent.get("laps").and_then(Value::as_u64) {
        sent["laps"] = json!(laps.saturating_sub(u64::from(detail.formation_laps)));
    }
    detail.formation_laps = 0;
}

impl LaunchDetail {
    /// The ranks, in the round, of the sessions this launch ran.
    pub fn session_ranks(&self) -> Vec<usize> {
        self.sessions.iter().map(|(_, rank)| *rank).collect()
    }
}

/// The seed of one day of a round, derived from its round's (CHAMP§13.1):
/// the launches of one day share their sky.
pub fn launch_seed(round_seed: u64, day_rank: usize) -> u64 {
    pitbox_weather::generate::derive_launch_seed(round_seed, day_rank.min(u8::MAX as usize) as u8)
}

/// An opponent as the session screen's grid sends it (`launch::Opponent`).
/// The nationality goes as the game's name when it resolves, else as written.
fn opponent(e: &Entry, success_kg: u32) -> Value {
    let nationality = e
        .nationality
        .as_deref()
        .map(|raw| super::library::resolve_country(raw).unwrap_or_else(|| raw.to_string()));
    json!({
        "car_id": e.car_id,
        "car_skin": e.skin,
        "ai_level": e.ai_level,
        "aggression": e.aggression,
        "driver_name": (!e.driver_name.trim().is_empty()).then(|| e.driver_name.clone()),
        "nationality": nationality,
        "ballast": e.ballast + success_kg,
        "restrictor": e.restrictor,
    })
}

/// The launch `launch` of round `r`, started at its session `first` (CHAMP§14.4bis):
/// a later session of its own — a practice passed, a qualifying left for the
/// standings' grid —, at the hour that session would have started. The
/// sessions before it are not sent and stay without a result.
fn from_session(champ: &Championship, r: &Round, mut launch: weekend::Launch, first: usize) -> weekend::Launch {
    let Some(from) = launch.position_of(first).filter(|&at| at > 0) else {
        return launch;
    };
    let weekend = r.weekend(&champ.settings);
    let cond = r.conditions_of(&champ.settings, &launch);
    let minutes: u32 = launch.sessions[..from]
        .iter()
        .map(|&i| cond.duration_of(weekend[i].kind, weekend[i].duration))
        .sum();
    let clock = cond.time_hours.value + (minutes * cond.time_multiplier.value.unwrap_or(1)) as f32 / 60.0;
    launch.start_hours = Some(clock.min(23.0 + 55.0 / 60.0));
    launch.sessions.drain(..from);
    launch
}

/// The setup of the launch of round `round` that holds session `first`, sent
/// from that session on, laid on `base`, and what the journal keeps of it. Fails with an error key when the launch cannot start.
/// `plan_of` finds a weather plan of the library, whose first weather the
/// suggested air and wind come from.
#[allow(clippy::too_many_arguments)]
pub fn build_setup(
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
    round: usize,
    first: usize,
    base: Value,
    plan_of: &dyn Fn(&WeatherPlanId) -> Option<WeatherPlan>,
) -> Result<(Value, LaunchDetail), String> {
    let r = champ
        .rounds
        .get(round)
        .ok_or(crate::errors::CHAMPIONSHIP_ROUND_MISSING)?;
    let launch = r
        .launch_of(&champ.settings, first)
        .map(|(_, l)| from_session(champ, r, l, first))
        .ok_or(crate::errors::CHAMPIONSHIP_ROUND_MISSING)?;
    let weekend = r.weekend(&champ.settings);
    let sessions: Vec<&Session> = launch.sessions.iter().map(|i| &weekend[*i]).collect();
    let kinds: Vec<SessionKind> = sessions.iter().map(|s| s.kind).collect();
    let shape = quick_drive_shape(&kinds).ok_or(crate::errors::CHAMPIONSHIP_LAUNCH_UNSUPPORTED)?;
    let player = champ.player().ok_or(crate::errors::CHAMPIONSHIP_NO_PLAYER)?;
    let cond = r.conditions_of(&champ.settings, &launch);

    // Sent without its qualifying, a race has no grid of the game's.
    let grid_of = match shape.qualifying {
        Some(_) => race_grid,
        None => built_grid,
    };
    let grid = shape
        .race
        .map(|s| grid_of(champ, results, penalties, ruleset, (round, launch.sessions[s])));
    // A stage of a knockout after its first (DISC§9.4): only the cars still
    // in are sent. A launch with a race has its own starters.
    let runners = match (shape.race, shape.qualifying) {
        (None, Some(q)) => knockout::runners(champ, results, penalties, ruleset, (round, launch.sessions[q])),
        _ => None,
    };
    let player_not_starting = shape
        .race
        .and_then(|s| starters(champ, results, penalties, ruleset, (round, launch.sessions[s])))
        .or_else(|| runners.clone())
        .is_some_and(|cars| !cars.contains(&player.id));
    let (mut opponents, start_position) = grid_order(champ, player, grid);
    if let Some(cars) = &runners {
        opponents.retain(|e| cars.contains(&e.id));
    }
    let mut setup = match base {
        Value::Object(map) => map,
        _ => serde_json::Map::new(),
    };
    // DISC§4.6: from the rounds run before this one.
    let success = success_ballast(champ, results, penalties, ruleset, round);
    let sent = Sent {
        success: &success,
        champ,
        player,
        round: r,
        sessions: &sessions,
        shape,
        cond,
        opponents,
        start_position,
    };
    let fields = session_fields(&sent);
    let Sent { cond, opponents, .. } = sent;
    for (k, v) in fields {
        setup.insert(k.to_string(), v);
    }
    // DISC§6.3: the formation lap of a rolling start is the game's first;
    // one more keeps the race its length in racing laps.
    let mut formation_laps = 0;
    if ruleset.judged.rolling_start && shape.race.is_some() {
        if let Some(laps) = setup.get("laps").and_then(Value::as_u64) {
            formation_laps = pitbox_championship::stewarding::FORMATION_LAPS;
            setup.insert("laps".into(), json!(laps + u64::from(formation_laps)));
        }
    }
    for (key, value) in set_only_fields(&cond) {
        setup.insert(key.into(), value);
    }
    // The launch's day of the weekend (CHAMP§6.3): the sun stands where it
    // did that day. Real weather sets the day it read instead, just below.
    if let Some(date) = r.date.as_deref().and_then(calendar::parse) {
        let day = calendar::weekend_day(date, launch.day);
        setup.insert("season_date".into(), json!(calendar::format(day)));
    }
    let seed = launch_seed(r.weather_seed, r.day_rank(&champ.settings, launch.day));
    let real = || r.day_real_weather(&champ.settings, launch.day);
    for (k, v) in weather_fields(&real, &cond, seed)? {
        setup.insert(k.to_string(), v);
    }
    let season = setup
        .get("season_date")
        .and_then(Value::as_str)
        .and_then(weather::season_of_date);
    for (k, v) in suggested_fields(&cond, season, plan_of) {
        setup.insert(k.to_string(), v);
    }

    let setup = Value::Object(setup);
    // What the launch will read, checked now rather than in the game.
    serde_json::from_value::<crate::launch::RaceSetup>(setup.clone()).map_err(|e| format!("setup: {e}"))?;
    let entries = std::iter::once(player.id.clone())
        .chain(opponents.iter().map(|e| e.id.clone()))
        .collect();
    let sessions = [shape.practice, shape.qualifying, shape.race]
        .into_iter()
        .flatten()
        .map(|i| (kinds[i], launch.sessions[i]))
        .collect();
    Ok((
        setup,
        LaunchDetail {
            championship_id: champ.id.clone(),
            round_id: r.id.clone(),
            entries,
            sessions,
            in_round: true,
            player_not_starting,
            formation_laps,
        },
    ))
}

/// The opponents in the order they are sent, and the player's rank when
/// Pit Box built the grid (CHAMP§8.3); the game's own grid, from its
/// qualifying, keeps the entry order and no rank.
fn grid_order<'a>(champ: &'a Championship, player: &Entry, grid: Option<RaceGrid>) -> (Vec<&'a Entry>, Option<usize>) {
    let (order, rank) = match grid {
        Some(RaceGrid::Ordered { order, .. }) => {
            let rank = order.iter().position(|id| *id == player.id).map(|i| i + 1);
            (order, rank)
        }
        _ => (champ.entries.iter().map(|e| e.id.clone()).collect(), None),
    };
    let opponents = order
        .iter()
        .filter(|id| **id != player.id)
        .filter_map(|id| champ.entry(id))
        .collect();
    (opponents, rank)
}

/// What the championship decides in the setup: the player's car, the
/// track, the opponents in grid order, the sessions and the conditions.
struct Sent<'a> {
    success: &'a BTreeMap<String, u32>,
    champ: &'a Championship,
    player: &'a Entry,
    round: &'a Round,
    /// The launch's sessions, in order: the shape's indices point here.
    sessions: &'a [&'a Session],
    shape: QuickDriveShape,
    cond: Resolved,
    opponents: Vec<&'a Entry>,
    start_position: Option<usize>,
}

/// What the championship sends only when it sets it, leaving `base` its own
/// otherwise: the simulation's rates and tyre blankets (CHAMP§5.3, the
/// player's own from the session screen).
///
/// Following the time, wear and fuel start from the real rate (100 %), never
/// from a rate set beside it nor from the player's: one choice at a time.
fn set_only_fields(cond: &Resolved) -> Vec<(&'static str, Value)> {
    let follows = cond.wear_follows_time.value == Some(true);
    let rate = |own: Option<u32>| if follows { Some(100) } else { own }.map(Value::from);
    [
        ("damage", cond.damage.value.map(Value::from)),
        ("fuel_rate", rate(cond.fuel_rate.value)),
        ("tyre_wear", rate(cond.tyre_wear.value)),
        ("tyre_blankets", cond.tyre_blankets.value.map(Value::from)),
    ]
    .into_iter()
    .filter_map(|(key, value)| value.map(|v| (key, v)))
    .collect()
}

fn session_fields(sent: &Sent) -> Vec<(&'static str, Value)> {
    let Sent {
        success,
        champ,
        player,
        round: r,
        sessions,
        shape,
        cond,
        opponents,
        start_position,
    } = sent;
    let duration = |i: Option<usize>| i.map_or(0, |i| cond.duration_of(sessions[i].kind, sessions[i].duration));
    let kg = |e: &Entry| success.get(&e.id).copied().unwrap_or(0);

    vec![
        ("car_id", json!(player.car_id)),
        ("car_skin", json!(player.skin)),
        ("player_ballast", json!(player.ballast + kg(player))),
        ("player_restrictor", json!(player.restrictor)),
        ("track_id", json!(r.track_id)),
        ("track_layout", json!(r.track_layout)),
        // A qualifying without a race is a Weekend all the same (DISC§9.2):
        // its one-lap race is the game's, left unrun and never kept, since
        // the journal maps no session of ours to it.
        (
            "session_type",
            json!(if shape.race.is_some() || shape.qualifying.is_some() {
                "race"
            } else {
                "practice"
            }),
        ),
        (
            "opponents",
            Value::Array(opponents.iter().map(|e| opponent(e, kg(e))).collect()),
        ),
        ("start_position", json!(start_position)),
        ("ai_level", json!(champ.settings.ai_level)),
        ("ai_spread", json!(champ.settings.ai_spread)),
        ("aggression", json!(champ.settings.aggression)),
        ("aggression_spread", json!(champ.settings.aggression_spread)),
        ("practice_enabled", json!(shape.practice.is_some())),
        ("practice_minutes", json!(duration(shape.practice))),
        ("qualify_enabled", json!(shape.qualifying.is_some())),
        ("qualify_minutes", json!(duration(shape.qualifying))),
        ("laps", json!(duration(shape.race).max(1))),
        ("time_hours", json!(cond.time_hours.value)),
        ("ambient_c", json!(cond.ambient_c.value)),
        ("road_c", json!(cond.road_c.value)),
        ("time_multiplier", json!(cond.time_multiplier.value)),
        ("weather_minutes", json!(cond.weather_minutes.value)),
        // A bool in the setup: not set is not following.
        (
            "wear_follows_time",
            json!(cond.wear_follows_time.value.unwrap_or(false)),
        ),
        // The ruleset judges cuts and jump starts (DISC§5): the game's own
        // penalties, a session-screen setting, would punish them twice.
        ("penalties", json!(false)),
        ("jump_start_penalty", json!(0)),
        ("weather_live", Value::Null),
        ("compiled_weather", Value::Null),
        // Unset is Auto, set by the weather (CHAMP§5.3) — never the player's
        // session screen, which would make a round depend on it.
        ("track_state", json!(cond.track_state.value)),
        ("grip", json!(crate::quickdrive::GRIP_WEATHER)),
    ]
}

/// The simple weather's folder, the plan with the launch's seed — never a
/// fresh draw in a season (CHAMP§13.1) —, or the round's real weather. A plan
/// and real weather leave `weather` to the base: the launch replaces it with
/// what it compiles.
fn weather_fields(
    real: &dyn Fn() -> Option<pitbox_weather::archive::WeatherArchive>,
    cond: &Resolved,
    seed: u64,
) -> Result<Vec<(&'static str, Value)>, String> {
    Ok(match &cond.weather.value {
        WeatherChoice::Simple { weather } => vec![
            ("weather", json!(weather)),
            ("weather_plan", Value::Null),
            ("weather_archive", Value::Null),
        ],
        WeatherChoice::Plan { id, name } => {
            let reference = WeatherPlanRef {
                id: WeatherPlanId(id.clone()),
                last_known_name: name.clone(),
                seed: WeatherSeed::Fixed(seed),
            };
            vec![
                (
                    "weather_plan",
                    serde_json::to_value(reference).map_err(|e| e.to_string())?,
                ),
                ("weather_archive", Value::Null),
            ]
        }
        WeatherChoice::Real => real_weather_fields(real(), cond)?,
    })
}

/// Under a simple weather or a plan, the air, the track and the wind the
/// session screen would suggest (SESSION§3.3, METEO§9.1) — from the weather,
/// the start hour and the season of the launch's date — where the
/// championship fixes none: without them the game got a flat 22 °C and the
/// player's own wind. A fixed air keeps the suggested gap to the track.
fn suggested_fields(
    cond: &Resolved,
    season: Option<&str>,
    plan_of: &dyn Fn(&WeatherPlanId) -> Option<WeatherPlan>,
) -> Vec<(&'static str, Value)> {
    let tile = match &cond.weather.value {
        // An unknown folder takes the table's middle values.
        WeatherChoice::Simple { weather } => weather::tile_of_weather(weather).unwrap_or(""),
        WeatherChoice::Plan { id, .. } => plan_of(&WeatherPlanId(id.clone()))
            .as_ref()
            .map_or("", weather::tile_of_plan),
        WeatherChoice::Real => return Vec::new(),
    };
    let s = weather::implicit_conditions(tile, cond.time_hours.value, season);
    let air = cond.ambient_c.value.unwrap_or(s.ambient);
    vec![
        ("ambient_c", json!(air)),
        ("road_c", json!(cond.road_c.value.unwrap_or(air + s.road - s.ambient))),
        ("wind_speed_kmh", json!(s.wind_speed_kmh)),
        ("wind_direction_deg", json!(s.wind_direction_deg)),
    ]
}

/// The round's real weather (CHAMP§5.5): the hours it read from the launch's
/// own day (CHAMP§6.3) — the same for two launches of one day —, which the
/// launch makes into slots, and what goes with them at the start hour — the air and
/// the wind, over any air the championship fixes (an imported `.champ` fixes
/// 18 °C everywhere) — on the day it was, so the sun stands where it stood.
/// Refused without a reading of this track and date: nothing is invented.
fn real_weather_fields(
    archive: Option<pitbox_weather::archive::WeatherArchive>,
    cond: &Resolved,
) -> Result<Vec<(&'static str, Value)>, String> {
    let archive = archive.ok_or(crate::errors::REAL_WEATHER_MISSING)?;
    let start = archive
        .hour_at(cond.time_hours.value)
        .ok_or(crate::errors::REAL_WEATHER_MISSING)?;
    Ok(vec![
        ("weather_plan", Value::Null),
        (
            "weather_archive",
            serde_json::to_value(&archive).map_err(|e| e.to_string())?,
        ),
        ("wind_speed_kmh", json!(start.wind_kmh.round().max(0.0) as u32)),
        (
            "wind_direction_deg",
            json!(start.wind_direction_deg.round().rem_euclid(360.0) as u32),
        ),
        ("season_date", json!(archive.date)),
        ("ambient_c", json!(start.temperature_c.round() as i32)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitbox_championship::format::Template;
    use pitbox_championship::grid::GridRule;
    use pitbox_championship::model::{ChampionshipState, Round, SeasonSettings};
    use pitbox_championship::ruleset::builtin_by_id;

    fn entry(id: &str, player: bool) -> Entry {
        Entry {
            id: id.into(),
            is_player: player,
            driver_name: if player { String::new() } else { format!("Driver {id}") },
            nationality: Some("NZ".into()),
            car_id: "car_a".into(),
            skin: Some("red".into()),
            team_id: None,
            ballast: if player { 5 } else { 10 },
            restrictor: 0,
            ai_level: None,
            aggression: None,
            hand_edited: Vec::new(),
            car_class: None,
            category: None,
            crew: Vec::new(),
            guest: false,
        }
    }

    fn champ(template: Template) -> Championship {
        // A plain Grand Prix is one start here, chained on race day.
        let sessions = match template {
            Template::GrandPrix => template.chained(),
            _ => template.sessions(),
        };
        Championship {
            id: "c".into(),
            name: "c".into(),
            description: String::new(),
            notes: String::new(),
            author: String::new(),
            state: ChampionshipState::Active,
            ruleset_id: "builtin-gp-2025".into(),
            team_ids: Vec::new(),
            settings: SeasonSettings {
                format: sessions.clone(),
                spread: true,
                ..Default::default()
            },
            generator: None,
            source: None,
            rounds: vec![Round {
                id: "r1".into(),
                track_id: "spa".into(),
                track_layout: Some("gp".into()),
                date: None,
                date_note: None,
                name: None,
                overrides: Default::default(),
                weather_seed: 7,
                real_weather: None,
                real_date: None,
                format_overridden: false,
                days: Default::default(),
                sessions,
                event: None,
                teammate_qualifying: None,
                points_factor: None,
            }],
            entries: vec![entry("me", true), entry("a", false), entry("b", false)],
        }
    }

    fn f1() -> Ruleset {
        builtin_by_id("builtin-gp-2025").unwrap()
    }

    fn no_plans(_: &WeatherPlanId) -> Option<WeatherPlan> {
        None
    }

    /// CHAMP§5.3, SESSION§3.3: with no air fixed, a simple weather or a plan
    /// sends the air, track and wind the session screen would suggest for that
    /// weather, hour and season — not a flat 22 °C and the player's wind.
    #[test]
    fn the_air_follows_the_weather_unless_fixed() {
        let mut c = champ(Template::GrandPrix);
        c.rounds[0].date = Some("1991-07-14".into());
        c.settings.conditions.time_hours = 14.0;
        c.settings.conditions.weather = WeatherChoice::Simple {
            weather: "sol_35_rain".into(),
        };
        let base = json!({"wind_speed_kmh": 3});
        let (rain, _) = build_setup(&c, &[], &[], &f1(), 0, 0, base, &no_plans).unwrap();
        let s = weather::implicit_conditions("rain", 14.0, Some("summer"));
        assert_eq!(rain["ambient_c"], s.ambient, "rain at 14:00 in July");
        assert_eq!(rain["road_c"], s.road);
        assert_eq!(rain["wind_speed_kmh"], s.wind_speed_kmh, "not the player's wind");

        c.settings.conditions.ambient_c = Some(30);
        let (fixed, _) = build_setup(&c, &[], &[], &f1(), 0, 0, json!({}), &no_plans).unwrap();
        assert_eq!(fixed["ambient_c"], 30, "a fixed air stays");
        assert_eq!(fixed["road_c"], 30 + s.road - s.ambient, "the track keeps its gap");

        c.settings.conditions.ambient_c = None;
        c.settings.conditions.weather = WeatherChoice::Plan {
            id: "wp-1".into(),
            name: "Storm".into(),
        };
        let storm = |_: &WeatherPlanId| {
            Some(WeatherPlan {
                id: WeatherPlanId("wp-1".into()),
                name: "Storm".into(),
                description: None,
                origin: pitbox_weather::plan::PlanOrigin::PitBox,
                content: pitbox_weather::plan::PlanContent::Fixed(vec![pitbox_weather::plan::WeatherSlot {
                    condition: pitbox_weather::condition::WeatherCondition::Thunderstorm,
                    duration_min: 30,
                }]),
                loop_at_end: false,
                proposed_by: None,
            })
        };
        let (plan, _) = build_setup(&c, &[], &[], &f1(), 0, 0, json!({}), &storm).unwrap();
        let s = weather::implicit_conditions("storm", 14.0, Some("summer"));
        assert_eq!(plan["ambient_c"], s.ambient, "from the plan's first weather");
        assert_eq!(plan["wind_speed_kmh"], s.wind_speed_kmh);
    }

    /// CHAMP§5.3: a rate the championship sets replaces the player's, one it
    /// leaves unset keeps the player's from the session screen.
    #[test]
    fn the_championship_rates_replace_the_players_only_when_set() {
        let mut c = champ(Template::GrandPrix);
        c.settings.conditions.fuel_rate = Some(100);
        c.settings.conditions.tyre_blankets = Some(true);
        let base = json!({"damage": 30, "fuel_rate": 175, "tyre_blankets": false});
        let (setup, _) = build_setup(&c, &[], &[], &f1(), 0, 0, base, &no_plans).unwrap();
        assert_eq!(setup["fuel_rate"], 100, "the championship's fuel");
        assert_eq!(setup["tyre_blankets"], true, "the championship's blankets");
        assert_eq!(setup["damage"], 30, "the player's damage, unset here");
    }

    /// CHAMP§5.3: following the time starts from the real rate, whatever rate
    /// the season or the player holds.
    #[test]
    fn wear_and_fuel_following_the_time_ignore_every_other_rate() {
        let mut c = champ(Template::GrandPrix);
        c.settings.conditions.wear_follows_time = Some(true);
        c.settings.conditions.fuel_rate = Some(50);
        let base = json!({"damage": 30, "fuel_rate": 175, "tyre_wear": 150});
        let (setup, _) = build_setup(&c, &[], &[], &f1(), 0, 0, base, &no_plans).unwrap();
        assert_eq!(setup["fuel_rate"], 100, "not the season's 50");
        assert_eq!(setup["tyre_wear"], 100, "not the player's 150");
        assert_eq!(setup["wear_follows_time"], true, "multiplied by the time from there");
        assert_eq!(setup["damage"], 30, "damage follows nothing");
    }

    /// CHAMP§5.3: an unset track state is Auto, set by the weather, whatever
    /// the player's session screen holds.
    #[test]
    fn an_unset_track_state_is_set_by_the_weather() {
        let c = champ(Template::GrandPrix);
        let base = json!({"grip": 96, "track_state": {"origin": "builtin", "name": "Green"}});
        let (setup, _) = build_setup(&c, &[], &[], &f1(), 0, 0, base, &no_plans).unwrap();
        assert_eq!(setup["track_state"], Value::Null, "the player's state is not kept");
        assert_eq!(setup["grip"], crate::quickdrive::GRIP_WEATHER, "Auto");
    }

    /// DISC§5: the game's penalties are a setting of single sessions only.
    #[test]
    fn a_championship_never_takes_the_games_penalties() {
        let c = champ(Template::GrandPrix);
        let base = json!({"penalties": true, "jump_start_penalty": 2});
        let (setup, _) = build_setup(&c, &[], &[], &f1(), 0, 0, base, &no_plans).unwrap();
        assert_eq!(setup["penalties"], false, "the ruleset judges cuts");
        assert_eq!(setup["jump_start_penalty"], 0, "and jump starts");
    }

    /// CHAMP§2, CHAMP§8.2: a Grand Prix is one Weekend, the game builds the grid
    /// from its qualifying, and the base's own settings are kept.
    #[test]
    fn a_grand_prix_is_one_weekend_on_the_base_settings() {
        let c = champ(Template::GrandPrix);
        let (setup, detail) = build_setup(
            &c,
            &[],
            &[],
            &f1(),
            0,
            0,
            json!({"damage": 30, "abs": "off"}),
            &no_plans,
        )
        .unwrap();
        assert_eq!(setup["session_type"], "race");
        assert_eq!(setup["practice_enabled"], true);
        assert_eq!(setup["qualify_enabled"], true);
        assert_eq!(setup["laps"], 10, "the season's laps");
        assert_eq!(setup["damage"], 30, "the player's own setting kept");
        assert_eq!(setup["start_position"], Value::Null, "the game's grid");
        assert_eq!(setup["player_ballast"], 5);
        assert_eq!(setup["opponents"].as_array().unwrap().len(), 2);
        assert_eq!(setup["opponents"][0]["driver_name"], "Driver a");
        assert_eq!(detail.entries, ["me", "a", "b"], "player first");
        assert_eq!(detail.sessions.len(), 3);
    }

    /// DISC§6.3: a rolling start lengthens the race by its formation lap,
    /// which its result will drop; when the Pit Box app will not run, the start
    /// stays standing and the race keeps its length.
    #[test]
    fn a_rolling_start_adds_its_formation_lap_only_with_the_app() {
        let mut rolling = f1();
        rolling.judged.rolling_start = true;
        let c = champ(Template::GrandPrix);
        let (mut sent, mut detail) = build_setup(&c, &[], &[], &rolling, 0, 0, json!({}), &no_plans).unwrap();
        assert_eq!(sent["laps"], 11, "ten racing laps after the formation lap");
        assert_eq!(detail.formation_laps, 1, "the result will drop it");
        let mut setup: crate::launch::RaceSetup = serde_json::from_value(sent.clone()).unwrap();
        keep_standing_start(&mut detail, &mut setup, &mut sent);
        assert_eq!(setup.laps, 10, "the game runs the race at its length");
        assert_eq!(sent["laps"], 10, "and the journal says so");
        assert_eq!(detail.formation_laps, 0, "the result keeps every lap");
    }

    /// DISC§4.6: the ballast won in the round before goes on top of the
    /// car's own, for the player and the opponents.
    #[test]
    fn a_launch_carries_the_success_ballast() {
        let mut c = champ(Template::GrandPrix);
        let mut second = c.rounds[0].clone();
        second.id = "next".into();
        c.rounds.push(second);
        let results: Vec<ResultLine> = ["a", "me", "b"]
            .iter()
            .enumerate()
            .map(|(i, id)| ResultLine {
                round_id: c.rounds[0].id.clone(),
                session: 2,
                kind: SessionKind::Race,
                entry_id: (*id).into(),
                position: i as u32 + 1,
                laps: 10,
                best_lap_ms: None,
                total_ms: 1,
                dnf: false,
                laps_led: 0,
                lap_ends_ms: Vec::new(),
                second_best_lap_ms: None,
                stage_laps: Vec::new(),
                absent: false,
            })
            .collect();
        let rules = builtin_by_id("builtin-german-touring-1996").unwrap();
        let (setup, _) = build_setup(&c, &results, &[], &rules, 1, 0, json!({}), &no_plans).unwrap();
        assert_eq!(setup["player_ballast"], 5 + 15, "second: 15 kg on its own 5");
        assert_eq!(setup["opponents"][0]["ballast"], 10 + 18, "the winner");
    }

    /// DISC§9.2: a qualifying without a race goes as a Weekend whose one-lap
    /// race the journal maps to nothing — it is never kept.
    #[test]
    fn a_lone_qualifying_is_a_weekend_whose_race_is_not_kept() {
        let c = champ(Template::GrandPrixTwoQualifying);
        let (setup, detail) = build_setup(&c, &[], &[], &f1(), 0, 2, json!({}), &no_plans).unwrap();
        assert_eq!(
            setup["session_type"], "race",
            "the game always ends a Weekend on a race"
        );
        assert_eq!(setup["qualify_enabled"], true);
        assert_eq!(setup["practice_enabled"], false);
        assert_eq!(setup["laps"], 1, "the shortest race there is");
        assert_eq!(
            detail.sessions,
            [(SessionKind::Qualifying, 2)],
            "only the qualifying is kept, named by its rank in the round"
        );
    }

    /// CHAMP§8.3: the second launch of a sprint weekend is a Race whose grid
    /// Pit Box built — the player placed where the rule says.
    #[test]
    fn a_built_grid_sends_the_order_and_the_player_rank() {
        let mut c = champ(Template::Sprint);
        c.rounds[0].sessions[3].grid = Some(GridRule::ReverseStandings);
        let results: Vec<ResultLine> = ["me", "a", "b"]
            .iter()
            .enumerate()
            .map(|(i, id)| ResultLine {
                round_id: "r1".into(),
                session: 2,
                kind: SessionKind::SprintRace,
                entry_id: (*id).into(),
                position: i as u32 + 1,
                laps: 3,
                best_lap_ms: None,
                total_ms: 1000 * i as u64,
                dnf: false,
                laps_led: 0,
                lap_ends_ms: Vec::new(),
                second_best_lap_ms: None,
                stage_laps: Vec::new(),
                absent: false,
            })
            .collect();
        let (setup, detail) = build_setup(&c, &results, &[], &f1(), 0, 3, json!({}), &no_plans).unwrap();
        assert_eq!(setup["qualify_enabled"], false, "a Race, not a Weekend");
        assert_eq!(setup["start_position"], 3, "the sprint winner starts last");
        assert_eq!(detail.entries, ["me", "b", "a"], "reversed");
    }

    /// DISC§9.4: a knockout's second stage is sent only the cars the first
    /// let through; the player, knocked out, still drives — the game needs
    /// their car — and their line is no result.
    #[test]
    fn a_knockout_stage_is_sent_only_the_cars_still_in() {
        let mut c = champ(Template::GrandPrixKnockout);
        c.entries.extend(["c", "d"].map(|id| entry(id, false)));
        let q1: Vec<ResultLine> = ["a", "b", "c", "d", "me"]
            .iter()
            .enumerate()
            .map(|(i, id)| ResultLine {
                round_id: "r1".into(),
                session: 3,
                kind: SessionKind::Qualifying,
                entry_id: (*id).into(),
                position: i as u32 + 1,
                laps: 3,
                best_lap_ms: Some(90_000 + i as u32 * 100),
                total_ms: 0,
                dnf: false,
                laps_led: 0,
                lap_ends_ms: Vec::new(),
                second_best_lap_ms: None,
                stage_laps: Vec::new(),
                absent: false,
            })
            .collect();
        c.rounds[0].sessions[6].grid = Some(GridRule::Knockout { last: 1 });
        let (_, detail) = build_setup(&c, &q1, &[], &f1(), 0, 4, json!({}), &no_plans).unwrap();
        assert_eq!(
            detail.entries,
            ["me", "a", "b", "c"],
            "the first three of five, and the player"
        );
        assert!(
            detail.player_not_starting,
            "the player is out: their Q2 counts for nothing"
        );
        let (_, q1_detail) = build_setup(&c, &[], &[], &f1(), 0, 3, json!({}), &no_plans).unwrap();
        assert_eq!(q1_detail.entries.len(), 5, "Q1: everyone");
        assert!(!q1_detail.player_not_starting);
    }

    /// CHAMP§6.3: each launch is sent on its day of the weekend — a sprint
    /// weekend's first launch the day before the race.
    #[test]
    fn each_launch_is_sent_on_its_day() {
        let mut c = champ(Template::Sprint);
        c.rounds[0].date = Some("1991-04-28".into());
        let (first, _) = build_setup(&c, &[], &[], &f1(), 0, 0, json!({}), &no_plans).unwrap();
        let (second, _) = build_setup(&c, &[], &[], &f1(), 0, 3, json!({}), &no_plans).unwrap();
        assert_eq!(first["season_date"], "1991-04-27", "Saturday");
        assert_eq!(second["season_date"], "1991-04-28", "Sunday, the round's date");
    }

    /// CHAMP§13.1: a plan travels with the launch's derived seed, never fresh.
    #[test]
    fn a_plan_is_sent_with_the_launch_seed() {
        let mut c = champ(Template::Sprint);
        c.settings.conditions.weather = WeatherChoice::Plan {
            id: "wp-1".into(),
            name: "Shower".into(),
        };
        let (first, _) = build_setup(&c, &[], &[], &f1(), 0, 0, json!({}), &no_plans).unwrap();
        let (second, _) = build_setup(&c, &[], &[], &f1(), 0, 3, json!({}), &no_plans).unwrap();
        let seed = |s: &Value| s["weather_plan"]["seed"]["fixed"].as_str().unwrap().to_string();
        assert_eq!(seed(&first), launch_seed(7, 0).to_string());
        assert_ne!(seed(&first), seed(&second), "sprint and race draw apart");
    }

    /// CHAMP§5.5: real weather sends the hours of the launch's own day
    /// (CHAMP§6.3), with the air and the wind of the start hour and the day it
    /// was; the air the championship fixes stays. Without a reading of this
    /// date going back to the first launch's day, the launch is refused.
    #[test]
    fn real_weather_sends_the_hours_and_their_start() {
        use pitbox_weather::archive::{ArchiveHour, WeatherArchive};
        let mut c = champ(Template::Sprint);
        c.settings.conditions.weather = WeatherChoice::Real;
        c.rounds[0].date = Some("1998-08-30".into());
        assert_eq!(
            build_setup(&c, &[], &[], &f1(), 0, 0, json!({}), &no_plans).unwrap_err(),
            crate::errors::REAL_WEATHER_MISSING,
            "never read"
        );
        let hour = |t: f32| ArchiveHour {
            code: Some(61),
            temperature_c: t,
            wind_kmh: 17.6,
            wind_direction_deg: 365.0,
        };
        let mut sunday_alone = WeatherArchive {
            track_id: "spa".into(),
            track_layout: Some("gp".into()),
            date: "1998-08-30".into(),
            days_before: 0,
            hours: (0..24).map(|h| hour(h as f32)).collect(),
        };
        c.rounds[0].real_weather = Some(sunday_alone.clone());
        assert_eq!(
            build_setup(&c, &[], &[], &f1(), 0, 0, json!({}), &no_plans).unwrap_err(),
            crate::errors::REAL_WEATHER_MISSING,
            "the Sprint's Saturday was not read"
        );
        sunday_alone.days_before = 1;
        sunday_alone.hours = (0..48).map(|h| hour(h as f32)).collect();
        c.rounds[0].real_weather = Some(sunday_alone);
        let (sunday, _) = build_setup(&c, &[], &[], &f1(), 0, 3, json!({}), &no_plans).unwrap();
        assert_eq!(
            sunday["weather_archive"]["date"], "1998-08-30",
            "the race plays its own day"
        );
        assert_eq!(sunday["ambient_c"], 38, "Sunday's 14:00, the race's own start");
        let (setup, _) = build_setup(
            &c,
            &[],
            &[],
            &f1(),
            0,
            0,
            json!({"weather_plan": {"id": "x"}}),
            &no_plans,
        )
        .unwrap();
        assert_eq!(
            setup["weather_archive"]["date"], "1998-08-29",
            "the first launch plays Saturday"
        );
        assert_eq!(setup["weather_plan"], Value::Null, "no plan of the base kept");
        assert_eq!(setup["ambient_c"], 11, "the air at Saturday's 11:00 start");
        assert_eq!(setup["wind_speed_kmh"], 18);
        assert_eq!(setup["wind_direction_deg"], 5, "degrees on the compass");
        assert_eq!(setup["season_date"], "1998-08-29", "the sun of that day");
        c.settings.conditions.ambient_c = Some(25);
        let (fixed, _) = build_setup(&c, &[], &[], &f1(), 0, 0, json!({}), &no_plans).unwrap();
        assert_eq!(fixed["ambient_c"], 11, "the real air wins over the championship's");
    }

    /// CHAMP§6, CHAMP§13.1: two starts of one day share its sky — the same
    /// seed, the same real hours — each from its own start hour.
    #[test]
    fn two_starts_of_one_day_share_their_sky() {
        use pitbox_weather::archive::{ArchiveHour, WeatherArchive};
        let mut c = champ(Template::GrandPrix);
        c.rounds[0].sessions[2].start_hours = Some(16.0);
        c.settings.conditions.weather = WeatherChoice::Plan {
            id: "wp-1".into(),
            name: "Shower".into(),
        };
        let (quali, _) = build_setup(&c, &[], &[], &f1(), 0, 0, json!({}), &no_plans).unwrap();
        let (race, detail) = build_setup(&c, &[], &[], &f1(), 0, 2, json!({}), &no_plans).unwrap();
        assert_eq!(quali["weather_plan"], race["weather_plan"], "one sky for the day");
        assert_eq!(race["time_hours"], 16.0, "the race's own start");
        assert_eq!(detail.sessions, [(SessionKind::Race, 2)]);

        c.settings.conditions.weather = WeatherChoice::Real;
        c.rounds[0].date = Some("1998-08-30".into());
        c.rounds[0].real_weather = Some(WeatherArchive {
            track_id: "spa".into(),
            track_layout: Some("gp".into()),
            date: "1998-08-30".into(),
            days_before: 0,
            hours: (0..24)
                .map(|h| ArchiveHour {
                    code: Some(61),
                    temperature_c: h as f32,
                    wind_kmh: 10.0,
                    wind_direction_deg: 90.0,
                })
                .collect(),
        });
        let (quali, _) = build_setup(&c, &[], &[], &f1(), 0, 0, json!({}), &no_plans).unwrap();
        let (race, _) = build_setup(&c, &[], &[], &f1(), 0, 2, json!({}), &no_plans).unwrap();
        assert_eq!(quali["weather_archive"], race["weather_archive"], "the same hours");
        assert_eq!(quali["ambient_c"], 13, "the day's 13:00");
        assert_eq!(race["ambient_c"], 16, "the race's 16:00");
    }

    /// CHAMP§14.4bis: a launch may start at a later session of its own — the
    /// practice passed —, at the hour that session would have started; the
    /// sessions before it are not sent. Nothing starts without a player.
    #[test]
    fn a_launch_may_start_at_a_later_session_of_its_own() {
        let mut c = champ(Template::GrandPrix);
        let (whole, _) = build_setup(&c, &[], &[], &f1(), 0, 0, json!({}), &no_plans).unwrap();
        let (passed, detail) = build_setup(&c, &[], &[], &f1(), 0, 1, json!({}), &no_plans).unwrap();
        assert_eq!(
            detail.sessions,
            [(SessionKind::Qualifying, 1), (SessionKind::Race, 2)],
            "the practice is not sent"
        );
        assert_eq!(passed["practice_enabled"], false);
        assert_eq!(passed["qualify_enabled"], true);
        let hours = |s: &Value| s["time_hours"].as_f64().unwrap();
        let practice = f64::from(c.settings.conditions.practice_min) * whole["time_multiplier"].as_f64().unwrap_or(1.0);
        assert!(
            (hours(&passed) - (hours(&whole) + practice / 60.0)).abs() < 0.01,
            "the qualifying's own hour: {} after {}",
            hours(&passed),
            hours(&whole)
        );
        c.entries.retain(|e| !e.is_player);
        assert_eq!(
            build_setup(&c, &[], &[], &f1(), 0, 0, json!({}), &no_plans).unwrap_err(),
            crate::errors::CHAMPIONSHIP_NO_PLAYER
        );
    }

    /// CHAMP§14.4bis: sent without its qualifying, a race has no grid of the
    /// game's: Pit Box builds it, or the player starts anywhere.
    #[test]
    fn a_race_sent_without_its_qualifying_starts_on_a_grid_pit_box_builds() {
        let c = champ(Template::GrandPrix);
        let (whole, _) = build_setup(&c, &[], &[], &f1(), 0, 0, json!({}), &no_plans).unwrap();
        assert!(whole["start_position"].is_null(), "the game's own grid");
        let (alone, _) = build_setup(&c, &[], &[], &f1(), 0, 2, json!({}), &no_plans).unwrap();
        assert!(alone["start_position"].is_number(), "the standings' grid");
    }
}
