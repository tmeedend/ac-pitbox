//! A lap time where no lap was ever driven (METEO§2.2): the track's AI spline
//! driven by a point mass with the car's power-to-weight ratio.
//!
//! The race estimate of the timeline needs a lap time, and the lap history
//! has none on a track nobody has driven yet — the normal case of an imported
//! championship. The spline every track ships for the AI (`ai/fast_lane.ai`)
//! holds what is needed: its points give the length of the lap and the radius
//! of every corner.
//!
//! The model is the classic point-mass lap: in a corner the speed is capped by
//! grip (`v² = μ·g·r`); between corners the car accelerates on its power,
//! less drag, and brakes in time for the next corner. A guess, never a
//! measure: the result is flagged as an estimate, and a lap actually driven
//! always wins over it.
//!
//! Measured on the 58 splines of an install (2026-11-30): the header's own
//! lap-time field is 0 in every one of them, Kunos' included, so it is not
//! read. The points' running distance matches each track's real length
//! (Spa 6 944 m, Monza 5 757 m, Nordschleife 20 799 m).
//!
//! Tried on ten Kunos tracks at 2.5 kg/hp, against GT3 laps known from the
//! game (2026-11-30): 3 to 11 % slow, the order of the tracks kept — Monza
//! 1:51 for about 1:47, Imola 1:44 for 1:41, the Nordschleife 7:24 for about
//! 7:05, Mugello 1:59 for 1:47. The bias is the same everywhere, which is what
//! `calibration` takes off once real laps exist.

/// Grip of an average car on average tyres, in g. A starting point, to adjust
/// against real laps — the global factor of `calibration` does the rest.
const GRIP_G: f32 = 1.2;
/// Braking, in g: a little more than cornering, the tyres' whole grip in line.
const BRAKING_G: f32 = 1.3;
const G: f32 = 9.81;
/// Drag, as the deceleration it gives per (m/s)²: with it, 300 W/kg (2.5 kg/hp)
/// tops out near 300 km/h and 75 W/kg (10 kg/hp) near 190 km/h.
const DRAG_PER_V2: f32 = 5.2e-4;
/// Watts per horsepower.
const WATTS_PER_HP: f32 = 745.7;
/// Half the chord the corner radius is measured over, in metres: short enough
/// for a hairpin, long enough to smooth the spline's jitter.
const RADIUS_REACH_M: f32 = 8.0;
/// A slower car is still a car: below this, the ratio is not believed.
const PLAUSIBLE_KG_PER_HP: std::ops::RangeInclusive<f32> = 0.5..=40.0;

