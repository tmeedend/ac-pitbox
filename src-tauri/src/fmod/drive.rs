//! How the engine is driven over time, apart from FMOD itself: the start
//! sequence, the throttle the slider's gestures imply, the showcase routine,
//! and the watch that tells a silent engine event (FMOD§4.1, FMOD§6bis to
//! FMOD§6septies).
//!
//! All of it is **clockless** — time comes in through `tick`/`observe` — and
//! touches no DLL, which is what lets it be tested without a game or a sound
//! card. The thread in `engine.rs` owns the instances and hands these models
//! the 20 ms tick.

use std::time::Duration;

/// How long an engine event is listened to before being called silent.
///
/// Long enough to cover a start sequence (crank, catch and settle add up to
/// 2.6 s) and the samples' own fade-in; short enough that the log line sits
/// next to the click that caused it.
pub(super) const SILENCE_WINDOW: Duration = Duration::from_secs(3);

/// Loudest output peak still counted as nothing at all: -80 dBFS. A stock
/// engine at 1 rpm, the quietest it gets, peaks at 0.18 — measured on the GT40
/// — so nothing audible comes anywhere near.
const SILENCE_FLOOR: f32 = 1e-4;

/// Watches the output while an engine event starts, and says once whether it
/// stayed silent.
///
/// The case it exists for: `mpp_teslamodel3_perf` reuses a petrol car's bank
/// and its author emptied every engine event, as befits an electric car. They
/// play — `Playing`, every parameter accepted — and send exactly 0 to the
/// output at every engine speed and throttle. Nothing failed, so nothing was
/// written anywhere, and "I hear nothing" had no trace to be read back from.
///
/// Clockless like [`Throttle`]: time comes in through `observe`.
#[derive(Debug, Default)]
pub(super) struct SilenceWatch {
    elapsed: Duration,
    loudest: f32,
    /// Whether any reading came in at all: none means no mixing, which is not
    /// the same thing as a silent event.
    heard_anything: bool,
    pub(super) done: bool,
}

impl SilenceWatch {
    /// Takes one reading, `None` when nothing was mixed since the last one.
    /// Returns the loudest peak once, at the end of the window, when the event
    /// stayed below [`SILENCE_FLOOR`] throughout.
    pub(super) fn observe(&mut self, dt: Duration, peak: Option<f32>) -> Option<f32> {
        if self.done {
            return None;
        }
        if let Some(peak) = peak {
            self.heard_anything = true;
            self.loudest = self.loudest.max(peak);
        }
        self.elapsed += dt;
        if self.loudest >= SILENCE_FLOOR {
            self.done = true;
            return None;
        }
        if self.elapsed < SILENCE_WINDOW {
            return None;
        }
        self.done = true;
        self.heard_anything.then_some(self.loudest)
    }
}

/// Idle for a few seconds, then a handful of short throttle blips — someone
/// letting a bystander hear what the car has. FMOD§6bis.
///
/// It lives on the audio thread rather than in the interface for one reason:
/// a blip is 200 ms of rising engine speed, and driving that from the webview
/// would mean an IPC round trip per step. The 20 ms tick is already here.
pub(super) struct Showcase {
    idle_rev: f32,
    ceiling: f32,
    /// Where the limiter actually is, when the car states one. Kept apart from
    /// `ceiling` because the two only coincide by accident — see
    /// [`REDLINE_FRACTION`].
    redline: f32,
    phase: Phase,
    /// Time inside the current phase. Fed by the caller rather than read from a
    /// clock, so the routine can be exercised in a test without sleeping
    /// through a minute of engine noise.
    elapsed: Duration,
    span: Duration,
    /// Whether the blip under way is one of the ones that reaches the limiter —
    /// the only ones allowed to hang there.
    at_limiter: bool,
    /// Blips left in the current burst.
    left: u32,
    /// Engine speed this blip is reaching for.
    peak: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// Ticking over, waiting. This is most of the time.
    Idle,
    /// Foot going down.
    Attack,
    /// Held at the top, briefly.
    Hold,
    /// Foot off, revs falling.
    Release,
    /// Between two blips of the same burst.
    Gap,
}

/// How long the engine idles between two bursts. The user asked for 3 to 7
/// seconds, and the randomness is the point: a fixed interval reads as a
/// machine, an irregular one as somebody being pleased with their car.
const IDLE_SPAN: (f32, f32) = (3.0, 7.0);
const BLIPS_PER_BURST: (u32, u32) = (2, 5);

