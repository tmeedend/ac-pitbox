//! What a session's rules say to the player before it runs (DISC§7.5): what
//! makes a qualifying's order, what each place pays, and what Pit Box judges
//! in a race — the event's own rules, the main race's only where a sprint has
//! none. The round page lays it out under each session.

use serde::Serialize;

use crate::format::SessionKind;
use crate::model::Round;
use crate::ruleset::Ruleset;
use crate::scoring::{session_pay, SessionPay};
use crate::stewarding::{self, Sanctions};

/// What makes a qualifying's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Counts {
    /// The best lap of the session.
    BestLap,
    /// One flying lap each, alone on the track (DISC§13.2).
    OneFlyingLap,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SessionRules {
    /// What makes the order of a qualifying; `None` for any other session.
    pub counts: Option<Counts>,
    /// The running order and the fuel of a one-lap qualifying (DISC§9.5):
    /// read from the season's results, so filled by the caller.
    pub one_lap: Option<crate::one_lap::Briefing>,
    /// What each place pays, the lap led included.
    pub pay: SessionPay,
    /// To the fastest lap of the race, and the places it scores from
    /// (`None`: any).
    pub fastest_lap: u32,
    pub fastest_lap_within: Option<u32>,
    /// What Pit Box judges in the race, with the season's numbers, its stages
    /// included (DISC§4.8); `None` outside a race.
    pub sanctions: Option<Sanctions>,
    /// Each car's fuel is allocated for the race (DISC§12.3).
    pub fuel_allocation: bool,
}

