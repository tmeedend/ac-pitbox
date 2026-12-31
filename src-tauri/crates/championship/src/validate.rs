//! Validation of a championship (CHAMP§13): a function, not a screen. It
//! takes a season and what the library holds, and returns structured issues
//! without text. The editor paints its cards with it; an external generator
//! will correct what it proposes with it (CHAMP§15).
//!
//! The weather issues are not here: they depend on the track's CSP config and
//! the lap history, read from the disk, so the application runs
//! `validate_weather_plan` once per launch and adds them as `Weather` issues.

use serde::{Deserialize, Serialize};

pub use pitbox_weather::validate::Severity;
use pitbox_weather::validate::WeatherPlanIssue;

use crate::conditions::WeatherChoice;
use crate::format::SessionKind;
use crate::grid::{qualifies_in_launch, stated_rule, GridRule};
use crate::model::{Championship, Entry, ResultLine, Round};
use crate::playoffs::Playoffs;
use crate::ruleset::Ruleset;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueCode {
    TrackMissing,
    LayoutMissing,
    CarMissing,
    /// The car is in the library, in showcase (ESPACE§): it cannot run.
    CarInShowcase,
    /// The track is in the library, in showcase: it cannot run.
    TrackInShowcase,
    SkinMissing,
    NoEntries,
    NoRounds,
    PlayerNotEntered,
    GridExceedsTrack,
    PointsShorterThanGrid,
    TeamWithoutEntries,
    /// An entry names a car class or a category its ruleset does not declare
    /// (CHAMP§7.3), the id in `subject`: it scores in no class table.
    ClassUnknown,
    /// The ruleset declares categories and the entry has none: it scores in
    /// no category table.
    CategoryMissing,
    /// A car's crew, its own driver included, outside the ruleset's size
    /// (CHAMP§7.4); the bounds in `subject`.
    CrewSize,
    /// No driver of a car's crew is in the category its class requires
    /// (DISC§12: a Bronze in Pro/Am), the category in `subject`.
    CrewCategoryMissing,
    RoundOrderUndetermined,
    /// Results of the round that no session of the same kind stands at any
    /// more: the weekend was rearranged after it ran (CHAMP§3). Nothing is
    /// erased; they count where they are until the sessions are put back.
    ResultWithoutSession,
    /// A session's own start comes before the previous launch of the same day
    /// is over (CHAMP§6): said, not refused — the game does not care.
    StartBeforePreviousEnds,
    /// Quick Drive has no one-car-at-a-time qualifying: a normal one runs.
    QualifyingByExitAsQualifying,
    /// A race the first of the qualifying sit out (DISC§13.3) with no AI
    /// beyond them: the player would run it alone.
    QualifyingRaceWithoutField,
    /// The launch runs the real weather of its round (CHAMP§5.5), and the round
    /// has no reading of it for its track and date: nothing is invented.
    RealWeatherMissing,
    /// AI opponents on a layout that has no AI line (`ai/fast_lane.ai`): the
    /// game cannot drive them round it.
    NoAiLine,
    /// A season setting away from what its ruleset recommends (DISC§3); the
    /// setting in `subject`. Information only: the season stays the player's.
    SettingAwayFromRuleset,
    /// The connector only (MCP§9): a ruleset made by hand where a built-in
    /// season matches the discipline and the year; that one in `subject`.
    HandmadeRulesetForPeriod,
    /// The ruleset judges something in the race (DISC§6) and the game has no
    /// Custom Shaders Patch: the race runs, unwatched.
    RefereeWithoutCsp,
    /// The ruleset's final phase cannot work as written (DISC§4.9): no
    /// regular season or nothing after it, nobody qualified, a cut that keeps
    /// nobody or no fewer than the part before, more races than the phase.
    PlayoffsInconsistent,
    /// The calendar is too short for a regular round and every part of the
    /// final phase: the season is scored without it (DISC§4.9).
    PlayoffsCalendarTooShort,
    /// The track's year is more than [`ERA_YEARS`] from the season's (an
    /// undated track says nothing); its year in `subject`. Said, not
    /// refused: the season stays the player's (CHAMP§13).
    TrackOutOfEra,
    /// On its fuel allocation (DISC§12.3), the AI cars of a model run dry
    /// before the end; its name in `subject`, the lap in `lap`.
    FuelShortAi,
    /// And the player's own car.
    FuelShortPlayer,
    /// A car held to an allocation whose files do not give its consumption:
    /// to watch; its name in `subject`.
    FuelUnknown,
    /// Without refuelling (DISC§6), a full tank does not last the race at the
    /// consumption set: the thirstiest car's name in `subject`, the lap in `lap`.
    TankShort,
    /// From `validate_weather_plan`, carried in `weather`.
    Weather,
}

