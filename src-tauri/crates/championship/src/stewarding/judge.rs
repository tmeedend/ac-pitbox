//! The sanctions judged on the way back, from the facts the app noted.

use std::collections::{BTreeMap, BTreeSet};

use super::journal::*;
use super::sanctions::*;
use crate::format::SessionKind;
use crate::model::PenaltyKind;

/// Fuel added at a stop below this is the gauge's noise, not refuelling.
const REFUEL_LITRES: f64 = 0.5;
/// The 2025 pit-lane scale's lightest step.
const GRADUATED_PIT_LANE_SECONDS: u32 = 5;
/// The minute a jump start cost before 1991 (DISC§6.6).
const MINUTE_ADDED_SECONDS: u32 = 60;
/// Short by this or less, a stop takes the lighter sanction, once.
const STOP_TOLERANCE_MS: u64 = 1000;
/// Over a driving time by this much or less: a drive-through; beyond, a
/// stop-and-go (DISC§6.2), here of `STINT_STOP_AND_GO_SECONDS`.
const STINT_GRACE_MS: u64 = 5 * 60_000;
const STINT_STOP_AND_GO_SECONDS: u32 = 10;

/// A sanction decided on the way back, before it becomes a penalty of the
/// championship (CHAMP§10.2).
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    /// The game's car index.
    pub car: usize,
    /// The championship session.
    pub session: usize,
    pub kind: PenaltyKind,
    pub rule: Rule,
}

/// The time a graduated jump start costs (DISC§6.6), by the lead taken;
/// none from `heavy_m`, where the app called a drive-through.
fn jump_start_seconds(distance_m: f64, heavy_m: f64) -> Option<u32> {
    if distance_m < 2.0 {
        Some(5)
    } else if distance_m < heavy_m {
        Some(10)
    } else {
        None
    }
}

/// What adds up for one car in one game session of a race, from the facts the
/// app noted.
#[derive(Default)]
struct Tally {
    excursions: u32,
    called: u32,
    served: u32,
    compounds: BTreeSet<i32>,
    started: bool,
    laps: u32,
    jump: Option<f64>,
    refuelled: bool,
    changed_tyres: bool,
    /// The stops under the mandatory-stop rule, in order.
    stops: Vec<StopMade>,
    stop_and_go_served: u32,
    /// The stop-and-goes called for a rule other than the mandatory stop.
    stop_and_go_called: Vec<(u32, Rule)>,
    over_kmh: Vec<f64>,
    black_flag: Option<(Rule, PenaltyKind)>,
    /// What each stop of the scoring cost, once resumed.
    laps_lost: Vec<(Rule, PenaltyKind)>,
    places_kept: u32,
    /// The stints, in order: driver and length.
    stints: Vec<(usize, u64)>,
}