/// The rules of the session of rank `rank` in `round`, in a field of `field`
/// cars. A practice has none. `race_minutes`: the race's estimated length,
/// to which the stop window and the driving times are brought as the launch
/// brings them (DISC§6.1); `None` says them as written.
pub fn session_rules(
    ruleset: &Ruleset,
    round: &Round,
    rank: usize,
    field: u32,
    race_minutes: Option<f32>,
) -> SessionRules {
    let Some(kind) = round.sessions.get(rank).map(|s| s.kind) else {
        return SessionRules::default();
    };
    let mut rules = SessionRules {
        counts: match kind {
            SessionKind::OneLapQualifying => Some(Counts::OneFlyingLap),
            // AC has no one-car-at-a-time qualifying: it runs as an ordinary one.
            SessionKind::Qualifying | SessionKind::QualifyingByExit => Some(Counts::BestLap),
            _ => None,
        },
        pay: session_pay(ruleset, round, kind, rank, field),
        ..SessionRules::default()
    };
    if !kind.is_race() {
        return rules;
    }
    let main = kind == SessionKind::Race;
    if main && ruleset.race_bonuses.is_empty() {
        rules.fastest_lap = ruleset.fastest_lap_points;
        rules.fastest_lap_within = ruleset.fastest_lap_within;
    }
    let judged = ruleset.judged_for(round.event.as_deref());
    let mut sanctions = stewarding::sanctions(&judged, ruleset.season);
    if let Some(share) = ruleset.played_share(round.event.as_deref(), race_minutes) {
        sanctions.fit(share);
    }
    if main {
        sanctions.stages = ruleset.stages.iter().map(|s| s.at_share).collect();
    } else {
        // The mandatory stop and the two compounds are the main race's: a
        // sprint has neither (DISC§13, DISC§14), as the app in the game holds it.
        sanctions.mandatory_stop = None;
        sanctions.two_dry_compounds = false;
    }
    rules.fuel_allocation = judged.fuel_allocation;
    rules.sanctions = Some(sanctions);
    rules
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::Template;
    use crate::ruleset::builtin_by_id;

    fn touring_round() -> Round {
        let mut r = crate::standings::tests::round("r1");
        r.sessions = Template::TouringSprintFeature.sessions();
        r
    }

    fn rank(r: &Round, kind: SessionKind) -> usize {
        r.sessions.iter().position(|s| s.kind == kind).unwrap()
    }

    /// DISC§7.5: a Super Touring weekend says, session by session, what
    /// counts and what is judged — the stop in the feature race only.
    #[test]
    fn a_touring_weekend_says_each_session_its_rules() {
        let touring = builtin_by_id("builtin-touring-1998").unwrap();
        let r = touring_round();
        let practice = session_rules(&touring, &r, rank(&r, SessionKind::Practice), 10, None);
        assert_eq!(practice, SessionRules::default(), "a practice has no rule to say");

        let quali = session_rules(&touring, &r, rank(&r, SessionKind::Qualifying), 10, None);
        assert_eq!(quali.counts, Some(Counts::BestLap), "the qualifying: the best lap");
        assert!(quali.sanctions.is_none(), "nothing judged outside a race");
        let one = session_rules(&touring, &r, rank(&r, SessionKind::OneLapQualifying), 10, None);
        assert_eq!(one.counts, Some(Counts::OneFlyingLap), "the one lap: one flying lap");

        let sprint = session_rules(&touring, &r, rank(&r, SessionKind::SprintRace), 10, None);
        let feature = session_rules(&touring, &r, rank(&r, SessionKind::Race), 10, None);
        assert!(
            sprint.sanctions.as_ref().unwrap().mandatory_stop.is_none(),
            "no stop in the sprint"
        );
        assert!(
            feature.sanctions.as_ref().unwrap().mandatory_stop.is_some(),
            "the stop in the feature race"
        );
        assert_eq!(
            (sprint.pay.lap_led, feature.pay.lap_led),
            (0, 1),
            "the lap led pays in the feature race"
        );
        assert!(
            sprint.counts.is_none() && !feature.pay.places.is_empty(),
            "a race pays by place"
        );
    }

    /// DISC§7.5: the fastest lap's point, and the places it is scored from.
    #[test]
    fn a_race_says_what_the_fastest_lap_pays() {
        let mut gp = builtin_by_id("builtin-touring-1998").unwrap();
        gp.race_bonuses.clear();
        gp.fastest_lap_points = 1;
        gp.fastest_lap_within = Some(10);
        let r = touring_round();
        let race = session_rules(&gp, &r, rank(&r, SessionKind::Race), 20, None);
        assert_eq!(
            (race.fastest_lap, race.fastest_lap_within),
            (1, Some(10)),
            "one point, from the top ten"
        );
    }

    /// DISC§6.1, DISC§7.5: a shortened race says its stop window and driving
    /// times at the share the launch brings them to, not as written.
    #[test]
    fn a_shortened_race_says_its_minutes_as_the_launch_brings_them() {
        let mut rs = builtin_by_id("builtin-touring-1998").unwrap();
        rs.recommended.get_or_insert_with(Default::default).race_minutes = Some(60);
        rs.judged.mandatory_stop = true;
        rs.judged.params.stop_from_percent = None;
        rs.judged.params.stop_to_percent = None;
        rs.judged.params.stop_from_minute = Some(20);
        rs.judged.params.stop_to_minute = Some(40);
        rs.judged.driving_times = true;
        rs.judged.params.max_stint_minutes = Some(30);
        let r = touring_round();
        let race = rank(&r, SessionKind::Race);
        let half = session_rules(&rs, &r, race, 10, Some(30.0)).sanctions.unwrap();
        let stop = half.mandatory_stop.unwrap();
        assert_eq!(
            (stop.from_ms, stop.to_ms),
            (10 * 60_000, 20 * 60_000),
            "half the race: half the window"
        );
        assert_eq!(
            half.driving.unwrap().max_stint_ms,
            Some(15 * 60_000),
            "and half the stint"
        );
        let written = session_rules(&rs, &r, race, 10, None).sanctions.unwrap();
        assert_eq!(
            written.mandatory_stop.unwrap().from_ms,
            20 * 60_000,
            "no estimate: as written"
        );
    }
}