/// How far from its season a round's track may be before it is said.
pub const ERA_YEARS: i64 = 10;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChampionshipIssue {
    pub code: IssueCode,
    pub severity: Severity,
    #[serde(default)]
    pub round_id: Option<String>,
    /// The session the issue is about; for a launch, its first one.
    #[serde(default)]
    pub session: Option<usize>,
    #[serde(default)]
    pub entry_id: Option<String>,
    /// The id the issue is about: the missing track, car or skin.
    #[serde(default)]
    pub subject: Option<String>,
    /// The lap of the race the issue is about.
    #[serde(default)]
    pub lap: Option<u32>,
    #[serde(default)]
    pub weather: Option<WeatherPlanIssue>,
}

impl ChampionshipIssue {
    pub fn new(code: IssueCode, severity: Severity) -> Self {
        Self {
            code,
            severity,
            round_id: None,
            session: None,
            entry_id: None,
            subject: None,
            lap: None,
            weather: None,
        }
    }

    /// A weather issue of the launch whose first session is `session`.
    pub fn weather(round_id: &str, session: usize, issue: WeatherPlanIssue) -> Self {
        Self {
            round_id: Some(round_id.into()),
            session: Some(session),
            severity: issue.severity,
            weather: Some(issue),
            ..Self::new(IssueCode::Weather, Severity::Info)
        }
    }

    pub fn round(mut self, id: &str) -> Self {
        self.round_id = Some(id.into());
        self
    }

    pub fn at_session(mut self, rank: usize) -> Self {
        self.session = Some(rank);
        self
    }

    fn entry(mut self, id: &str) -> Self {
        self.entry_id = Some(id.into());
        self
    }

    pub fn subject(mut self, s: &str) -> Self {
        self.subject = Some(s.into());
        self
    }

    pub fn lap(mut self, lap: Option<u32>) -> Self {
        self.lap = lap;
        self
    }
}

/// What the library holds of a track.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrackInfo {
    /// Layout ids; empty for a track without layouts.
    pub layouts: Vec<String>,
    /// Pit boxes by layout (`None` key: the track without layout); absent
    /// when the track does not say.
    pub pit_boxes: Vec<(Option<String>, u32)>,
    /// Layouts known to have no AI line (`None`: the track without layout).
    /// Empty when the track could not be read: unknown is not absent.
    pub without_ai_line: Vec<Option<String>>,
    /// Kept as a skeleton (ESPACE§): listed, but not playable.
    pub showcase: bool,
    /// The year of the circuit as modelled; `None` when unknown.
    pub year: Option<i64>,
}

impl TrackInfo {
    /// Whether the layout that runs (`layout`, or the first when none is
    /// chosen) is known to have no AI line: the AI cannot drive it.
    pub fn runs_without_ai_line(&self, layout: Option<&str>) -> bool {
        let runs = layout.or_else(|| self.layouts.first().map(String::as_str));
        self.without_ai_line
            .iter()
            .any(|l| l.as_deref().map(str::to_lowercase) == runs.map(str::to_lowercase))
    }
}

/// What the library holds of a car.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CarInfo {
    pub skins: Vec<String>,
    /// Kept as a skeleton (ESPACE§): listed, but not playable.
    pub showcase: bool,
}

/// The library as validation sees it. The application implements it over its
/// base; a generator over whatever it knows.
pub trait Library {
    fn track(&self, id: &str) -> Option<TrackInfo>;
    fn car(&self, id: &str) -> Option<CarInfo>;
}

/// Every issue of the season but the weather's (CHAMP§13).
pub fn validate(
    champ: &Championship,
    library: &dyn Library,
    ruleset: &Ruleset,
    results: &[ResultLine],
) -> Vec<ChampionshipIssue> {
    let mut out = Vec::new();
    if champ.rounds.is_empty() {
        out.push(ChampionshipIssue::new(IssueCode::NoRounds, Severity::Blocking));
    }
    entry_issues(champ, library, ruleset, &mut out);
    for (ri, round) in champ.rounds.iter().enumerate() {
        track_issues(champ, round, library, ruleset.season, &mut out);
        launch_issues(champ, ri, results, &mut out);
    }
    for s in crate::recommended::drift(&champ.settings, ruleset) {
        out.push(ChampionshipIssue::new(IssueCode::SettingAwayFromRuleset, Severity::Info).subject(s.as_str()));
    }
    out
}