/// Milliseconds a blip takes to rise, before the part that depends on how far
/// it is reaching.
///
/// The first version drew this from a flat 150–260 ms and it was audibly wrong:
/// a ratio of 1.7 between the fastest and the slowest is not enough to hear, so
/// every prod of the throttle had the same urgency and the routine sounded
/// mechanical. Two things fix it — the reach-proportional part below, and the
/// occasional lazy one.
const ATTACK_BASE_MS: (u32, u32) = (110, 230);
/// …plus this much, in proportion to how far up the rev range the blip goes.
/// A real engine has inertia: a flick to 3000 rpm is over before a pull to the
/// limiter has got going. This is what makes a big blip *sound* big rather than
/// just end higher.
const ATTACK_REACH_MS: (u32, u32) = (150, 380);
/// And now and then, someone leaning on it rather than flicking it.
const LAZY_ODDS: f32 = 0.30;
const LAZY_FACTOR: (f32, f32) = (1.45, 2.10);

const HOLD_MS: (u32, u32) = (60, 150);
/// Held **against the limiter**, when a blip went all the way up: the engine
/// sits there bouncing instead of being let go straight away.
///
/// Capped at a second and a half on purpose. It is a demonstration of what the
/// car can do, not a demonstration of abusing it, and a limiter held longer
/// than that stops being impressive and becomes uncomfortable.
const LIMITER_HOLD_MS: (u32, u32) = (700, 1500);
/// Odds of hanging on the limiter, **among the blips that reach it** — so
/// roughly one blip in seven overall.
const LIMITER_HOLD_ODDS: f32 = 0.5;

/// Falling back to idle, before the reach-proportional part: coming down from
/// the limiter takes longer than coming down from 3000 rpm.
const RELEASE_BASE_MS: (u32, u32) = (280, 420);
const RELEASE_REACH_MS: (u32, u32) = (220, 420);
const GAP_MS: (u32, u32) = (120, 360);
/// Fraction of the car's own ceiling a normal blip reaches.
const PEAK_FRACTION: (f32, f32) = (0.50, 0.75);
/// …and now and then, right onto the limiter. Slightly past it on purpose: an
/// engine held against its stop bounces around it rather than resting below,
/// and the limiter event only sounds while the needle is actually there.
///
/// **A fraction of the rev ceiling is not the same thing as the limiter**, and
/// conflating the two silenced the limiter entirely for a while. When the
/// ceiling came from the power curve the two were far apart — 8000 against a
/// real 6500 on the GT40 — so 88–97 % of it landed *above* the stop. Once the
/// ceiling became the stop itself, the same 88–97 % landed 130 rpm *below* the
/// trigger, and the sound could never fire.
const REDLINE_FRACTION: (f32, f32) = (1.0, 1.02);
const REDLINE_ODDS: f32 = 0.28;

fn span_ms(range: (u32, u32)) -> Duration {
    Duration::from_millis(fastrand::u32(range.0..=range.1) as u64)
}

fn between(range: (f32, f32)) -> f32 {
    range.0 + fastrand::f32() * (range.1 - range.0)
}

impl Showcase {
    pub(super) fn new(idle_rev: f32, ceiling: f32, redline: Option<f32>) -> Self {
        Showcase {
            idle_rev,
            ceiling,
            // Without a stated limiter there is no limiter sound either, so the
            // top of the range is as good a place as any to reach for.
            redline: redline.unwrap_or(ceiling * 0.95),
            phase: Phase::Idle,
            elapsed: Duration::ZERO,
            // Start on a short idle rather than blipping the instant it is
            // switched on: the first thing heard should be the engine ticking
            // over.
            span: Duration::from_secs_f32(between((1.5, 3.0))),
            at_limiter: false,
            left: 0,
            peak: idle_rev,
        }
    }

    /// Chooses the top of the next blip, and remembers whether it is one of the
    /// ones that reaches the limiter.
    fn pick_peak(&mut self) {
        self.at_limiter = fastrand::f32() < REDLINE_ODDS;
        self.peak = if self.at_limiter {
            // Onto the stop itself, wherever the car says it is.
            self.redline * between(REDLINE_FRACTION)
        } else {
            self.ceiling * between(PEAK_FRACTION)
        }
        .max(self.idle_rev + 500.0);
    }

    /// How far up its own range this blip is reaching, 0 to 1. Both the rise
    /// and the fall are stretched by it.
    fn reach_fraction(&self) -> f32 {
        ((self.peak - self.idle_rev) / (self.ceiling - self.idle_rev).max(1.0)).clamp(0.0, 1.0)
    }

    fn attack_span(&self) -> Duration {
        let base = fastrand::u32(ATTACK_BASE_MS.0..=ATTACK_BASE_MS.1) as f32;
        let reach = fastrand::u32(ATTACK_REACH_MS.0..=ATTACK_REACH_MS.1) as f32 * self.reach_fraction();
        let lazy = if fastrand::f32() < LAZY_ODDS {
            between(LAZY_FACTOR)
        } else {
            1.0
        };
        Duration::from_millis(((base + reach) * lazy) as u64)
    }

    fn release_span(&self) -> Duration {
        let base = fastrand::u32(RELEASE_BASE_MS.0..=RELEASE_BASE_MS.1) as f32;
        let reach = fastrand::u32(RELEASE_REACH_MS.0..=RELEASE_REACH_MS.1) as f32 * self.reach_fraction();
        Duration::from_millis((base + reach) as u64)
    }