impl Tally {
    /// Counts one fact noted by this car.
    fn count(&mut self, sanctions: &Sanctions, e: &Event) {
        self.laps = self.laps.max(e.lap);
        match &e.fact {
            Fact::OffTrack { .. } => self.excursions += 1,
            Fact::DriveThrough { .. } => self.called += 1,
            Fact::DriveThroughServed => self.served += 1,
            Fact::RaceStart { compound } => {
                self.started = true;
                self.compounds.insert(*compound);
            }
            Fact::JumpStart { distance_m } => self.jump = Some(self.jump.unwrap_or(0.0).max(*distance_m)),
            Fact::PitStop {
                fuel_before,
                fuel_after,
                compound_before,
                compound_after,
                reverted,
            } => {
                self.compounds.insert(*compound_after);
                self.refuelled |= !reverted && fuel_after - fuel_before > REFUEL_LITRES;
                self.changed_tyres |= compound_before != compound_after;
            }
            Fact::Stop {
                from_start_ms,
                stationary_ms,
                lane_ms,
                serving: false,
                driver_changed,
                distance_permille,
                tyres_changed,
            } => {
                let rule = sanctions.mandatory_stop.as_ref();
                let change_needed = rule.is_some_and(|r| r.driver_change) && sanctions.crew_size(e.car) > 1;
                // Tyres not counted are given the benefit of the doubt.
                let tyres_short = rule.is_some_and(|r| tyres_changed.is_some_and(|n| n < r.min_tyres));
                if (*driver_changed || !change_needed) && !tyres_short {
                    self.stops.push(StopMade {
                        from_ms: *from_start_ms,
                        stationary_ms: *stationary_ms,
                        lane_ms: *lane_ms,
                        distance_permille: *distance_permille,
                    });
                }
            }
            Fact::StopAndGoServed => self.stop_and_go_served += 1,
            Fact::StopAndGo {
                seconds,
                rule: Some(rule),
            } => self.stop_and_go_called.push((*seconds, *rule)),
            Fact::Speeding { over_kmh } => self.over_kmh.push(*over_kmh),
            Fact::BlackFlag { rule, not_scored } => {
                let kind = if *not_scored {
                    // The game counts the formation lap of a rolling start.
                    let formation = if sanctions.rolling_start { FORMATION_LAPS } else { 0 };
                    PenaltyKind::NotScored {
                        after: Some(e.lap.saturating_sub(formation)),
                    }
                } else {
                    PenaltyKind::Disqualified
                };
                self.black_flag = self.black_flag.or(Some((*rule, kind)));
            }
            Fact::ScoringResumed { laps_lost } => {
                if let Some((rule, PenaltyKind::NotScored { after })) = self.black_flag {
                    self.black_flag = None;
                    if *laps_lost > 0 {
                        let kind = PenaltyKind::LapsLost {
                            laps: *laps_lost,
                            after: after.unwrap_or(0),
                        };
                        self.laps_lost.push((rule, kind));
                    }
                }
            }
            Fact::PlaceKept => self.places_kept += 1,
            Fact::Stint { driver, ms } => self.stints.push((*driver, *ms)),
            _ => {}
        }
    }
}

/// Per car and game session of a race: what adds up. A session `sessions`
/// does not hold, or that is not a race, is not judged.
fn tallies(
    sanctions: &Sanctions,
    sessions: &[(SessionKind, usize)],
    events: &[Event],
) -> BTreeMap<(usize, usize), Tally> {
    let mut tally: BTreeMap<(usize, usize), Tally> = BTreeMap::new();
    for e in events {
        let Some(&(kind, _)) = sessions.get(e.session) else {
            continue;
        };
        if kind.is_race() {
            tally.entry((e.car, e.session)).or_default().count(sanctions, e);
        }
    }
    tally
}

/// The game sessions where `fact` was noted.
fn noted_in(events: &[Event], fact: &Fact) -> BTreeSet<usize> {
    events.iter().filter(|e| &e.fact == fact).map(|e| e.session).collect()
}

/// One car's race, and where its verdicts go.
struct Verdicts<'a> {
    car: usize,
    /// The game's session, then the championship's.
    game_session: usize,
    session: usize,
    out: &'a mut Vec<Verdict>,
}

impl Verdicts<'_> {
    fn add(&mut self, kind: PenaltyKind, rule: Rule) {
        self.out.push(Verdict {
            car: self.car,
            session: self.session,
            kind,
            rule,
        });
    }
}

fn judge_track_limits(v: &mut Verdicts, sanctions: &Sanctions, t: &Tally) {
    if let Some(limits) = sanctions.track_limits {
        let over = t.excursions.saturating_sub(limits.warnings);
        if over > 0 {
            v.add(
                PenaltyKind::TimeAdded {
                    seconds: over * limits.seconds,
                },
                Rule::TrackLimits,
            );
        }
    }
}

fn judge_jump_start(v: &mut Verdicts, sanctions: &Sanctions, t: &Tally) {
    match (sanctions.jump_start, t.jump) {
        (Some(JumpStart::Graduated), Some(d)) => {
            if let Some(seconds) = jump_start_seconds(d, sanctions.jump_heavy_m.unwrap_or(JUMP_HEAVY_M)) {
                v.add(PenaltyKind::TimeAdded { seconds }, Rule::JumpStart)
            }
        }
        (Some(JumpStart::MinuteAdded), Some(_)) => v.add(
            PenaltyKind::TimeAdded {
                seconds: MINUTE_ADDED_SECONDS,
            },
            Rule::JumpStart,
        ),
        _ => {}
    }
}

