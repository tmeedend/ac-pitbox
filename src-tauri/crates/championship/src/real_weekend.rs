//! The weekend a real season ran (CHAMP§6.3, CHAMP§7), laid over the weekend
//! its ruleset advises: how many sessions of each kind and in which order come
//! from the source; a kind the source leaves out, the grid rules and every
//! hour no source gives come from the template. The one place that merges
//! them: the advice, its drift, the wizard and the AI connector read this.

use serde::{Deserialize, Serialize};

use crate::conditions::SeasonConditions;
use crate::format::SessionKind;
use crate::grid::GridRule;
use crate::model::{Placed, SeasonSettings, Session};
use crate::ruleset::{RealRound, RealSeason, RealSession, Ruleset};

/// Between two sessions no hour separates, in hours.
const PAUSE: f32 = 0.25;

/// A round of the real season: its sessions, what its source says of each,
/// and whether its weekend is not the season's (a sprint weekend).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoundWeekend {
    /// The round's date: what names it in the calendar.
    pub date: String,
    pub sessions: Vec<Session>,
    pub real: Vec<RealSession>,
    pub own: bool,
}

/// The kinds a source counts together: a qualifying run one car at a time is
/// still the season's qualifying, a one-lap one is another session.
fn family(kind: SessionKind) -> SessionKind {
    match kind {
        SessionKind::QualifyingByExit => SessionKind::Qualifying,
        k => k,
    }
}

/// The ranks of a family's sessions in a list of kinds.
fn ranks(kinds: &[SessionKind], of: SessionKind) -> Vec<usize> {
    (0..kinds.len()).filter(|i| family(kinds[*i]) == of).collect()
}

/// The weekend the ruleset advises, over its real season's when it has one.
pub fn advised_format(rules: &Ruleset) -> Vec<Session> {
    let template = template_of(rules);
    match &rules.real {
        Some(real) => merge(&real.weekend, &template, true, None),
        None => template,
    }
}

fn template_of(rules: &Ruleset) -> Vec<Session> {
    match &rules.recommended {
        Some(r) => r.template().sessions(),
        None => SeasonSettings::default().format,
    }
}

/// The weekend of each round of the real calendar, in its order.
pub fn round_weekends(rules: &Ruleset) -> Vec<RoundWeekend> {
    let Some(season) = &rules.real else { return Vec::new() };
    let template = template_of(rules);
    season
        .calendar
        .iter()
        .map(|round| {
            let real = real_sessions(season, round);
            let own =
                !round.weekend.is_empty() && !real.iter().map(|s| s.kind).eq(season.weekend.iter().map(|s| s.kind));
            RoundWeekend {
                date: round.date.clone(),
                sessions: merge(&real, &template, !own, round.race_start.map(|h| (h, placed_by(round)))),
                real,
                own,
            }
        })
        .collect()
}

fn placed_by(round: &RealRound) -> Placed {
    if round.race_start_unconfirmed {
        Placed::Unconfirmed
    } else {
        Placed::Sourced
    }
}

/// What a round's source says of its sessions: its own weekend, a length it
/// leaves out being the season's for the same session, else the season's.
fn real_sessions(season: &RealSeason, round: &RealRound) -> Vec<RealSession> {
    let mut out = if round.weekend.is_empty() {
        season.weekend.clone()
    } else {
        round.weekend.clone()
    };
    let of = |list: &[RealSession]| list.iter().map(|s| s.kind).collect::<Vec<_>>();
    let (own, all) = (of(&out), of(&season.weekend));
    for (i, s) in out.iter_mut().enumerate() {
        if s.minutes.is_none() && s.km.is_none() {
            if let Some(like) = counterpart(&own, i, &all) {
                (s.minutes, s.km) = (season.weekend[like].minutes, season.weekend[like].km);
            }
        }
    }
    if let Some(race) = out.iter_mut().find(|s| s.kind == SessionKind::Race) {
        if round.race_minutes.is_some() || round.race_km.is_some() {
            (race.minutes, race.km) = (round.race_minutes, round.race_km.map(|k| (k, k)));
        }
    }
    out
}

