//! Crews in qualifying (DISC§11.3): under a ruleset that qualifies by driver,
//! each qualifying session of a round is driven by one driver of each crew,
//! and an AI teammate of the player's car is driven on autopilot or has its
//! time simulated. Under a class that imposes its qualifier (DISC§12.2),
//! one driver of the crew, of that category, qualifies the car.

use serde::{Deserialize, Serialize};

use crate::classes::category_of_level;
use crate::model::{Championship, Entry, ResultLine, Round};
use crate::ruleset::Ruleset;

/// How an AI teammate of the player's car qualifies (DISC§11.3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TeammateQualifying {
    /// Its time is the one of the session's AI at the nearest level, in a
    /// car of its class.
    #[default]
    Simulated,
    /// The player's car runs the session on autopilot, under its name.
    Driven,
}

/// Which of the round's qualifying sessions the session of rank `rank` is:
/// the driver of that rank in each crew drives it. `None`: not a qualifying.
pub fn qualifying_index(round: &Round, rank: usize) -> Option<usize> {
    round.sessions.get(rank).filter(|s| s.kind.is_qualifying())?;
    Some(round.sessions[..rank].iter().filter(|s| s.kind.is_qualifying()).count())
}

/// The driver of `entry` in the round's qualifying of index `index`: 0 is
/// its own, `k` its teammate `k - 1`. A crew smaller than the sessions
/// starts again from its own driver; a fourth driver does not qualify.
pub fn driver_in(entry: &Entry, index: usize) -> usize {
    index % (1 + entry.crew.len())
}

/// The category of driver `driver` of `entry`: its own driver's is the
/// entry's, else every driver's is the band of its AI level.
pub fn driver_category<'a>(ruleset: &'a Ruleset, entry: &'a Entry, driver: usize, season: u32) -> Option<&'a str> {
    match (driver, entry.category.as_deref()) {
        (0, Some(own)) => Some(own),
        _ => category_of_level(&ruleset.categories, level_of(entry, driver, season)),
    }
}

/// The driver the class of `entry` imposes in qualifying (DISC§12.2): the
/// first of the crew in the category it names (`driver_category`), else
/// the one of lowest level. `None`: the class imposes nobody.
pub fn imposed_driver(ruleset: &Ruleset, entry: &Entry, season: u32) -> Option<usize> {
    let class = ruleset
        .car_classes
        .iter()
        .find(|c| entry.car_class.as_ref() == Some(&c.id))?;
    let wanted = class.qualifying_category.as_deref()?;
    let drivers = 0..=entry.crew.len();
    drivers
        .clone()
        .find(|&d| driver_category(ruleset, entry, d, season) == Some(wanted))
        .or_else(|| drivers.min_by_key(|&d| (level_of(entry, d, season), d)))
}

/// Who drives `entry` in the round's qualifying of index `index`: the
/// driver its class imposes, else the one of that rank (`driver_in`) under
/// qualifying by driver, else its own.
pub fn qualifying_driver(ruleset: &Ruleset, entry: &Entry, index: usize, season: u32) -> usize {
    imposed_driver(ruleset, entry, season).unwrap_or_else(|| {
        if ruleset.qualifying_by_driver {
            driver_in(entry, index)
        } else {
            0
        }
    })
}

/// Whether some class of the ruleset imposes its qualifier (DISC§12.2).
pub fn imposes_qualifier(ruleset: &Ruleset) -> bool {
    ruleset.car_classes.iter().any(|c| c.qualifying_category.is_some())
}

/// The AI level of driver `driver` of `entry`; `season` when neither the
/// teammate nor the entry sets one.
pub fn level_of(entry: &Entry, driver: usize, season: u32) -> u32 {
    let own = entry.ai_level.unwrap_or(season);
    match driver {
        0 => own,
        k => entry.crew.get(k - 1).and_then(|m| m.ai_level).unwrap_or(own),
    }
}

