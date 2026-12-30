//! A session's final order once its penalties are applied (CHAMP§10.2):
//! what the standings score and what a grid on a session's result reads.

use serde::{Deserialize, Serialize};

use crate::model::{Penalty, PenaltyKind, ResultLine};

/// One car in a session once the penalties are applied (CHAMP§10.2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Classified {
    pub entry_id: String,
    pub position: u32,
    /// As the game classified, before penalties.
    pub game_position: u32,
    pub laps: u32,
    pub best_lap_ms: Option<u32>,
    pub total_ms: u64,
    pub dnf: bool,
    /// Out of the classification: disqualified or, `not_scored`, scored no
    /// more (DISC§6.6).
    pub disqualified: bool,
    #[serde(default)]
    pub not_scored: bool,
    /// Not at the start (CHAMP§14.4bis): scores nothing.
    #[serde(default)]
    pub absent: bool,
    /// Laps led in a race (DISC§10.2).
    pub laps_led: u32,
    /// Its place and points in its class, the finest it is in (CHAMP§9.3);
    /// `None` in a season without classes.
    #[serde(default)]
    pub class_position: Option<u32>,
    #[serde(default)]
    pub class_points: f64,
    /// Points this session gave, pole and fastest lap included; a half
    /// point is possible (DISC§4.5).
    pub points: f64,
}

/// The cars of one session, in their final order: the laps not scored taken
/// out, time penalties among cars on the same lap, then places lost, then
/// disqualified cars at the end.
pub fn classify(lines: &[&ResultLine], penalties: &[&Penalty]) -> Vec<Classified> {
    match crate::laps::scored(lines, penalties) {
        Some(scored) => classify_scored(lines, &scored.iter().collect::<Vec<_>>(), penalties),
        None => classify_scored(lines, lines, penalties),
    }
}

/// `classify`, the lines as scored (`laps::scored`) already at hand; `lines`,
/// the game's own, keep its order.
pub(crate) fn classify_scored(
    lines: &[&ResultLine],
    scored: &[&ResultLine],
    penalties: &[&Penalty],
) -> Vec<Classified> {
    let mut order = scored.to_vec();
    order.sort_by_key(|l| l.position);
    add_time(&mut order, penalties);
    drop_places(&mut order, penalties);
    let given = |entry: &str, kind| penalties.iter().any(|p| p.entry_id == entry && p.kind == kind);
    let not_scored = |entry: &str| {
        penalties
            .iter()
            .any(|p| p.entry_id == entry && matches!(p.kind, PenaltyKind::NotScored { .. }))
    };
    let disqualified = |entry: &str| given(entry, PenaltyKind::Disqualified) || not_scored(entry);
    // `scored` moves a car: its place in the game's own order.
    let game_position = |l: &ResultLine| {
        let own = lines.iter().find(|o| o.entry_id == l.entry_id);
        own.map_or(l.position, |o| o.position)
    };
    let (kept, out): (Vec<&ResultLine>, Vec<&ResultLine>) = order.into_iter().partition(|l| !disqualified(&l.entry_id));
    kept.into_iter()
        .chain(out)
        .enumerate()
        .map(|(i, l)| Classified {
            entry_id: l.entry_id.clone(),
            position: i as u32 + 1,
            game_position: game_position(l),
            laps: l.laps,
            best_lap_ms: l.best_lap_ms,
            total_ms: l.total_ms + added_ms(&l.entry_id, penalties),
            dnf: l.dnf,
            disqualified: disqualified(&l.entry_id),
            not_scored: not_scored(&l.entry_id) && !given(&l.entry_id, PenaltyKind::Disqualified),
            absent: l.absent,
            laps_led: l.laps_led,
            class_position: None,
            class_points: 0.0,
            points: 0.0,
        })
        .collect()
}

/// The time penalties of a car, added up.
fn added_ms(entry: &str, penalties: &[&Penalty]) -> u64 {
    penalties
        .iter()
        .filter(|p| p.entry_id == entry)
        .map(|p| match p.kind {
            PenaltyKind::TimeAdded { seconds } => u64::from(seconds) * 1000,
            _ => 0,
        })
        .sum()
}

/// Time penalties only reorder within a run of finishers on the same lap:
/// a lapped car never gains a lap from someone else's penalty, and without
/// any penalty the game's order is kept exactly.
fn add_time(order: &mut [&ResultLine], penalties: &[&Penalty]) {
    let is_race = order.first().is_some_and(|l| l.kind.is_race());
    let any = penalties
        .iter()
        .any(|p| matches!(p.kind, PenaltyKind::TimeAdded { .. }));
    if !is_race || !any {
        return;
    }
    for run in order.chunk_by_mut(|a, b| a.laps == b.laps && a.dnf == b.dnf) {
        if !run[0].dnf {
            run.sort_by_key(|l| l.total_ms + added_ms(&l.entry_id, penalties));
        }
    }
}

/// Places lost, taken in the order of the finish.
fn drop_places(order: &mut Vec<&ResultLine>, penalties: &[&Penalty]) {
    let losers: Vec<(String, u32)> = order
        .iter()
        .filter_map(|l| {
            let places: u32 = penalties
                .iter()
                .filter(|p| p.entry_id == l.entry_id)
                .map(|p| match p.kind {
                    PenaltyKind::PlacesAtFinish { places } => places,
                    _ => 0,
                })
                .sum();
            (places > 0).then(|| (l.entry_id.clone(), places))
        })
        .collect();
    for (entry, places) in losers {
        if let Some(i) = order.iter().position(|l| l.entry_id == entry) {
            let car = order.remove(i);
            let to = (i + places as usize).min(order.len());
            order.insert(to, car);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standings::tests::{penalty, race};

    /// Places lost at the finish move the car down, never past the last.
    #[test]
    fn places_lost_are_bounded_by_the_grid() {
        let lines = race("r1", &["a", "b", "c"]);
        let refs: Vec<&ResultLine> = lines.iter().collect();
        let p = penalty("a", "r1", PenaltyKind::PlacesAtFinish { places: 10 });
        let out = classify(&refs, &[&p]);
        assert_eq!(out.last().unwrap().entry_id, "a");
        assert_eq!(out[0].game_position, 2, "b was second on the road");
    }

    /// DISC§6.6: a car scored no more leaves the classification as a
    /// disqualified one does, and is not said disqualified.
    #[test]
    fn a_car_scored_no_more_is_last_and_said_so() {
        let lines = race("r1", &["a", "b", "c"]);
        let refs: Vec<&ResultLine> = lines.iter().collect();
        let p = penalty("a", "r1", PenaltyKind::NotScored { after: None });
        let out = classify(&refs, &[&p]);
        let a = out.last().unwrap();
        assert_eq!((a.entry_id.as_str(), a.disqualified, a.not_scored), ("a", true, true));
        assert_eq!((out[0].entry_id.as_str(), out[0].position), ("b", 1), "b moves up");
        let dq = penalty("a", "r1", PenaltyKind::Disqualified);
        let out = classify(&refs, &[&p, &dq]);
        assert!(
            !out.last().unwrap().not_scored,
            "disqualified besides: that is what is said"
        );
    }
}
