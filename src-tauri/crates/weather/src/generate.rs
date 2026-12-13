//! The draw of a generated plan (METEO§5).
//!
//! Pit Box draws, not the controller: the game receives ordinary slots —
//! a base-schedule schedule, or Pure's session plan when Pure plays them
//! (`generate_free_slots`) — every driver of a seeded launch gets the same
//! ones, and the archive can say what really fell (METEO§5.1).
//!
//! Everything here must stay **stable across Pit Box versions**: an archived
//! seed has to replay the same weather after an update. Hence a hand-written
//! SplitMix64 rather than `fastrand` or the standard hasher, neither of which
//! promises a stable sequence — and hence: changing the draw below changes
//! every archived generated race. Do it only on purpose, and say so.

use crate::condition::SEVERITY_SCALE;
use crate::controller::{SCHEDULE_MAX_SLOTS, SCHEDULE_SLOT_MINUTES};
use crate::plan::{timeline_end_min, SessionSpan, WeatherIntent, WeatherRecipe, WeatherSlot};

/// Total duration when neither the recipe nor the timeline gives one.
const FALLBACK_DURATION_MIN: u32 = 60;
/// First rank of `SEVERITY_SCALE` that is rain (light rain).
const FIRST_RAIN_RANK: usize = 8;

/// SplitMix64 (Steele, Lea, Flood 2014): tiny, fast, and its sequence is fixed
/// by the algorithm — the property the archive needs.
struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix(self.0)
    }

    /// Uniform in `lo..=hi`. The modulo bias is irrelevant on ranges this small.
    fn range(&mut self, lo: usize, hi: usize) -> usize {
        debug_assert!(lo <= hi);
        lo + (self.next_u64() % (hi - lo + 1) as u64) as usize
    }
}

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The seed of one launch of a round (METEO§5.5). A round stores one seed;
/// without this derivation, a sprint and a race of the same weekend referring
/// to the same generated plan would draw exactly the same weather.
pub fn derive_launch_seed(round_seed: u64, launch_index: u8) -> u64 {
    mix(round_seed ^ mix(u64::from(launch_index) + 1))
}

/// Inclusive rank bounds of an intent on `SEVERITY_SCALE` (METEO§5.3).
pub fn intent_bounds(intent: WeatherIntent) -> (usize, usize) {
    let last = SEVERITY_SCALE.len() - 1;
    match intent {
        // Clear to broken clouds: never a drop.
        WeatherIntent::Dry => (0, 3),
        // Broken clouds to drizzle: never sustained rain.
        WeatherIntent::Overcast => (3, 6),
        WeatherIntent::Wet | WeatherIntent::Unpredictable => (0, last),
    }
}

/// Deterministic: same recipe + same seed + same timeline → exactly the same
/// slots (METEO§5.4). Pure, testable.
///
/// The output is always playable by base-schedule, which ships with CSP: at
/// most five slots of equal duration, each within 1..=30 minutes (METEO§11).
/// A launch longer than 150 minutes therefore loops — validation says so.
///
/// METEO§5.4's seasonal hints (no snow in summer…) are not a parameter yet:
/// the severity scale has no snow nor sleet, so they would have nothing to
/// exclude. They come with the first condition that needs them.
pub fn generate_slots(recipe: &WeatherRecipe, seed: u64, timeline: &[SessionSpan]) -> Vec<WeatherSlot> {
    let mut rng = SplitMix64(seed);
    let lean = lean_of(recipe);

    let total = target_total_min(recipe, timeline);
    let max_per_slot = u32::from(*SCHEDULE_SLOT_MINUTES.end());
    let needed = total.div_ceil(max_per_slot) as usize;
    let drawn = rng.range(1 + lean, (2 + lean).min(SCHEDULE_MAX_SLOTS));
    let count = drawn.max(needed).min(SCHEDULE_MAX_SLOTS);
    let per_slot = total
        .div_ceil(count as u32)
        .clamp(u32::from(*SCHEDULE_SLOT_MINUTES.start()), max_per_slot) as u16;

    draw_ranks(&mut rng, recipe.intent, count, lean)
        .into_iter()
        .map(|rank| WeatherSlot {
            condition: SEVERITY_SCALE[rank],
            duration_min: per_slot,
        })
        .collect()
}