/// A place kept costs its own time where excursions are counted, else the
/// period's sanction, the jump start's: called in the race, but for the
/// minute, added here.
fn judge_places_kept(v: &mut Verdicts, sanctions: &Sanctions, t: &Tally) {
    let kept = match sanctions.track_gain_seconds {
        Some(seconds) => Some(seconds),
        None if sanctions.jump_start == Some(JumpStart::MinuteAdded) => Some(MINUTE_ADDED_SECONDS),
        None => None,
    };
    if let Some(seconds) = kept.filter(|_| sanctions.track_gain) {
        for _ in 0..t.places_kept {
            v.add(PenaltyKind::TimeAdded { seconds }, Rule::TrackLimits);
        }
    }
}

/// The 2025 scale's lightest step; the heavier ones were called.
fn judge_light_pit_speeding(v: &mut Verdicts, sanctions: &Sanctions, t: &Tally) {
    if sanctions.pit_lane_speed && sanctions.pit_lane_penalty == PitLanePenalty::Graduated {
        let light = t
            .over_kmh
            .iter()
            .filter(|&&o| o > 0.0 && o < GRADUATED_DRIVE_THROUGH_KMH);
        for _ in light {
            v.add(
                PenaltyKind::TimeAdded {
                    seconds: GRADUATED_PIT_LANE_SECONDS,
                },
                Rule::PitLaneSpeed,
            );
        }
    }
}

/// A penalty left unserved past its laps is the black flag (above):
/// one left at the finish fell too late to be served. It becomes the
/// season's time (`LatePenalty`, DISC§6.6). Returns the stop-and-goes
/// served for a rule rather than the mandatory stop.
// shortcut: a stop-and-go served is counted against the ones called for a
// rule first, then the mandatory stop's; split by call order if a race ever
// owes both.
fn judge_unserved(v: &mut Verdicts, late: LatePenalty, t: &Tally, events: &[Event]) -> usize {
    let served_for_rules = (t.stop_and_go_served as usize).min(t.stop_and_go_called.len());
    for (seconds, rule) in t.stop_and_go_called.iter().skip(served_for_rules) {
        v.add(
            PenaltyKind::TimeAdded {
                seconds: late.of_stop_and_go(*seconds),
            },
            *rule,
        );
    }
    let unserved = t.called.saturating_sub(t.served);
    if unserved > 0 {
        v.add(
            PenaltyKind::TimeAdded {
                seconds: unserved * late.drive_through,
            },
            // The rule of the drive-through is in the journal; the time is
            // the same whatever called it.
            first_drive_through_rule(events, v.car, v.game_session),
        );
    }
    served_for_rules
}

fn judge_fuel_and_tyres(v: &mut Verdicts, sanctions: &Sanctions, t: &Tally) {
    if sanctions.refuelling_banned && t.refuelled {
        v.add(PenaltyKind::Disqualified, Rule::Refuelling);
    }
    if sanctions.tyre_change_banned && t.changed_tyres {
        v.add(
            PenaltyKind::TimeAdded {
                seconds: DRIVE_THROUGH_SECONDS,
            },
            Rule::TyreChange,
        );
    }
}

/// Only the player is held to the compound rule (see `judge`); in the wet,
/// no one is.
fn judge_two_compounds(v: &mut Verdicts, sanctions: &Sanctions, t: &Tally, wet: bool) {
    if sanctions.two_dry_compounds && v.car == 0 && t.started && t.laps > 0 && !wet && t.compounds.len() < 2 {
        v.add(PenaltyKind::Disqualified, Rule::TwoDryCompounds);
    }
}

