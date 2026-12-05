//! Météo simplifiée à dégradé gracieux (SESSION§3.3). L'utilisateur choisit une
//! **intention** (Beau, Pluie…) ; l'app la traduit dans le meilleur dossier
//! météo disponible selon la stack détectée (SOL riche → vanilla limité), avec
//! **température implicite** (jamais saisie). Périmètre v1 : météo statique.
//!
//! `context`: what the weather plans of docs/SPEC-meteo.md are validated
//! against, read from the install. `plans`: their storage, and their
//! compilation into a launch. `pure`: the plans of Pure, read in place.
//! `now`: the real weather at a track right now, for the Live mode.

pub mod archive;
pub mod context;
pub mod laptime;
pub mod now;
pub mod plans;
pub mod pure;
pub mod pure_session;

use std::collections::BTreeSet;

use serde::Serialize;

use pitbox_weather::condition::{ConditionFamily, WeatherCondition, DISPLAY_ORDER};
use pitbox_weather::preset::PresetWeather;

use crate::config::AppConfig;

#[derive(Debug, Clone, Serialize)]
pub struct WeatherStack {
    pub csp: bool,
    pub sol: bool,
    pub vanilla: bool,
}

pub fn detect_stack(cfg: &AppConfig) -> WeatherStack {
    let Some(ac) = &cfg.ac_install_path else {
        return WeatherStack {
            csp: false,
            sol: false,
            vanilla: false,
        };
    };
    let csp = ac.join("dwrite.dll").is_file() || ac.join("extension").is_dir();
    let weather_dir = ac.join("content").join("weather");
    let mut sol = false;
    let mut vanilla = false;
    if let Ok(entries) = std::fs::read_dir(&weather_dir) {
        for e in entries.flatten() {
            if !e.path().is_dir() {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_lowercase();
            if name.starts_with("sol_") {
                sol = true;
            } else if name.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                vanilla = true;
            }
        }
    }
    WeatherStack { csp, sol, vanilla }
}

/// Une intention météo et sa résolution pour l'install courante.
#[derive(Debug, Clone, Serialize)]
pub struct WeatherOption {
    pub id: String,
    pub label: String,
    pub available: bool,
    /// Dossier météo retenu (WeatherId du preset Quick Drive), si disponible.
    pub weather: Option<String>,
    /// Backend retenu, ex. "via SOL".
    pub backend: Option<String>,
    /// Raison de l'indisponibilité, le cas échéant.
    pub reason: Option<String>,
    /// La pluie est-elle impliquée (nécessite CSP pour le rendu) ?
    pub wet: bool,
}

struct Intent {
    id: &'static str,
    label: &'static str,
    /// What the tile sends when CSP is there: a condition, played by the
    /// controller CM picks for fixed weather (METEO§3.1, METEO§9.1).
    condition: WeatherCondition,
    sol: &'static [&'static str],
    vanilla: &'static [&'static str],
    wet: bool,
}

const INTENTS: &[Intent] = &[
    Intent {
        id: "clear",
        label: "Beau",
        condition: WeatherCondition::Clear,
        sol: &["sol_01_clear", "sol_00_no_clouds"],
        vanilla: &["3_clear", "4_mid_clear"],
        wet: false,
    },
    Intent {
        id: "few_clouds",
        label: "Quelques nuages",
        condition: WeatherCondition::FewClouds,
        sol: &["sol_02_few_clouds", "sol_03_scattered_clouds"],
        vanilla: &["5_light_clouds", "4_mid_clear"],
        wet: false,
    },
    Intent {
        id: "overcast",
        label: "Couvert",
        condition: WeatherCondition::OvercastClouds,
        sol: &["sol_06_overcast", "sol_05_broken_clouds"],
        vanilla: &["7_heavy_clouds", "6_mid_clouds"],
        wet: false,
    },
    Intent {
        id: "fog",
        label: "Brouillard",
        condition: WeatherCondition::Fog,
        sol: &["sol_12_fog", "sol_11_mist"],
        vanilla: &["1_heavy_fog", "2_light_fog"],
        wet: false,
    },
    Intent {
        id: "light_rain",
        label: "Pluie légère",
        condition: WeatherCondition::LightRain,
        sol: &["sol_34_light_rain", "sol_31_light_drizzle"],
        vanilla: &[],
        wet: true,
    },
    Intent {
        id: "rain",
        label: "Pluie",
        condition: WeatherCondition::Rain,
        sol: &["sol_35_rain", "sol_36_heavy_rain"],
        vanilla: &[],
        wet: true,
    },
    Intent {
        id: "storm",
        label: "Orage",
        condition: WeatherCondition::Thunderstorm,
        sol: &["sol_42_thunderstorm", "sol_43_heavy_thunderstorm"],
        vanilla: &[],
        wet: true,
    },
    Intent {
        id: "snow",
        label: "Neige",
        condition: WeatherCondition::Snow,
        sol: &["sol_51_light_snow", "sol_52_snow", "sol_53_heavy_snow"],
        vanilla: &[],
        wet: true,
    },
];