/// The opening sky of `count` draws of `intent`, one per seed `0..count`
/// (CHAMP§14.1bis): an example of what a season of drawn rounds gives, shown
/// before its rounds exist. Each round draws on its own seed at creation, so
/// the season's real draw differs; only the walk of the intent is the same.
pub fn sample_skies(intent: WeatherIntent, count: usize) -> Vec<crate::condition::WeatherCondition> {
    let recipe = WeatherRecipe {
        intent,
        volatility: 0.5,
        target_duration_min: None,
    };
    (0..count as u64)
        .map(|i| generate_slots(&recipe, i.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x005E_A50A, &[])[0].condition)
        .collect()
}

/// A free draw changes the weather at least about once in this many minutes:
/// a long launch is not left under one sky because the volatility is low.
const FREE_SLOT_TYPICAL_MIN: u32 = 60;
/// More slots than this would be noise, even over 24 hours.
const FREE_MAX_SLOTS: usize = 48;

/// The draw of a plan pureCtrl will play, through the session plan Pit Box
/// writes (METEO§5.4, METEO§4.2): neither base-schedule's five slots nor its
/// equal durations — slots of unequal lengths, as many as the launch needs,
/// and no loop since the plan covers the whole launch.
///
/// Deterministic like `generate_slots`, and pinned on its own: same recipe,
/// seed and timeline, same slots. The conditions follow the same walk; only
/// the count and the lengths differ.
pub fn generate_free_slots(recipe: &WeatherRecipe, seed: u64, timeline: &[SessionSpan]) -> Vec<WeatherSlot> {
    let mut rng = SplitMix64(seed);
    let lean = lean_of(recipe);
    let total = target_total_min(recipe, timeline).min(u32::from(u16::MAX));
    let needed = total.div_ceil(FREE_SLOT_TYPICAL_MIN) as usize;
    let drawn = rng.range(1 + lean, 2 + lean);
    let count = drawn.max(needed).min(FREE_MAX_SLOTS).min(total as usize).max(1);
    let ranks = draw_ranks(&mut rng, recipe.intent, count, lean);
    let lengths = split_unequally(&mut rng, total, count, lean);
    ranks
        .into_iter()
        .zip(lengths)
        .map(|(rank, duration_min)| WeatherSlot {
            condition: SEVERITY_SCALE[rank],
            duration_min,
        })
        .collect()
}

/// `total` minutes in `count` lengths that add up to it exactly, each of at
/// least a minute. The rest is shared by weights drawn close together at low
/// volatility (2 to 4: the lengths stay near each other) and far apart at high
/// volatility (1 to 5).
fn split_unequally(rng: &mut SplitMix64, total: u32, count: usize, lean: usize) -> Vec<u16> {
    let lo = if lean == 0 { 2 } else { 1 };
    let weights: Vec<u32> = (0..count).map(|_| rng.range(lo, 6 - lo) as u32).collect();
    let sum: u32 = weights.iter().sum();
    let rest = total - count as u32;
    let mut lengths: Vec<u16> = weights.iter().map(|w| (1 + rest * w / sum) as u16).collect();
    let given: u32 = lengths.iter().map(|l| u32::from(*l)).sum();
    if let Some(last) = lengths.last_mut() {
        *last += (total - given) as u16;
    }
    lengths
}

/// How far the volatility leans: 0 → 1 to 2 slots, one step apart; 3 → 4 to 5
/// slots, up to four steps.
fn lean_of(recipe: &WeatherRecipe) -> usize {
    let volatility = if recipe.volatility.is_nan() {
        0.0
    } else {
        recipe.volatility.clamp(0.0, 1.0)
    };
    (volatility * 3.0).round() as usize
}

/// The conditions of `count` slots, as ranks on `SEVERITY_SCALE`: a walk within
/// the intent's bounds, at most `1 + lean` steps at a time, raised to rain
/// when `Wet` drew none (METEO§5.3).
fn draw_ranks(rng: &mut SplitMix64, intent: WeatherIntent, count: usize, lean: usize) -> Vec<usize> {
    let max_step = 1 + lean;
    let (lo, hi) = intent_bounds(intent);
    let mut ranks = Vec::with_capacity(count);
    let mut current = rng.range(lo, hi);
    ranks.push(current);
    for _ in 1..count {
        let down = current.saturating_sub(max_step).max(lo);
        let up = (current + max_step).min(hi);
        current = rng.range(down, up);
        ranks.push(current);
    }
    if intent == WeatherIntent::Wet && ranks.iter().all(|r| *r < FIRST_RAIN_RANK) {
        force_rain(&mut ranks, rng, max_step, hi);
    }
    ranks
}

