//! What the laps of a race add up to, from when each car completed its own.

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