    /// Advances the routine by `dt` and returns the engine speed and throttle
    /// to apply.
    pub(super) fn tick(&mut self, dt: Duration) -> (f32, f32) {
        self.elapsed += dt;
        // A `while`, not an `if`: a long stall — a debugger, a machine coming
        // back from sleep — must not leave the routine several phases behind.
        while self.elapsed >= self.span {
            self.elapsed -= self.span;
            self.advance();
        }
        let t = (self.elapsed.as_secs_f32() / self.span.as_secs_f32()).clamp(0.0, 1.0);
        let reach = self.peak - self.idle_rev;
        match self.phase {
            Phase::Idle | Phase::Gap => (self.idle_rev, 0.0),
            // Rises quickly then eases into the top, the way an engine under
            // full throttle actually behaves.
            Phase::Attack => (self.idle_rev + reach * t.powf(0.7), 1.0),
            Phase::Hold => (self.peak, 1.0),
            // Falls away fast at first, then hangs near idle.
            Phase::Release => (self.idle_rev + reach * (1.0 - t).powf(1.6), 0.0),
        }
    }

    fn advance(&mut self) {
        match self.phase {
            Phase::Idle => {
                self.left = fastrand::u32(BLIPS_PER_BURST.0..=BLIPS_PER_BURST.1);
                self.pick_peak();
                self.phase = Phase::Attack;
                self.span = self.attack_span();
            }
            Phase::Attack => {
                self.phase = Phase::Hold;
                // Only a blip that actually got to the limiter may sit on it.
                self.span = if self.at_limiter && fastrand::f32() < LIMITER_HOLD_ODDS {
                    span_ms(LIMITER_HOLD_MS)
                } else {
                    span_ms(HOLD_MS)
                };
            }
            Phase::Hold => {
                self.phase = Phase::Release;
                self.span = self.release_span();
            }
            Phase::Release => {
                self.left = self.left.saturating_sub(1);
                if self.left == 0 {
                    self.phase = Phase::Idle;
                    self.span = Duration::from_secs_f32(between(IDLE_SPAN));
                } else {
                    self.phase = Phase::Gap;
                    self.span = span_ms(GAP_MS);
                }
            }
            Phase::Gap => {
                self.pick_peak();
                self.phase = Phase::Attack;
                self.span = self.attack_span();
            }
        }
        // A zero span would spin `tick`'s loop forever.
        self.span = self.span.max(Duration::from_millis(1));
    }
}

/// How long the starter turns before the engine catches.
///
/// From what a CSP car does in the game: the key is held, a whine builds, and
/// the engine picks up after a beat. Short enough not to become a wait on a
/// button meant to start playing a sound.
const CRANK: Duration = Duration::from_millis(1300);

/// How long the engine takes to pick up once it fires.
const CATCH: Duration = Duration::from_millis(400);

/// And how long the flare takes to fall back to the idle.
const SETTLE: Duration = Duration::from_millis(900);

/// Cranking speed, as a fraction of the idle. A starter turns an engine far
/// slower than it idles — the whine is the starter's, the rumble underneath is
/// the engine being turned over.
const CRANK_FRACTION: f32 = 0.3;

/// How far past the idle it flares when it catches. Every engine does this; an
/// engine that reached its idle without overshooting sounds like a fade-in.
const CATCH_FLARE: f32 = 1.35;

/// What the engine is doing at one instant of the start.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Cranking {
    pub(super) rev: f32,
    pub(super) throttle: f32,
    /// Whether the starter should be sounding right now.
    pub(super) starter: bool,
    /// Set on the tick that ends the sequence.
    pub(super) done: bool,
}

/// Starting the engine, for a car that has an ignition event (FMOD§6sexies).
///
/// Clockless like [`Throttle`] and [`Showcase`]: time comes in through `tick`.
#[derive(Debug)]
pub(super) struct Startup {
    idle: f32,
    elapsed: Duration,
}

impl Startup {
    pub(super) fn new(idle: f32) -> Self {
        Startup {
            idle: idle.max(1.0),
            elapsed: Duration::ZERO,
        }
    }

    pub(super) fn tick(&mut self, dt: Duration) -> Cranking {
        self.elapsed += dt;
        let crank_rev = self.idle * CRANK_FRACTION;

        if self.elapsed < CRANK {
            // Turning over: the speed wavers up as the starter takes hold
            // rather than sitting flat, which would sound like a held note.
            let progress = self.elapsed.as_secs_f32() / CRANK.as_secs_f32();
            return Cranking {
                rev: crank_rev * (0.55 + 0.45 * progress),
                throttle: 0.0,
                starter: true,
                done: false,
            };
        }

        let since = self.elapsed - CRANK;
        if since < CATCH {
            // It fires: the speed shoots past the idle, and the throttle opens
            // with it — this is the moment that makes a start sound like a
            // start and not like a volume fader.
            let progress = since.as_secs_f32() / CATCH.as_secs_f32();
            return Cranking {
                rev: crank_rev + (self.idle * CATCH_FLARE - crank_rev) * progress,
                throttle: 0.55 * (1.0 - progress),
                starter: false,
                done: false,
            };
        }

        let since = since - CATCH;
        let progress = (since.as_secs_f32() / SETTLE.as_secs_f32()).min(1.0);
        Cranking {
            rev: self.idle * CATCH_FLARE + (self.idle - self.idle * CATCH_FLARE) * progress,
            throttle: 0.0,
            starter: false,
            done: progress >= 1.0,
        }
    }
}