/// `Wet` promises rain (METEO§5.3): raise one slot to rain, then raise its
/// neighbours just enough that no jump exceeds `max_step` — raising never leaves
/// the bounds of `Wet`, which span the whole scale.
fn force_rain(ranks: &mut [usize], rng: &mut SplitMix64, max_step: usize, hi: usize) {
    let k = rng.range(0, ranks.len() - 1);
    ranks[k] = rng.range(FIRST_RAIN_RANK, hi);
    for j in (0..k).rev() {
        ranks[j] = ranks[j].max(ranks[j + 1].saturating_sub(max_step));
    }
    for j in k + 1..ranks.len() {
        ranks[j] = ranks[j].max(ranks[j - 1].saturating_sub(max_step));
    }
}

/// METEO§5.4: the recipe's target, else the end of the last session, else an
/// hour. A race of unknown length (no lap history) counts for that hour on top
/// of the sessions before it — aiming at the end of qualifying would leave the
/// whole race to the loop.
fn target_total_min(recipe: &WeatherRecipe, timeline: &[SessionSpan]) -> u32 {
    if let Some(target) = recipe.target_duration_min.filter(|t| *t > 0) {
        return u32::from(target);
    }
    let known_end = timeline_end_min(timeline).unwrap_or(0.0).ceil() as u32;
    if timeline.iter().any(|s| s.estimated && s.duration_min <= 0.0) {
        return known_end + FALLBACK_DURATION_MIN;
    }
    if known_end >= 1 {
        known_end
    } else {
        FALLBACK_DURATION_MIN
    }
}

