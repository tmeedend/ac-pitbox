//! Success ballast (DISC§4.6): kilos a car gains or loses from its results,
//! computed from the rounds run before and never stored, like the standings.

use std::collections::{BTreeMap, HashSet};

use crate::format::SessionKind;
use crate::model::{Championship, Penalty, ResultLine};
use crate::ruleset::Ruleset;
use crate::scoring::counted_sessions;
use crate::standings::standings;

/// The success ballast of each entry for round `round`, in whole kilos; only
/// the cars that carry some. The two races of one weekend run at the same
/// weight: the rounds before this one count, nothing of its own.
pub fn success_ballast(
    champ: &Championship,
    results: &[ResultLine],
    penalties: &[Penalty],
    ruleset: &Ruleset,
    round: usize,
) -> BTreeMap<String, u32> {
    let Some(rule) = &ruleset.success_ballast else {
        return BTreeMap::new();
    };
    let earlier: HashSet<&str> = champ.rounds.iter().take(round).map(|r| r.id.as_str()).collect();
    let results: Vec<ResultLine> = results
        .iter()
        .filter(|l| earlier.contains(l.round_id.as_str()))
        .cloned()
        .collect();
    let max = rule.max_kg.map_or(f64::MAX, f64::from);
    let scoring = ruleset.scoring_positions() as u32;
    let mut kg: BTreeMap<String, f64> = BTreeMap::new();
    // A race that pays nothing for a win takes no part: the qualifying race
    // of a two-stage weekend (DISC§13.3). A scoring sprint counts. The field
    // only matters to a scale that follows it (DISC§4.2): any full one will do.
    let counts = |kind: SessionKind| {
        kind.is_race() && ruleset.finish_points(kind, None, 0, 1, 1, 20) > f64::from(ruleset.participation_points)
    };
    for s in counted_sessions(&Default::default(), champ, &results, penalties, ruleset)
        .iter()
        .filter(|s| counts(s.kind))
    {
        for c in s.cars.iter().filter(|c| !c.dnf && !c.disqualified) {
            let place = (c.position as usize).checked_sub(1).and_then(|i| rule.by_place.get(i));
            let delta = match place {
                Some(added) => *added,
                None if c.position > scoring => -rule.out_of_points_kg,
                None => 0.0,
            };
            let own = kg.entry(c.entry_id.clone()).or_default();
            *own = (*own + delta).clamp(0.0, max);
        }
    }
    if rule.guest_takes_make_leader {
        let table = standings(champ, &results, penalties, ruleset, false);
        for guest in champ.entries.iter().filter(|e| e.guest) {
            let leader = table
                .drivers
                .iter()
                .filter_map(|d| champ.entry(&d.entry_id))
                .find(|e| !e.guest && e.team_id.is_some() && e.team_id == guest.team_id);
            let carried = leader.and_then(|e| kg.get(&e.id)).copied().unwrap_or(0.0);
            kg.insert(guest.id.clone(), carried);
        }
    }
    kg.into_iter()
        .map(|(id, v)| (id, v.round() as u32))
        .filter(|(_, v)| *v > 0)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ruleset::builtin_by_id;
    use crate::standings::tests::{champ, entry, race, round};

    fn two_races(round: &str, ids: &[&str]) -> Vec<ResultLine> {
        let mut lines = race(round, ids);
        let second: Vec<ResultLine> = lines
            .iter()
            .cloned()
            .map(|mut l| {
                l.session += 1;
                l
            })
            .collect();
        lines.extend(second);
        lines
    }

    /// DISC§13: 1995–1996, 3 kg a place among the first six, added up from
    /// race to race; nothing is taken back.
    #[test]
    fn the_first_six_carry_three_kilos_a_place() {
        let ids = ["a", "b", "c", "d", "e", "f", "g"];
        let c = champ(
            ids.iter().map(|i| entry(i, None)).collect(),
            vec![round("r1"), round("r2")],
        );
        let rules = builtin_by_id("builtin-german-touring-1996").unwrap();
        let results = two_races("r1", &ids);
        assert!(
            success_ballast(&c, &results, &[], &rules, 0).is_empty(),
            "the first round runs light, whatever it has already run"
        );
        let kg = success_ballast(&c, &results, &[], &rules, 1);
        assert_eq!((kg["a"], kg["b"], kg["f"]), (36, 30, 6), "18, 15 and 3 kg, twice");
        assert!(!kg.contains_key("g"), "seventh carries nothing");
    }

    /// DISC§4.6: a sprint that scores counts, as any race; the qualifying
    /// race of a two-stage weekend, which scores nothing, does not.
    #[test]
    fn only_a_race_that_scores_adds_ballast() {
        let ids = ["a", "b"];
        let c = champ(
            ids.iter().map(|i| entry(i, None)).collect(),
            vec![round("r1"), round("r2")],
        );
        let sprint: Vec<ResultLine> = race("r1", &ids)
            .into_iter()
            .map(|mut l| {
                l.kind = SessionKind::SprintRace;
                l
            })
            .collect();
        let mut scoring = builtin_by_id("builtin-german-touring-1996").unwrap();
        assert!(scoring.sprint_points.is_empty(), "the sprint on the race's scale");
        assert_eq!(
            success_ballast(&c, &sprint, &[], &scoring, 1)["a"],
            18,
            "a scoring sprint"
        );
        scoring.sprint_points = vec![0.0];
        assert!(
            success_ballast(&c, &sprint, &[], &scoring, 1).is_empty(),
            "a qualifying race scores nothing, weighs nothing"
        );
    }

    /// DISC§13: 1988–1990, the podium gains, a finish out of the points sheds,
    /// the total stays between 0 and 100 kg, and a guest carries what the
    /// leading driver of its make carries.
    #[test]
    fn the_podium_gains_and_a_guest_takes_the_make_leader_s() {
        let mut ids: Vec<String> = (0..20).map(|i| format!("e{i}")).collect();
        ids.push("guest".into());
        let mut entries: Vec<_> = ids.iter().map(|i| entry(i, None)).collect();
        entries[0].team_id = Some("make".into());
        entries[20].team_id = Some("make".into());
        entries[20].guest = true;
        let rounds = (1..=7).map(|n| round(&format!("r{n}"))).collect();
        let c = champ(entries, rounds);
        let order: Vec<&str> = ids.iter().map(String::as_str).collect();
        let rules = builtin_by_id("builtin-german-touring-1988").unwrap();

        let kg = success_ballast(&c, &two_races("r1", &order), &[], &rules, 1);
        assert_eq!((kg["e0"], kg["e1"], kg["e2"]), (40, 30, 15), "20, 15 and 7.5 kg, twice");
        assert_eq!(kg["guest"], 40, "as the leading driver of its make");
        assert!(!kg.contains_key("e3"), "scoring, off the podium: nothing");

        let wins: Vec<ResultLine> = (1..=6).flat_map(|n| two_races(&format!("r{n}"), &order)).collect();
        assert_eq!(success_ballast(&c, &wins, &[], &rules, 6)["e0"], 100, "capped");

        // e0 then finishes last, out of the 18 points places.
        let mut last = order.clone();
        last.rotate_left(1);
        let mut lines = two_races("r1", &order);
        lines.extend(two_races("r2", &last));
        assert_eq!(
            success_ballast(&c, &lines, &[], &rules, 2)["e0"],
            30,
            "40 less 5 kg a race"
        );
    }
}