/// The entry list: a player, the cars and liveries, the scale, the teams.
fn entry_issues(champ: &Championship, library: &dyn Library, ruleset: &Ruleset, out: &mut Vec<ChampionshipIssue>) {
    use IssueCode::*;
    use Severity::*;
    if champ.entries.is_empty() {
        out.push(ChampionshipIssue::new(NoEntries, Blocking));
    } else if champ.player().is_none() {
        out.push(ChampionshipIssue::new(PlayerNotEntered, Blocking));
    }
    for e in &champ.entries {
        let Some(car) = library.car(&e.car_id) else {
            out.push(
                ChampionshipIssue::new(CarMissing, Blocking)
                    .entry(&e.id)
                    .subject(&e.car_id),
            );
            continue;
        };
        if car.showcase {
            out.push(
                ChampionshipIssue::new(CarInShowcase, Blocking)
                    .entry(&e.id)
                    .subject(&e.car_id),
            );
        }
        if let Some(skin) = e.skin.as_deref().filter(|s| !s.is_empty()) {
            if !car.skins.iter().any(|k| k.eq_ignore_ascii_case(skin)) {
                out.push(ChampionshipIssue::new(SkinMissing, Warning).entry(&e.id).subject(skin));
            }
        }
        class_issues(e, ruleset, champ.settings.ai_level, out);
    }
    if let Some(p) = &ruleset.playoffs {
        playoffs_issues(p, champ.rounds.len(), out);
    }
    let uses_points = !ruleset.points.is_empty() && ruleset.participation_points == 0;
    if uses_points && ruleset.scoring_positions() < champ.entries.len() {
        out.push(ChampionshipIssue::new(PointsShorterThanGrid, Info));
    }
    for t in &champ.team_ids {
        if !champ.entries.iter().any(|e| e.team_id.as_ref() == Some(t)) {
            out.push(ChampionshipIssue::new(TeamWithoutEntries, Info).subject(t));
        }
    }
}

/// An entry's classes against those its ruleset declares (CHAMP§7.3).
fn class_issues(e: &Entry, ruleset: &Ruleset, season: u32, out: &mut Vec<ChampionshipIssue>) {
    let unknown_class = e
        .car_class
        .as_ref()
        .filter(|c| !ruleset.car_classes.iter().any(|k| &k.id == *c));
    let unknown_category = e
        .category
        .as_ref()
        .filter(|c| !ruleset.categories.iter().any(|k| &k.id == *c));
    for id in unknown_class.into_iter().chain(unknown_category) {
        out.push(
            ChampionshipIssue::new(IssueCode::ClassUnknown, Severity::Warning)
                .entry(&e.id)
                .subject(id),
        );
    }
    if !ruleset.categories.is_empty() && e.category.is_none() {
        out.push(ChampionshipIssue::new(IssueCode::CategoryMissing, Severity::Warning).entry(&e.id));
    }
    let drivers = 1 + e.crew.len() as u32;
    if let Some(size) = ruleset.crew.filter(|s| !(s.min..=s.max).contains(&drivers)) {
        let bounds = if size.min == size.max {
            size.min.to_string()
        } else {
            format!("{}–{}", size.min, size.max)
        };
        out.push(
            ChampionshipIssue::new(IssueCode::CrewSize, Severity::Warning)
                .entry(&e.id)
                .subject(&bounds),
        );
    }
    let required = ruleset
        .car_classes
        .iter()
        .find(|c| e.car_class.as_ref() == Some(&c.id))
        .and_then(|c| c.crew_requires.as_deref());
    if let Some(wanted) = required
        .filter(|w| !(0..=e.crew.len()).any(|d| crate::crew::driver_category(ruleset, e, d, season) == Some(*w)))
    {
        out.push(
            ChampionshipIssue::new(IssueCode::CrewCategoryMissing, Severity::Warning)
                .entry(&e.id)
                .subject(wanted),
        );
    }
}

/// A round's track: installed, with its layout, with room for every car.
fn track_issues(
    champ: &Championship,
    round: &Round,
    library: &dyn Library,
    season: Option<u16>,
    out: &mut Vec<ChampionshipIssue>,
) {
    use IssueCode::*;
    use Severity::*;
    let Some(track) = library.track(&round.track_id) else {
        out.push(
            ChampionshipIssue::new(TrackMissing, Blocking)
                .round(&round.id)
                .subject(&round.track_id),
        );
        return;
    };
    if track.showcase {
        out.push(
            ChampionshipIssue::new(TrackInShowcase, Blocking)
                .round(&round.id)
                .subject(&round.track_id),
        );
    }
    let layout = round.track_layout.as_deref().filter(|l| !l.is_empty());
    // A track with layouts and none chosen runs its first.
    let layout_ok = layout.is_none_or(|l| track.layouts.iter().any(|x| x.eq_ignore_ascii_case(l)));
    if !layout_ok {
        out.push(
            ChampionshipIssue::new(LayoutMissing, Blocking)
                .round(&round.id)
                .subject(layout.unwrap_or_default()),
        );
    }
    let boxes = track
        .pit_boxes
        .iter()
        .find(|(l, _)| l.as_deref().map(str::to_lowercase) == layout.map(str::to_lowercase))
        .or_else(|| track.pit_boxes.first())
        .map(|(_, n)| *n);
    if boxes.is_some_and(|n| (n as usize) < champ.entries.len()) {
        out.push(ChampionshipIssue::new(GridExceedsTrack, Blocking).round(&round.id));
    }
    if track.runs_without_ai_line(layout) && champ.entries.iter().any(|e| !e.is_player) {
        out.push(
            ChampionshipIssue::new(NoAiLine, Warning)
                .round(&round.id)
                .subject(&round.track_id),
        );
    }
    if let (Some(year), Some(season)) = (track.year, season) {
        if (year - i64::from(season)).abs() > ERA_YEARS {
            out.push(
                ChampionshipIssue::new(TrackOutOfEra, Warning)
                    .round(&round.id)
                    .subject(&year.to_string()),
            );
        }
    }
}

