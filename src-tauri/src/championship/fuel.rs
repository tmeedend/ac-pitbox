//! A car short of fuel, said before the race (DISC§12.3): the consumption the
//! car's own files give against the allocation its season holds it to, over
//! the race planned. Said, never corrected. And the consumption brought, at the
//! launch, to what a full tank lasts where refuelling is banned (DISC§6).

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
    cars: RefCell<HashMap<String, Option<Option<Thirst>>>>,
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

    /// `None`: no files to read, a car missing or not mounted, said elsewhere;
    /// `Some(None)`: files that do not say, as many mods'.
    fn of(&self, car_id: &str) -> Option<Option<Thirst>> {
        *self.cars.borrow_mut().entry(car_id.to_string()).or_insert_with(|| {
            let m = crate::overlay::get_mod(self.conn, car_id).ok()??;
            let stack = crate::techsheet::active_stack(self.conn, self.cfg, &m)?;
            Some(thirst(&CarData::new(&stack.dirs, car_id)))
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
    /// one issue by model for the AI, one for the player; and the models held
    /// to one whose consumption is unknown, whoever drives them. `champ`: its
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
                let allocation = fuel.get(at)?.as_ref()?;
                let Some(t) = self.of(car)? else {
                    return Some((car, IssueCode::FuelUnknown, None));
                };
                let tank = t.tank.filter(|_| sanctions.refuelling_banned);
                let dry = allocation.dry_lap(setup.laps, lap_km, t.km_per_litre, rate, tank)?;
                let code = if at == 0 {
                    IssueCode::FuelShortPlayer
                } else {
                    IssueCode::FuelShortAi
                };
                Some((car, code, Some(dry.saturating_sub(detail.formation_laps).max(1))))
            })();
            let Some((car, code, lap)) = found else { continue };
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

/// More than the race takes, as the referee's app fills the AI (`fillAI`): the
/// game's average is some percent under what a race burns (13.4 L a lap for
/// 12.9, seen in the game).
const MARGIN: f64 = 1.1;

impl Thirsts<'_> {
    /// Without refuelling, a full tank is all a car has: the consumption rate of
    /// `setup` lowered to what the thirstiest car's lasts the race on, and that
    /// car said; `None`, nothing to lower. A rate that follows the clock is a
    /// whole number, rounded up, which alone asks more than the real race. A
    /// season with an allocation keeps its rate: running short is its rule.
    pub fn fit_tank(
        &self,
        champ: &Championship,
        ruleset: &Ruleset,
        round: &Round,
        detail: &LaunchDetail,
        setup: &mut RaceSetup,
    ) -> Option<ChampionshipIssue> {
        let &(_, race) = detail.sessions.iter().find(|(k, _)| k.is_race())?;
        let sanctions = super::referee::sanctions_of(ruleset, champ, detail, None);
        if !sanctions.refuelling_banned || sanctions.fuel.is_some() {
            return None;
        }
        let km = self.lap_km(round)? * f64::from(setup.laps);
        let (car, most) = detail
            .entries
            .iter()
            .filter_map(|id| {
                let car = &champ.entries.iter().find(|e| e.id == *id)?.car_id;
                let t = self.of(car)??;
                Some((car, t.tank? * t.km_per_litre / (km * MARGIN)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let rate = crate::quickdrive::applied_rates(setup).1 / 100.0;
        if rate <= most {
            return None;
        }
        // What one percent becomes on the clock: `rate` may be capped.
        setup.fuel_rate = 1;
        setup.fuel_rate = (most * 100.0 / crate::quickdrive::applied_rates(setup).1) as u32;
        let name = self.lib.car_label(car).map_or_else(|| car.clone(), |c| c.name);
        Some(
            ChampionshipIssue::new(IssueCode::FuelRateLowered, Severity::Info)
                .round(&round.id)
                .at_session(race)
                .subject(&name),
        )
    }
}

/// [`Thirsts::fit_tank`] on the setup of round `round` as the launch sends it.
pub fn fit_fuel_to_tank(
    conn: &Connection,
    cfg: &AppConfig,
    champ: &Championship,
    ruleset: &Ruleset,
    round: usize,
    detail: &LaunchDetail,
    setup: &mut serde_json::Value,
) {
    let mut read: RaceSetup = match serde_json::from_value(setup.clone()) {
        Ok(read) => read,
        Err(e) => {
            log::warn!("fuel consumption left as set, the setup does not read: {e}");
            return;
        }
    };
    let lowered = Thirsts::new(conn, cfg).fit_tank(champ, ruleset, &champ.rounds[round], detail, &mut read);
    if lowered.is_some() {
        setup["fuel_rate"] = read.fuel_rate.into();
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

    /// The issues of Monaco 1986 (260 km written, 195 L), over `laps` of
    /// a 3.337 km lap at `rate` percent of the real consumption: the player
    /// in the first of `cars`, the AI in the others.
    fn all_issues(cars: &[(&str, Option<f64>)], laps: u32, rate: u32, year: u16) -> Vec<ChampionshipIssue> {
        with_season(cars, laps, rate, year, |conn, places, champ, ruleset| {
            super::super::draft_issues(conn, places, champ, ruleset).0
        })
    }

    fn with_season<T>(
        cars: &[(&str, Option<f64>)],
        laps: u32,
        rate: u32,
        year: u16,
        read: impl FnOnce(&Connection, &super::super::Places, &Championship, &Ruleset) -> T,
    ) -> T {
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
        read(&conn, &places, &champ, &ruleset)
    }

    /// Those of fuel, as `(code, car, lap)`.
    fn issues(cars: &[(&str, Option<f64>)], laps: u32, rate: u32, year: u16) -> Vec<(IssueCode, String, Option<u32>)> {
        all_issues(cars, laps, rate, year)
            .into_iter()
            .filter(|i| {
                matches!(
                    i.code,
                    IssueCode::FuelShortAi | IssueCode::FuelShortPlayer | IssueCode::FuelUnknown
                )
            })
            .map(|i| {
                assert_eq!(
                    (i.severity, i.session),
                    (Severity::Warning, Some(0)),
                    "a warning of the race"
                );
                (i.code, i.subject.unwrap(), i.lap)
            })
            .collect()
    }

    /// DISC§12.3: a car whose own consumption takes more than the 195 L of
    /// 1986 is said before the race, once by model, and one whose files do not
    /// say as unknown; one that finishes is not.
    #[test]
    fn the_cars_that_cannot_finish_on_their_allocation_are_said_once_by_model() {
        let cars = [
            ("lotus", Some(1.8205)),
            ("thirsty", Some(1.0)),
            ("thirsty", Some(1.0)),
            ("mute", None),
            ("mute", None),
        ];
        assert_eq!(
            issues(&cars, 78, 100, 1986),
            [
                (IssueCode::FuelShortAi, "The thirsty".to_string(), Some(59)),
                (IssueCode::FuelUnknown, "The mute".to_string(), None)
            ],
            "195 L at 1 km/L: 195 km, dry on lap 59 of 78"
        );
        assert_eq!(
            issues(&[("thirsty", Some(1.0)), ("lotus", Some(1.8205))], 78, 100, 1986),
            [(IssueCode::FuelShortPlayer, "The thirsty".to_string(), Some(59))],
            "the player told of their own car"
        );
    }

    /// The user's race of 2026-12-31: 147 L to burn for a 133 L tank. 1991, no
    /// refuelling and no allocation: Monaco's 78 laps are 260 km, 195 L last them
    /// up to 1.21 times the consumption at 1.8 km/L.
    #[test]
    fn without_refuelling_the_consumption_is_lowered_to_what_the_tank_lasts() {
        let lowered = |cars: &[(&str, Option<f64>)], laps, rate, year| {
            with_season(cars, laps, rate, year, |conn, places, champ, ruleset| {
                let (setup, detail) =
                    super::super::launch::build_setup(champ, &[], &[], ruleset, 0, 0, serde_json::json!({}), &|_| None)
                        .unwrap();
                let mut setup: RaceSetup = serde_json::from_value(setup).unwrap();
                let issue =
                    Thirsts::new(conn, places.cfg).fit_tank(champ, ruleset, &champ.rounds[0], &detail, &mut setup);
                (setup.fuel_rate, issue.and_then(|i| i.subject))
            })
        };
        let cars = [("lotus", Some(1.8205)), ("thirsty", Some(1.2)), ("mute", None)];
        assert_eq!(
            lowered(&cars, 78, 100, 1991),
            (81, Some("The thirsty".into())),
            "the thirstiest car sets it"
        );
        assert_eq!(
            lowered(&cars, 11, 700, 1991),
            (579, Some("The thirsty".into())),
            "a short race at x7"
        );
        // A clock at x100: 10000 %, sent as 5000 %, the most the game takes.
        with_season(&cars, 2, 100, 1991, |conn, places, champ, ruleset| {
            let (setup, detail) =
                super::super::launch::build_setup(champ, &[], &[], ruleset, 0, 0, serde_json::json!({}), &|_| None)
                    .unwrap();
            let mut setup: RaceSetup = serde_json::from_value(setup).unwrap();
            (setup.wear_follows_time, setup.time_multiplier) = (true, Some(100));
            Thirsts::new(conn, places.cfg).fit_tank(champ, ruleset, &champ.rounds[0], &detail, &mut setup);
            assert_eq!(setup.fuel_rate, 31, "3189 % at most, below the 5000 % sent");
        });
        assert_eq!(
            lowered(&cars[..1], 78, 100, 1991),
            (100, None),
            "a tank that lasts: untouched"
        );
        assert_eq!(
            lowered(&cars[2..], 78, 100, 1991),
            (100, None),
            "a consumption unknown: untouched"
        );
        assert_eq!(
            lowered(&cars, 78, 100, 1986),
            (100, None),
            "an allocation is the season's rule"
        );
        assert_eq!(lowered(&cars, 78, 100, 1998), (100, None), "refuelling allowed");
        with_season(&cars, 78, 100, 1991, |conn, places, champ, ruleset| {
            let (mut sent, detail) =
                super::super::launch::build_setup(champ, &[], &[], ruleset, 0, 0, serde_json::json!({}), &|_| None)
                    .unwrap();
            fit_fuel_to_tank(conn, places.cfg, champ, ruleset, 0, &detail, &mut sent);
            assert_eq!(sent["fuel_rate"], 81, "in the setup sent to the game");
        });
        let said = |rate| {
            all_issues(&cars, 78, rate, 1991)
                .iter()
                .filter(|i| i.code == IssueCode::FuelRateLowered)
                .count()
        };
        assert_eq!(
            (said(100), said(50)),
            (1, 0),
            "said before the race, where it is lowered"
        );
    }

    /// The allocation follows the race played and its consumption: half the
    /// distance, or a quarter at four times the consumption, runs dry at the
    /// same share of the race. No consumption, or no allocation in the
    /// season: nothing said.
    #[test]
    fn a_shortened_race_runs_dry_at_the_same_share_of_it() {
        let cars = [("lotus", Some(1.8205)), ("thirsty", Some(1.0))];
        let lap = |laps, rate| issues(&cars, laps, rate, 1986).first().and_then(|i| i.2);
        assert_eq!(lap(39, 100), Some(30), "half the race");
        assert_eq!(lap(20, 400), Some(15), "a quarter, at four times the consumption");
        assert_eq!(lap(78, 0), None, "no consumption");
        assert_eq!(issues(&cars, 78, 100, 1991), [], "no allocation in 1991");
        let mute = [("mute", None)];
        assert_eq!(
            issues(&mute, 78, 100, 1986),
            [(IssueCode::FuelUnknown, "The mute".to_string(), None)],
            "the player's own car unknown: said too"
        );
        assert_eq!(issues(&mute, 78, 0, 1986), [], "no consumption: nothing to watch");
        assert_eq!(issues(&mute, 78, 100, 1991), [], "nor without an allocation");
    }
}
