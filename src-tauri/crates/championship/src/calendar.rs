//! The calendar of a season (CHAMP§5.6, CHAMP§5.7, CHAMP§6.3): every round
//! has a date, and the order of the rounds is the order of their dates.
//!
//! The rank of a round is not data: it is its place once the rounds are
//! sorted by date. A calendar out of order then cannot exist — the 1991 test
//! season had Great Britain (14 July) as R1 and San Marino (28 April) as R2,
//! unseen because no card showed a date. Two rounds never share a date, which
//! keeps the sort deterministic.
//!
//! Nobody has to type a date: [`settle`] gives one to every round lacking it
//! — the slot after the round before, a cadence apart — and sorts. The
//! application calls it on every save and every load, so an import (a `.champ`
//! has no dates), a draft from the AI connector or a season saved by an older
//! version comes out dated and in order.

use chrono::{Datelike, Duration, NaiveDate, Weekday};

use crate::model::{Championship, SeasonSettings};

/// Two weeks between rounds, unless the season says otherwise.
pub const DEFAULT_CADENCE_DAYS: u32 = 14;

/// A date as the calendar stores it, `YYYY-MM-DD`; anything else is not one.
pub fn parse(text: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(text.trim(), "%Y-%m-%d").ok()
}

pub fn format(date: NaiveDate) -> String {
    // By hand: chrono's formatting needs its `alloc` feature for so little.
    format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day())
}

/// The second Sunday of March: where a season starts by default (CHAMP§5.6).
pub fn second_sunday_of_march(year: i32) -> NaiveDate {
    let first = NaiveDate::from_ymd_opt(year, 3, 1).unwrap_or(NaiveDate::MIN);
    let to_sunday = (7 - first.weekday().num_days_from_sunday()) % 7;
    first + Duration::days(i64::from(to_sunday) + 7)
}

/// The year a season is dated by when it says none (CHAMP§5.6): its cars'
/// most recent model year, else its tracks', else this year. The cars first:
/// tracks are often modern versions raced in a historic season — Silverstone
/// and Monza in 1991 would give a year of the 2010s.
pub fn default_year(car_year: Option<i32>, track_year: Option<i32>, this_year: i32) -> i32 {
    car_year.or(track_year).unwrap_or(this_year)
}

fn cadence(s: &SeasonSettings) -> Duration {
    Duration::days(i64::from(s.cadence_days.max(1)))
}

/// Where the first round falls: the season's date, else the second Sunday of
/// March of `year`.
pub fn start(s: &SeasonSettings, year: i32) -> NaiveDate {
    s.first_date
        .as_deref()
        .and_then(parse)
        .unwrap_or_else(|| second_sunday_of_march(year))
}

/// Gives every round a date and sorts them by it (CHAMP§5.6). A date that is
/// not one (free text, written by an older version or proposed by an AI)
/// moves to the round's note, where it stays shown; the round takes the slot
/// after the latest date of the rounds before it in the current order — or
/// the season's start for the first —, a day later while that date is taken. Rounds already dated
/// keep their date, a second one on the same day included, moved a day later
/// the same way. Returns whether anything changed.
pub fn settle(c: &mut Championship, year: i32) -> bool {
    let before: Vec<(String, Option<String>)> = c.rounds.iter().map(|r| (r.id.clone(), r.date.clone())).collect();
    let first = start(&c.settings, year);
    let step = cadence(&c.settings);
    let mut taken = std::collections::BTreeSet::new();
    let mut previous: Option<NaiveDate> = None;
    for round in &mut c.rounds {
        let given = round.date.as_deref().and_then(parse);
        if given.is_none() {
            if let Some(text) = round.date.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
                if round.date_note.is_none() {
                    round.date_note = Some(text.to_string());
                }
            }
        }
        let mut date = given.unwrap_or_else(|| previous.map_or(first, |p| p + step));
        while taken.contains(&date) {
            date += Duration::days(1);
        }
        taken.insert(date);
        round.date = Some(format(date));
        // The latest so far, not merely the round before: an undated round
        // added at the end of a season out of order stays at its end.
        previous = Some(previous.map_or(date, |p| p.max(date)));
    }
    // Stable: rounds of equal dates cannot exist any more.
    c.rounds.sort_by_key(|r| r.date.as_deref().and_then(parse));
    let after: Vec<(String, Option<String>)> = c.rounds.iter().map(|r| (r.id.clone(), r.date.clone())).collect();
    before != after
}

/// The date of the slot after the last round: where a round added falls.
pub fn next_slot(c: &Championship, year: i32) -> NaiveDate {
    c.rounds
        .iter()
        .filter_map(|r| r.date.as_deref().and_then(parse))
        .max()
        .map_or_else(|| start(&c.settings, year), |last| last + cadence(&c.settings))
}

/// The day a launch runs (CHAMP§6.3): the round's date is the race's, the last
/// launch runs on it and each one before the day before the next — a Sprint's
/// first launch on Saturday, its race on Sunday.
pub fn launch_day(round_date: NaiveDate, launch: usize, launches: usize) -> NaiveDate {
    let before_last = launches.saturating_sub(1).saturating_sub(launch);
    round_date - Duration::days(before_last as i64)
}

