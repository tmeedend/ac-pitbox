//! What the laps of a race add up to, from when each car completed its own.

use std::cmp::Reverse;

use crate::model::{Penalty, PenaltyKind, ResultLine};

/// The lines of a race as it is scored (DISC§6.6): without the laps a car ran
/// while its scoring was stopped, the car dropped to where the laps left put
/// it and the laps led counted again; the position and the lap ends follow.
/// `None` when no scoring was stopped.
// shortcut: the best lap stays the game's, even set on a lap not scored; drop
// it once the lines keep each lap's validity.
pub fn scored(lines: &[&ResultLine], penalties: &[&Penalty]) -> Option<Vec<ResultLine>> {
    // Whether the car's lap `n`, from 0, was run while not scored.
    let unscored = |entry: &str, n: u32| {
        penalties.iter().filter(|p| p.entry_id == entry).any(|p| match p.kind {
            PenaltyKind::LapsLost { laps, after } => n >= after && n - after < laps,
            PenaltyKind::NotScored { after: Some(after) } => n >= after,
            _ => false,
        })
    };
    let mut out: Vec<ResultLine> = lines.iter().map(|l| (*l).clone()).collect();
    out.sort_by_key(|l| l.position);
    let mut short = Vec::new();
    for l in &mut out {
        let laps = (0..l.laps).filter(|&n| !unscored(&l.entry_id, n)).count() as u32;
        if laps == l.laps {
            continue;
        }
        l.laps = laps;
        let mut n = 0;
        l.lap_ends_ms.retain(|_| {
            n += 1;
            !unscored(&l.entry_id, n - 1)
        });
        short.push(l.entry_id.clone());
    }
    if short.is_empty() {
        return None;
    }
    let rank = |l: &ResultLine| (l.dnf, Reverse(l.laps), l.total_ms);
    for entry in short {
        if let Some(i) = out.iter().position(|l| l.entry_id == entry) {
            let car = out.remove(i);
            let to = out[i..]
                .iter()
                .position(|l| rank(l) > rank(&car))
                .map_or(out.len(), |k| i + k);
            out.insert(to, car);
        }
    }
    for (i, l) in out.iter_mut().enumerate() {
        l.position = i as u32 + 1;
    }
    let ends: Vec<Vec<u64>> = out.iter().map(|l| l.lap_ends_ms.clone()).collect();
    if ends.iter().any(|e| !e.is_empty()) {
        for (l, led) in out.iter_mut().zip(laps_led(&ends)) {
            l.laps_led = led;
        }
    }
    Some(out)
}

/// Laps led by each car of a race (DISC§10.2): lap `n` is led by the car
/// that completed it first, its first `n` laps added up. A lap the file gives
/// no time for (begun, not driven) ends the car's count there. The laps the
/// game extrapolates after the player leaves count like the others: their
/// totals stay consistent with the order (see the head of `raceresult`).
pub fn laps_led(elapsed: &[Vec<u64>]) -> Vec<u32> {
    let cars = elapsed.len();
    let mut led = vec![0; cars];
    let most = elapsed.iter().map(Vec::len).max().unwrap_or(0);
    for n in 0..most {
        if let Some(car) = (0..cars)
            .filter(|&c| elapsed[c].len() > n)
            .min_by_key(|&c| elapsed[c][n])
        {
            led[car] += 1;
        }
    }
    led
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standings::tests::{penalty, race};

    /// DISC§6.6: the laps run unscored are lost: the car drops behind those
    /// with more laps, and the laps it led meanwhile go to the next.
    #[test]
    fn laps_run_unscored_are_lost_and_led_by_the_next_car() {
        let mut lines = race("r1", &["a", "b", "c"]);
        for (l, (laps, ends)) in lines.iter_mut().zip([
            (4, vec![100, 200, 300, 400]),
            (4, vec![110, 210, 310, 410]),
            (3, vec![130, 270, 420]),
        ]) {
            (l.laps, l.total_ms, l.lap_ends_ms) = (laps, *ends.last().unwrap(), ends);
        }
        let refs: Vec<&ResultLine> = lines.iter().collect();
        assert!(scored(&refs, &[]).is_none(), "nothing stopped: the game's lines");
        let lost = penalty("a", "r1", PenaltyKind::LapsLost { laps: 1, after: 1 });
        let out = scored(&refs, &[&lost]).unwrap();
        let of = |l: &ResultLine| (l.entry_id.clone(), l.position, l.laps, l.laps_led);
        assert_eq!(
            out.iter().map(of).collect::<Vec<_>>(),
            [("b".into(), 1, 4, 3), ("a".into(), 2, 3, 1), ("c".into(), 3, 3, 0)],
            "a lap down, ahead of c who completed as many later"
        );
        assert_eq!(out[1].lap_ends_ms, [100, 300, 400], "its second lap taken out");
        let never = penalty("a", "r1", PenaltyKind::NotScored { after: Some(1) });
        let out = scored(&refs, &[&never]).unwrap();
        assert_eq!((out[0].laps_led, out[2].laps_led), (3, 1), "never resumed: one lap led");
        let old = serde_json::from_str::<PenaltyKind>(r#"{"type":"not_scored"}"#).unwrap();
        assert_eq!(old, PenaltyKind::NotScored { after: None }, "a penalty saved before");
    }
}