/// The player's time in one qualifying session driven by a simulated AI
/// teammate (DISC§11.3): the time of the session's AI driver nearest to the
/// teammate's level, in a car of the same class; the session placed again
/// by time. `lines`: the session's lines; `champ`: its entries in their
/// class. Nothing changes when the player drives, or no AI has a time.
pub fn simulate_teammate(
    lines: &mut [ResultLine],
    champ: &Championship,
    ruleset: &Ruleset,
    round: &Round,
    rank: usize,
) {
    let Some(index) = qualifying_index(round, rank) else {
        return;
    };
    let teammate = round.teammate_qualifying.unwrap_or(champ.settings.teammate_qualifying);
    let Some(player) = champ.entries.iter().find(|e| e.is_player) else {
        return;
    };
    let season = champ.settings.ai_level;
    let driver = qualifying_driver(ruleset, player, index, season);
    if teammate != TeammateQualifying::Simulated || driver == 0 || player.crew[driver - 1].human {
        return;
    }
    let level = level_of(player, driver, season);
    let nearest = lines
        .iter()
        .filter_map(|l| {
            let e = champ
                .entry(&l.entry_id)
                .filter(|e| !e.is_player && e.car_class == player.car_class)?;
            let ms = l.best_lap_ms?;
            Some((
                level_of(e, qualifying_driver(ruleset, e, index, season), season).abs_diff(level),
                ms,
            ))
        })
        .min();
    let Some((_, ms)) = nearest else {
        return;
    };
    if let Some(l) = lines.iter_mut().find(|l| l.entry_id == player.id) {
        l.best_lap_ms = Some(ms);
    }
    // Placed by time, the cars without one behind in their order.
    let mut order: Vec<usize> = (0..lines.len()).collect();
    order.sort_by_key(|&i| (lines[i].best_lap_ms.is_none(), lines[i].best_lap_ms, lines[i].position));
    for (place, i) in order.into_iter().enumerate() {
        lines[i].position = place as u32 + 1;
    }
}