fn installed_weathers(cfg: &AppConfig) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    if let Some(ac) = &cfg.ac_install_path {
        if let Ok(entries) = std::fs::read_dir(ac.join("content").join("weather")) {
            for e in entries.flatten() {
                if e.path().is_dir() {
                    if let Some(n) = e.file_name().to_str() {
                        set.insert(n.to_string());
                    }
                }
            }
        }
    }
    set
}

pub fn options(cfg: &AppConfig) -> Vec<WeatherOption> {
    let stack = detect_stack(cfg);
    let installed = installed_weathers(cfg);
    let pick = |cands: &[&str]| cands.iter().find(|c| installed.contains(**c)).map(|s| s.to_string());

    INTENTS
        .iter()
        .map(|it| {
            // With CSP, a tile is a condition (METEO§9.1): CSP plays any of
            // them whatever weather folders are installed, and CM picks the
            // folder it writes in race.ini itself.
            if stack.csp {
                return WeatherOption {
                    id: it.id.to_string(),
                    label: it.label.to_string(),
                    available: true,
                    weather: Some(PresetWeather::Static(it.condition).to_weather_id()),
                    backend: Some("CSP".to_string()),
                    reason: None,
                    wet: it.condition.is_precipitation(),
                };
            }
            let sol_pick = pick(it.sol);
            let vanilla_pick = pick(it.vanilla);
            let (weather, backend, available, reason) = if let Some(w) = sol_pick {
                (Some(w), Some("via SOL".to_string()), true, None)
            } else if let Some(w) = vanilla_pick {
                (Some(w), Some("Standard".to_string()), true, None)
            } else {
                let reason = if it.wet {
                    "Nécessite SOL (+ CSP) pour les précipitations".to_string()
                } else {
                    "Aucune météo correspondante installée".to_string()
                };
                (None, None, false, Some(reason))
            };
            // Pluie/neige nécessitent CSP pour le rendu, même via SOL.
            let (available, reason) = if it.wet && available && !stack.csp {
                (
                    false,
                    Some("Nécessite CSP pour le rendu des précipitations".to_string()),
                )
            } else {
                (available, reason)
            };
            WeatherOption {
                id: it.id.to_string(),
                label: it.label.to_string(),
                available,
                weather,
                backend,
                reason,
                wet: it.wet,
            }
        })
        .collect()
}

/// One condition of the full list behind the tiles (METEO§9.1).
#[derive(Debug, Clone, Serialize)]
pub struct ConditionChoice {
    pub condition: WeatherCondition,
    pub family: ConditionFamily,
    /// The preset's `WeatherId`: `*<ac.WeatherType>`.
    pub weather: String,
    /// Something falls: RainFX matters.
    pub wet: bool,
}

