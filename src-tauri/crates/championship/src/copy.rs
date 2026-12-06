//! A championship duplicated into a new one (CHAMP§3.1): the definition
//! comes, the progress does not.
//!
//! Results and penalties live in their own tables, keyed by the source's
//! ids: they are not part of a `Championship`, so leaving them is the
//! caller's part — copying the definition alone already starts the season
//! anew. What this module owns is the ids: rounds and entries are keyed
//! globally in the base, so the copy draws its own and every reference to
//! them inside the definition (a grid typed by hand) follows.

use std::collections::HashMap;

use crate::grid::GridRule;
use crate::model::{Championship, ChampionshipState};

/// The copy of `source` under `name`: a draft with new ids and new weather
/// seeds. `new_id` draws an id from a prefix; `new_seed` a weather seed.
pub fn duplicate(
    source: &Championship,
    name: &str,
    new_id: &mut dyn FnMut(&str) -> String,
    new_seed: &mut dyn FnMut() -> u64,
) -> Championship {
    let mut c = source.clone();
    c.id = new_id("ch");
    c.name = name.trim().to_string();
    c.state = ChampionshipState::Draft;
    for r in &mut c.rounds {
        r.id = new_id("rd");
        // A new season draws its own weather (CHAMP§13.1); the real weather
        // read for the round's track and date is a fact, not a draw, and
        // stays (CHAMP§5.5).
        r.weather_seed = new_seed();
    }
    let entry_ids: HashMap<String, String> = c
        .entries
        .iter_mut()
        .map(|e| {
            let old = std::mem::replace(&mut e.id, new_id("e"));
            (old, e.id.clone())
        })
        .collect();
    let remap = |rule: &mut GridRule| {
        if let GridRule::Fixed { entry_ids: ids } = rule {
            // An id that named no entry of the source names none of the copy
            // either: dropped rather than kept dangling.
            *ids = ids.iter().filter_map(|id| entry_ids.get(id).cloned()).collect();
        }
    };
    remap(&mut c.settings.grid);
    for s in c
        .rounds
        .iter_mut()
        .flat_map(|r| r.launches.iter_mut())
        .flat_map(|l| l.sessions.iter_mut())
    {
        if let Some(rule) = s.grid.as_mut() {
            remap(rule);
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standings::tests::{champ, entry, round};
    use pitbox_weather::archive::WeatherArchive;

    fn ids() -> impl FnMut(&str) -> String {
        let mut n = 0;
        move |prefix| {
            n += 1;
            format!("{prefix}-new{n}")
        }
    }

    fn source() -> Championship {
        let mut c = champ(
            vec![entry("a", Some("t1")), entry("b", Some("t1"))],
            vec![round("r1"), round("r2")],
        );
        c.state = ChampionshipState::Active;
        c.description = "desc".into();
        c.author = "me".into();
        c.settings.ai_level = 88;
        c.settings.music = Some(serde_json::json!({ "season": { "source": "D:/Music" } }));
        c.settings.grid = GridRule::Fixed {
            entry_ids: vec!["b".into(), "a".into(), "ghost".into()],
        };
        c.rounds[0].date = Some("1991-03-10".into());
        c.rounds[0].weather_seed = 42;
        c.rounds[0].real_weather = Some(WeatherArchive {
            track_id: "spa".into(),
            track_layout: None,
            date: "1991-03-10".into(),
            days_before: 0,
            hours: Vec::new(),
        });
        c.rounds[1].launches[0].sessions[2].grid = Some(GridRule::Fixed {
            entry_ids: vec!["a".into()],
        });
        c
    }

    /// CHAMP§3.1: the copy is a draft under its own name and id, with the
    /// source's settings, calendar and entries.
    #[test]
    fn the_copy_is_a_new_draft_with_the_same_definition() {
        let src = source();
        let copy = duplicate(&src, "  Season (copy) ", &mut ids(), &mut || 7);
        assert_ne!(copy.id, src.id, "a new id");
        assert_eq!(copy.name, "Season (copy)", "the name given, trimmed");
        assert_eq!(copy.state, ChampionshipState::Draft, "a season not started");
        assert_eq!(copy.description, src.description);
        assert_eq!(copy.author, src.author);
        assert_eq!(copy.ruleset_id, src.ruleset_id);
        assert_eq!(copy.team_ids, src.team_ids, "teams are library entities, shared");
        assert_eq!(copy.settings.ai_level, 88, "the season's settings come");
        assert_eq!(copy.settings.music, src.settings.music, "the music comes");
        assert_eq!(copy.rounds.len(), 2);
        assert_eq!(copy.rounds[0].track_id, src.rounds[0].track_id);
        assert_eq!(copy.rounds[0].date, src.rounds[0].date);
        assert_eq!(copy.rounds[0].launches, src.rounds[0].launches, "the weekend comes");
        assert_eq!(copy.rounds[0].overrides, src.rounds[0].overrides, "the overrides come");
        assert_eq!(copy.entries.len(), 2);
        assert_eq!(copy.entries[0].car_id, src.entries[0].car_id);
        assert_eq!(copy.entries[0].team_id, src.entries[0].team_id);
    }

    /// Rounds and entries are keyed globally in the base: the copy draws its
    /// own, and a grid typed by hand follows its entries.
    #[test]
    fn rounds_and_entries_get_new_ids_and_fixed_grids_follow() {
        let src = source();
        let copy = duplicate(&src, "x", &mut ids(), &mut || 7);
        for (a, b) in src.rounds.iter().zip(&copy.rounds) {
            assert_ne!(a.id, b.id, "a new round id");
        }
        for (a, b) in src.entries.iter().zip(&copy.entries) {
            assert_ne!(a.id, b.id, "a new entry id");
        }
        let (a, b) = (copy.entries[0].id.clone(), copy.entries[1].id.clone());
        assert_eq!(
            copy.settings.grid,
            GridRule::Fixed {
                entry_ids: vec![b, a.clone()]
            },
            "the season's fixed grid names the copy's entries, the unknown id dropped"
        );
        assert_eq!(
            copy.rounds[1].launches[0].sessions[2].grid,
            Some(GridRule::Fixed { entry_ids: vec![a] }),
            "a session's fixed grid too"
        );
    }

    /// CHAMP§3.1: new weather seeds — a new season draws its own weather —
    /// but the real weather read for a track and date stays.
    #[test]
    fn seeds_are_drawn_again_and_real_weather_stays() {
        let src = source();
        let copy = duplicate(&src, "x", &mut ids(), &mut || 7);
        assert!(copy.rounds.iter().all(|r| r.weather_seed == 7), "new seeds");
        assert_eq!(
            copy.rounds[0].real_weather, src.rounds[0].real_weather,
            "the reading stays"
        );
        assert!(
            copy.rounds[0].current_real_weather().is_some(),
            "and is still the round's: same track, same date"
        );
    }
}