/// Whether a date falls on a Sunday — the day a race is set on by default.
pub fn is_sunday(date: NaiveDate) -> bool {
    date.weekday() == Weekday::Sun
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Launch, Round};

    fn round(id: &str, date: Option<&str>) -> Round {
        Round {
            id: id.into(),
            track_id: id.into(),
            track_layout: None,
            date: date.map(str::to_string),
            date_note: None,
            name: None,
            overrides: Default::default(),
            weather_seed: 0,
            real_weather: None,
            format_overridden: false,
            launches: vec![Launch {
                overrides: Default::default(),
                sessions: Vec::new(),
            }],
        }
    }

    fn season(rounds: Vec<Round>) -> Championship {
        Championship {
            id: "c".into(),
            name: "Season".into(),
            description: String::new(),
            notes: String::new(),
            author: String::new(),
            state: Default::default(),
            ruleset_id: "builtin-f1".into(),
            team_ids: Vec::new(),
            settings: SeasonSettings::default(),
            generator: None,
            source: None,
            rounds,
            entries: Vec::new(),
        }
    }

    fn order(c: &Championship) -> Vec<(&str, &str)> {
        c.rounds
            .iter()
            .map(|r| (r.id.as_str(), r.date.as_deref().unwrap_or("")))
            .collect()
    }

    /// CHAMP§5.6, the case that fixed the rule: the 1991 season had Great
    /// Britain before San Marino; sorted by date, San Marino comes first.
    #[test]
    fn rounds_are_in_the_order_of_their_dates() {
        let mut c = season(vec![round("gb", Some("1991-07-14")), round("sm", Some("1991-04-28"))]);
        assert!(settle(&mut c, 1991), "the order changed");
        assert_eq!(order(&c), vec![("sm", "1991-04-28"), ("gb", "1991-07-14")]);
        assert!(!settle(&mut c, 1991), "settled stays settled");
    }

    /// CHAMP§5.6, CHAMP§16: a season without dates (a `.champ`) keeps the
    /// order it came in, dated from the second Sunday of March, two weeks
    /// apart.
    #[test]
    fn undated_rounds_are_dated_in_their_order() {
        let mut c = season(vec![round("a", None), round("b", None), round("c", None)]);
        settle(&mut c, 1991);
        assert_eq!(
            order(&c),
            vec![("a", "1991-03-10"), ("b", "1991-03-24"), ("c", "1991-04-07")]
        );
    }

    /// The season's own start and cadence win over the defaults.
    #[test]
    fn the_season_sets_its_start_and_cadence() {
        let mut c = season(vec![round("a", None), round("b", None)]);
        c.settings.first_date = Some("1991-03-10".into());
        c.settings.cadence_days = 7;
        settle(&mut c, 2024);
        assert_eq!(order(&c), vec![("a", "1991-03-10"), ("b", "1991-03-17")]);
    }

    /// A round added without a date takes the slot after the round before it;
    /// a free-text date goes to the note, kept on screen.
    #[test]
    fn a_round_without_a_date_takes_the_next_slot() {
        let mut c = season(vec![round("a", Some("1991-04-28")), round("b", Some("Mai 1991"))]);
        settle(&mut c, 1991);
        assert_eq!(order(&c), vec![("a", "1991-04-28"), ("b", "1991-05-12")]);
        assert_eq!(c.rounds[1].date_note.as_deref(), Some("Mai 1991"), "the text is kept");
    }

    /// CHAMP§5.6: two rounds never share a date — the second moves a day.
    #[test]
    fn two_rounds_never_share_a_date() {
        let mut c = season(vec![round("a", Some("1991-04-28")), round("b", Some("1991-04-28"))]);
        settle(&mut c, 1991);
        assert_eq!(order(&c), vec![("a", "1991-04-28"), ("b", "1991-04-29")]);
    }

    #[test]
    fn the_default_start_is_the_second_sunday_of_march() {
        assert_eq!(format(second_sunday_of_march(1991)), "1991-03-10");
        assert_eq!(format(second_sunday_of_march(2026)), "2026-03-08");
        assert!(is_sunday(second_sunday_of_march(2023)));
    }

    /// CHAMP§5.6: the cars date a season before the tracks do.
    #[test]
    fn the_year_comes_from_the_cars_first() {
        assert_eq!(default_year(Some(1991), Some(2018), 2026), 1991);
        assert_eq!(default_year(None, Some(2018), 2026), 2018);
        assert_eq!(default_year(None, None, 2026), 2026);
    }

    /// CHAMP§6.3: the race runs on the round's date, each launch before it the
    /// day before.
    #[test]
    fn each_launch_runs_on_its_day() {
        let sunday = parse("1991-04-28").unwrap();
        assert_eq!(launch_day(sunday, 0, 1), sunday, "a single launch: race day");
        assert_eq!(format(launch_day(sunday, 0, 2)), "1991-04-27", "a sprint on Saturday");
        assert_eq!(launch_day(sunday, 1, 2), sunday, "the race on Sunday");
        assert_eq!(format(launch_day(sunday, 0, 3)), "1991-04-26", "Friday");
    }

    #[test]
    fn the_next_slot_follows_the_last_round() {
        let mut c = season(vec![round("a", Some("1991-04-28"))]);
        assert_eq!(format(next_slot(&c, 1991)), "1991-05-12");
        c.rounds.clear();
        assert_eq!(format(next_slot(&c, 1991)), "1991-03-10", "an empty season: its start");
    }
}
