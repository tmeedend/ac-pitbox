//! What each of a season's three times lets change (CHAMP§3.2). A draft
//! changes everything. Once launched, the season's shape is fixed — its
//! ruleset, its weekend format, the sessions, date and track of a round that
//! has a result, the length of a session run, the entries that have one — so
//! that a standings already lived is never rewritten without anything showing
//! it. Finished, only what tells the season still changes. Changing the shape means
//! duplicating the season (CHAMP§3.1): the copy is a draft.
//!
//! A result is any line of `championship_result`, a simulated race's
//! included (CHAMP§14.4ter): it counts for the standings like a race run.

use serde::Serialize;

use crate::format::SessionKind;
use crate::model::{Championship, ChampionshipState, ResultLine, Round};

/// What the season keeps as it is, for the screen to show read-only, each
/// field with its reason (CHAMP§3.2).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Locks {
    /// Launched or finished: its ruleset and its weekend format are fixed.
    pub season: bool,
    /// The rounds with a result: their sessions keep their kinds and their
    /// order, and the round stays in the calendar.
    pub started_rounds: Vec<String>,
    /// The entries with a result: they stay in the field.
    pub entries_with_results: Vec<String>,
    /// A launched season no session of which has a result: « Start the
    /// season » can be undone.
    pub back_to_draft: bool,
}

/// What a save or a change of state is refused for (CHAMP§3.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Refusal {
    Ruleset,
    SeasonFormat,
    RoundShape {
        round_id: String,
    },
    RoundRemoved {
        round_id: String,
    },
    EntryRemoved {
        entry_id: String,
    },
    /// The date, track or layout of a round with a result.
    RoundPlace {
        round_id: String,
    },
    /// The length a session ran with: its own, its round's or its season's.
    RunSession {
        round_id: String,
        session: usize,
    },
    /// Anything but the season's name, description, notes, author or music,
    /// once finished.
    Finished,
    /// Back to a draft, while a session has a result.
    HasResults,
}

pub fn locks(c: &Championship, results: &[ResultLine]) -> Locks {
    if c.state == ChampionshipState::Draft {
        return Locks::default();
    }
    let started_rounds = c
        .rounds
        .iter()
        .filter(|r| results.iter().any(|l| l.round_id == r.id))
        .map(|r| r.id.clone())
        .collect();
    let entries_with_results = c
        .entries
        .iter()
        .filter(|e| results.iter().any(|l| l.entry_id == e.id))
        .map(|e| e.id.clone())
        .collect();
    Locks {
        season: true,
        started_rounds,
        entries_with_results,
        back_to_draft: c.state == ChampionshipState::Active && results.is_empty(),
    }
}

/// Whether `after` may replace `before`, the season as stored. Its state is
/// not judged here: a save keeps the stored one, and a change of state goes
/// through `check_state`.
pub fn check_edit(before: &Championship, after: &Championship, results: &[ResultLine]) -> Result<(), Refusal> {
    let locks = locks(before, results);
    if !locks.season {
        return Ok(());
    }
    if after.ruleset_id != before.ruleset_id {
        return Err(Refusal::Ruleset);
    }
    if after.settings.format != before.settings.format {
        return Err(Refusal::SeasonFormat);
    }
    if before.state == ChampionshipState::Finished && !same_season(before, after) {
        return Err(Refusal::Finished);
    }
    for id in &locks.started_rounds {
        let (Some(was), now) = (before.round(id), after.round(id)) else {
            continue;
        };
        let Some(now) = now else {
            return Err(Refusal::RoundRemoved { round_id: id.clone() });
        };
        let kinds = |r: &Round| r.sessions.iter().map(|s| s.kind).collect::<Vec<SessionKind>>();
        if kinds(was) != kinds(now) {
            return Err(Refusal::RoundShape { round_id: id.clone() });
        }
        if (&was.date, &was.track_id, &was.track_layout) != (&now.date, &now.track_id, &now.track_layout) {
            return Err(Refusal::RoundPlace { round_id: id.clone() });
        }
        let ran = results.iter().filter(|l| &l.round_id == id).map(|l| l.session);
        if let Some(session) = ran
            .filter(|&rank| length(before, was, rank) != length(after, now, rank))
            .min()
        {
            return Err(Refusal::RunSession {
                round_id: id.clone(),
                session,
            });
        }
    }
    if let Some(id) = locks.entries_with_results.iter().find(|id| after.entry(id).is_none()) {
        return Err(Refusal::EntryRemoved { entry_id: id.clone() });
    }
    Ok(())
}