/// A round's launches (CHAMP§6): each runs its day's weather, and each race's
/// grid rule is one that can be honoured. Every launch Quick Drive can start:
/// the sessions are cut where the game cannot chain them.
fn launch_issues(champ: &Championship, ri: usize, results: &[ResultLine], out: &mut Vec<ChampionshipIssue>) {
    use IssueCode::*;
    use Severity::*;
    let round = &champ.rounds[ri];
    let launches = round.launches(&champ.settings);
    // The reading is the round's, not a launch's: said once.
    let unread = launches.iter().any(|l| {
        round.conditions_of(&champ.settings, l).weather.value == WeatherChoice::Real
            && round.day_real_weather(&champ.settings, l.day).is_none()
    });
    if unread {
        out.push(ChampionshipIssue::new(RealWeatherMissing, Blocking).round(&round.id));
    }
    for launch in launches {
        let at = |code, severity| {
            ChampionshipIssue::new(code, severity)
                .round(&round.id)
                .at_session(launch.first())
        };
        let kinds = launch.sessions.iter().map(|r| round.sessions[*r].kind);
        if kinds.clone().any(|k| k == SessionKind::QualifyingByExit) {
            out.push(at(QualifyingByExitAsQualifying, Info));
        }
        for rank in launch
            .sessions
            .iter()
            .copied()
            .filter(|r| round.sessions[*r].kind.is_race())
        {
            let rule = stated_rule(&champ.settings, round, rank);
            if let GridRule::QualifyingAfterTop { top } = rule {
                if champ.entries.iter().filter(|e| !e.is_player).count() <= top as usize {
                    out.push(at(QualifyingRaceWithoutField, Warning));
                }
            }
            let own_quali = qualifies_in_launch(champ, ri, rank);
            if needs_earlier_result(&rule, own_quali) && !earlier_result_exists(champ, results, &rule, (ri, rank)) {
                out.push(at(RoundOrderUndetermined, Warning));
            }
        }
    }
    let astray = results
        .iter()
        .filter(|l| l.round_id == round.id)
        .find(|l| round.sessions.get(l.session).is_none_or(|s| s.kind != l.kind));
    if let Some(l) = astray {
        out.push(
            ChampionshipIssue::new(ResultWithoutSession, Warning)
                .round(&round.id)
                .at_session(l.session),
        );
    }
}

fn needs_earlier_result(rule: &GridRule, own_quali: bool) -> bool {
    match rule {
        GridRule::Qualifying | GridRule::BestOfQualifying | GridRule::SecondBestQualifyingLap => !own_quali,
        GridRule::PreviousRaceOrder
        | GridRule::ReverseTopOfPreviousRace { .. }
        | GridRule::ReverseDrawnTopOfPreviousRace { .. }
        | GridRule::SessionResult { .. }
        | GridRule::ReverseTopOfSession { .. }
        | GridRule::ReverseGridOf { .. }
        | GridRule::ReverseRoundPoints
        | GridRule::QualifyingAfterTop { .. } => true,
        _ => false,
    }
}

/// Whether the result a rule reads can exist when the race comes: run already,
/// or scheduled earlier in the season.
fn earlier_result_exists(champ: &Championship, results: &[ResultLine], rule: &GridRule, at: (usize, usize)) -> bool {
    if let GridRule::SessionResult { session } | GridRule::ReverseTopOfSession { session, .. } = rule {
        return *session < at.1;
    }
    // DISC§16.1: an earlier race of the same round, the grid of one or the
    // points of all.
    let earlier_race = |s: usize| s < at.1 && champ.rounds[at.0].sessions.get(s).is_some_and(|x| x.kind.is_race());
    match rule {
        GridRule::ReverseGridOf { session } => return earlier_race(*session),
        GridRule::ReverseRoundPoints => return (0..at.1).any(earlier_race),
        _ => {}
    }
    let want_race = !rule.reads_qualifying() && !matches!(rule, GridRule::QualifyingAfterTop { .. });
    let round = at.0;
    let scheduled = champ.rounds.iter().enumerate().any(|(ri, r)| {
        r.sessions.iter().enumerate().any(|(si, s)| {
            (ri, si) < at
                && if want_race {
                    s.kind.is_race()
                } else {
                    s.kind.is_qualifying() && ri == round
                }
        })
    });
    scheduled
        || results.iter().any(|l| {
            if want_race {
                l.kind.is_race()
            } else {
                l.kind.is_qualifying()
            }
        })
}

/// Blocking issues of one round: what keeps it from being launched.
pub fn blocks_round(issues: &[ChampionshipIssue], round_id: &str) -> bool {
    issues
        .iter()
        .any(|i| i.severity == Severity::Blocking && (i.round_id.is_none() || i.round_id.as_deref() == Some(round_id)))
}

