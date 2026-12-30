//! A car short of fuel, said before the race (DISC§12.3): the consumption the
//! car's own files give against the allocation its season holds it to, over
//! the race planned. Said, never corrected.

use std::cell::RefCell;
use std::collections::HashMap;

use pitbox_championship::model::{Championship, Round};
use pitbox_championship::ruleset::Ruleset;
use pitbox_championship::validate::{ChampionshipIssue, IssueCode, Severity};
use rusqlite::Connection;

use super::launch::LaunchDetail;
use super::library::AppLibrary;
use crate::cardata::{ini_value, CarData};
use crate::config::AppConfig;
use crate::launch::RaceSetup;

/// What a car's physics says of its fuel.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Thirst {
    /// `fuel_cons.ini [FUEL_EVAL] KM_PER_LITER`: the game's own average.
    km_per_litre: f64,
    /// `car.ini [FUEL] MAX_FUEL`, litres.
    tank: Option<f64>,
}

fn thirst(data: &CarData) -> Option<Thirst> {
    let number = |file: &str, section: &str, key: &str| {
        let v: f64 = ini_value(&data.text(file)?, section, key)?.parse().ok()?;
        (v > 0.0).then_some(v)
    };
    Some(Thirst {
        km_per_litre: number("fuel_cons.ini", "[FUEL_EVAL]", "KM_PER_LITER")?,
        tank: number("car.ini", "[FUEL]", "MAX_FUEL"),
    })
}

/// The cars' figures, each car read once for a season.
pub struct Thirsts<'a> {
    conn: &'a Connection,
    cfg: &'a AppConfig,
    lib: AppLibrary<'a>,
    cars: RefCell<HashMap<String, Option<Thirst>>>,
}

impl<'a> Thirsts<'a> {
    pub fn new(conn: &'a Connection, cfg: &'a AppConfig) -> Self {
        Self {
            conn,
            cfg,
            lib: AppLibrary::new(conn, cfg),
            cars: RefCell::default(),
        }
    }

    /// `None`: a car whose files do not say, as many mods' (nothing is said
    /// of it either).
    fn of(&self, car_id: &str) -> Option<Thirst> {
        *self.cars.borrow_mut().entry(car_id.to_string()).or_insert_with(|| {
            let m = crate::overlay::get_mod(self.conn, car_id).ok()??;
            let stack = crate::techsheet::active_stack(self.conn, self.cfg, &m)?;
            thirst(&CarData::new(&stack.dirs, car_id))
        })
    }

    fn lap_km(&self, round: &Round) -> Option<f64> {
        let m = crate::overlay::get_mod(self.conn, &round.track_id).ok()??;
        let layout = round.track_layout.as_deref().unwrap_or_default();
        let detail = crate::library::track_layouts_detail(self.conn, self.cfg, &m);
        let length = detail.layouts.iter().find(|l| l.id == layout)?.length.as_deref()?;
        crate::track_level::length_metres(length).map(|m| m / 1000.0)
    }