/// A length changed on the season, a round or a day reaches only the sessions
/// not run yet (CHAMP§3.2): each session run that took it from there keeps
/// the length it ran with, written as its own. A session whose own length was
/// changed is left as it is, for `check_edit` to refuse.
pub fn keep_run_lengths(before: &Championship, after: &mut Championship, results: &[ResultLine]) {
    if before.state == ChampionshipState::Draft {
        return;
    }
    for r in 0..after.rounds.len() {
        let Some(was) = before.round(&after.rounds[r].id) else {
            continue;
        };
        let mut ran: Vec<usize> = results
            .iter()
            .filter(|l| l.round_id == was.id)
            .map(|l| l.session)
            .collect();
        ran.sort_unstable();
        ran.dedup();
        for rank in ran {
            let old = length(before, was, rank);
            let untouched =
                after.rounds[r].sessions.get(rank).map(|s| s.duration) == was.sessions.get(rank).map(|s| s.duration);
            if untouched && old.is_some() && length(after, &after.rounds[r], rank) != old {
                after.rounds[r].sessions[rank].duration = old;
            }
        }
    }
}

/// The length the session of rank `rank` runs with, wherever it comes from:
/// its own, its day's or round's, the season's (CHAMP§5.3).
fn length(c: &Championship, r: &Round, rank: usize) -> Option<u32> {
    let weekend = r.weekend(&c.settings);
    let (_, launch) = r.launch_of(&c.settings, rank)?;
    let s = weekend.get(rank)?;
    Some(r.conditions_of(&c.settings, &launch).duration_of(s.kind, s.duration))
}

/// A finished season as it ran: everything but what tells it — its name,
/// description, notes, author and music.
fn same_season(before: &Championship, after: &Championship) -> bool {
    let told = |c: &Championship| {
        let mut c = c.clone();
        c.name.clear();
        c.description.clear();
        c.notes.clear();
        c.author.clear();
        c.settings.music = None;
        // A save keeps the stored state: a stale one sent along is no change.
        c.state = ChampionshipState::Finished;
        c
    };
    told(before) == told(after)
}

