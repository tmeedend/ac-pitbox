//! Reading a Content Manager championship (CHAMP§11): `<name>.champ`, its
//! sidecar `<name>.champ.json`, and an image beside them.
//!
//! The interoperability is one-way: nothing is ever written back to this
//! format. What the two files say is read, compared, and the differences are
//! reported — never settled in silence. The result is a draft (CHAMP§11.8).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::conditions::{ConditionOverrides, SeasonConditions, WeatherChoice};
use crate::format::{LaunchSpec, SessionKind, Template};
use crate::model::{Championship, ChampionshipState, Entry, Round, SeasonSettings};

#[derive(Debug, Deserialize)]
struct ChampFile {
    #[serde(default)]
    name: String,
    #[serde(default)]
    rules: Rules,
    #[serde(default)]
    opponents: Vec<Opponent>,
    #[serde(default)]
    rounds: Vec<ChampRound>,
    #[serde(default, rename = "maxCars")]
    max_cars: Option<u32>,
    #[serde(default, rename = "changedByCm")]
    changed_by_cm: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
struct Rules {
    #[serde(default)]
    practice: u32,
    #[serde(default)]
    qualifying: u32,
    #[serde(default)]
    points: Vec<u32>,
    #[serde(default)]
    penalties: bool,
    #[serde(default)]
    jumpstart: u32,
}

#[derive(Debug, Deserialize)]
struct Opponent {
    #[serde(default)]
    name: String,
    #[serde(default)]
    car: String,
    #[serde(default)]
    skin: Option<String>,
    #[serde(default, rename = "aiLevel")]
    ai_level: Option<f64>,
    #[serde(default, rename = "aiAggression")]
    ai_aggression: Option<f64>,
    #[serde(default)]
    ballast: Option<f64>,
    #[serde(default)]
    restrictor: Option<f64>,
    #[serde(default)]
    nationality: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ChampRound {
    #[serde(default)]
    track: String,
    #[serde(default)]
    laps: Option<u32>,
    #[serde(default)]
    surface: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
struct Sidecar {
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    author: Option<String>,
    #[serde(default, rename = "previewCrop")]
    preview_crop: Option<String>,
    #[serde(default)]
    rounds: Vec<SidecarRound>,
    #[serde(default, rename = "raceGridData")]
    race_grid_data: Option<String>,
    #[serde(default, rename = "timeMultiplier")]
    time_multiplier: Option<f64>,
    #[serde(default)]
    difficulty: Option<String>,
    #[serde(default, rename = "championshipRankingGoal")]
    ranking_goal: Option<u32>,
    #[serde(default, rename = "pointsForBestLap")]
    points_for_best_lap: Option<u32>,
    #[serde(default, rename = "pointsForPolePosition")]
    points_for_pole: Option<u32>,
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    version: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SidecarRound {
    #[serde(default)]
    track: String,
    #[serde(default)]
    time: Option<u32>,
    #[serde(default)]
    temperature: Option<f64>,
    #[serde(default)]
    laps: Option<u32>,
    /// A weather folder; never the `.champ`'s integer, which indexes the
    /// author's installed weathers (CHAMP§11.4).
    #[serde(default)]
    weather: Option<String>,
    #[serde(default)]
    description: Option<String>,
}

/// What the library knows, for resolving references (CHAMP§11.3, CHAMP§11.5).
pub trait ImportLibrary {
    /// The layouts of a track (empty for a track without any), or `None` when
    /// the track is not in the library.
    fn track_layouts(&self, id: &str) -> Option<Vec<String>>;
    fn has_car(&self, id: &str) -> bool;
    /// The library's country for what an author wrote, or `None`.
    fn country(&self, raw: &str) -> Option<String>;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoundNote {
    /// 0-based.
    pub round: usize,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Discrepancy {
    pub round: usize,
    pub champ: String,
    pub sidecar: String,
}

/// What the import report shows (CHAMP§11.8). Nothing in it was corrected.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ImportReport {
    pub tracks_missing: Vec<RoundNote>,
    pub cars_missing: Vec<String>,
    pub discrepancies: Vec<Discrepancy>,
    pub nationalities_unresolved: Vec<String>,
    pub weather_unknown: Vec<RoundNote>,
    /// `.champ` and sidecar disagree on the number of rounds: the sidecar's
    /// are read, up to the `.champ`'s count.
    pub round_counts: Option<(usize, usize)>,
    pub no_sidecar: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Imported {
    pub championship: Championship,
    /// The scale as read, never normalised (CHAMP§9.2).
    pub points: Vec<u32>,
    pub pole_points: u32,
    pub fastest_lap_points: u32,
    /// `x,y,w,h` on the image (CHAMP§11.2, deduced from the corpus).
    pub crop: Option<[u32; 4]>,
    pub report: ImportReport,
}

/// The most frequent value, the first seen on a tie.
fn most_common<T: Clone + PartialEq>(values: &[T]) -> Option<T> {
    let mut best: Option<(&T, usize)> = None;
    for v in values {
        let n = values.iter().filter(|x| *x == v).count();
        if best.is_none_or(|(_, m)| n > m) {
            best = Some((v, n));
        }
    }
    best.map(|(v, _)| v.clone())
}

/// A `.champ` track string, resolved against the library only: `a-b` is
/// track `a-b`, else the first split where `a` is a track with layout `b`.
/// Never cut blindly — track ids contain dashes (CHAMP§11.3).
fn resolve_champ_track(raw: &str, lib: &dyn ImportLibrary) -> Option<(String, Option<String>)> {
    if lib.track_layouts(raw).is_some() {
        return Some((raw.to_string(), None));
    }
    raw.match_indices('-').find_map(|(i, _)| {
        let (track, layout) = (&raw[..i], &raw[i + 1..]);
        lib.track_layouts(track)
            .filter(|layouts| layouts.iter().any(|l| l.eq_ignore_ascii_case(layout)))
            .map(|_| (track.to_string(), Some(layout.to_string())))
    })
}

fn split_sidecar_track(raw: &str) -> (String, Option<String>) {
    match raw.split_once('/') {
        Some((t, l)) if !l.is_empty() => (t.to_string(), Some(l.to_string())),
        _ => (raw.trim_end_matches('/').to_string(), None),
    }
}

fn parse_crop(raw: &str) -> Option<[u32; 4]> {
    let v: Vec<u32> = raw.split(',').map(|p| p.trim().parse().ok()).collect::<Option<_>>()?;
    <[u32; 4]>::try_from(v).ok()
}

/// One round as the two files describe it, the sidecar first.
struct ReadRound {
    track: (String, Option<String>),
    laps: Option<u32>,
    weather: Option<WeatherChoice>,
    time: Option<u32>,
    temperature: Option<i32>,
    name: Option<String>,
}

/// Round `i`: the sidecar is authoritative (CHAMP§11.2), what the `.champ`
/// says otherwise goes to the report.
fn read_round(
    i: usize,
    c: &ChampRound,
    s: Option<&SidecarRound>,
    lib: &dyn ImportLibrary,
    report: &mut ImportReport,
) -> ReadRound {
    let track = match s.filter(|s| !s.track.is_empty()) {
        Some(s) => {
            let parsed = split_sidecar_track(&s.track);
            let joined = match &parsed.1 {
                Some(l) => format!("{}-{l}", parsed.0),
                None => parsed.0.clone(),
            };
            if !joined.eq_ignore_ascii_case(&c.track) {
                report.discrepancies.push(Discrepancy {
                    round: i,
                    champ: c.track.clone(),
                    sidecar: s.track.clone(),
                });
            }
            parsed
        }
        None => resolve_champ_track(&c.track, lib).unwrap_or((c.track.clone(), None)),
    };
    if lib.track_layouts(&track.0).is_none() {
        report.tracks_missing.push(RoundNote {
            round: i,
            value: match &track.1 {
                Some(l) => format!("{}/{l}", track.0),
                None => track.0.clone(),
            },
        });
    }
    let weather = s.and_then(|s| s.weather.clone()).and_then(|w| {
        if w.is_empty() || w.starts_with('*') {
            report.weather_unknown.push(RoundNote { round: i, value: w });
            None
        } else {
            Some(WeatherChoice::Simple { weather: w })
        }
    });
    if let (Some(a), Some(b)) = (c.laps, s.and_then(|s| s.laps)) {
        if a != b {
            report.discrepancies.push(Discrepancy {
                round: i,
                champ: format!("{a} laps"),
                sidecar: format!("{b} laps"),
            });
        }
    }
    ReadRound {
        track,
        laps: s.and_then(|s| s.laps).or(c.laps),
        weather,
        time: s.and_then(|s| s.time),
        temperature: s.and_then(|s| s.temperature).map(|t| t.round() as i32),
        name: s.and_then(|s| s.description.clone()).filter(|d| !d.trim().is_empty()),
    }
}

fn hours(seconds: u32) -> f32 {
    seconds as f32 / 3600.0
}

/// What most rounds say becomes the season's; the others override it
/// (CHAMP§5.4 — the corpus is uniform, a season value is the honest read).
fn season_conditions(read: &[ReadRound], rules: &Rules, side: &Sidecar) -> SeasonConditions {
    let laps: Vec<u32> = read.iter().filter_map(|r| r.laps).collect();
    let weathers: Vec<WeatherChoice> = read.iter().filter_map(|r| r.weather.clone()).collect();
    let times: Vec<u32> = read.iter().filter_map(|r| r.time).collect();
    let temps: Vec<i32> = read.iter().filter_map(|r| r.temperature).collect();
    let defaults = SeasonConditions::default();
    let minutes = |m: u32, default: u32| if m > 0 { m } else { default };
    SeasonConditions {
        practice_min: minutes(rules.practice, defaults.practice_min),
        qualifying_min: minutes(rules.qualifying, defaults.qualifying_min),
        race_laps: most_common(&laps).unwrap_or(defaults.race_laps),
        weather: most_common(&weathers).unwrap_or(defaults.weather.clone()),
        time_hours: most_common(&times).map_or(defaults.time_hours, hours),
        ambient_c: most_common(&temps),
        road_c: None,
        track_state: None,
        // 0 is "not set", never a stopped clock (CHAMP§11.7).
        time_multiplier: side.time_multiplier.filter(|m| *m > 0.0).map(|m| m.round() as u32),
        weather_minutes: None,
        wear_follows_time: None,
        // Not read from the import: the player's own rates go (CHAMP§5.3).
        damage: None,
        fuel_rate: None,
        tyre_wear: None,
        tyre_blankets: None,
    }
}

/// CM's rules: no practice or no qualifying minutes, no such session.
fn format_of(rules: &Rules) -> Vec<LaunchSpec> {
    let mut sessions = Vec::new();
    if rules.practice > 0 {
        sessions.push(SessionKind::Practice);
    }
    if rules.qualifying > 0 {
        sessions.push(SessionKind::Qualifying);
    }
    sessions.push(SessionKind::Race);
    if sessions.len() == 3 {
        return Template::GrandPrix.launches();
    }
    vec![LaunchSpec {
        sessions: sessions
            .into_iter()
            .map(|kind| crate::model::Session {
                kind,
                duration: None,
                grid: None,
            })
            .collect(),
    }]
}

/// What a round says beyond the season's.
fn overrides_of(r: &ReadRound, season: &SeasonConditions) -> ConditionOverrides {
    ConditionOverrides {
        race_laps: r.laps.filter(|l| *l != season.race_laps),
        weather: r.weather.clone().filter(|w| *w != season.weather),
        time_hours: r.time.map(hours).filter(|t| *t != season.time_hours),
        ambient_c: r.temperature.filter(|t| Some(*t) != season.ambient_c),
        ..Default::default()
    }
}

/// The rounds, each on the season's weekend with what it says beyond the season.
fn rounds_of(
    read: &[ReadRound],
    season: &SeasonConditions,
    format: &[LaunchSpec],
    new_id: &mut dyn FnMut() -> String,
    new_seed: &mut dyn FnMut() -> u64,
) -> Vec<Round> {
    read.iter()
        .map(|r| Round {
            id: new_id(),
            track_id: r.track.0.clone(),
            track_layout: r.track.1.clone(),
            date: None,
            date_note: None,
            name: r.name.clone(),
            overrides: overrides_of(r, season),
            weather_seed: new_seed(),
            real_weather: None,
            format_overridden: false,
            launches: format.iter().map(|l| l.to_launch()).collect(),
        })
        .collect()
}

/// Entry `i`; the first is the player, as in Content Manager.
fn entry_of(i: usize, o: &Opponent, id: String, lib: &dyn ImportLibrary, report: &mut ImportReport) -> Entry {
    if !o.car.is_empty() && !lib.has_car(&o.car) && !report.cars_missing.contains(&o.car) {
        report.cars_missing.push(o.car.clone());
    }
    let nationality = o.nationality.clone().filter(|n| !n.trim().is_empty());
    if let Some(n) = &nationality {
        if lib.country(n).is_none() && !report.nationalities_unresolved.contains(n) {
            report.nationalities_unresolved.push(n.clone());
        }
    }
    let num = |v: Option<f64>| v.map(|x| x.max(0.0).round() as u32);
    Entry {
        id,
        is_player: i == 0,
        driver_name: if i == 0 { String::new() } else { o.name.clone() },
        nationality,
        car_id: o.car.clone(),
        skin: o.skin.clone().filter(|s| !s.is_empty()),
        team_id: None,
        ballast: num(o.ballast).unwrap_or(0),
        restrictor: num(o.restrictor).unwrap_or(0),
        ai_level: num(o.ai_level),
        aggression: num(o.ai_aggression),
        hand_edited: Vec::new(),
    }
}

/// What is kept without effect on the model (CHAMP§11.7).
fn source_of(champ: &ChampFile, side: &Sidecar, file_stem: &str) -> Value {
    let mut source = serde_json::Map::new();
    source.insert("file".into(), Value::String(file_stem.to_string()));
    let mut put = |k: &str, v: Option<Value>| {
        if let Some(v) = v {
            source.insert(k.into(), v);
        }
    };
    put("maxCars", champ.max_cars.map(Value::from));
    put("changedByCm", champ.changed_by_cm.map(Value::from));
    put("difficulty", side.difficulty.clone().map(Value::from));
    put("championshipRankingGoal", side.ranking_goal.map(Value::from));
    put("code", side.code.clone().map(Value::from));
    put("version", side.version.clone().map(Value::from));
    let surfaces: Vec<Value> = champ
        .rounds
        .iter()
        .map(|r| r.surface.map_or(Value::Null, Value::from))
        .collect();
    put("surfaces", Some(Value::from(surfaces)));
    Value::Object(source)
}

fn parse_json<T: serde::de::DeserializeOwned>(text: &str, what: &str) -> Result<T, String> {
    serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("{what}: {e}"))
}

/// Reads a championship. `file_stem` names it when the `.champ` has no name;
/// `new_id` and `new_seed` draw the ids and the rounds' weather seeds.
pub fn import(
    champ_json: &str,
    sidecar_json: Option<&str>,
    file_stem: &str,
    lib: &dyn ImportLibrary,
    new_id: &mut dyn FnMut() -> String,
    new_seed: &mut dyn FnMut() -> u64,
) -> Result<Imported, String> {
    let champ: ChampFile = parse_json(champ_json, ".champ")?;
    let sidecar: Option<Sidecar> = sidecar_json.map(|s| parse_json(s, ".champ.json")).transpose()?;
    let mut report = ImportReport {
        no_sidecar: sidecar.is_none(),
        ..Default::default()
    };
    let side = sidecar.unwrap_or_default();
    if !report.no_sidecar && side.rounds.len() != champ.rounds.len() {
        report.round_counts = Some((champ.rounds.len(), side.rounds.len()));
    }

    let read: Vec<ReadRound> = champ
        .rounds
        .iter()
        .enumerate()
        .map(|(i, c)| read_round(i, c, side.rounds.get(i), lib, &mut report))
        .collect();
    let conditions = season_conditions(&read, &champ.rules, &side);
    let format = format_of(&champ.rules);
    let rounds = rounds_of(&read, &conditions, &format, new_id, new_seed);
    let entries: Vec<Entry> = champ
        .opponents
        .iter()
        .enumerate()
        .map(|(i, o)| entry_of(i, o, new_id(), lib, &mut report))
        .collect();
    // `raceGridData` is JSON inside a string, or null (CHAMP§11.6).
    let generator = side
        .race_grid_data
        .as_deref()
        .map(|g| serde_json::from_str::<Value>(g).unwrap_or_else(|_| Value::String(g.to_string())));
    let name = match champ.name.trim() {
        "" => file_stem.to_string(),
        _ => champ.name.clone(),
    };
    let championship = Championship {
        id: new_id(),
        name,
        description: side.description.clone().unwrap_or_default(),
        notes: String::new(),
        author: side.author.clone().unwrap_or_default(),
        state: ChampionshipState::Draft,
        ruleset_id: String::new(),
        team_ids: Vec::new(),
        settings: SeasonSettings {
            format,
            conditions,
            penalties: champ.rules.penalties,
            jump_start: champ.rules.jumpstart,
            ..SeasonSettings::default()
        },
        generator,
        source: Some(source_of(&champ, &side, file_stem)),
        rounds,
        entries,
    };
    Ok(Imported {
        championship,
        points: champ.rules.points,
        pole_points: side.points_for_pole.unwrap_or(0),
        fastest_lap_points: side.points_for_best_lap.unwrap_or(0),
        crop: side.preview_crop.as_deref().and_then(parse_crop),
        report,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Lib;
    impl ImportLibrary for Lib {
        fn track_layouts(&self, id: &str) -> Option<Vec<String>> {
            match id {
                "monaco_1966" => Some(vec![]),
                "mt-tremblant_69" => Some(vec!["gp".into()]),
                "watkins_f3ct" => Some(vec!["watkins_gp".into()]),
                _ => None,
            }
        }
        fn has_car(&self, id: &str) -> bool {
            id == "car_a"
        }
        fn country(&self, raw: &str) -> Option<String> {
            match raw {
                "NZ" | "New Zealand" => Some("New Zealand".into()),
                "ita" => Some("Italy".into()),
                _ => None,
            }
        }
    }

    /// A season shaped like the corpus (CHAMP§11.1): uniform hour and
    /// temperature, one round with another weather, a `.champ` and a sidecar
    /// that disagree on one track.
    const CHAMP: &str = r#"{
      "name": "Season of a test",
      "rules": {"practice": 30, "qualifying": 15, "points": [9, 6, 4, 3, 2, 1, 0, 0], "penalties": false, "jumpstart": 0},
      "opponents": [
        {"name": "PLAYER", "car": "car_a", "skin": "2"},
        {"name": "Driver One", "car": "car_a", "skin": "11", "aiLevel": 95.0, "nationality": "NZ"},
        {"name": "Driver Two", "car": "car_b", "skin": "x", "aiAggression": 100.0, "ballast": 12.0, "restrictor": 2.0, "nationality": "Scotland"}
      ],
      "rounds": [
        {"track": "monaco_1966", "laps": 10, "weather": 9, "surface": 5},
        {"track": "mt-tremblant_69-gp", "laps": 10, "weather": 9, "surface": 5},
        {"track": "prince_george-dry", "laps": 8, "weather": 9, "surface": 4}
      ],
      "maxCars": 24,
      "changedByCm": true
    }"#;

    const SIDECAR: &str = r#"{
      "championshipRankingGoal": 5,
      "difficulty": "Average",
      "timeMultiplier": 0,
      "author": "An author",
      "previewCrop": "222,0,575,575",
      "rounds": [
        {"track": "monaco_1966", "time": 46800, "temperature": 18.0, "laps": 10, "weather": "sol_02_few_clouds"},
        {"track": "mt-tremblant_69/gp", "time": 46800, "temperature": 18.0, "laps": 10, "weather": "sol_02_few_clouds"},
        {"track": "prince_george", "time": 46800, "temperature": 18.0, "laps": 8, "weather": "*7"}
      ],
      "raceGridData": "{\"ModeId\":\"same_brand_class\",\"OpponentsNumber\":19}",
      "description": "A description."
    }"#;

    fn run(champ: &str, sidecar: Option<&str>) -> Imported {
        let mut n = 0;
        let mut seed = 0;
        import(
            champ,
            sidecar,
            "file",
            &Lib,
            &mut || {
                n += 1;
                format!("id{n}")
            },
            &mut || {
                seed += 1;
                seed
            },
        )
        .expect("reads")
    }

    /// CHAMP§11.2, CHAMP§11.3: the sidecar is authoritative and its `/` separates
    /// the layout; a disagreement with the `.champ` is reported, not settled.
    #[test]
    fn the_sidecar_is_authoritative_and_disagreements_are_reported() {
        let i = run(CHAMP, Some(SIDECAR));
        let r = &i.championship.rounds;
        assert_eq!(
            (r[1].track_id.as_str(), r[1].track_layout.as_deref()),
            ("mt-tremblant_69", Some("gp")),
            "a dash inside the track id"
        );
        assert_eq!(i.report.discrepancies.len(), 1, "{:?}", i.report.discrepancies);
        assert_eq!(i.report.discrepancies[0].champ, "prince_george-dry");
        assert_eq!(i.report.tracks_missing.len(), 1, "prince_george is not installed");
        assert_eq!(i.championship.state, ChampionshipState::Draft, "an import is a draft");
    }

    /// Without a sidecar the `.champ`'s string is resolved against the
    /// library, never cut blindly.
    #[test]
    fn without_a_sidecar_tracks_are_resolved_against_the_library() {
        let i = run(CHAMP, None);
        let r = &i.championship.rounds;
        assert_eq!(r[1].track_id, "mt-tremblant_69");
        assert_eq!(r[1].track_layout.as_deref(), Some("gp"));
        assert_eq!(r[2].track_id, "prince_george-dry", "unknown: kept whole");
        assert_eq!(r[2].track_layout, None);
        assert!(i.report.no_sidecar);
    }

    /// CHAMP§5.4, CHAMP§11.4, CHAMP§11.7: what all rounds share is the season's; the
    /// weather integer is ignored; `timeMultiplier: 0` is not set.
    #[test]
    fn uniform_conditions_become_the_season_and_the_rest_overrides() {
        let i = run(CHAMP, Some(SIDECAR));
        let s = &i.championship.settings.conditions;
        assert_eq!(s.time_hours, 13.0);
        assert_eq!(s.ambient_c, Some(18));
        assert_eq!(
            s.weather,
            WeatherChoice::Simple {
                weather: "sol_02_few_clouds".into()
            }
        );
        assert_eq!(s.time_multiplier, None, "0 is not set");
        assert_eq!(s.race_laps, 10);
        let r = &i.championship.rounds;
        assert!(r[0].overrides.is_empty(), "the first round inherits everything");
        assert_eq!(r[2].overrides.race_laps, Some(8), "its own laps");
        assert_eq!(r[2].overrides.weather, None, "an unknown weather takes the season's");
        assert_eq!(
            i.report.weather_unknown,
            vec![RoundNote {
                round: 2,
                value: "*7".into()
            }]
        );
    }

    /// CHAMP§9.2, CHAMP§11.5, CHAMP§11.6, CHAMP§11.7: the scale kept as read, nationalities
    /// kept as written, the generator parsed, the rest kept without effect.
    #[test]
    fn entries_scale_and_generator_are_kept_as_read() {
        let i = run(CHAMP, Some(SIDECAR));
        assert_eq!(i.points, vec![9, 6, 4, 3, 2, 1, 0, 0], "never normalised");
        let e = &i.championship.entries;
        assert!(e[0].is_player && e[0].driver_name.is_empty(), "the first is the player");
        assert_eq!(e[1].nationality.as_deref(), Some("NZ"), "kept as written");
        assert_eq!(e[2].ballast, 12);
        assert_eq!(e[2].aggression, Some(100));
        assert_eq!(i.report.nationalities_unresolved, vec!["Scotland".to_string()]);
        assert_eq!(i.report.cars_missing, vec!["car_b".to_string()]);
        assert_eq!(i.championship.generator.as_ref().unwrap()["ModeId"], "same_brand_class");
        assert_eq!(
            i.championship.source.as_ref().unwrap()["maxCars"],
            24,
            "a capacity, kept"
        );
        assert_eq!(i.crop, Some([222, 0, 575, 575]));
        assert_eq!(
            i.championship.name, "Season of a test",
            "the name inside, not the file's"
        );
        let kinds: Vec<SessionKind> = i.championship.settings.format[0]
            .sessions
            .iter()
            .map(|s| s.kind)
            .collect();
        assert_eq!(
            kinds,
            [SessionKind::Practice, SessionKind::Qualifying, SessionKind::Race]
        );
    }

    /// The whole downloaded corpus reads, when it is at hand: set
    /// `PITBOX_CHAMP_CORPUS` to a folder of `.champ` files. Not in the
    /// repository (other authors' work), so CI skips the walk.
    #[test]
    fn the_downloaded_corpus_reads() {
        let Ok(dir) = std::env::var("PITBOX_CHAMP_CORPUS") else {
            return;
        };
        let mut stack = vec![std::path::PathBuf::from(dir)];
        let mut read = 0;
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "champ") {
                    let champ = std::fs::read_to_string(&p).unwrap();
                    let sidecar = std::fs::read_to_string(p.with_extension("champ.json")).ok();
                    let i = run(&champ, sidecar.as_deref());
                    assert!(!i.championship.rounds.is_empty(), "{}", p.display());
                    read += 1;
                }
            }
        }
        assert!(read > 0, "no .champ found");
    }
}