    /// The cars of a launch that cannot finish its race on their allocation:
    /// one issue by model for the AI, one for the player. `champ`: its
    /// entries in their class; `race_minutes`: the race's estimated length.
    pub fn short(
        &self,
        champ: &Championship,
        ruleset: &Ruleset,
        round: &Round,
        detail: &LaunchDetail,
        setup: &RaceSetup,
        race_minutes: Option<f32>,
    ) -> Vec<ChampionshipIssue> {
        let Some(&(_, race)) = detail.sessions.iter().find(|(k, _)| k.is_race()) else {
            return Vec::new();
        };
        let mut sanctions = super::referee::sanctions_of(ruleset, champ, detail, race_minutes);
        let rate = crate::quickdrive::applied_rates(setup).1 / 100.0;
        sanctions.at_fuel_rate(rate);
        let Some(fuel) = sanctions.fuel else {
            return Vec::new();
        };
        let lap_km = self.lap_km(round);
        let mut issues: Vec<ChampionshipIssue> = Vec::new();
        for (at, id) in detail.entries.iter().enumerate() {
            let found = (|| {
                let car = &champ.entries.iter().find(|e| e.id == *id)?.car_id;
                let t = self.of(car)?;
                let tank = t.tank.filter(|_| sanctions.refuelling_banned);
                let dry = fuel
                    .get(at)?
                    .as_ref()?
                    .dry_lap(setup.laps, lap_km, t.km_per_litre, rate, tank)?;
                Some((car, dry.saturating_sub(detail.formation_laps).max(1)))
            })();
            let Some((car, lap)) = found else { continue };
            let code = if at == 0 {
                IssueCode::FuelShortPlayer
            } else {
                IssueCode::FuelShortAi
            };
            let name = self.lib.car_label(car).map_or_else(|| car.clone(), |c| c.name);
            let issue = ChampionshipIssue::new(code, Severity::Warning)
                .round(&round.id)
                .at_session(race)
                .subject(&name)
                .lap(lap);
            // Two classes may hold one model to two amounts: two laps, both said.
            if !issues.contains(&issue) {
                issues.push(issue);
            }
        }
        issues
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlay;
    use crate::testutil::temp_dir;
    use std::path::Path;

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn car(ac: &Path, id: &str, km_per_litre: Option<f64>) {
        let dir = ac.join("content").join("cars").join(id);
        write(&dir.join("ui/ui_car.json"), &format!(r#"{{"name":"The {id}"}}"#));
        write(&dir.join("data/engine.ini"), "[ENGINE_DATA]\nLIMITER=9000\n");
        write(&dir.join("data/car.ini"), "[FUEL]\nMAX_FUEL=195\n");
        if let Some(n) = km_per_litre {
            write(
                &dir.join("data/fuel_cons.ini"),
                &format!("[FUEL_EVAL]\nKM_PER_LITER={n}\n"),
            );
        }
    }

    /// The fuel issues of Monaco 1986 (260 km written, 195 L), over `laps` of
    /// a 3.337 km lap at `rate` percent of the real consumption: the player
    /// in the first of `cars`, the AI in the others.
    fn issues(cars: &[(&str, Option<f64>)], laps: u32, rate: u32, year: u16) -> Vec<(IssueCode, String, u32)> {
        let base = temp_dir("fuel-short");
        let ac = base.join("ac");
        for (id, km_per_litre) in cars {
            car(&ac, id, *km_per_litre);
        }
        write(
            &ac.join("content/tracks/monaco/ui/ui_track.json"),
            r#"{"name":"Monaco","length":"3337 m","pitboxes":"26"}"#,
        );
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac),
            ..Default::default()
        };
        crate::stock::index_stock_content(&conn, &cfg, &crate::rules::Rules::default(), false).unwrap();
        let entries: Vec<_> = cars
            .iter()
            .enumerate()
            .map(|(i, (id, _))| serde_json::json!({"id": format!("e{i}"), "car_id": id, "is_player": i == 0}))
            .collect();
        let mut champ: Championship = serde_json::from_value(serde_json::json!({
            "id": "c", "name": "c", "ruleset_id": format!("builtin-gp-{year}"), "entries": entries,
            "rounds": [{"id": "r1", "track_id": "monaco", "real_date": format!("{year}-05-11"),
                "weather_seed": "1", "sessions": [{"kind": "race"}]}],
        }))
        .unwrap();
        champ.settings.conditions.race_laps = laps;
        champ.settings.conditions.fuel_rate = Some(rate);
        let ruleset = pitbox_championship::ruleset::builtin_by_id(&champ.ruleset_id).unwrap();
        let places = super::super::Places {
            cfg: &cfg,
            config_dir: &base,
        };
        super::super::draft_issues(&conn, &places, &champ, &ruleset)
            .0
            .into_iter()
            .filter(|i| matches!(i.code, IssueCode::FuelShortAi | IssueCode::FuelShortPlayer))
            .map(|i| {
                assert_eq!(
                    (i.severity, i.session),
                    (Severity::Warning, Some(0)),
                    "a warning of the race"
                );
                (i.code, i.subject.unwrap(), i.lap.unwrap())
            })
            .collect()
    }

    /// DISC§12.3: a car whose own consumption takes more than the 195 L of
    /// 1986 is said before the race, once by model; one that finishes, or
    /// whose files do not say, is not.
    #[test]
    fn the_cars_that_cannot_finish_on_their_allocation_are_said_once_by_model() {
        let cars = [
            ("lotus", Some(1.8205)),
            ("thirsty", Some(1.0)),
            ("thirsty", Some(1.0)),
            ("mute", None),
        ];
        assert_eq!(
            issues(&cars, 78, 100, 1986),
            [(IssueCode::FuelShortAi, "The thirsty".to_string(), 59)],
            "195 L at 1 km/L: 195 km, dry on lap 59 of 78"
        );
        assert_eq!(
            issues(&[("thirsty", Some(1.0)), ("lotus", Some(1.8205))], 78, 100, 1986),
            [(IssueCode::FuelShortPlayer, "The thirsty".to_string(), 59)],
            "the player told of their own car"
        );
    }

    /// The allocation follows the race played and its consumption: half the
    /// distance, or a quarter at four times the consumption, runs dry at the
    /// same share of the race. No consumption, or no allocation in the
    /// season: nothing said.
    #[test]
    fn a_shortened_race_runs_dry_at_the_same_share_of_it() {
        let cars = [("lotus", Some(1.8205)), ("thirsty", Some(1.0))];
        let lap = |laps, rate| issues(&cars, laps, rate, 1986).first().map(|i| i.2);
        assert_eq!(lap(39, 100), Some(30), "half the race");
        assert_eq!(lap(20, 400), Some(15), "a quarter, at four times the consumption");
        assert_eq!(lap(78, 0), None, "no consumption");
        assert_eq!(issues(&cars, 78, 100, 1991), [], "no allocation in 1991");
    }
}