/// The points of an AI spline (`fast_lane.ai`, version 7), x/y/z in metres.
/// `None` for another version or a file too short for its own count.
pub fn parse_ai_spline(bytes: &[u8]) -> Option<Vec<[f32; 3]>> {
    let int = |at: usize| Some(i32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    let float = |at: usize| Some(f32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    if int(0)? != 7 {
        return None;
    }
    let count = usize::try_from(int(4)?).ok()?;
    // Header of four ints, then per point: x, y, z, running distance, id.
    (0..count)
        .map(|i| {
            let at = 16 + 20 * i;
            Some([float(at)?, float(at + 4)?, float(at + 8)?])
        })
        .collect::<Option<Vec<_>>>()
        .filter(|points| points.len() >= 3)
}

/// The radius of the circle through three points, in the ground plane (x, z):
/// infinite on a straight.
fn radius(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> f32 {
    let (ax, az, bx, bz, cx, cz) = (a[0], a[2], b[0], b[2], c[0], c[2]);
    let ab = ((bx - ax).powi(2) + (bz - az).powi(2)).sqrt();
    let bc = ((cx - bx).powi(2) + (cz - bz).powi(2)).sqrt();
    let ca = ((ax - cx).powi(2) + (az - cz).powi(2)).sqrt();
    let cross = ((bx - ax) * (cz - az) - (bz - az) * (cx - ax)).abs();
    if cross < 1e-6 {
        f32::INFINITY
    } else {
        ab * bc * ca / (2.0 * cross)
    }
}

/// The lap time of a car of this power-to-weight ratio (kg per horsepower) on
/// this closed spline, in seconds. `None` for a spline that does not close
/// into a lap or a ratio past belief.
pub fn simulate_lap(points: &[[f32; 3]], kg_per_hp: f32) -> Option<f32> {
    if !PLAUSIBLE_KG_PER_HP.contains(&kg_per_hp) || points.len() < 3 {
        return None;
    }
    let n = points.len();
    let step = |i: usize| {
        let (a, b) = (points[i], points[(i + 1) % n]);
        ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt()
    };
    let ds: Vec<f32> = (0..n).map(step).collect();
    let length: f32 = ds.iter().sum();
    let spacing = length / n as f32;
    if !(length > 100.0 && spacing > 0.0) {
        return None;
    }
    let reach = ((RADIUS_REACH_M / spacing).round() as usize).clamp(1, n / 3);
    let power_per_kg = WATTS_PER_HP / kg_per_hp;
    let top = (power_per_kg / DRAG_PER_V2).cbrt();
    let cap: Vec<f32> = (0..n)
        .map(|i| {
            let r = radius(points[(i + n - reach) % n], points[i], points[(i + reach) % n]);
            (GRIP_G * G * r).sqrt().min(top)
        })
        .collect();

    // Accelerate forward from each corner, twice round so the lap's start
    // speed is the one its end carries; then brake backward, twice round too.
    let mut v = cap.clone();
    let mut speed = 0.0_f32;
    for k in 0..2 * n {
        let i = k % n;
        let drive = (power_per_kg / speed.max(1.0)).min(GRIP_G * G) - DRAG_PER_V2 * speed * speed;
        speed = (speed * speed + 2.0 * drive.max(0.0) * ds[i])
            .sqrt()
            .min(cap[(i + 1) % n]);
        let next = (i + 1) % n;
        if k >= n {
            v[next] = v[next].min(speed);
        }
    }
    for k in (0..2 * n).rev() {
        let i = k % n;
        let next = (i + 1) % n;
        let braked = (v[next] * v[next] + 2.0 * BRAKING_G * G * ds[i]).sqrt();
        v[i] = v[i].min(braked);
    }
    let time: f32 = (0..n)
        .map(|i| {
            let mean = (v[i] + v[(i + 1) % n]) / 2.0;
            ds[i] / mean.max(1.0)
        })
        .sum();
    time.is_finite().then_some(time)
}

/// The factor that brings simulated laps to the user's own: the median of
/// real / simulated over the laps both are known for, kept within reason.
/// 1 without any — the model alone.
pub fn calibration(pairs: &[(f32, f32)]) -> f32 {
    let mut ratios: Vec<f32> = pairs
        .iter()
        .filter(|(real, simulated)| *real > 0.0 && *simulated > 0.0)
        .map(|(real, simulated)| real / simulated)
        .collect();
    if ratios.is_empty() {
        return 1.0;
    }
    ratios.sort_by(f32::total_cmp);
    let mid = ratios.len() / 2;
    let median = if ratios.len().is_multiple_of(2) {
        (ratios[mid - 1] + ratios[mid]) / 2.0
    } else {
        ratios[mid]
    };
    median.clamp(0.7, 1.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An oval of two straights joined by two half circles, one point a metre.
    fn oval(straight: f32, r: f32) -> Vec<[f32; 3]> {
        let mut points = Vec::new();
        let push_line = |x0: f32, z0: f32, x1: f32, z1: f32, points: &mut Vec<[f32; 3]>| {
            let len = ((x1 - x0).powi(2) + (z1 - z0).powi(2)).sqrt();
            for k in 0..len as usize {
                let t = k as f32 / len;
                points.push([x0 + (x1 - x0) * t, 0.0, z0 + (z1 - z0) * t]);
            }
        };
        let arc = |cx: f32, from: f32, points: &mut Vec<[f32; 3]>| {
            let steps = (std::f32::consts::PI * r) as usize;
            for k in 0..steps {
                let a = from + std::f32::consts::PI * k as f32 / steps as f32;
                points.push([cx + r * a.cos(), 0.0, r * a.sin()]);
            }
        };
        push_line(0.0, -r, straight, -r, &mut points);
        arc(straight, -std::f32::consts::FRAC_PI_2, &mut points);
        push_line(straight, r, 0.0, r, &mut points);
        arc(0.0, std::f32::consts::FRAC_PI_2, &mut points);
        points
    }

    fn spline_file(points: &[[f32; 3]], version: i32) -> Vec<u8> {
        let mut bytes = Vec::new();
        for v in [version, points.len() as i32, 0, 0] {
            bytes.extend(v.to_le_bytes());
        }
        let mut run = 0.0_f32;
        for (i, p) in points.iter().enumerate() {
            for v in [p[0], p[1], p[2], run] {
                bytes.extend(v.to_le_bytes());
            }
            bytes.extend((i as i32).to_le_bytes());
            run += 1.0;
        }
        bytes
    }

    /// METEO§2.2: the spline's points are read as they are laid out — four
    /// ints of header, then x, y, z, distance and id per point; another
    /// version is not guessed at.
    #[test]
    fn a_version_7_spline_reads() {
        let points = oval(300.0, 50.0);
        let read = parse_ai_spline(&spline_file(&points, 7)).expect("version 7");
        assert_eq!(read.len(), points.len(), "every point");
        assert_eq!(read[1], points[1], "x, y, z as written");
        assert_eq!(parse_ai_spline(&spline_file(&points, 3)), None, "another version");
        assert_eq!(
            parse_ai_spline(&spline_file(&points, 7)[..100]),
            None,
            "a truncated file"
        );
    }

    /// METEO§2.2: a lap is plausible — an oval of 300 m straights and 50 m
    /// corners takes a road car between half a minute and a minute.
    #[test]
    fn a_lap_takes_a_plausible_time() {
        let t = simulate_lap(&oval(300.0, 50.0), 8.0).expect("a lap");
        assert!((25.0..60.0).contains(&t), "a road car round a small oval: {t} s");
    }

    /// METEO§2.2: more power is faster, and tighter corners are slower — what
    /// sets Monza apart from Magione without a lap driven on either.
    #[test]
    fn power_and_corners_move_the_lap_the_right_way() {
        let track = oval(500.0, 60.0);
        let road = simulate_lap(&track, 10.0).unwrap();
        let race = simulate_lap(&track, 2.5).unwrap();
        assert!(race < road, "a race car is faster: {race} vs {road}");
        let same_length_tighter = oval(500.0 + std::f32::consts::PI * 40.0, 20.0);
        let tight = simulate_lap(&same_length_tighter, 10.0).unwrap();
        assert!(
            tight > road,
            "tighter corners cost time at equal length: {tight} vs {road}"
        );
    }

    /// A ratio past belief, or a spline that is no lap, gives no time — never
    /// a number made up from bad data.
    #[test]
    fn bad_data_gives_no_time() {
        assert_eq!(simulate_lap(&oval(300.0, 50.0), 0.0), None, "no ratio");
        assert_eq!(simulate_lap(&oval(300.0, 50.0), 400.0), None, "a ratio past belief");
        assert_eq!(simulate_lap(&[[0.0; 3]; 10], 8.0), None, "no length");
    }

    /// The calibration is the median ratio, within reason, and 1 without data.
    #[test]
    fn the_calibration_is_a_bounded_median() {
        assert_eq!(calibration(&[]), 1.0, "the model alone");
        assert_eq!(calibration(&[(110.0, 100.0), (90.0, 100.0), (130.0, 100.0)]), 1.1);
        assert_eq!(calibration(&[(400.0, 100.0)]), 1.5, "a wild lap is held back");
    }
}