/// The session of `to` that session `i` of `from` stands for: counted from
/// the last of the kind, so that an extra one falls on the first.
fn counterpart(from: &[SessionKind], i: usize, to: &[SessionKind]) -> Option<usize> {
    let kind = family(from[i]);
    let (mine, theirs) = (ranks(from, kind), ranks(to, kind));
    let after = mine.len() - 1 - mine.iter().position(|r| *r == i)?;
    (!theirs.is_empty()).then(|| theirs[theirs.len().saturating_sub(after + 1)])
}

/// The source's sessions with the template's grids, days and hours; with
/// `complete`, the kinds the source leaves out are added where the template
/// has them. `race_start`: when the race itself is known to have started, and
/// how well.
fn merge(
    real: &[RealSession],
    template: &[Session],
    complete: bool,
    race_start: Option<(f32, Placed)>,
) -> Vec<Session> {
    let template = with_days(template);
    let t_kinds: Vec<_> = template.iter().map(|s| s.kind).collect();
    let r_kinds: Vec<_> = real.iter().map(|s| s.kind).collect();
    // Each session's rank in the source, and in the template.
    let mut slots: Vec<(Option<usize>, Option<usize>)> = (0..real.len())
        .map(|i| (Some(i), counterpart(&r_kinds, i, &t_kinds)))
        .collect();
    let absent = |t: usize| ranks(&r_kinds, family(t_kinds[t])).is_empty();
    if complete {
        for t in (0..template.len()).filter(|t| absent(*t)) {
            let at = (t + 1..template.len())
                .find_map(|next| slots.iter().position(|s| s.1 == Some(next)))
                .unwrap_or(slots.len());
            slots.insert(at, (None, Some(t)));
        }
    }
    let kinds: Vec<_> = slots
        .iter()
        .map(|(r, t)| t.map_or_else(|| r_kinds[r.unwrap()], |t| t_kinds[t]))
        .collect();
    // Where a session of the template now stands; the last to stand for it.
    let moved = |t: usize| {
        let same = slots.iter().rposition(|s| s.1 == Some(t));
        same.or_else(|| ranks(&kinds, family(t_kinds[t])).first().copied())
    };
    // Q2 and Q3 are on the day the source gives Q1.
    let mut days: Vec<Option<i32>> = Vec::new();
    for (i, s) in real.iter().enumerate() {
        let stage = i > 0 && s.kind.is_qualifying() && family(real[i - 1].kind) == family(s.kind);
        days.push(s.day.or(if stage { days[i - 1] } else { None }));
    }
    let mut out: Vec<Session> = Vec::new();
    for (i, (r, t)) in slots.iter().enumerate() {
        let (source, model) = (r.map(|r| &real[r]), t.map(|t| &template[t]));
        let mut s = model.cloned().unwrap_or_else(|| Session::new(kinds[i], None));
        if let (Some(_), Some(m)) = (
            s.duration.filter(|_| !kinds[i].is_race()),
            source.and_then(|s| s.minutes),
        ) {
            s.duration = Some(m);
        }
        s.grid = match source.and_then(|s| s.grid.clone()) {
            Some(own) => Some(own),
            None => s.grid.and_then(|g| renumber(g, &moved)),
        };
        if let (Some(t), None, true) = (*t, &s.grid, kinds[i].is_race()) {
            s.grid = usual_grid(&t_kinds, t, &kinds, i, &moved);
        }
        // A session the source moved after a later one of the template does
        // not go back a day.
        let last = out.last().and_then(|b: &Session| b.day);
        s.day = r.and_then(|r| days[r]).or(s.day.max(last));
        // An extra session of the source has its counterpart's hour, but once
        // a day: the others run one after another.
        if t.is_some() && slots[..i].iter().zip(&out).any(|(o, b)| o.1 == *t && b.day == s.day) {
            s.start_hours = None;
        }
        if let Some(start) = source.and_then(|s| s.start) {
            (s.start_hours, s.placed) = (Some(start), Some(Placed::Sourced));
        }
        out.push(s);
    }
    if let (Some((start, placed)), Some(race)) = (race_start, out.iter_mut().rfind(|s| s.kind == SessionKind::Race)) {
        (race.day, race.start_hours, race.placed) = (Some(0), Some(start), Some(placed));
    }
    // A template without days (the oval) runs it all on the day of the
    // session the source dates.
    for i in (1..out.len()).rev() {
        out[i - 1].day = out[i - 1].day.or(out[i].day);
    }
    let steps: Vec<Option<f32>> = (0..slots.len())
        .map(|i| {
            let (before, t) = (slots[i.checked_sub(1)?].1?, slots[i].1?);
            let same = template[before].day == template[t].day && family(t_kinds[before]) == family(t_kinds[t]);
            (same && before != t).then_some(template[t].start_hours? - template[before].start_hours?)
        })
        .collect();
    // A race the source gives a distance runs at some 150 km/h; without any,
    // an hour: only to place the hours around it.
    let usual = SeasonConditions::default();
    let minutes = |i: usize| {
        let source = slots[i].0.map(|r| &real[r]);
        let known = source.and_then(|s| s.minutes.or(s.km.map(|(_, most)| most * 60 / 150)));
        match kinds[i].is_race() {
            true => known.unwrap_or(60),
            // Without any length, the season's own default.
            false => known.or(out[i].duration).unwrap_or(match kinds[i] {
                SessionKind::Practice => usual.practice_min,
                _ => usual.qualifying_min,
            }),
        }
    };
    let lengths: Vec<f32> = (0..slots.len()).map(|i| minutes(i) as f32 / 60.0).collect();
    settle_hours(&mut out, &lengths, &steps);
    out
}