/// Throttle held while the slider is not moving.
///
/// Neither 0 nor 1: holding an engine at a speed takes a partly open throttle.
/// At 0 the ear would get engine braking while the reading does not move — the
/// two contradict each other, and the ear wins that argument.
pub const HOLD_THROTTLE: f32 = 0.3;

/// How long without slider movement counts as "put down".
///
/// A mouse drag arrives in bursts rather than continuously: too short a delay
/// and every gap between two pixels would lift off the throttle.
const SETTLE_AFTER: Duration = Duration::from_millis(180);

/// Time constant of the throttle plate, in seconds.
///
/// A real one opens in a few tens of milliseconds; what matters here is mostly
/// not switching abruptly between two layers of the bank, which is heard as a
/// click rather than as a pedal.
const THROTTLE_TAU: f32 = 0.07;

/// Below this change, the value is not sent to FMOD: it has converged, and
/// repeating it fifty times a second changes nothing.
const THROTTLE_EPSILON: f32 = 0.002;

/// The throttle, deduced from **which way the rev slider is moving**.
///
/// The slider states an engine speed, but the gesture says something its
/// position cannot: one climbs to 5000 rpm *on the throttle* and comes back
/// down *off* it. Without this a mod was only ever heard under load — half of
/// what a bank holds, the off-throttle layers of FMOD§2.4, stayed inaudible.
///
/// Deliberately clockless: time comes in through `tick`, which makes the rule
/// testable without FMOD running.
#[derive(Debug)]
pub(super) struct Throttle {
    /// Smoothed value, the one the event is given.
    pub(super) current: f32,
    /// What it moves towards: 1 while rising, 0 while falling, hold at rest.
    target: f32,
    /// How long the slider has been still.
    still: Duration,
    /// What the pointer says about the pedal, when a pointer is on the slider
    /// at all. `None`: nobody is holding it - keyboard, gamepad, or a slider
    /// simply left alone - and the direction rule below decides on its own.
    /// `Some(true)`: the button is down, which IS the pedal down. `Some(false)`:
    /// it was released, foot off.
    pedal: Option<bool>,
    /// Last value actually handed to FMOD. `None` until something has been,
    /// and after a take-over, which has to force a send.
    sent: Option<f32>,
}

impl Throttle {
    pub(super) fn new() -> Self {
        // The slider has not moved yet, so the starting state is the resting
        // one — which is also what the play command set before `Start`.
        Throttle {
            current: HOLD_THROTTLE,
            target: HOLD_THROTTLE,
            still: SETTLE_AFTER,
            pedal: None,
            sent: Some(HOLD_THROTTLE),
        }
    }

    /// The pointer just took the slider, or let it go.
    ///
    /// Reported apart from the movement because it says what a movement cannot:
    /// a slider held still, button down, is an engine held ON the throttle -
    /// where the direction rule alone had no choice but to read the stillness
    /// as "put down" and settle back (reported: holding the slider in place
    /// dropped the sound to the off-throttle layers).
    pub(super) fn pedal_set(&mut self, down: bool) {
        self.pedal = Some(down);
        self.target = if down { 1.0 } else { 0.0 };
        self.still = Duration::ZERO;
    }

    /// The slider just went from `from` to `to`.
    pub(super) fn slider_moved(&mut self, from: f32, to: f32) {
        self.still = Duration::ZERO;
        // Moving with no button held is not the pointer: keyboard or gamepad,
        // which have no pedal to press - what stillness means goes back to the
        // direction rule's own answer. A held button keeps its meaning.
        if self.pedal != Some(true) {
            self.pedal = None;
        }
        // The same value sent again — which happens, the slider emits on every
        // pixel it passes over — is not a movement and says nothing about a
        // direction.
        if to > from {
            self.target = 1.0;
        } else if to < from {
            self.target = 0.0;
        }
    }

    /// Takes back control from the showcase routine, which drove the throttle
    /// itself: whatever the last blip left behind, this is the resting state.
    pub(super) fn take_over(&mut self) {
        self.current = HOLD_THROTTLE;
        self.target = HOLD_THROTTLE;
        self.still = SETTLE_AFTER;
        self.pedal = None;
        // `sent` is forgotten on purpose: the value has to reach FMOD again on
        // the next tick, or the event would stay wherever the last blip left it.
        self.sent = None;
    }