fn judge_mandatory_stop(
    v: &mut Verdicts,
    sanctions: &Sanctions,
    t: &Tally,
    window_closed: bool,
    served_for_rules: usize,
) {
    if let Some(rule) = sanctions.mandatory_stop.as_ref().filter(|_| t.started) {
        let judged = judge_stops(rule, rule.min_of(v.car), &t.stops, window_closed);
        for kind in judged.penalties {
            v.add(kind, Rule::MandatoryStop);
        }
        // A stop-and-go not served by the finish: the season's time for its
        // length (DISC§6.1), the last ones called first unserved.
        let served = t.stop_and_go_served as usize - served_for_rules;
        for seconds in judged.stop_and_go.iter().skip(served) {
            v.add(
                PenaltyKind::TimeAdded {
                    seconds: sanctions.late_penalty.of_stop_and_go(*seconds),
                },
                Rule::MandatoryStop,
            );
        }
    }
}

fn judge_driving_times(v: &mut Verdicts, sanctions: &Sanctions, t: &Tally) {
    if let Some(rule) = sanctions.driving.filter(|_| t.started) {
        for kind in judge_driving(&rule, sanctions.crew_size(v.car), &t.stints) {
            v.add(kind, Rule::DrivingTimes);
        }
    }
}

/// The sanctions of one launch, from the facts its app noted. `sessions` maps
/// the game's session index to the championship's (`LaunchDetail::sessions`):
/// only a race is judged, and a session it does not hold (the race a lone
/// qualifying ends on) is not. Only the player (car 0) is held to the
/// compound rule: AC's AI makes no stop of its own in most races.
pub fn judge(sanctions: &Sanctions, sessions: &[(SessionKind, usize)], events: &[Event]) -> Vec<Verdict> {
    let wet = noted_in(events, &Fact::Wet);
    let closed = noted_in(events, &Fact::StopWindowClosed);
    let modern = noted_in(events, &Fact::Penalties { modern: true });
    let mut out = Vec::new();
    for ((car, game_session), t) in tallies(sanctions, sessions, events) {
        let chosen = sanctions.chosen(modern.contains(&game_session));
        let sanctions = &chosen;
        let mut v = Verdicts {
            car,
            game_session,
            session: sessions[game_session].1,
            out: &mut out,
        };
        for &(rule, kind) in &t.laps_lost {
            v.add(kind, rule);
        }
        // Out of the race at the black flag: no time to add to it.
        if let Some((rule, kind)) = t.black_flag {
            v.add(kind, rule);
            continue;
        }
        judge_track_limits(&mut v, sanctions, &t);
        judge_jump_start(&mut v, sanctions, &t);
        judge_places_kept(&mut v, sanctions, &t);
        judge_light_pit_speeding(&mut v, sanctions, &t);
        let served_for_rules = judge_unserved(&mut v, sanctions.late_penalty, &t, events);
        judge_fuel_and_tyres(&mut v, sanctions, &t);
        judge_two_compounds(&mut v, sanctions, &t, wet.contains(&game_session));
        judge_mandatory_stop(&mut v, sanctions, &t, closed.contains(&game_session), served_for_rules);
        judge_driving_times(&mut v, sanctions, &t);
    }
    out
}

/// The sanctions of one crew's driving times (DISC§6.2), from its stints in
/// order. Over a limit, one sanction each time: a drive-through's time up to
/// five minutes over, a stop-and-go's beyond, as the real regulations call
/// them in the race; a driver short of the minimum, the time missing. A car
/// driven alone has no driving times.
pub fn judge_driving(rule: &Driving, crew_size: usize, stints: &[(usize, u64)]) -> Vec<PenaltyKind> {
    let mut out = Vec::new();
    if crew_size < 2 {
        return out;
    }
    let over = |limit: Option<u64>, ms: u64, out: &mut Vec<PenaltyKind>| {
        let Some(limit) = limit.filter(|l| ms > *l) else {
            return;
        };
        let seconds = if ms - limit <= STINT_GRACE_MS {
            DRIVE_THROUGH_SECONDS
        } else {
            DRIVE_THROUGH_SECONDS + STINT_STOP_AND_GO_SECONDS
        };
        out.push(PenaltyKind::TimeAdded { seconds });
    };
    let mut totals = vec![0u64; crew_size];
    // A run at the wheel: consecutive stints of one driver.
    let mut run: Option<(usize, u64)> = None;
    for &(driver, ms) in stints {
        over(rule.max_stint_ms, ms, &mut out);
        if let Some(total) = totals.get_mut(driver) {
            *total += ms;
        }
        run = match run {
            Some((d, total)) if d == driver => Some((d, total + ms)),
            Some((_, total)) => {
                over(rule.max_continuous_ms, total, &mut out);
                Some((driver, ms))
            }
            None => Some((driver, ms)),
        };
    }
    if let Some((_, total)) = run {
        over(rule.max_continuous_ms, total, &mut out);
    }
    for total in &totals {
        over(rule.max_driver_ms, *total, &mut out);
    }
    if let Some(min) = rule.min_driver_ms {
        for total in totals.iter().filter(|t| **t < min) {
            out.push(PenaltyKind::TimeAdded {
                seconds: (min - total).div_ceil(1000) as u32,
            });
        }
    }
    out
}