/// Whether the season may go from `from` to `to`: back to a draft only while
/// no session has a result.
pub fn check_state(from: ChampionshipState, to: ChampionshipState, results: &[ResultLine]) -> Result<(), Refusal> {
    if to == ChampionshipState::Draft && from != ChampionshipState::Draft && !results.is_empty() {
        return Err(Refusal::HasResults);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    //! CHAMP§3.2: what a launched season refuses, and what it still lets
    //! change.
    use super::*;
    use crate::format::Template;
    use crate::model::Session;
    use crate::standings::tests::{champ, entry, race, round};

    /// A season of two rounds and three entries; `r1`'s race run by `a` and `b`.
    fn launched() -> (Championship, Vec<ResultLine>) {
        let mut c = champ(
            vec![entry("a", None), entry("b", None), entry("c", None)],
            vec![round("r1"), round("r2")],
        );
        c.state = ChampionshipState::Active;
        (c, race("r1", &["a", "b"]))
    }

    #[test]
    fn a_draft_changes_everything() {
        let (mut before, results) = launched();
        before.state = ChampionshipState::Draft;
        let mut after = before.clone();
        after.ruleset_id = "builtin-other".into();
        after.settings.format = Template::Sprint.sessions();
        after.rounds.clear();
        after.entries.clear();
        assert_eq!(
            check_edit(&before, &after, &results),
            Ok(()),
            "nothing is fixed in a draft"
        );
        assert_eq!(
            locks(&before, &results),
            Locks::default(),
            "a draft shows nothing read-only"
        );
    }

    #[test]
    fn a_launched_season_refuses_another_ruleset() {
        let (before, _) = launched();
        let mut after = before.clone();
        after.ruleset_id = "builtin-other".into();
        assert_eq!(
            check_edit(&before, &after, &[]),
            Err(Refusal::Ruleset),
            "fixed from the start, results or not"
        );
    }

    #[test]
    fn a_launched_season_refuses_another_weekend_format() {
        let (before, results) = launched();
        let mut after = before.clone();
        after.settings.format = Template::Sprint.sessions();
        assert_eq!(check_edit(&before, &after, &results), Err(Refusal::SeasonFormat));
        let mut longer = before.clone();
        longer.settings.format[0].duration = Some(90);
        assert_eq!(
            check_edit(&before, &longer, &results),
            Err(Refusal::SeasonFormat),
            "a duration of the season's weekend is part of it"
        );
    }

    #[test]
    fn a_finished_season_is_fixed_as_a_launched_one() {
        let (mut before, results) = launched();
        before.state = ChampionshipState::Finished;
        let mut after = before.clone();
        after.ruleset_id = "builtin-other".into();
        assert_eq!(check_edit(&before, &after, &results), Err(Refusal::Ruleset));
    }

    #[test]
    fn a_round_with_a_result_keeps_its_sessions() {
        let (before, results) = launched();
        let mut added = before.clone();
        added.rounds[0].sessions.push(Session::new(SessionKind::Race, None));
        assert_eq!(
            check_edit(&before, &added, &results),
            Err(Refusal::RoundShape { round_id: "r1".into() }),
            "a session added"
        );
        let mut swapped = before.clone();
        swapped.rounds[0].sessions.swap(0, 1);
        assert_eq!(
            check_edit(&before, &swapped, &results),
            Err(Refusal::RoundShape { round_id: "r1".into() }),
            "two sessions swapped"
        );
    }

    #[test]
    fn a_round_with_a_result_still_takes_durations_and_times() {
        let (before, results) = launched();
        let mut after = before.clone();
        after.rounds[0].sessions[0].duration = Some(45);
        after.rounds[0].sessions[2].start_hours = Some(15.0);
        after.rounds[0].format_overridden = true;
        assert_eq!(
            check_edit(&before, &after, &results),
            Ok(()),
            "the shape is the kinds, in order"
        );
    }

    #[test]
    fn a_round_with_a_result_is_not_removed() {
        let (before, results) = launched();
        let mut after = before.clone();
        after.rounds.retain(|r| r.id != "r1");
        assert_eq!(
            check_edit(&before, &after, &results),
            Err(Refusal::RoundRemoved { round_id: "r1".into() })
        );
    }

    #[test]
    fn a_round_not_run_yet_changes_and_goes_and_a_new_one_comes() {
        let (before, results) = launched();
        let mut after = before.clone();
        after.rounds[1].sessions = Template::Sprint.sessions();
        after.rounds[1].format_overridden = true;
        after.rounds.push(round("r3"));
        assert_eq!(check_edit(&before, &after, &results), Ok(()), "r2 reshaped, r3 added");
        after.rounds.retain(|r| r.id != "r2");
        assert_eq!(check_edit(&before, &after, &results), Ok(()), "r2 removed");
    }

    #[test]
    fn an_entry_with_a_result_is_not_removed() {
        let (before, results) = launched();
        let mut after = before.clone();
        after.entries.retain(|e| e.id != "b");
        assert_eq!(
            check_edit(&before, &after, &results),
            Err(Refusal::EntryRemoved { entry_id: "b".into() }),
            "its points would leave the others' standings"
        );
    }

    #[test]
    fn an_entry_without_a_result_comes_and_goes() {
        let (before, results) = launched();
        let mut after = before.clone();
        after.entries.retain(|e| e.id != "c");
        after.entries.push(entry("d", None));
        after.entries[0].skin = Some("red".into());
        after.entries[0].ai_level = Some(90);
        assert_eq!(check_edit(&before, &after, &results), Ok(()));
    }

    #[test]
    fn a_round_with_a_result_keeps_its_date_and_its_track() {
        let (before, results) = launched();
        for (what, change) in [
            (
                "its date",
                (|r: &mut Round| r.date = Some("1999-05-02".into())) as fn(&mut Round),
            ),
            ("its track", |r| r.track_id = "monza".into()),
            ("its layout", |r| r.track_layout = Some("national".into())),
        ] {
            let mut after = before.clone();
            change(&mut after.rounds[0]);
            assert_eq!(
                check_edit(&before, &after, &results),
                Err(Refusal::RoundPlace { round_id: "r1".into() }),
                "{what}: a result was set there"
            );
            let mut free = before.clone();
            change(&mut free.rounds[1]);
            assert_eq!(
                check_edit(&before, &free, &results),
                Ok(()),
                "{what} of a round not run yet"
            );
        }
    }

    #[test]
    fn a_session_run_keeps_its_length_wherever_it_comes_from() {
        let (before, results) = launched();
        let mut own = before.clone();
        own.rounds[0].sessions[2].duration = Some(30);
        assert_eq!(
            check_edit(&before, &own, &results),
            Err(Refusal::RunSession {
                round_id: "r1".into(),
                session: 2
            }),
            "the race's own laps"
        );
        let mut round_wide = before.clone();
        round_wide.rounds[0].overrides.race_laps = Some(30);
        assert_eq!(
            check_edit(&before, &round_wide, &results),
            Err(Refusal::RunSession {
                round_id: "r1".into(),
                session: 2
            }),
            "the round's laps, which it took"
        );
        let mut season_wide = before.clone();
        season_wide.settings.conditions.race_laps = 30;
        assert_eq!(
            check_edit(&before, &season_wide, &results),
            Err(Refusal::RunSession {
                round_id: "r1".into(),
                session: 2
            }),
            "the season's laps, which it took"
        );
        season_wide.rounds[0].sessions[2].duration = Some(before.settings.conditions.race_laps);
        assert_eq!(
            check_edit(&before, &season_wide, &results),
            Ok(()),
            "the race keeps its length: the others take the season's new one"
        );
    }

    #[test]
    fn a_longer_season_leaves_the_sessions_run_as_they_ran() {
        let (before, results) = launched();
        let laps = before.settings.conditions.race_laps;
        let mut after = before.clone();
        after.settings.conditions.race_laps = laps + 10;
        keep_run_lengths(&before, &mut after, &results);
        assert_eq!(
            after.rounds[0].sessions[2].duration,
            Some(laps),
            "r1's race keeps the laps it ran"
        );
        assert_eq!(
            after.rounds[1].sessions[2].duration, None,
            "r2's race takes the new length"
        );
        assert_eq!(check_edit(&before, &after, &results), Ok(()));
    }

    #[test]
    fn a_session_run_given_another_length_by_hand_is_still_refused() {
        let (before, results) = launched();
        let mut after = before.clone();
        after.rounds[0].sessions[2].duration = Some(3);
        keep_run_lengths(&before, &mut after, &results);
        assert_eq!(
            after.rounds[0].sessions[2].duration,
            Some(3),
            "its own length is not taken back"
        );
        assert_eq!(
            check_edit(&before, &after, &results),
            Err(Refusal::RunSession {
                round_id: "r1".into(),
                session: 2
            })
        );
    }

    #[test]
    fn a_finished_season_takes_no_change_but_its_name_and_music() {
        let (mut before, results) = launched();
        before.state = ChampionshipState::Finished;
        for (what, change) in [
            (
                "a round not run",
                (|c: &mut Championship| c.rounds[1].date = Some("1999-06-01".into())) as fn(&mut Championship),
            ),
            ("a round added", |c| c.rounds.push(round("r3"))),
            ("an entry's AI", |c| c.entries[2].ai_level = Some(80)),
            ("the season's conditions", |c| c.settings.conditions.practice_min = 5),
        ] {
            let mut after = before.clone();
            change(&mut after);
            assert_eq!(check_edit(&before, &after, &results), Err(Refusal::Finished), "{what}");
        }
        let mut after = before.clone();
        after.name = "Another name".into();
        after.description = "Done.".into();
        after.settings.music = Some(serde_json::json!({ "title": "a playlist" }));
        assert_eq!(
            check_edit(&before, &after, &results),
            Ok(()),
            "what tells the season, not what ran"
        );
    }

    #[test]
    fn locks_name_the_started_rounds_and_the_entries_that_ran() {
        let (c, results) = launched();
        assert_eq!(
            locks(&c, &results),
            Locks {
                season: true,
                started_rounds: vec!["r1".into()],
                entries_with_results: vec!["a".into(), "b".into()],
                back_to_draft: false,
            }
        );
    }

    #[test]
    fn back_to_draft_while_no_session_has_a_result() {
        let (c, results) = launched();
        assert!(locks(&c, &[]).back_to_draft, "launched, nothing run");
        assert_eq!(
            check_state(ChampionshipState::Active, ChampionshipState::Draft, &[]),
            Ok(())
        );
        assert!(!locks(&c, &results).back_to_draft, "a race run");
        assert_eq!(
            check_state(ChampionshipState::Active, ChampionshipState::Draft, &results),
            Err(Refusal::HasResults)
        );
        assert_eq!(
            check_state(ChampionshipState::Finished, ChampionshipState::Draft, &results),
            Err(Refusal::HasResults),
            "a finished season neither"
        );
    }

    #[test]
    fn a_qualifying_alone_is_a_result() {
        let (c, mut results) = launched();
        results.iter_mut().for_each(|l| l.kind = SessionKind::Qualifying);
        assert!(!locks(&c, &results).back_to_draft, "any session's result counts");
    }

    #[test]
    fn the_other_changes_of_state_are_free() {
        for (from, to) in [
            (ChampionshipState::Draft, ChampionshipState::Active),
            (ChampionshipState::Finished, ChampionshipState::Active),
            (ChampionshipState::Active, ChampionshipState::Finished),
        ] {
            assert_eq!(check_state(from, to, &race("r1", &["a"])), Ok(()), "{from:?} → {to:?}");
        }
    }
}