/// The template's sessions, each saying its day where any does.
fn with_days(template: &[Session]) -> Vec<Session> {
    let mut day = None;
    template
        .iter()
        .map(|s| {
            day = s.day.or(day);
            Session {
                day,
                placed: day.map(|_| Placed::Typical),
                ..s.clone()
            }
        })
        .collect()
}

/// A grid read from a session follows it to its new rank.
pub(crate) fn renumber(grid: GridRule, moved: &dyn Fn(usize) -> Option<usize>) -> Option<GridRule> {
    Some(match grid {
        GridRule::SessionResult { session } => GridRule::SessionResult {
            session: moved(session)?,
        },
        GridRule::ReverseTopOfSession { session, n } => GridRule::ReverseTopOfSession {
            session: moved(session)?,
            n,
        },
        GridRule::ReverseGridOf { session } => GridRule::ReverseGridOf {
            session: moved(session)?,
        },
        g => g,
    })
}

/// A race with no rule of its own starts from the qualifying before it. When
/// the source runs the same qualifyings in another order (both before two
/// races), the race names the one it had, so as not to take the other's.
fn usual_grid(
    template: &[SessionKind],
    t: usize,
    kinds: &[SessionKind],
    i: usize,
    moved: &dyn Fn(usize) -> Option<usize>,
) -> Option<GridRule> {
    let before = |list: &[SessionKind], at: usize| list[..at].iter().rposition(|k| k.is_qualifying());
    let count = |list: &[SessionKind]| list.iter().filter(|k| k.is_qualifying()).count();
    let session = moved(before(template, t)?)?;
    (count(template) == count(kinds) && before(kinds, i) != Some(session))
        .then_some(GridRule::SessionResult { session })
}

