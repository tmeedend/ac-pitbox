//! A round's weekend (CHAMP§6): the sessions the user edits, and the launches
//! of the game they make.
//!
//! The sessions are the object: each has a kind, a length, a grid rule, and
//! optionally a day of the weekend and a start time of its own. A launch — one
//! start of the game — is never edited: it is deduced here, the one place that
//! knows the rule, for the launch itself, the validation and the screen.
//!
//! A new launch starts before a session when it has a start time of its own,
//! when its day is not the previous session's, or when the game cannot chain
//! it: practice, qualifying and race run at most once each and in that order
//! in one start, a race (a sprint too) ends it (CHAMP§6.2), and a race whose
//! grid Pit Box builds cannot follow the qualifying the game would build it
//! from (CHAMP§8.3).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::conditions::ConditionOverrides;
use crate::format::SessionKind;
use crate::model::{Placed, ResultLine, Round, SeasonSettings, Session};

/// One start of the game, deduced from the sessions. It has no id of its own:
/// it is known by its first session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Launch {
    /// The ranks of its sessions in the round, in order.
    pub sessions: Vec<usize>,
    /// Days from the round's date: 0 the race's day, -1 the day before.
    pub day: i32,
    /// The start its first session sets; `None`: the day's time.
    pub start_hours: Option<f32>,
    /// Where that start comes from, when nobody typed it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placed: Option<Placed>,
}

impl Launch {
    /// The rank of its first session: what names it.
    pub fn first(&self) -> usize {
        self.sessions[0]
    }

    /// Where the session of rank `rank` stands in this launch.
    pub fn position_of(&self, rank: usize) -> Option<usize> {
        self.sessions.iter().position(|s| *s == rank)
    }

    /// Whether this launch of round `round_id` has a result. A qualifying the
    /// player passed leaves the race behind it to run (CHAMP§14.4bis).
    pub fn ran(&self, round_id: &str, results: &[ResultLine]) -> bool {
        let of = |rank: usize| {
            results
                .iter()
                .filter(move |l| l.round_id == round_id && l.session == rank)
        };
        self.sessions.iter().enumerate().any(|(i, &rank)| {
            let passed = i + 1 < self.sessions.len() && of(rank).any(|l| l.absent && l.kind.is_qualifying());
            !passed && of(rank).next().is_some()
        })
    }
}

/// The stage of a session in one start: practice, then qualifying, then race.
fn stage(kind: SessionKind) -> u8 {
    match kind {
        SessionKind::Practice => 0,
        SessionKind::Qualifying | SessionKind::QualifyingByExit | SessionKind::OneLapQualifying => 1,
        SessionKind::Race | SessionKind::SprintRace => 2,
    }
}

/// The launches a list of sessions makes, their days and start times already
/// resolved (`Round::weekend`). A day never goes back: one earlier than the
/// previous session's is taken as that one. `pit_box_grid` says which races
/// have a grid Pit Box builds.
pub fn launches(sessions: &[Session], pit_box_grid: &dyn Fn(usize) -> bool) -> Vec<Launch> {
    let mut out: Vec<Launch> = Vec::new();
    let mut day = 0;
    for (rank, s) in sessions.iter().enumerate() {
        let own = s.day.unwrap_or(day).min(0);
        let today = if rank == 0 { own } else { own.max(day) };
        let new_day = rank > 0 && today != day;
        day = today;
        let chains = out.last().is_some_and(|l| {
            let kinds = l.sessions.iter().map(|r| sessions[*r].kind);
            let closed = kinds.clone().any(SessionKind::is_race);
            let qualified = kinds.clone().any(SessionKind::is_qualifying);
            let top = kinds.map(stage).max().unwrap_or(0);
            !closed && stage(s.kind) > top && !(s.kind.is_race() && qualified && pit_box_grid(rank))
        });
        if rank == 0 || s.start_hours.is_some() || new_day || !chains {
            out.push(Launch {
                sessions: vec![rank],
                day,
                start_hours: s.start_hours,
                placed: s.placed.filter(|_| s.start_hours.is_some()),
            });
        } else if let Some(l) = out.last_mut() {
            l.sessions.push(rank);
        }
    }
    out
}