    /// Advances one tick and returns the value to hand over, or `None` when it
    /// has not moved enough to be worth the trip.
    pub(super) fn tick(&mut self, dt: Duration) -> Option<f32> {
        self.still += dt;
        // What a slider that has stopped moving means - the direction it was
        // last moving in has already had its say in `slider_moved`, and holds
        // until the settling delay tells a paused drag from a hand at rest.
        match self.pedal {
            // Released is released: it does not drift back to anything, so the
            // off-throttle layers stay listenable without holding a drag.
            Some(false) => self.target = 0.0,
            // Held still is an engine held ON the throttle, for as long as the
            // button is down. Coming back DOWN the range stays a lift-off all
            // the same: that is the deceleration, and it is the hand that
            // controls how far it goes - `slider_moved` above owns that half.
            Some(true) if self.still >= SETTLE_AFTER => self.target = 1.0,
            None if self.still >= SETTLE_AFTER => self.target = HOLD_THROTTLE,
            _ => {}
        }
        // Exponential approach: the step follows `dt`, so a tick stretched by a
        // command arriving in between does not make the value jump.
        let k = 1.0 - (-dt.as_secs_f32() / THROTTLE_TAU).exp();
        self.current += (self.target - self.current) * k;
        self.current = self.current.clamp(0.0, 1.0);
        if self
            .sent
            .is_some_and(|sent| (self.current - sent).abs() <= THROTTLE_EPSILON)
        {
            return None;
        }
        self.sent = Some(self.current);
        Some(self.current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fmod::engine::{LIMITER_MARGIN, TICK};

    /// Runs the model for `ms` with nobody touching the slider, and returns
    /// where the throttle ended up.
    fn coast(throttle: &mut Throttle, ms: u64) -> f32 {
        let mut last = throttle.current;
        for _ in 0..(ms / 20) {
            if let Some(value) = throttle.tick(TICK) {
                last = value;
            }
        }
        last
    }

    /// `mpp_teslamodel3_perf`: an event that plays and sends exactly 0 to the
    /// output is reported once, at the end of the window.
    #[test]
    fn an_engine_that_stays_silent_is_reported_once() {
        let mut watch = SilenceWatch::default();
        let mut reports = Vec::new();
        for _ in 0..(SILENCE_WINDOW.as_millis() / TICK.as_millis() + 50) {
            reports.extend(watch.observe(TICK, Some(0.0)));
        }
        assert_eq!(reports, vec![0.0], "one report, carrying the loudest peak");
    }

    /// A stock engine at its quietest is far above the floor: never reported,
    /// even if it only comes in after a silent start (a starter, a fade-in).
    #[test]
    fn an_engine_heard_within_the_window_is_never_reported() {
        let mut watch = SilenceWatch::default();
        let mut reports = Vec::new();
        for step in 0..400 {
            let peak = if step < 100 { 0.0 } else { 0.18 };
            reports.extend(watch.observe(TICK, Some(peak)));
        }
        assert!(reports.is_empty(), "audible within the window: {reports:?}");
    }

    /// No reading at all means nothing was mixed — a missing audio device, not
    /// a silent bank — and saying "silent bank" there would send the diagnosis
    /// the wrong way.
    #[test]
    fn no_reading_at_all_is_not_called_silence() {
        let mut watch = SilenceWatch::default();
        let reports: Vec<f32> = (0..400).filter_map(|_| watch.observe(TICK, None)).collect();
        assert!(reports.is_empty(), "nothing measured, nothing claimed");
    }

    /// Walks a whole start and returns every step it went through.
    fn whole_start(idle: f32) -> Vec<Cranking> {
        let mut startup = Startup::new(idle);
        let mut steps = Vec::new();
        for _ in 0..400 {
            let step = startup.tick(TICK);
            let done = step.done;
            steps.push(step);
            if done {
                break;
            }
        }
        steps
    }

    /// The shape of a start, in the order a start has: the starter turns below
    /// the idle, the engine catches above it, then it settles on it.
    #[test]
    fn a_start_cranks_then_catches_then_settles() {
        let steps = whole_start(1000.0);
        let last = steps.last().expect("the sequence ends");
        assert!(last.done, "it finishes rather than running forever");

        let cranking: Vec<_> = steps.iter().filter(|s| s.starter).collect();
        assert!(!cranking.is_empty(), "the starter turns");
        assert!(
            cranking.iter().all(|s| s.rev < 1000.0),
            "an engine being turned over never reaches its idle"
        );

        let peak = steps.iter().map(|s| s.rev).fold(0.0_f32, f32::max);
        assert!(peak > 1000.0, "it flares past the idle when it fires, got {peak}");
        assert!((last.rev - 1000.0).abs() < 20.0, "and settles on it, got {}", last.rev);
    }

    /// The starter stops the moment the engine fires — it must not still be
    /// grinding under a running engine.
    #[test]
    fn the_starter_stops_when_the_engine_catches() {
        let steps = whole_start(1000.0);
        let last_crank = steps.iter().rposition(|s| s.starter).expect("the starter turns");
        assert!(
            steps[last_crank + 1..].iter().all(|s| !s.starter),
            "once released it stays released"
        );
        assert!(
            steps[last_crank + 1..].iter().any(|s| s.rev > 1000.0),
            "and what follows is the engine picking up"
        );
    }

    /// The flare comes with the throttle, which is what makes it sound like an
    /// engine firing rather than a fader being pushed.
    #[test]
    fn catching_opens_the_throttle_briefly() {
        let steps = whole_start(1000.0);
        assert!(steps.iter().any(|s| s.throttle > 0.4), "it fires with some throttle");
        let last = steps.last().expect("the sequence ends");
        assert_eq!(last.throttle, 0.0, "and is off it again once settled");
    }

    /// Every engine speed handed to an event stays a plausible one, whatever
    /// the idle — an F1 idling at 3900 and a van at 800 go through the same code.
    #[test]
    fn a_start_is_sane_at_both_ends_of_the_idle_range() {
        for idle in [700.0, 1000.0, 3900.0] {
            for step in whole_start(idle) {
                assert!(
                    step.rev >= 0.0 && step.rev <= idle * 2.0,
                    "sane speed at idle {idle}: {}",
                    step.rev
                );
                assert!((0.0..=1.0).contains(&step.throttle), "sane throttle: {}", step.throttle);
            }
        }
    }

    /// The rule of FMOD§6quater: pushing the slider up is accelerating.
    #[test]
    fn pushing_the_slider_up_opens_the_throttle() {
        let mut throttle = Throttle::new();
        throttle.slider_moved(1000.0, 1400.0);
        let after = coast(&mut throttle, 100);
        assert!(after > 0.8, "climbing means on the throttle, got {after} after 100 ms");
    }

    /// And the half that was missing before: pulling it back down is lifting
    /// off, which is what makes the off-throttle layers of the bank audible.
    #[test]
    fn pulling_the_slider_down_closes_the_throttle() {
        let mut throttle = Throttle::new();
        throttle.slider_moved(5000.0, 4600.0);
        let after = coast(&mut throttle, 100);
        assert!(after < 0.1, "coming down means off the throttle, got {after}");
    }

    /// A slider that is being dragged arrives in bursts, and the gaps between
    /// two pixels must not be read as letting go.
    #[test]
    fn a_gap_inside_a_drag_does_not_lift_off() {
        let mut throttle = Throttle::new();
        throttle.slider_moved(1000.0, 1200.0);
        coast(&mut throttle, 100);
        throttle.slider_moved(1200.0, 1400.0);
        let during = coast(&mut throttle, 100);
        assert!(during > 0.8, "still accelerating across the gap, got {during}");
    }

    /// Slider put down: the engine holds its speed, so the throttle holds too —
    /// neither wide open nor shut, which would be engine braking at a steady
    /// reading.
    #[test]
    fn a_still_slider_settles_on_the_holding_throttle() {
        let mut throttle = Throttle::new();
        throttle.slider_moved(1000.0, 4000.0);
        coast(&mut throttle, 100);
        let settled = coast(&mut throttle, 1000);
        assert!(
            (settled - HOLD_THROTTLE).abs() < 0.02,
            "settles on the holding value, got {settled}"
        );
    }

    /// The reported bug, as a rule: a slider held still with the button down is
    /// an engine held ON the throttle, for as long as it is held. The direction
    /// rule alone read that stillness as "put down" and settled back, which is
    /// what dropped the sound to the off-throttle layers under a motionless
    /// hand.
    #[test]
    fn a_held_button_keeps_the_throttle_open_however_long_it_is_held() {
        let mut throttle = Throttle::new();
        throttle.pedal_set(true);
        throttle.slider_moved(1000.0, 4000.0);
        let opened = coast(&mut throttle, 100);
        assert!(opened > 0.8, "on the throttle while climbing, got {opened}");
        let still_held = coast(&mut throttle, 3000);
        assert!(
            still_held > 0.9,
            "and three seconds of stillness change nothing, got {still_held}"
        );
    }

    /// Letting go is lifting off, and it stays lifted: what makes the
    /// off-throttle layers listenable without having to drag the slider down.
    #[test]
    fn releasing_the_button_lifts_off_and_stays_off() {
        let mut throttle = Throttle::new();
        throttle.pedal_set(true);
        coast(&mut throttle, 100);
        throttle.pedal_set(false);
        // From wide open rather than from the holding value, so the plate takes
        // a couple of time constants to shut - hence 300 ms and not 100.
        let after = coast(&mut throttle, 300);
        assert!(after < 0.05, "off the throttle on release, got {after}");
        let later = coast(&mut throttle, 3000);
        assert!(later < 0.1, "and it does not drift back to holding, got {later}");
    }

    /// The button says what stillness means, never what a movement means:
    /// coming back down the range is a lift-off whether or not it is held. That
    /// is the deceleration, and dragging is how the ear controls how far it
    /// goes - a held button that overrode the direction would take it away.
    #[test]
    fn dragging_down_is_a_lift_off_even_with_the_button_held() {
        let mut throttle = Throttle::new();
        throttle.pedal_set(true);
        throttle.slider_moved(5000.0, 4600.0);
        let falling = coast(&mut throttle, 100);
        assert!(falling < 0.1, "off the throttle on the way down, got {falling}");

        // And it stays off for as long as the hand keeps pulling it down,
        // gaps between two bursts of the drag included.
        throttle.slider_moved(4600.0, 4200.0);
        let still_falling = coast(&mut throttle, 100);
        assert!(still_falling < 0.1, "still off further down, got {still_falling}");

        // Stopping - button still down - is holding the engine there, which is
        // the rule the button was added for.
        let held_there = coast(&mut throttle, 1000);
        assert!(held_there > 0.9, "held still means back on it, got {held_there}");
    }

    /// The keyboard has no button to hold, so it keeps the whole direction rule,
    /// stillness included: it settles on the holding value rather than on wide
    /// open. Moving with nothing held is what hands the slider back to it.
    #[test]
    fn moving_without_the_button_returns_to_the_direction_rule() {
        let mut throttle = Throttle::new();
        throttle.pedal_set(true);
        throttle.pedal_set(false);
        coast(&mut throttle, 60);
        throttle.slider_moved(3000.0, 3400.0);
        // Not the 0.8 of the tests above: the plate starts from shut here
        // rather than from the holding value, and the settling delay pulls it
        // back down before it can get any higher than this.
        let arrows = coast(&mut throttle, 100);
        assert!(arrows > 0.7, "climbing by keyboard opens it again, got {arrows}");
        let settled = coast(&mut throttle, 1000);
        assert!(
            (settled - HOLD_THROTTLE).abs() < 0.02,
            "and a keyboard slider left alone settles on holding, got {settled}"
        );
    }

    /// The same value sent twice — the slider emits on every pixel it crosses —
    /// says nothing about a direction and must not change the throttle.
    #[test]
    fn a_repeated_value_is_not_a_direction() {
        let mut throttle = Throttle::new();
        throttle.slider_moved(3000.0, 2000.0);
        coast(&mut throttle, 100);
        throttle.slider_moved(2000.0, 2000.0);
        let after = coast(&mut throttle, 60);
        assert!(after < 0.1, "still off the throttle, got {after}");
    }

    /// Leaving the showcase must re-send the throttle even when the model's own
    /// value has not changed: the routine drove the parameter directly, so FMOD
    /// is wherever the last blip left it.
    #[test]
    fn taking_over_from_the_showcase_forces_a_send() {
        let mut throttle = Throttle::new();
        assert_eq!(throttle.tick(TICK), None, "nothing to send while at rest");
        throttle.take_over();
        assert!(
            throttle.tick(TICK).is_some(),
            "the holding value has to reach FMOD again"
        );
    }

    /// Whatever the sequence, the value handed to an event stays a ratio.
    #[test]
    fn the_throttle_stays_between_zero_and_one() {
        let mut throttle = Throttle::new();
        for step in 0..200 {
            let from = 1000.0 + (step % 7) as f32 * 500.0;
            throttle.slider_moved(from, from + if step % 3 == 0 { -800.0 } else { 900.0 });
            let value = coast(&mut throttle, 40);
            assert!((0.0..=1.0).contains(&value), "sane throttle at step {step}: {value}");
        }
    }

    /// Runs the routine for a simulated stretch and reports, per blip, how long
    /// each phase lasted and where it peaked. No sleeping: the clock is an
    /// argument, which is the whole reason `tick` takes one.
    fn simulate(seconds: u32) -> (Vec<Duration>, Vec<Duration>, f32, f32, bool) {
        let mut showcase = Showcase::new(900.0, 8000.0, Some(6500.0));
        let (mut attacks, mut holds) = (Vec::new(), Vec::new());
        let (mut peak, mut lowest, mut throttle_open) = (0.0_f32, f32::MAX, false);
        let (mut phase, mut phase_for) = (showcase.phase, Duration::ZERO);

        for _ in 0..(seconds as u64 * 1000 / TICK.as_millis() as u64) {
            let (rev, throttle) = showcase.tick(TICK);
            peak = peak.max(rev);
            lowest = lowest.min(rev);
            throttle_open |= throttle > 0.5;

            if showcase.phase == phase {
                phase_for += TICK;
            } else {
                match phase {
                    Phase::Attack => attacks.push(phase_for),
                    Phase::Hold => holds.push(phase_for),
                    _ => {}
                }
                phase = showcase.phase;
                phase_for = Duration::ZERO;
            }
        }
        (attacks, holds, peak, lowest, throttle_open)
    }

    /// A blip has to actually reach for the top of *this* engine, and come back
    /// to idle. Pure logic, no audio: the routine is a state machine.
    #[test]
    fn the_showcase_idles_then_reaches_for_the_top() {
        let (attacks, _, peak, lowest, throttle_open) = simulate(180);
        assert!(throttle_open, "a blip opens the throttle");
        assert!(!attacks.is_empty(), "three minutes must contain several blips");
        assert!(peak > 900.0 * 2.0, "a blip must be audible as one, peaked at {peak}");
        assert!(
            peak <= 8000.0,
            "and must never exceed the car's own ceiling, peaked at {peak}"
        );
        assert!(
            (lowest - 900.0).abs() < 1.0,
            "and it must come back to idle, lowest was {lowest}"
        );
    }

    /// The correction the user asked for: every blip used to be prodded at the
    /// same speed, because the rise was drawn from a flat 150–260 ms. A rise
    /// that also depends on how far it reaches, plus the occasional lazy one,
    /// has to produce a spread wide enough to *hear*.
    #[test]
    fn blips_do_not_all_rise_at_the_same_speed() {
        let (attacks, ..) = simulate(600);
        let shortest = attacks.iter().min().copied().expect("blips happened");
        let longest = attacks.iter().max().copied().expect("blips happened");
        assert!(
            longest.as_secs_f32() / shortest.as_secs_f32() >= 2.0,
            "the slowest rise must be at least twice the quickest, got {shortest:?} to {longest:?}"
        );
    }

    /// The regression this file most needed. A blip aiming at "88 % of the
    /// ceiling" sounds fine and looks fine, and yet the limiter event never
    /// fires — because the trigger sits at the stop itself, and 88 % of it is
    /// below. Reaching *high* is not the same as reaching *the limiter*, and
    /// nothing but this assertion tells the two apart.
    #[test]
    fn a_redline_blip_actually_crosses_the_limiter_threshold() {
        const LIMITER: f32 = 6500.0;
        let mut showcase = Showcase::new(900.0, LIMITER, Some(LIMITER));
        let mut highest = 0.0_f32;
        for _ in 0..(300 * 1000 / TICK.as_millis() as u64) {
            let (rev, _) = showcase.tick(TICK);
            highest = highest.max(rev);
        }
        assert!(
            highest >= LIMITER - LIMITER_MARGIN,
            "the limiter sound is gated on {} rpm and the routine only reached {highest:.0}",
            LIMITER - LIMITER_MARGIN
        );
    }

    /// Without a stated limiter there is no limiter sound, and nothing should
    /// pretend there is one — but the routine must still rev out sensibly.
    #[test]
    fn a_car_with_no_stated_limiter_still_revs_out() {
        let mut showcase = Showcase::new(900.0, 8000.0, None);
        let mut highest = 0.0_f32;
        for _ in 0..(300 * 1000 / TICK.as_millis() as u64) {
            let (rev, _) = showcase.tick(TICK);
            highest = highest.max(rev);
        }
        assert!(highest > 900.0 * 4.0, "still reaches for the top, got {highest:.0}");
        assert!(
            highest <= 8000.0,
            "without ever inventing revs it has not got, got {highest:.0}"
        );
    }

    /// And the other correction: sometimes it reaches the limiter and *stays*
    /// there — but never for long. The upper bound matters as much as the lower
    /// one: a limiter held too long stops being a demonstration.
    #[test]
    fn some_blips_hang_on_the_limiter_but_never_for_long() {
        let (_, holds, ..) = simulate(600);
        let longest = holds.iter().max().copied().expect("blips happened");
        assert!(
            longest >= Duration::from_millis(LIMITER_HOLD_MS.0 as u64),
            "ten minutes must contain at least one blip held on the limiter, longest was {longest:?}"
        );
        // One tick of slack: the phase is sampled every TICK, so the measured
        // length can overshoot the span by that much.
        assert!(
            longest <= Duration::from_millis(LIMITER_HOLD_MS.1 as u64) + TICK,
            "never held longer than the cap, got {longest:?}"
        );
        assert!(
            holds
                .iter()
                .any(|h| *h <= Duration::from_millis(HOLD_MS.1 as u64) + TICK),
            "and most blips are still short flicks, not sustained pulls"
        );
    }

    /// A stalled thread — a debugger, a machine waking from sleep — must not
    /// leave the routine several phases behind, replaying them one tick at a
    /// time long after the fact.
    #[test]
    fn a_long_stall_does_not_leave_the_routine_behind() {
        let mut showcase = Showcase::new(900.0, 8000.0, Some(6500.0));
        let (rev, throttle) = showcase.tick(Duration::from_secs(30));
        assert!(
            rev.is_finite() && (900.0..=8000.0).contains(&rev),
            "still a sane engine speed: {rev}"
        );
        assert!((0.0..=1.0).contains(&throttle), "still a sane throttle: {throttle}");
    }
}