/// What one car's race owes under the mandatory stop.
#[derive(Debug, Default, PartialEq)]
pub struct JudgedStops {
    /// Time added, or a disqualification, on the way back.
    pub penalties: Vec<PenaltyKind>,
    /// The stop-and-go called, by length in seconds, in the order the app
    /// calls them (`pitbox_referee.lua` holds the same order).
    pub stop_and_go: Vec<u32>,
}

/// The sanctions of one car's race under the mandatory stop (DISC§6.1). The
/// stops that count are the first `count` begun in the window, then, short
/// of that, the earliest others, judged in that order. A stop missing once
/// the window has closed disqualifies, once.
pub fn judge_stops(rule: &MandatoryStop, min_ms: u64, stops: &[StopMade], window_closed: bool) -> JudgedStops {
    let inside = |s: &StopMade| rule.holds(s);
    let count = rule.count as usize;
    let mut counted: Vec<&StopMade> = stops.iter().filter(|s| inside(s)).take(count).collect();
    let missing = count - counted.len();
    counted.extend(stops.iter().filter(|s| !inside(s)).take(missing));
    let mut out = JudgedStops::default();
    if counted.len() < count && window_closed {
        out.penalties.push(PenaltyKind::Disqualified);
    }
    let mut joker = true;
    for s in counted {
        if !inside(s) {
            apply(rule.sanctions.outside, 0, &mut out);
        }
        let measured = match rule.measure {
            StopMeasure::Stationary => s.stationary_ms,
            StopMeasure::PitLane => s.lane_ms,
        };
        let short = min_ms.saturating_sub(measured);
        if short == 0 {
            continue;
        }
        let sanction = if short <= STOP_TOLERANCE_MS && joker {
            joker = false;
            rule.sanctions.short_within_second
        } else {
            rule.sanctions.short
        };
        apply(sanction, short, &mut out);
    }
    out
}

/// A sanction of the mandatory stop, `short_ms` missing at the stop.
fn apply(sanction: StopSanction, short_ms: u64, out: &mut JudgedStops) {
    let missing = short_ms.div_ceil(1000) as u32;
    match sanction {
        StopSanction::None => {}
        StopSanction::Seconds { seconds } => out.penalties.push(PenaltyKind::TimeAdded { seconds }),
        StopSanction::SecondsPlusMissing { seconds } => out.penalties.push(PenaltyKind::TimeAdded {
            seconds: seconds + missing,
        }),
        StopSanction::StopAndGo { seconds } => out.stop_and_go.push(seconds),
        StopSanction::StopAndGoOfMissing if missing > 0 => out.stop_and_go.push(missing),
        StopSanction::StopAndGoOfMissing => {}
    }
}

fn first_drive_through_rule(events: &[Event], car: usize, session: usize) -> Rule {
    events
        .iter()
        .find_map(|e| match e.fact {
            Fact::DriveThrough { rule } if e.car == car && e.session == session => Some(rule),
            _ => None,
        })
        .unwrap_or(Rule::PitLaneSpeed)
}