impl Round {
    /// The round's sessions with what the season's weekend gives them by
    /// default (CHAMP§6.3): its days and start times when the season spreads
    /// its weekend and the round follows it, a day carried from the previous
    /// session otherwise. A day and a start nobody typed — a template's, the
    /// real season's — apply only to a spread season, whatever the round; not
    /// spread, such a session runs on race day, or on the first day typed
    /// after it.
    pub fn weekend(&self, settings: &SeasonSettings) -> Vec<Session> {
        let defaults = (settings.spread && !self.format_overridden).then_some(&settings.format);
        let typed_after = |i: usize| {
            let typed = self.sessions[i..].iter().filter(|s| s.placed.is_none());
            typed.filter_map(|s| s.day).min().unwrap_or(0).min(0)
        };
        let mut day = 0;
        self.sessions
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let default = defaults.and_then(|f| f.get(i));
                let mut s = s.clone();
                if s.placed.is_some() && !settings.spread {
                    (s.day, s.start_hours, s.placed) = (Some(typed_after(i)), None, None);
                }
                if s.start_hours.is_none() {
                    s.placed = default.and_then(|d| d.placed);
                }
                day = s.day.or(default.and_then(|d| d.day)).unwrap_or(day);
                s.day = Some(day);
                s.start_hours = s.start_hours.or(default.and_then(|d| d.start_hours));
                s
            })
            .collect()
    }

    /// The launches of the round (CHAMP§6).
    pub fn launches(&self, settings: &SeasonSettings) -> Vec<Launch> {
        launches(&self.weekend(settings), &|rank| {
            !crate::grid::game_builds(settings, self, rank)
        })
    }

    /// The launch session `rank` belongs to, and its index.
    pub fn launch_of(&self, settings: &SeasonSettings, rank: usize) -> Option<(usize, Launch)> {
        self.launches(settings)
            .into_iter()
            .enumerate()
            .find(|(_, l)| l.position_of(rank).is_some())
    }

    /// What day `day` overrides; nothing when it has no override.
    pub fn day_overrides(&self, day: i32) -> &ConditionOverrides {
        static NONE: std::sync::OnceLock<ConditionOverrides> = std::sync::OnceLock::new();
        self.days
            .get(&day)
            .unwrap_or_else(|| NONE.get_or_init(ConditionOverrides::default))
    }

    /// The conditions launch `launch` runs in (CHAMP§5.3): the season's, the
    /// round's, its day's, and its own start when it has one.
    pub fn conditions_of(&self, settings: &SeasonSettings, launch: &Launch) -> crate::conditions::Resolved {
        let mut cond =
            crate::conditions::resolve(&settings.conditions, &self.overrides, self.day_overrides(launch.day));
        if let Some(h) = launch.start_hours {
            cond.time_hours = crate::conditions::Sourced {
                value: h,
                from: crate::conditions::Origin::Day,
            };
        }
        cond
    }

    /// The rank of day `day` among the days the round runs on: what the
    /// weather of that day is drawn from (CHAMP§13.1), so that two launches of
    /// one day share their sky, and a round converted from launches keeps the
    /// seed each of them had.
    pub fn day_rank(&self, settings: &SeasonSettings, day: i32) -> usize {
        self.days_run(settings).iter().position(|d| *d == day).unwrap_or(0)
    }

    /// The days the round runs on, earliest first.
    pub fn days_run(&self, settings: &SeasonSettings) -> Vec<i32> {
        let mut days: Vec<i32> = self.launches(settings).iter().map(|l| l.day).collect();
        days.dedup();
        days
    }
}

/// A launch as earlier versions stored it (CHAMP§3): its sessions, and what
/// it overrode. Read only, from an older base, an older export or a draft of
/// the AI connector in the former shape.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LegacyLaunch {
    #[serde(default)]
    pub overrides: ConditionOverrides,
    pub sessions: Vec<Session>,
}

/// Former launches made into sessions, so that they run as they did: every
/// launch on the day its rank gave it — the last on the round's date, each one
/// before on the day before — its first session carrying that day and the
/// start time the launch overrode, and its other overrides becoming its day's.
pub fn flatten(launches: &[LegacyLaunch]) -> (Vec<Session>, BTreeMap<i32, ConditionOverrides>) {
    let count = launches.len();
    let mut sessions = Vec::new();
    let mut days = BTreeMap::new();
    for (li, l) in launches.iter().enumerate() {
        let day = -((count - 1 - li) as i32);
        for (si, s) in l.sessions.iter().enumerate() {
            let mut s = s.clone();
            if si == 0 {
                s.day = (count > 1).then_some(day);
                s.start_hours = l.overrides.time_hours;
            }
            sessions.push(s);
        }
        let mut rest = l.overrides.clone();
        rest.time_hours = None;
        if !rest.is_empty() {
            days.insert(day, rest);
        }
    }
    (sessions, days)
}