/// Whether something that is no round's own — its entries: none, no player, a
/// car missing — keeps the whole season from running.
pub fn season_blocked(issues: &[ChampionshipIssue]) -> bool {
    issues
        .iter()
        .any(|i| i.severity == Severity::Blocking && i.round_id.is_none())
}

/// A final phase that cannot work as written, or that this calendar of
/// `rounds` rounds is too short to hold (DISC§4.9). With drivers let in
/// within points of the leader, the field of the first part is unknown.
fn playoffs_issues(p: &Playoffs, rounds: usize, out: &mut Vec<ChampionshipIssue>) {
    let phase = p.rounds.saturating_sub(p.regular_rounds);
    let mut field = match p.within_points {
        Some(_) => u32::MAX,
        None => p.qualified + p.wildcards.map_or(0, |w| w.count),
    };
    let narrows = p.cuts.iter().all(|c| {
        let ok = c.keep > 0 && c.keep < field;
        field = c.keep;
        ok
    });
    let races = p.cuts.iter().map(|c| c.races).sum::<u32>() + u32::from(p.final_race);
    if p.regular_rounds == 0 || phase == 0 || p.qualified == 0 || !narrows || races > phase {
        out.push(ChampionshipIssue::new(
            IssueCode::PlayoffsInconsistent,
            Severity::Warning,
        ));
    } else if rounds > 0 && crate::playoffs::parts(p, rounds).is_none() {
        out.push(ChampionshipIssue::new(
            IssueCode::PlayoffsCalendarTooShort,
            Severity::Info,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Session;
    use crate::ruleset::builtin_by_id;
    use crate::standings::tests::{champ, entry, round};

    struct Lib;
    impl Library for Lib {
        fn track(&self, id: &str) -> Option<TrackInfo> {
            (id == "spa" || id == "kept" || id == "dirt").then(|| TrackInfo {
                layouts: vec![],
                pit_boxes: vec![(None, 3)],
                without_ai_line: if id == "dirt" { vec![None] } else { vec![] },
                showcase: id == "kept",
                year: (id == "dirt").then_some(1980),
            })
        }
        fn car(&self, id: &str) -> Option<CarInfo> {
            (id == "car" || id == "kept_car").then(|| CarInfo {
                skins: vec!["red".into()],
                showcase: id == "kept_car",
            })
        }
    }

    fn codes(issues: &[ChampionshipIssue]) -> Vec<IssueCode> {
        issues.iter().map(|i| i.code).collect()
    }

    fn f1() -> Ruleset {
        builtin_by_id("builtin-gp-2025").unwrap()
    }

    /// The season with its ruleset's advice, its rounds on the advised weekend.
    fn advised(mut c: Championship) -> Championship {
        crate::recommended::apply(&mut c.settings, &f1());
        for r in &mut c.rounds {
            r.sessions = c.settings.format.clone();
        }
        c
    }

    /// A clean season, which follows its ruleset's advice, has nothing to say.
    #[test]
    fn a_runnable_season_is_clean() {
        let c = advised(champ(vec![entry("me", None), entry("b", None)], vec![round("r1")]));
        assert_eq!(codes(&validate(&c, &Lib, &f1(), &[])), Vec::<IssueCode>::new());
    }

    /// DISC§13.3: a qualifying race the whole grid sits out is said before
    /// the player runs it alone.
    #[test]
    fn a_qualifying_race_without_a_field_is_said() {
        let mut c = champ(vec![entry("me", None), entry("b", None)], vec![round("r1")]);
        c.rounds[0].sessions = crate::format::Template::TouringTwoStage.sessions();
        let said = |c: &Championship| {
            validate(c, &Lib, &f1(), &[])
                .into_iter()
                .filter(|i| i.code == IssueCode::QualifyingRaceWithoutField)
                .map(|i| i.severity)
                .collect::<Vec<_>>()
        };
        assert_eq!(said(&c), [Severity::Warning], "one AI, sixteen places: nobody to race");
        c.rounds[0].sessions[2].grid = Some(GridRule::QualifyingAfterTop { top: 0 });
        assert!(said(&c).is_empty(), "everyone runs it");
    }

    /// DISC§3: a setting away from the advice is said, as information, with
    /// the setting it is about.
    #[test]
    fn a_setting_away_from_the_ruleset_is_information() {
        let mut c = advised(champ(vec![entry("me", None), entry("b", None)], vec![round("r1")]));
        c.settings.conditions.tyre_blankets = Some(false);
        let issues = validate(&c, &Lib, &f1(), &[]);
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert_eq!(issues[0].code, IssueCode::SettingAwayFromRuleset);
        assert_eq!(issues[0].severity, Severity::Info, "never blocks");
        assert_eq!(issues[0].subject.as_deref(), Some("tyre_blankets"));
    }

    /// CHAMP§13: a car or a track kept in showcase (ESPACE§) is in the library
    /// but cannot run — blocking, on its entry or its round, like a missing one.
    #[test]
    fn content_in_showcase_blocks() {
        let mut c = champ(
            vec![entry("me", None), entry("b", None)],
            vec![round("r1"), round("r2")],
        );
        c.rounds[1].track_id = "kept".into();
        c.entries[1].car_id = "kept_car".into();
        let issues = validate(&c, &Lib, &f1(), &[]);
        let car = issues
            .iter()
            .find(|i| i.code == IssueCode::CarInShowcase)
            .expect("the car");
        assert_eq!(
            (car.entry_id.as_deref(), car.severity),
            (Some("b"), Severity::Blocking),
            "on its entry, blocking"
        );
        let track = issues
            .iter()
            .find(|i| i.code == IssueCode::TrackInShowcase)
            .expect("the track");
        assert_eq!(track.round_id.as_deref(), Some("r2"), "on its round");
        assert!(
            !codes(&issues).contains(&IssueCode::CarMissing),
            "not reported as missing"
        );
    }

    /// CHAMP§7.3: a class or category the ruleset does not declare, or no
    /// category where it declares some, leaves the driver out of a table.
    #[test]
    fn an_entry_outside_the_rulesets_classes_is_warned() {
        let mut c = champ(vec![entry("me", None), entry("b", None)], vec![round("r1")]);
        c.entries[0].category = Some("pro".into());
        c.entries[1].car_class = Some("gt4".into());
        let mut r = f1();
        r.categories = vec![crate::classes::DriverCategory {
            id: "pro".into(),
            name: None,
            ai_level: [95, 100],
        }];
        let issues = validate(&c, &Lib, &r, &[]);
        let about_b: Vec<_> = issues
            .iter()
            .filter(|i| i.entry_id.as_deref() == Some("b"))
            .map(|i| (i.code, i.subject.clone()))
            .collect();
        assert_eq!(
            about_b,
            [
                (IssueCode::ClassUnknown, Some("gt4".into())),
                (IssueCode::CategoryMissing, None)
            ],
            "an unknown car class, and no category"
        );
        assert!(
            !issues.iter().any(|i| i.entry_id.as_deref() == Some("me")),
            "a declared category is clean"
        );
    }

    /// DISC§12: a car whose crew has no driver in the category its class
    /// requires is warned of; a teammate counts by the band of its level.
    #[test]
    fn a_crew_without_its_required_category_is_warned() {
        let mut c = champ(vec![entry("me", None), entry("b", None)], vec![round("r1")]);
        let r = crate::ruleset::builtin_by_id("builtin-proto-european").unwrap();
        let am = r
            .car_classes
            .iter()
            .find(|k| k.crew_requires.is_some())
            .expect("a class needs a Bronze");
        for e in &mut c.entries {
            e.car_class = Some(am.id.clone());
            e.ai_level = Some(97);
        }
        c.entries[1].crew = vec![crate::model::CrewMember {
            name: "A Teammate".into(),
            ai_level: Some(82),
            human: false,
        }];
        let missing: Vec<_> = validate(&c, &Lib, &r, &[])
            .into_iter()
            .filter(|i| i.code == IssueCode::CrewCategoryMissing)
            .map(|i| (i.entry_id, i.subject))
            .collect();
        assert_eq!(
            missing,
            [(Some("me".into()), am.crew_requires.clone())],
            "the crew with a teammate at 82 has its Bronze"
        );
    }

    /// CHAMP§7.4: a car whose crew is not the ruleset's size is warned of.
    #[test]
    fn a_crew_outside_the_rulesets_size_is_warned() {
        let mut c = champ(vec![entry("me", None), entry("b", None)], vec![round("r1")]);
        c.entries[0].crew = vec![crate::model::CrewMember {
            name: "A Teammate".into(),
            ai_level: None,
            human: false,
        }];
        let mut r = f1();
        r.crew = Some(crate::ruleset::CrewSize { min: 2, max: 2 });
        let crews: Vec<_> = validate(&c, &Lib, &r, &[])
            .into_iter()
            .filter(|i| i.code == IssueCode::CrewSize)
            .map(|i| (i.entry_id, i.subject))
            .collect();
        assert_eq!(
            crews,
            [(Some("b".into()), Some("2".into()))],
            "a driver alone, two wanted"
        );
    }

    /// CHAMP§13: the missing content is found before the launch, on its round
    /// or its entry.
    #[test]
    fn missing_content_is_reported_where_it_is() {
        let mut c = champ(
            vec![entry("me", None), entry("b", None)],
            vec![round("r1"), round("r2")],
        );
        c.rounds[1].track_id = "bugatti67".into();
        c.entries[1].car_id = "gone".into();
        c.entries[0].skin = Some("blue".into());
        let issues = validate(&c, &Lib, &f1(), &[]);
        let track = issues
            .iter()
            .find(|i| i.code == IssueCode::TrackMissing)
            .expect("track");
        assert_eq!(track.round_id.as_deref(), Some("r2"));
        assert_eq!(track.subject.as_deref(), Some("bugatti67"));
        assert!(issues
            .iter()
            .any(|i| i.code == IssueCode::CarMissing && i.entry_id.as_deref() == Some("b")));
        assert!(issues
            .iter()
            .any(|i| i.code == IssueCode::SkinMissing && i.severity == Severity::Warning));
        assert!(blocks_round(&issues, "r2"));
    }

    /// CHAMP§13: a track more than ten years from the season is a warning on
    /// its round, its year said; an undated track or a season of no year
    /// says nothing.
    #[test]
    fn a_track_out_of_the_seasons_era_is_warned() {
        let mut dirt = round("r2");
        dirt.track_id = "dirt".into(); // 1980
        let c = champ(vec![entry("me", None)], vec![round("r1"), dirt]);
        let issues = validate(&c, &Lib, &f1(), &[]);
        let warned: Vec<_> = issues.iter().filter(|i| i.code == IssueCode::TrackOutOfEra).collect();
        assert_eq!(warned.len(), 1, "only the dated track far from 2025: {issues:?}");
        assert_eq!(warned[0].round_id.as_deref(), Some("r2"));
        assert_eq!(warned[0].subject.as_deref(), Some("1980"));
        assert_eq!(warned[0].severity, Severity::Warning, "it still launches");

        let mut near = f1();
        near.season = Some(1990);
        assert!(
            !codes(&validate(&c, &Lib, &near, &[])).contains(&IssueCode::TrackOutOfEra),
            "ten years off is still the era"
        );
        near.season = None;
        assert!(
            !codes(&validate(&c, &Lib, &near, &[])).contains(&IssueCode::TrackOutOfEra),
            "a season of no year"
        );
    }

    /// CHAMP§13: AI opponents on a track without an AI line are a warning on
    /// that round; the player alone there, or a track that has one, is not.
    #[test]
    fn opponents_on_a_track_without_ai_line_are_warned() {
        let mut dirt = round("r2");
        dirt.track_id = "dirt".into();
        let c = champ(
            vec![entry("me", None), entry("a", None)],
            vec![round("r1"), dirt.clone()],
        );
        let issues = validate(&c, &Lib, &f1(), &[]);
        let warned: Vec<_> = issues.iter().filter(|i| i.code == IssueCode::NoAiLine).collect();
        assert_eq!(warned.len(), 1, "only the round without a line: {issues:?}");
        assert_eq!(warned[0].round_id.as_deref(), Some("r2"));
        assert_eq!(warned[0].severity, Severity::Warning, "it still launches");

        let alone = champ(vec![entry("me", None)], vec![dirt]);
        assert!(
            !codes(&validate(&alone, &Lib, &f1(), &[])).contains(&IssueCode::NoAiLine),
            "no AI to drive"
        );
    }

    /// No player, too many cars for the pits, a short scale, an empty team.
    #[test]
    fn the_entry_list_is_checked() {
        let mut c = champ(
            vec![entry("a", None), entry("b", None), entry("c", None), entry("d", None)],
            vec![round("r1")],
        );
        c.team_ids = vec!["t1".into()];
        let r = crate::ruleset::Ruleset {
            points: vec![3.0, 2.0, 1.0],
            ..f1()
        };
        let got = codes(&validate(&c, &Lib, &r, &[]));
        for code in [
            IssueCode::PlayerNotEntered,
            IssueCode::GridExceedsTrack,
            IssueCode::PointsShorterThanGrid,
            IssueCode::TeamWithoutEntries,
        ] {
            assert!(got.contains(&code), "{code:?} in {got:?}");
        }
    }

    /// CHAMP§8.2: a rule with nothing to read before it is said.
    #[test]
    fn a_grid_rule_with_nothing_to_read_is_said() {
        let mut c = champ(vec![entry("me", None)], vec![round("r1")]);
        c.rounds[0].sessions = vec![Session {
            grid: Some(GridRule::PreviousRaceOrder),
            ..Session::new(SessionKind::Race, None)
        }];
        assert!(codes(&validate(&c, &Lib, &f1(), &[])).contains(&IssueCode::RoundOrderUndetermined));
    }

    /// DISC§16.1: a heat's grid reversed reads an earlier race of the round,
    /// and the round's points need one: a practice gives neither.
    #[test]
    fn a_reversed_grid_or_the_round_points_need_an_earlier_race() {
        let mut c = champ(vec![entry("me", None)], vec![round("r1")]);
        let race = |grid| Session {
            grid: Some(grid),
            ..Session::new(SessionKind::SprintRace, None)
        };
        for grid in [GridRule::ReverseGridOf { session: 0 }, GridRule::ReverseRoundPoints] {
            c.rounds[0].sessions = vec![Session::new(SessionKind::Practice, None), race(grid.clone())];
            let got = codes(&validate(&c, &Lib, &f1(), &[]));
            assert!(
                got.contains(&IssueCode::RoundOrderUndetermined),
                "{grid:?} after a practice"
            );
            c.rounds[0].sessions = vec![race(GridRule::Random), race(grid.clone())];
            let got = codes(&validate(&c, &Lib, &f1(), &[]));
            assert!(
                !got.contains(&IssueCode::RoundOrderUndetermined),
                "{grid:?} after a heat"
            );
        }
    }

    /// CHAMP§6, CHAMP§8.3: a built grid after a qualifying, two races in a
    /// row — cut into launches the game can start, never refused.
    #[test]
    fn what_the_game_cannot_chain_is_cut_not_refused() {
        let mut c = champ(vec![entry("me", None)], vec![round("r1")]);
        c.rounds[0].sessions.push(Session::new(SessionKind::Race, None));
        c.rounds[0].sessions[2].grid = Some(GridRule::Standings);
        let ranks: Vec<Vec<usize>> = c.rounds[0]
            .launches(&c.settings)
            .into_iter()
            .map(|l| l.sessions)
            .collect();
        assert_eq!(ranks, vec![vec![0, 1], vec![2], vec![3]]);
        let issues = validate(&c, &Lib, &f1(), &[]);
        assert!(!blocks_round(&issues, "r1"), "{issues:?}");
    }

    /// CHAMP§3: results that no session of their kind stands at any more are
    /// said, and kept.
    #[test]
    fn results_left_without_their_session_are_said() {
        let mut c = champ(vec![entry("me", None)], vec![round("r1")]);
        let results = crate::standings::tests::race("r1", &["me"]);
        assert!(!codes(&validate(&c, &Lib, &f1(), &results)).contains(&IssueCode::ResultWithoutSession));
        c.rounds[0].sessions.remove(0);
        assert!(
            codes(&validate(&c, &Lib, &f1(), &results)).contains(&IssueCode::ResultWithoutSession),
            "the race's results now stand on nothing"
        );
    }

    /// CHAMP§5.5: a round under real weather needs the reading of its own
    /// track and date — none, or one left from another date, blocks it.
    #[test]
    fn real_weather_needs_its_reading() {
        use pitbox_weather::archive::WeatherArchive;
        let mut c = champ(vec![entry("me", None), entry("b", None)], vec![round("r1")]);
        c.settings.conditions.weather = WeatherChoice::Real;
        c.rounds[0].date = Some("1998-08-30".into());
        let missing = |c: &Championship| codes(&validate(c, &Lib, &f1(), &[])).contains(&IssueCode::RealWeatherMissing);
        assert!(missing(&c), "never read");
        c.rounds[0].real_weather = Some(WeatherArchive {
            track_id: "spa".into(),
            track_layout: None,
            date: "1998-08-29".into(),
            days_before: 0,
            hours: vec![
                pitbox_weather::archive::ArchiveHour {
                    code: Some(0),
                    temperature_c: 20.0,
                    wind_kmh: 5.0,
                    wind_direction_deg: 0.0,
                };
                24
            ],
        });
        assert!(missing(&c), "read for another day");
        c.rounds[0].date = Some("1998-08-29".into());
        assert!(!missing(&c), "the round's own reading");

        // A weekend over two days starts twice, and lacks one reading.
        c.rounds[0].sessions = crate::format::Template::GrandPrix.chained();
        c.rounds[0].sessions[0].day = Some(-1);
        let sunday = Session {
            day: Some(0),
            ..c.rounds[0].sessions[0].clone()
        };
        c.rounds[0].sessions.push(sunday);
        assert_eq!(c.rounds[0].launches(&c.settings).len(), 2, "two starts");
        let said = codes(&validate(&c, &Lib, &f1(), &[]));
        assert_eq!(
            said.iter().filter(|k| **k == IssueCode::RealWeatherMissing).count(),
            1,
            "said once for the round"
        );
    }

    /// DISC§4.9: every shipped final phase holds together; one whose cut keeps
    /// as many as it lets in is warned of, and a calendar too short for it
    /// says the season is scored without it.
    #[test]
    fn a_final_phase_that_cannot_work_is_warned_of() {
        let codes = |p: &Playoffs, rounds| {
            let mut out = Vec::new();
            playoffs_issues(p, rounds, &mut out);
            out.into_iter().map(|i| i.code).collect::<Vec<_>>()
        };
        for r in crate::discipline::rulesets() {
            if let Some(p) = &r.playoffs {
                assert_eq!(codes(p, 36), Vec::new(), "{} holds together", r.id);
            }
        }
        let shipped = crate::discipline::rulesets()
            .iter()
            .find_map(|r| r.playoffs.clone().filter(|p| !p.cuts.is_empty()))
            .expect("a shipped phase with cuts");
        let mut wide = shipped.clone();
        wide.cuts[0].keep = wide.qualified;
        assert_eq!(
            codes(&wide, 36),
            [IssueCode::PlayoffsInconsistent],
            "a cut that keeps everyone"
        );
        assert_eq!(
            codes(&shipped, 3),
            [IssueCode::PlayoffsCalendarTooShort],
            "three rounds hold no phase"
        );
    }
}