/// Each car's average over the round's qualifying sessions (DISC§11.3), by
/// entry, best first: how many sessions it was timed in, and its average. A
/// car timed in fewer sessions ranks behind one timed in more. `times`:
/// entry, qualifying session and best time.
pub fn qualifying_averages<'a>(times: impl Iterator<Item = (&'a str, usize, Option<u32>)>) -> Vec<(String, u32, u64)> {
    let mut best: std::collections::BTreeMap<(&str, usize), u32> = Default::default();
    for (id, session, ms) in times {
        if let Some(ms) = ms {
            best.entry((id, session))
                .and_modify(|t| *t = (*t).min(ms))
                .or_insert(ms);
        }
    }
    let mut sums: std::collections::BTreeMap<&str, (u32, u64)> = Default::default();
    for ((id, _), ms) in best {
        let s = sums.entry(id).or_default();
        s.0 += 1;
        s.1 += u64::from(ms);
    }
    let mut out: Vec<(String, u32, u64)> = sums
        .into_iter()
        .map(|(id, (n, total))| (id.to_string(), n, total / u64::from(n)))
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)).then(a.0.cmp(&b.0)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::SessionKind;
    use crate::model::CrewMember;

    fn line(entry: &str, session: usize, best: Option<u32>, position: u32) -> ResultLine {
        ResultLine {
            round_id: "r".into(),
            session,
            kind: SessionKind::Qualifying,
            entry_id: entry.into(),
            position,
            laps: 3,
            best_lap_ms: best,
            total_ms: 0,
            dnf: false,
            laps_led: 0,
            lap_ends_ms: Vec::new(),
            second_best_lap_ms: None,
            stage_laps: Vec::new(),
            absent: false,
        }
    }

    /// DISC§11.3: the average of each car's best time in each session; a
    /// car timed in fewer sessions behind.
    #[test]
    fn the_grid_is_at_the_average_and_a_car_timed_less_starts_behind() {
        let lines = [
            line("a", 0, Some(100_000), 1),
            line("a", 1, Some(104_000), 1),
            line("b", 0, Some(101_000), 2),
            line("b", 1, Some(101_000), 2),
            line("c", 0, Some(90_000), 3),
        ];
        let avg = qualifying_averages(lines.iter().map(|l| (l.entry_id.as_str(), l.session, l.best_lap_ms)));
        let order: Vec<&str> = avg.iter().map(|(id, _, _)| id.as_str()).collect();
        assert_eq!(order, ["b", "a", "c"], "101 s before 102 s, one time behind");
        assert_eq!(avg[1], ("a".to_string(), 2, 102_000));
    }

    fn crewed(id: &str, player: bool, level: Option<u32>, mates: &[(Option<u32>, bool)]) -> Entry {
        let mut e: Entry = serde_json::from_value(serde_json::json!({"id": id, "car_id": "car"})).unwrap();
        e.is_player = player;
        e.ai_level = level;
        e.crew = mates
            .iter()
            .map(|(l, human)| CrewMember {
                name: String::new(),
                ai_level: *l,
                human: *human,
            })
            .collect();
        e
    }

    /// DISC§11.3: a simulated teammate takes the time of the AI driver
    /// nearest its level in the session; the player's own session, a human
    /// teammate's, or a driven one, stay as run.
    #[test]
    fn a_simulated_teammate_takes_the_time_of_the_nearest_ai() {
        let mut champ: Championship = serde_json::from_value(serde_json::json!({
            "id": "c", "name": "c", "ruleset_id": "r", "rounds": [], "entries": [],
        }))
        .unwrap();
        champ.entries = vec![
            crewed("me", true, None, &[(Some(84), false), (None, true)]),
            crewed("x", false, Some(90), &[(Some(80), false), (Some(70), false)]),
            crewed("y", false, Some(95), &[(Some(86), false), (Some(99), false)]),
        ];
        let mut round: Round = serde_json::from_value(serde_json::json!({
            "id": "r", "track_id": "t", "weather_seed": "1",
            "sessions": [{"kind": "qualifying"}, {"kind": "qualifying"}, {"kind": "qualifying"}, {"kind": "race"}],
        }))
        .unwrap();
        let session = |rank| {
            vec![
                line("me", rank, Some(200_000), 3),
                line("x", rank, Some(110_000), 1),
                line("y", rank, Some(120_000), 2),
            ]
        };
        let mut own = session(0);
        simulate_teammate(&mut own, &champ, &by_driver(), &round, 0);
        assert_eq!(own[0].best_lap_ms, Some(200_000), "the player's own session");

        let mut second = session(1);
        simulate_teammate(&mut second, &champ, &by_driver(), &round, 1);
        assert_eq!(second[0].best_lap_ms, Some(120_000), "86 is nearest to 84, not 80");
        assert_eq!(
            second.iter().map(|l| l.position).collect::<Vec<_>>(),
            [3, 1, 2],
            "placed again by time, behind the AI whose time it is"
        );

        let mut third = session(2);
        simulate_teammate(&mut third, &champ, &by_driver(), &round, 2);
        assert_eq!(third[0].best_lap_ms, Some(200_000), "a human teammate drives");

        round.teammate_qualifying = Some(TeammateQualifying::Driven);
        let mut driven = session(1);
        simulate_teammate(&mut driven, &champ, &by_driver(), &round, 1);
        assert_eq!(driven[0].best_lap_ms, Some(200_000), "driven on autopilot");
    }

    /// The ruleset these simulations run under: qualifying by driver.
    fn by_driver() -> Ruleset {
        Ruleset {
            qualifying_by_driver: true,
            ..Ruleset::default()
        }
    }

    /// DISC§12.2: a class that imposes its qualifier gives the session to
    /// the crew's driver of that category — by the entry's category for its
    /// own driver, by the band of the level for a teammate —, else to the
    /// slowest; a class that imposes nobody keeps the driver of the rank.
    #[test]
    fn the_class_imposes_its_qualifier() {
        let ruleset = crate::ruleset::builtin_by_id("builtin-proto-european").unwrap();
        let mut gt = crewed("gt", false, Some(97), &[(Some(82), false), (Some(91), false)]);
        gt.car_class = Some("gt3".into());
        assert_eq!(
            imposed_driver(&ruleset, &gt, 90),
            Some(1),
            "the teammate at 82 is the Bronze"
        );
        gt.category = Some("bronze".into());
        assert_eq!(
            imposed_driver(&ruleset, &gt, 90),
            Some(0),
            "its own driver, Bronze by its category"
        );
        let mut no_bronze = crewed("n", false, Some(97), &[(Some(93), false), (Some(88), false)]);
        no_bronze.car_class = Some("gt3".into());
        assert_eq!(
            imposed_driver(&ruleset, &no_bronze, 90),
            Some(2),
            "no Bronze: the slowest"
        );
        let mut lmp2 = crewed("p", false, Some(97), &[(Some(82), false)]);
        lmp2.car_class = Some("lmp2".into());
        assert_eq!(imposed_driver(&ruleset, &lmp2, 90), None, "LMP2 imposes nobody");
        assert_eq!(
            qualifying_driver(&ruleset, &lmp2, 1, 90),
            0,
            "its own driver, not the second's"
        );
    }

    /// CHAMP§14.1bis: a season whose bands are moved deduces a teammate's
    /// category from the moved bands, as the wizard dealt the levels.
    #[test]
    fn a_teammate_falls_in_the_category_of_the_shifted_band() {
        let mut ruleset = crate::ruleset::builtin_by_id("builtin-proto-european").unwrap();
        let bronze = ruleset.categories.iter().find(|c| c.id == "bronze").unwrap().ai_level[0];
        let mut gt = crewed("gt", false, Some(97), &[(Some(bronze - 5), false), (Some(99), false)]);
        gt.car_class = Some("gt3".into());
        assert_ne!(
            driver_category(&ruleset, &gt, 1, 90),
            Some("bronze"),
            "below the ruleset's Bronze band"
        );
        crate::classes::shift_categories(&mut ruleset.categories, -5);
        assert_eq!(
            driver_category(&ruleset, &gt, 1, 90),
            Some("bronze"),
            "Bronze once the bands are moved down by 5"
        );
        assert_eq!(imposed_driver(&ruleset, &gt, 90), Some(1), "so it qualifies the car");
    }
}