/// Every condition CSP knows, in the screen's order — empty without CSP,
/// which is what plays them (METEO§9.1).
pub fn condition_choices(cfg: &AppConfig) -> Vec<ConditionChoice> {
    if !detect_stack(cfg).csp {
        return Vec::new();
    }
    DISPLAY_ORDER
        .iter()
        .map(|(condition, family)| ConditionChoice {
            condition: *condition,
            family: *family,
            weather: PresetWeather::Static(*condition).to_weather_id(),
            wet: condition.is_precipitation(),
        })
        .collect()
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct ImplicitConditions {
    pub ambient: i32,
    pub road: i32,
    /// Vent implicite (SESSION§3.3) : suit la météo au même titre que la
    /// température, jamais réglé manuellement en v1.
    pub wind_speed_kmh: u32,
    pub wind_direction_deg: u32,
}

/// Écart de température (°C) associé à une saison (SESSION§3.3), appliqué à la base
/// horaire de l'intention météo. `None`/inconnu = pas d'ajustement (comportement
/// historique, saison non choisie).
fn season_delta(season: Option<&str>) -> i32 {
    match season {
        Some("spring") => 0,
        Some("summer") => 7,
        Some("autumn") => -4,
        Some("winter") => -14,
        _ => 0,
    }
}

/// Température + vent implicites (SESSION§3.3) déduits de l'intention + l'heure +
/// la saison optionnelle (SESSION§3.3). Sert de **valeur recommandée** — l'écran de
/// session la propose et permet ensuite à l'utilisateur de la corriger à la main.
pub fn implicit_conditions(intent_id: &str, hour: f32, season: Option<&str>) -> ImplicitConditions {
    // (ambient de référence à ~14h, écart piste-air, vent de base, direction) par intention.
    let (base, road_delta, wind_speed, wind_dir) = match intent_id {
        "clear" => (26, 9, 6, 250),
        "few_clouds" => (24, 6, 9, 260),
        "overcast" => (20, 3, 14, 280),
        "fog" => (14, 2, 3, 200),
        "light_rain" => (17, 1, 16, 300),
        "rain" => (15, 1, 22, 310),
        "storm" => (16, 1, 48, 320),
        "snow" => (-2, 0, 12, 290),
        _ => (22, 5, 10, 270),
    };
    // Refroidissement aux heures extrêmes (matin/soir).
    let adj = (-0.7 * (hour - 14.0).abs()).round() as i32;
    // Plage élargie sous zéro (hiver) : les bornes 5/42 d'origine empêchaient un
    // hiver crédible (neige incluse) de descendre sous 5°C.
    let ambient = (base + season_delta(season) + adj).clamp(-10, 42);
    ImplicitConditions {
        ambient,
        road: ambient + road_delta,
        wind_speed_kmh: wind_speed,
        wind_direction_deg: wind_dir,
    }
}

/// The tile a simple weather stands for — a folder of the table, a tile's
/// condition or any condition of CSP —, for [`implicit_conditions`]; `None`
/// for a folder the table does not know (an imported season's).
pub fn tile_of_weather(weather: &str) -> Option<&'static str> {
    if let Some(it) = INTENTS
        .iter()
        .find(|it| it.sol.contains(&weather) || it.vanilla.contains(&weather))
    {
        return Some(it.id);
    }
    pitbox_weather::condition::ALL
        .into_iter()
        .find(|c| PresetWeather::Static(*c).to_weather_id() == weather)
        .map(tile_of_condition)
}

/// Whether a simple weather rains or snows, by its tile; `None` for a folder
/// the table does not know.
pub fn is_wet(weather: &str) -> Option<bool> {
    let tile = tile_of_weather(weather)?;
    INTENTS.iter().find(|it| it.id == tile).map(|it| it.wet)
}

/// Which simple tile a condition, or a generated plan's intent, stands for
/// (METEO§9.1): `src/lib/weather/tiles.json`, read by the session screen as
/// well, so that both suggest the same air for the same weather.
#[derive(serde::Deserialize)]
struct Tiles {
    conditions: std::collections::BTreeMap<String, Vec<WeatherCondition>>,
    /// By the intent's name in a plan file (`dry`, `wet`…).
    plan_intents: std::collections::BTreeMap<String, String>,
}

fn tiles() -> &'static Tiles {
    static TILES: std::sync::OnceLock<Tiles> = std::sync::OnceLock::new();
    TILES.get_or_init(|| {
        serde_json::from_str(include_str!("../../../src/lib/weather/tiles.json")).expect("tiles.json is shipped valid")
    })
}

/// The tile nearest a condition; `""` (the table's middle values) for one the
/// table forgot, which `every_condition_has_one_tile` rules out.
pub fn tile_of_condition(c: WeatherCondition) -> &'static str {
    tiles()
        .conditions
        .iter()
        .find(|(_, conditions)| conditions.contains(&c))
        .map_or("", |(tile, _)| tile.as_str())
}

/// What a plan's suggested air and wind come from (METEO§9.1): its first
/// slot, or a typical condition of a generated plan's intent.
pub fn tile_of_plan(plan: &pitbox_weather::plan::WeatherPlan) -> &'static str {
    use pitbox_weather::plan::PlanContent;
    match &plan.content {
        PlanContent::Fixed(slots) => slots.first().map_or("clear", |s| tile_of_condition(s.condition)),
        PlanContent::Generated(recipe) => serde_json::to_value(recipe.intent)
            .ok()
            .and_then(|name| tiles().plan_intents.get(name.as_str()?))
            .map_or("", String::as_str),
    }
}