/// Longest launch a generated plan covers before base-schedule loops.
pub const GENERATED_MAX_COVERAGE_MIN: u32 = SCHEDULE_MAX_SLOTS as u32 * *SCHEDULE_SLOT_MINUTES.end() as u32;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::condition::WeatherCondition;
    use crate::plan::SessionKind;

    /// CHAMP§14.1bis: the example of a drawn season is the generator's own
    /// walk — one sky per round, the same twice, never rain when dry.
    #[test]
    fn a_season_sample_is_one_sky_per_round_and_stable() {
        let dry = sample_skies(WeatherIntent::Dry, 8);
        assert_eq!(dry.len(), 8, "one sky per round");
        assert_eq!(dry, sample_skies(WeatherIntent::Dry, 8), "the same example twice");
        let rank = |c: &WeatherCondition| SEVERITY_SCALE.iter().position(|x| x == c).unwrap();
        assert!(
            dry.iter().all(|c| rank(c) < FIRST_RAIN_RANK),
            "a dry season never rains"
        );
    }

    fn recipe(intent: WeatherIntent, volatility: f32) -> WeatherRecipe {
        WeatherRecipe {
            intent,
            volatility,
            target_duration_min: None,
        }
    }

    fn race_of(minutes: f32) -> Vec<SessionSpan> {
        vec![SessionSpan {
            kind: SessionKind::Race,
            start_min: 0.0,
            duration_min: minutes,
            estimated: false,
        }]
    }

    fn rank(slot: &WeatherSlot) -> usize {
        slot.condition
            .severity_rank()
            .expect("generated conditions are on the scale")
    }

    /// METEO§5.4: same inputs, same slots — what makes a seeded round fair and
    /// an archived race replayable.
    #[test]
    fn the_draw_is_deterministic() {
        let r = recipe(WeatherIntent::Unpredictable, 0.7);
        for seed in [0, 1, 42, u64::MAX] {
            assert_eq!(
                generate_slots(&r, seed, &race_of(45.0)),
                generate_slots(&r, seed, &race_of(45.0)),
                "seed {seed} draws twice the same"
            );
        }
    }

    /// Stability across versions (METEO§5.5): this exact draw is pinned. If
    /// this test fails, every archived generated race replays differently —
    /// change the expectation only for a deliberate change of the draw.
    #[test]
    fn the_draw_is_pinned_across_versions() {
        let slots = generate_slots(&recipe(WeatherIntent::Wet, 0.5), 2026, &race_of(40.0));
        let pinned: Vec<(WeatherCondition, u16)> = slots.iter().map(|s| (s.condition, s.duration_min)).collect();
        assert_eq!(pinned, PINNED_WET_2026, "the draw of seed 2026 must not move");
        assert_eq!(
            derive_launch_seed(2026, 0),
            PINNED_LAUNCH_SEED,
            "the derivation must not move"
        );
    }

    const PINNED_WET_2026: &[(WeatherCondition, u16)] = &[
        (WeatherCondition::Drizzle, 10),
        (WeatherCondition::HeavyDrizzle, 10),
        (WeatherCondition::HeavyDrizzle, 10),
        (WeatherCondition::LightRain, 10),
    ];
    const PINNED_LAUNCH_SEED: u64 = 5_679_585_848_399_652_423;

    /// METEO§5.3: the guarantees of the intents hold on every seed, not just
    /// on a lucky one.
    #[test]
    fn intents_keep_their_promises_on_every_seed() {
        for seed in 0..2000u64 {
            for volatility in [0.0, 0.5, 1.0] {
                let dry = generate_slots(&recipe(WeatherIntent::Dry, volatility), seed, &[]);
                assert!(
                    dry.iter().all(|s| !s.condition.is_precipitation()),
                    "Dry never drizzles (seed {seed})"
                );
                let overcast = generate_slots(&recipe(WeatherIntent::Overcast, volatility), seed, &[]);
                assert!(
                    overcast.iter().all(|s| !s.condition.is_rain()),
                    "Overcast never rains (seed {seed})"
                );
                let wet = generate_slots(&recipe(WeatherIntent::Wet, volatility), seed, &[]);
                assert!(
                    wet.iter().any(|s| s.condition.is_rain()),
                    "Wet always rains (seed {seed})"
                );
            }
        }
    }

    /// METEO§5.4, METEO§11: the output is always playable by base-schedule, and a
    /// low volatility moves one step at a time while a high one may jump.
    #[test]
    fn slots_fit_base_schedule_and_volatility_bounds_the_jumps() {
        for seed in 0..2000u64 {
            for (volatility, max_step) in [(0.0, 1), (1.0, 4)] {
                let slots = generate_slots(&recipe(WeatherIntent::Wet, volatility), seed, &race_of(500.0));
                assert!(!slots.is_empty() && slots.len() <= 5, "one to five slots");
                assert!(
                    slots.iter().all(|s| s.duration_min == slots[0].duration_min),
                    "equal durations"
                );
                assert!(
                    (1..=30).contains(&slots[0].duration_min),
                    "within base-schedule's range"
                );
                for pair in slots.windows(2) {
                    assert!(
                        rank(&pair[0]).abs_diff(rank(&pair[1])) <= max_step,
                        "volatility {volatility} jumps at most {max_step} (seed {seed})"
                    );
                }
            }
        }
    }

    /// METEO§5.4: the plan aims at the end of the last session, and a long
    /// launch gets as many slots as it takes, up to the five base-schedule plays.
    #[test]
    fn the_plan_covers_the_launch_when_it_can() {
        let slots = generate_slots(&recipe(WeatherIntent::Dry, 0.0), 7, &race_of(100.0));
        let total: u32 = slots.iter().map(|s| u32::from(s.duration_min)).sum();
        assert!(total >= 100, "a 100-minute launch is covered, got {total}");
        let no_timeline = generate_slots(&recipe(WeatherIntent::Dry, 0.0), 7, &[]);
        let total: u32 = no_timeline.iter().map(|s| u32::from(s.duration_min)).sum();
        assert!(total >= 60, "an hour without a timeline, got {total}");
    }

    /// METEO§5.4: a race of unknown length still gets its hour, after the
    /// sessions before it — not a plan that stops at the end of qualifying.
    #[test]
    fn a_race_of_unknown_length_counts_for_an_hour() {
        let weekend = vec![
            SessionSpan {
                kind: SessionKind::Qualifying,
                start_min: 0.0,
                duration_min: 30.0,
                estimated: false,
            },
            SessionSpan {
                kind: SessionKind::Race,
                start_min: 30.0,
                duration_min: 0.0,
                estimated: true,
            },
        ];
        let slots = generate_slots(&recipe(WeatherIntent::Dry, 0.0), 7, &weekend);
        let total: u32 = slots.iter().map(|s| u32::from(s.duration_min)).sum();
        assert!(total >= 90, "30 min of qualifying + an hour of race, got {total}");
    }

    /// METEO§5.4: the free draw is pinned on its own, like the schedule draw —
    /// an archived seed played by Pure replays the same weather.
    #[test]
    fn the_free_draw_is_pinned_across_versions() {
        let slots = generate_free_slots(&recipe(WeatherIntent::Wet, 0.5), 2026, &race_of(40.0));
        let pinned: Vec<(WeatherCondition, u16)> = slots.iter().map(|s| (s.condition, s.duration_min)).collect();
        assert_eq!(pinned, PINNED_FREE_WET_2026, "the free draw of seed 2026 must not move");
    }

    /// The same conditions as `PINNED_WET_2026` — the same walk — in lengths
    /// that differ and add up to the 40 minutes of the launch.
    const PINNED_FREE_WET_2026: &[(WeatherCondition, u16)] = &[
        (WeatherCondition::Drizzle, 9),
        (WeatherCondition::HeavyDrizzle, 3),
        (WeatherCondition::HeavyDrizzle, 14),
        (WeatherCondition::LightRain, 14),
    ];

    /// METEO§5.3, METEO§5.4: the free draw keeps the intents' promises and the
    /// volatility's bounds on every seed, covers the launch exactly, and is
    /// no longer held to five slots.
    #[test]
    fn the_free_draw_keeps_its_promises_and_covers_the_launch() {
        for seed in 0..2000u64 {
            for (volatility, max_step) in [(0.0, 1), (0.5, 3), (1.0, 4)] {
                let dry = generate_free_slots(&recipe(WeatherIntent::Dry, volatility), seed, &[]);
                assert!(
                    dry.iter().all(|s| !s.condition.is_precipitation()),
                    "Dry never drizzles"
                );
                let overcast = generate_free_slots(&recipe(WeatherIntent::Overcast, volatility), seed, &[]);
                assert!(overcast.iter().all(|s| !s.condition.is_rain()), "Overcast never rains");
                let wet = generate_free_slots(&recipe(WeatherIntent::Wet, volatility), seed, &race_of(500.0));
                assert!(
                    wet.iter().any(|s| s.condition.is_rain()),
                    "Wet always rains (seed {seed})"
                );
                let total: u32 = wet.iter().map(|s| u32::from(s.duration_min)).sum();
                assert_eq!(total, 500, "the whole launch, nothing to loop (seed {seed})");
                assert!(wet.len() > 5, "more than base-schedule's five slots over 500 minutes");
                assert!(wet.iter().all(|s| s.duration_min >= 1), "no empty slot");
                for pair in wet.windows(2) {
                    assert!(
                        rank(&pair[0]).abs_diff(rank(&pair[1])) <= max_step,
                        "volatility {volatility} jumps at most {max_step} (seed {seed})"
                    );
                }
            }
        }
    }

    /// METEO§5.4: the free draw does give unequal lengths — the reason for it.
    #[test]
    fn the_free_draw_gives_unequal_lengths() {
        let unequal = (0..200u64)
            .map(|seed| generate_free_slots(&recipe(WeatherIntent::Unpredictable, 1.0), seed, &race_of(90.0)))
            .filter(|slots| slots.iter().any(|s| s.duration_min != slots[0].duration_min))
            .count();
        assert!(unequal > 150, "most draws have unequal lengths, got {unequal} of 200");
    }

    /// METEO§5.5: two launches of the same round draw from different seeds.
    #[test]
    fn launches_of_a_round_get_different_seeds() {
        let round = 123_456_789;
        assert_ne!(
            derive_launch_seed(round, 0),
            derive_launch_seed(round, 1),
            "sprint and race differ"
        );
        assert_ne!(derive_launch_seed(round, 0), round, "the derivation changes the seed");
    }
}