/// Makes the typical hours fit around the sourced ones: `steps` keeps a stage
/// at its distance from the stage before it, a session never starts before
/// the previous one ends nor ends after the next one starts. A sourced hour
/// never moves. On five minutes, as a timetable is.
fn settle_hours(sessions: &mut [Session], lengths: &[f32], steps: &[Option<f32>]) {
    const STEP: f32 = 12.0;
    let up = |h: f32| (h * STEP - 0.01).ceil() / STEP;
    let down = |h: f32| (h * STEP + 0.01).floor() / STEP;
    let sourced =
        |s: &Session| matches!(s.placed, Some(Placed::Sourced | Placed::Unconfirmed)) && s.start_hours.is_some();
    // A template without days (the oval) runs it all on the race's.
    let day = |s: &Session| s.day.unwrap_or(0);
    let mut end: Option<f32> = None;
    for i in 0..sessions.len() {
        let chains = i > 0 && {
            let (a, b) = (sessions[i - 1].kind, sessions[i].kind);
            !a.is_race() && family(a) != family(b) && !(a.is_qualifying() && !b.is_race())
        };
        if i == 0 || day(&sessions[i]) != day(&sessions[i - 1]) {
            end = None;
        }
        if !sourced(&sessions[i]) {
            let start = match (steps[i], i.checked_sub(1).and_then(|p| sessions[p].start_hours), end) {
                (Some(step), Some(before), Some(_)) => Some(before + step),
                (_, _, Some(end)) if sessions[i].start_hours.is_none() && !chains => Some(end + PAUSE),
                _ => sessions[i].start_hours,
            };
            sessions[i].start_hours = start.map(|h| end.filter(|e| *e > h + 0.01).map_or(h, up));
        }
        end = sessions[i].start_hours.or(end).map(|h| h + lengths[i]);
    }
    let mut next: Option<f32> = None;
    for i in (0..sessions.len()).rev() {
        if sessions.get(i + 1).is_some_and(|n| day(n) != day(&sessions[i])) {
            next = None;
        }
        let first = i == 0 || day(&sessions[i - 1]) != day(&sessions[i]);
        let latest = next.map(|n| n - lengths[i]);
        match (sessions[i].start_hours, latest) {
            (Some(h), Some(l)) if h > l + 0.01 && !sourced(&sessions[i]) => sessions[i].start_hours = Some(down(l)),
            (None, Some(l)) if first => {
                sessions[i].start_hours = Some(down(l));
                sessions[i].placed = Some(Placed::Typical);
            }
            _ => {}
        }
        next = sessions[i].start_hours.or(latest);
    }
}

impl RealSeason {
    /// What a shipped timetable must hold: it is written by hand from its
    /// source, and a slip would otherwise put a session out of its place.
    pub fn check_hours(&self) -> Result<(), String> {
        timetable(&self.weekend)?;
        if self.weekend.iter().any(|s| s.grid.is_some()) {
            return Err("a grid on the season's weekend: it belongs to a round's own".into());
        }
        for r in &self.calendar {
            timetable(&real_sessions(self, r)).map_err(|e| format!("{}: {e}", r.date))?;
            if r.race_start_unconfirmed && r.race_start.is_none() {
                return Err(format!("{}: an unconfirmed race hour that is not there", r.date));
            }
            if r.race_start.is_some_and(|h| !(0.0..24.0).contains(&h)) {
                return Err(format!("{}: a race outside the day", r.date));
            }
        }
        Ok(())
    }
}

fn timetable(sessions: &[RealSession]) -> Result<(), String> {
    let mut last: Option<i32> = None;
    let mut end = 0.0;
    for (i, s) in sessions.iter().enumerate() {
        if s.start.is_some() && s.day.is_none() {
            return Err(format!("session {i}: an hour without its day"));
        }
        if let Some(day) = s.day {
            if day > 0 || last.is_some_and(|l| day < l) {
                return Err(format!("session {i}: day {day} goes back, or past the race"));
            }
            if last != Some(day) {
                end = 0.0;
            }
            last = Some(day);
        }
        if let Some(start) = s.start {
            if !(0.0..24.0).contains(&start) || start + 0.01 < end {
                return Err(format!("session {i}: starts at {start}, before the previous one ends"));
            }
            end = start + s.minutes.unwrap_or(0) as f32 / 60.0;
        }
        let rank = match s.grid {
            Some(GridRule::SessionResult { session }) | Some(GridRule::ReverseTopOfSession { session, .. }) => session,
            _ => continue,
        };
        if rank >= i {
            return Err(format!("session {i}: its grid is read from a later one"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