/// The season of a `YYYY-MM-DD` date, as [`implicit_conditions`] takes it —
/// the northern hemisphere's, as on the session screen (`seasonOfDate`).
pub fn season_of_date(date: &str) -> Option<&'static str> {
    match date.get(5..7)?.parse::<u8>().ok()? {
        12 | 1 | 2 => Some("winter"),
        3..=5 => Some("spring"),
        6..=8 => Some("summer"),
        9..=11 => Some("autumn"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// METEO§9.1: the table shared with the session screen gives every
    /// condition one tile, and every generated plan's intent one tile — a
    /// condition CSP adds and the table misses would suggest middle values.
    #[test]
    fn every_condition_has_one_tile() {
        let tiles = tiles();
        let known: Vec<&str> = INTENTS.iter().map(|it| it.id).collect();
        for c in pitbox_weather::condition::ALL {
            let n = tiles.conditions.values().filter(|cs| cs.contains(&c)).count();
            assert_eq!(n, 1, "{c:?} in {n} tiles");
        }
        for tile in tiles.conditions.keys().chain(tiles.plan_intents.values()) {
            assert!(known.contains(&tile.as_str()), "{tile} is no tile");
        }
        use pitbox_weather::plan::WeatherIntent::*;
        for intent in [Dry, Overcast, Wet, Unpredictable] {
            let name = serde_json::to_value(intent).unwrap();
            assert!(tiles.plan_intents.contains_key(name.as_str().unwrap()), "{intent:?}");
        }
    }

    /// A simple weather names its tile as a folder or as a CSP condition — a
    /// tile's or any other —, and a folder the table does not know names none.
    #[test]
    fn a_simple_weather_names_its_tile() {
        assert_eq!(tile_of_weather("7_heavy_clouds"), Some("overcast"));
        let drizzle = PresetWeather::Static(WeatherCondition::Drizzle).to_weather_id();
        assert_eq!(
            tile_of_weather(&drizzle),
            Some("light_rain"),
            "a condition off the tiles"
        );
        assert_eq!(tile_of_weather("my_custom_weather"), None);
        // Any folder of a tile, not only the one this install would pick.
        assert_eq!(is_wet("sol_36_heavy_rain"), Some(true), "the summary's wet round");
        assert_eq!(is_wet("sol_03_scattered_clouds"), Some(false));
        assert_eq!(season_of_date("1991-12-01"), Some("winter"));
        assert_eq!(season_of_date("Mai 1966"), None, "free text is no date");
    }

    fn install(with_csp: bool) -> (crate::testutil::TempDir, AppConfig) {
        let ac = crate::testutil::temp_dir("simple-weather");
        for folder in ["3_clear", "7_heavy_clouds"] {
            std::fs::create_dir_all(ac.join("content").join("weather").join(folder)).unwrap();
        }
        if with_csp {
            std::fs::create_dir_all(ac.join("extension")).unwrap();
        }
        let cfg = AppConfig {
            ac_install_path: Some(ac.to_path_buf()),
            ..Default::default()
        };
        (ac, cfg)
    }

    /// METEO§9.1: with CSP, a tile sends a condition — rain included, even on
    /// an install whose weather folders have none; without CSP, it keeps the
    /// folder logic and rain stays out of reach.
    #[test]
    fn with_csp_a_tile_is_a_condition() {
        let (_ac, csp) = install(true);
        let tiles = options(&csp);
        let rain = tiles.iter().find(|o| o.id == "rain").unwrap();
        assert_eq!(rain.weather.as_deref(), Some("*7"), "Rain's ac.WeatherType id");
        assert!(rain.available, "CSP plays rain without a rain folder");
        assert_eq!(condition_choices(&csp).len(), 33, "every condition of CSP");

        let (_ac, vanilla) = install(false);
        let tiles = options(&vanilla);
        assert_eq!(
            tiles.iter().find(|o| o.id == "clear").unwrap().weather.as_deref(),
            Some("3_clear"),
            "without CSP, the folder"
        );
        assert!(
            !tiles.iter().find(|o| o.id == "rain").unwrap().available,
            "no rain without CSP"
        );
        assert!(condition_choices(&vanilla).is_empty(), "no list without CSP");
    }

    #[test]
    fn season_shifts_ambient_and_road_together() {
        let summer = implicit_conditions("clear", 14.0, Some("summer"));
        let winter = implicit_conditions("clear", 14.0, Some("winter"));
        let none = implicit_conditions("clear", 14.0, None);

        assert_eq!(none.ambient, 26, "sans saison : comportement historique inchangé");
        assert_eq!(summer.ambient, 33, "été : plus chaud que sans saison");
        assert_eq!(winter.ambient, 12, "hiver : plus froid que sans saison");
        // La piste suit le même écart d'intention (road_delta constant) — la
        // cohérence air/piste est préservée quelle que soit la saison.
        assert_eq!(summer.road - summer.ambient, none.road - none.ambient);
        assert_eq!(winter.road - winter.ambient, none.road - none.ambient);
    }

    #[test]
    fn winter_snow_can_go_below_old_floor() {
        // L'ancien plancher (5°C) empêchait un hiver enneigé crédible.
        let c = implicit_conditions("snow", 14.0, Some("winter"));
        assert!(
            c.ambient < 5,
            "hiver + neige doit pouvoir descendre sous 5°C, obtenu {}",
            c.ambient
        );
    }

    #[test]
    fn unknown_season_is_a_no_op() {
        let a = implicit_conditions("overcast", 10.0, None);
        let b = implicit_conditions("overcast", 10.0, Some("bogus"));
        assert_eq!(a.ambient, b.ambient);
    }
}