/// The rank in the round of session `session` of former launch `launch`.
pub fn legacy_rank(launches: &[usize], launch: usize, session: usize) -> usize {
    launches.iter().take(launch).sum::<usize>() + session
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{SessionKind::*, Template};

    fn s(kind: SessionKind) -> Session {
        Session::new(kind, None)
    }

    fn ranks(sessions: &[Session]) -> Vec<Vec<usize>> {
        launches(sessions, &|_| false).into_iter().map(|l| l.sessions).collect()
    }

    /// CHAMP§6: practice, qualifying and race of one day run in one start.
    #[test]
    fn practice_qualifying_race_stay_in_one_launch() {
        assert_eq!(ranks(&[s(Practice), s(Qualifying), s(Race)]), vec![vec![0, 1, 2]]);
    }

    /// CHAMP§6: a start time of its own opens a launch.
    #[test]
    fn a_start_time_of_its_own_opens_a_launch() {
        let mut race = s(Race);
        race.start_hours = Some(15.0);
        let l = launches(&[s(Practice), s(Qualifying), race], &|_| false);
        assert_eq!(
            l.iter().map(|l| l.sessions.clone()).collect::<Vec<_>>(),
            vec![vec![0, 1], vec![2]]
        );
        assert_eq!(l[1].start_hours, Some(15.0));
    }

    /// CHAMP§6: another day opens a launch; two launches may share a day.
    #[test]
    fn another_day_opens_a_launch_and_two_may_share_one() {
        let mut fp = s(Practice);
        fp.day = Some(-1);
        let mut q = s(Qualifying);
        q.day = Some(0);
        let mut r = s(Race);
        r.start_hours = Some(15.0);
        let l = launches(&[fp, q, r], &|_| false);
        assert_eq!(
            l.iter().map(|l| (l.sessions.clone(), l.day)).collect::<Vec<_>>(),
            vec![(vec![0], -1), (vec![1], 0), (vec![2], 0)]
        );
    }

    /// CHAMP§6.2: a second practice, a second qualifying, or a session after a
    /// race starts the game again.
    #[test]
    fn what_the_game_cannot_chain_opens_a_launch() {
        assert_eq!(ranks(&[s(Practice), s(Practice)]), vec![vec![0], vec![1]]);
        assert_eq!(
            ranks(&[s(Qualifying), s(Qualifying), s(Race)]),
            vec![vec![0], vec![1, 2]]
        );
        assert_eq!(ranks(&[s(Race), s(Race)]), vec![vec![0], vec![1]]);
        assert_eq!(ranks(&[s(SprintRace), s(Qualifying)]), vec![vec![0], vec![1]]);
        assert_eq!(ranks(&[s(Qualifying), s(Practice)]), vec![vec![0], vec![1]]);
    }

    /// CHAMP§8.3: a race whose grid Pit Box builds starts the game again
    /// after a qualifying, never after a practice alone.
    #[test]
    fn a_race_on_a_grid_of_pit_box_starts_after_the_qualifying() {
        let built = |rank: usize| rank == 2;
        assert_eq!(
            launches(&[s(Practice), s(Qualifying), s(Race)], &built).len(),
            2,
            "split after the qualifying"
        );
        let ranks: Vec<Vec<usize>> = launches(&[s(Practice), s(Race), s(Race)], &|r| r == 1)
            .into_iter()
            .map(|l| l.sessions)
            .collect();
        assert_eq!(
            ranks,
            vec![vec![0, 1], vec![2]],
            "a practice alone: the grid is sent as it is"
        );
    }

    /// CHAMP§6: a day never goes back, and is never after the race's.
    #[test]
    fn days_never_go_back_nor_beyond_the_race() {
        let mut a = s(Practice);
        a.day = Some(-1);
        let mut b = s(Qualifying);
        b.day = Some(-2);
        let mut c = s(Race);
        c.day = Some(2);
        let l = launches(&[a, b, c], &|_| false);
        assert_eq!(
            l.iter().map(|l| l.day).collect::<Vec<_>>(),
            vec![-1, 0],
            "Saturday's qualifying chains"
        );
    }

    /// CHAMP§3: every former template, flattened, makes the launches it made.
    #[test]
    fn former_launches_flatten_into_the_same_launches() {
        for t in Template::ALL {
            let legacy: Vec<LegacyLaunch> = t
                .legacy_launches()
                .into_iter()
                .map(|sessions| LegacyLaunch {
                    overrides: Default::default(),
                    sessions,
                })
                .collect();
            let (sessions, days) = flatten(&legacy);
            let got = launches(&sessions, &|_| false);
            assert_eq!(got.len(), legacy.len(), "{t:?}: as many launches");
            let mut rank = 0;
            for (li, (g, l)) in got.iter().zip(&legacy).enumerate() {
                let want: Vec<usize> = (rank..rank + l.sessions.len()).collect();
                rank += l.sessions.len();
                assert_eq!(g.sessions, want, "{t:?}: launch {li}'s sessions");
                assert_eq!(g.day, -((legacy.len() - 1 - li) as i32), "{t:?}: launch {li}'s day");
            }
            assert!(days.is_empty(), "nothing overridden");
        }
    }

    /// CHAMP§3: a launch's start time goes to its first session, its other
    /// overrides to its day.
    #[test]
    fn a_launch_overrides_become_its_day_and_its_start() {
        let legacy = vec![
            LegacyLaunch {
                overrides: ConditionOverrides {
                    time_hours: Some(10.0),
                    ambient_c: Some(14),
                    ..Default::default()
                },
                sessions: vec![s(Practice), s(Qualifying)],
            },
            LegacyLaunch {
                overrides: Default::default(),
                sessions: vec![s(Race)],
            },
        ];
        let (sessions, days) = flatten(&legacy);
        assert_eq!(sessions[0].start_hours, Some(10.0), "the launch's start");
        assert_eq!(sessions[0].day, Some(-1));
        assert_eq!(sessions[2].day, Some(0));
        assert_eq!(days[&-1].ambient_c, Some(14), "the launch's air, now its day's");
        assert_eq!(days[&-1].time_hours, None, "the start is the session's");
        assert!(!days.contains_key(&0));
        let l = launches(&sessions, &|_| false);
        assert_eq!(l[0].start_hours, Some(10.0));
        assert_eq!(l[1].start_hours, None);
    }

    #[test]
    fn a_former_session_is_found_by_its_rank() {
        assert_eq!(legacy_rank(&[2, 1, 1], 0, 1), 1);
        assert_eq!(legacy_rank(&[2, 1, 1], 2, 0), 3);
    }

    /// CHAMP§3: a season saved by an earlier version — its weekend a list of
    /// launches — reads as sessions, spread when it had several launches.
    #[test]
    fn an_earlier_season_reads_as_sessions() {
        let json = r#"{"format":[{"sessions":[{"kind":"practice"},{"kind":"qualifying"}]},{"sessions":[{"kind":"race"}]}],"ai_level":90}"#;
        let s: SeasonSettings = serde_json::from_str(json).unwrap();
        assert_eq!(s.format.len(), 3, "flattened");
        assert!(s.spread, "two launches: it stays spread");
        assert_eq!(s.ai_level, 90, "the other settings read as they are");
        let one: SeasonSettings = serde_json::from_str(r#"{"format":[{"sessions":[{"kind":"race"}]}]}"#).unwrap();
        assert!(!one.spread, "one launch: nothing to spread");
        let empty: SeasonSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(empty, SeasonSettings::default(), "nothing stored: the defaults");
    }

    /// CHAMP§3: a round saved by an earlier version, in an export or a draft,
    /// reads as sessions and day overrides, and runs the same launches.
    #[test]
    fn an_earlier_round_reads_as_sessions() {
        let json = r#"{"id":"r","track_id":"spa","weather_seed":"1","launches":[
            {"overrides":{"time_hours":10.0,"ambient_c":12},"sessions":[{"kind":"practice"},{"kind":"qualifying"}]},
            {"sessions":[{"kind":"race"}]}]}"#;
        let r: Round = serde_json::from_str(json).unwrap();
        assert_eq!(r.sessions.len(), 3);
        assert_eq!(r.days[&-1].ambient_c, Some(12));
        let l = r.launches(&SeasonSettings::default());
        assert_eq!(
            l.iter()
                .map(|l| (l.sessions.clone(), l.day, l.start_hours))
                .collect::<Vec<_>>(),
            vec![(vec![0, 1], -1, Some(10.0)), (vec![2], 0, None)]
        );
        let back: Round = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(back, r, "written in the new shape, read back the same");
    }

    /// DISC§4.5, DISC§11.3: a round keeps its event and how the player's
    /// teammate qualifies through a save from the screen, which reads it
    /// back from JSON — both were dropped there.
    #[test]
    fn a_round_keeps_its_event_and_teammate_qualifying_once_read() {
        let json = r#"{"id":"r","track_id":"spa","weather_seed":"1","sessions":[{"kind":"race"}],
            "event":"24h","teammate_qualifying":"driven","points_factor":2}"#;
        let r: Round = serde_json::from_str(json).unwrap();
        assert_eq!(r.event.as_deref(), Some("24h"), "the event kept");
        assert_eq!(
            r.teammate_qualifying,
            Some(crate::crew::TeammateQualifying::Driven),
            "the teammate's qualifying kept"
        );
        assert_eq!(r.points_factor, Some(2.0), "an earlier whole factor reads as a decimal");
        let back: Round = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(back, r, "read back the same");
        let older: Round =
            serde_json::from_str(r#"{"id":"r","track_id":"spa","weather_seed":"1","sessions":[]}"#).unwrap();
        assert_eq!(
            (older.event, older.teammate_qualifying),
            (None, None),
            "none written: the season's"
        );
    }

    /// CHAMP§6.3: a day and a start nobody typed apply to a spread season
    /// only, in a round with its own weekend too; one set by hand always does.
    #[test]
    fn a_typical_hour_follows_the_spread_and_a_typed_one_does_not() {
        let mut settings = SeasonSettings::default();
        let mut r: Round = serde_json::from_value(serde_json::json!({
            "id": "r", "track_id": "spa", "weather_seed": "1", "format_overridden": true,
            "sessions": Template::GrandPrixKnockout.sessions(),
        }))
        .unwrap();
        let starts = |s: &SeasonSettings, r: &Round| {
            let l = r.launches(s);
            l.iter().map(|l| (l.day, l.start_hours, l.placed)).collect::<Vec<_>>()
        };
        assert!(
            starts(&settings, &r).iter().all(|l| *l == (0, None, None)),
            "not spread: all on the race's day"
        );
        settings.spread = true;
        let spread = starts(&settings, &r);
        assert_eq!(
            spread[0],
            (-2, Some(13.5), Some(Placed::Typical)),
            "spread, and said typical"
        );
        settings.spread = false;
        (r.sessions[0].day, r.sessions[0].start_hours, r.sessions[0].placed) = (Some(-1), Some(9.0), None);
        let typed = starts(&settings, &r);
        assert_eq!(typed[0], (-1, Some(9.0), None), "typed: whatever the season");
        assert_eq!(typed.last().unwrap().0, 0, "the race does not follow it");
        (r.sessions[0].day, r.sessions[0].placed) = (Some(-2), Some(Placed::Typical));
        (r.sessions[3].day, r.sessions[3].placed) = (Some(-1), None);
        let typed = starts(&settings, &r);
        assert_eq!(typed[0].0, -1, "never after a day typed further on");
        assert_eq!(typed.last().unwrap().0, 0);
    }

    /// CHAMP§14.2: a spread season gives its days and times to the rounds
    /// that follow its weekend; off, they run chained on the race's day.
    #[test]
    fn the_season_spreads_its_weekend_or_not() {
        let mut settings = SeasonSettings {
            format: Template::GrandPrixThreePractices.sessions(),
            ..SeasonSettings::default()
        };
        let r: Round = serde_json::from_value(serde_json::json!({
            "id": "r", "track_id": "spa", "weather_seed": "1",
            "sessions": Template::GrandPrixThreePractices.chained(),
        }))
        .unwrap();
        let days = |s: &SeasonSettings| r.launches(s).iter().map(|l| l.day).collect::<Vec<_>>();
        assert_eq!(
            days(&settings),
            vec![0, 0, 0],
            "chained: FP2 and FP3 restart the game, same day"
        );
        settings.spread = true;
        assert_eq!(days(&settings), vec![-2, -2, -1, -1, 0], "spread: Friday to Sunday");
    }
}
