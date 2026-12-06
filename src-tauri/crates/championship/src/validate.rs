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

use crate::conditions::{resolve, WeatherChoice};
use crate::format::{quick_drive_shape, SessionKind};
use crate::grid::{effective_rule, qualifies_in_launch, GridRule};
use crate::model::{Championship, ResultLine, Round};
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
    RoundOrderUndetermined,
    /// A launch Quick Drive cannot start: two races, or sessions out of order.
    LaunchShapeUnsupported,
    /// A grid Pit Box builds, after a qualifying of the same launch: the game
    /// would start the race from that qualifying instead.
    GridAfterQualifying,
    /// Quick Drive has no one-car-at-a-time qualifying: a normal one runs.
    QualifyingByExitAsQualifying,
    /// The launch runs the real weather of its round (CHAMP§5.5), and the round
    /// has no reading of it for its track and date: nothing is invented.
    RealWeatherMissing,
    /// AI opponents on a layout that has no AI line (`ai/fast_lane.ai`): the
    /// game cannot drive them round it.
    NoAiLine,
    /// A season setting away from what its ruleset recommends (DISC§3); the
    /// setting in `subject`. Information only: the season stays the player's.
    SettingAwayFromRuleset,
    /// The 107 % rule on a race whose grid the game builds from the
    /// qualifying of its own launch (DISC§9.3): Pit Box cannot apply it there.
    Rule107OnGameGrid,
    /// The connector only (MCP§9): a ruleset made by hand where a built-in
    /// season matches the discipline and the year; that one in `subject`.
    HandmadeRulesetForPeriod,
    /// The ruleset judges something in the race (DISC§6) and the game has no
    /// Custom Shaders Patch: the race runs, unwatched.
    RefereeWithoutCsp,
    /// From `validate_weather_plan`, carried in `weather`.
    Weather,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChampionshipIssue {
    pub code: IssueCode,
    pub severity: Severity,
    #[serde(default)]
    pub round_id: Option<String>,
    #[serde(default)]
    pub launch: Option<usize>,
    #[serde(default)]
    pub entry_id: Option<String>,
    /// The id the issue is about: the missing track, car or skin.
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub weather: Option<WeatherPlanIssue>,
}

impl ChampionshipIssue {
    pub fn new(code: IssueCode, severity: Severity) -> Self {
        Self {
            code,
            severity,
            round_id: None,
            launch: None,
            entry_id: None,
            subject: None,
            weather: None,
        }
    }

    pub fn weather(round_id: &str, launch: usize, issue: WeatherPlanIssue) -> Self {
        Self {
            round_id: Some(round_id.into()),
            launch: Some(launch),
            severity: issue.severity,
            weather: Some(issue),
            ..Self::new(IssueCode::Weather, Severity::Info)
        }
    }

    fn round(mut self, id: &str) -> Self {
        self.round_id = Some(id.into());
        self
    }

    fn launch(mut self, i: usize) -> Self {
        self.launch = Some(i);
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
        track_issues(champ, round, library, &mut out);
        launch_issues(champ, ri, results, &mut out);
    }
    if let Some(advice) = &ruleset.recommended {
        for s in crate::recommended::drift(&champ.settings, advice) {
            out.push(ChampionshipIssue::new(IssueCode::SettingAwayFromRuleset, Severity::Info).subject(s.as_str()));
        }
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

/// A round's track: installed, with its layout, with room for every car.
fn track_issues(champ: &Championship, round: &Round, library: &dyn Library, out: &mut Vec<ChampionshipIssue>) {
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
}

/// A round's launches: each one Quick Drive can start, each race's grid rule
/// one that can be honoured.
fn launch_issues(champ: &Championship, ri: usize, results: &[ResultLine], out: &mut Vec<ChampionshipIssue>) {
    use IssueCode::*;
    use Severity::*;
    let round = &champ.rounds[ri];
    for (li, launch) in round.launches.iter().enumerate() {
        let at = |code, severity| ChampionshipIssue::new(code, severity).round(&round.id).launch(li);
        if quick_drive_shape(launch).is_none() {
            out.push(at(LaunchShapeUnsupported, Blocking));
            continue;
        }
        let weather = resolve(&champ.settings.conditions, &round.overrides, &launch.overrides).weather;
        if weather.value == WeatherChoice::Real && round.current_real_weather().is_none() {
            out.push(at(RealWeatherMissing, Blocking));
        }
        if launch.sessions.iter().any(|s| s.kind == SessionKind::QualifyingByExit) {
            out.push(at(QualifyingByExitAsQualifying, Info));
        }
        for (si, _) in launch.sessions.iter().enumerate().filter(|(_, s)| s.kind.is_race()) {
            let rule = effective_rule(champ, ri, li, si);
            let own_quali = qualifies_in_launch(champ, ri, li, si);
            if !rule.reads_qualifying() && own_quali {
                out.push(at(GridAfterQualifying, Blocking));
            }
            if rule.reads_qualifying() && own_quali && champ.settings.rule_107 {
                out.push(at(Rule107OnGameGrid, Info));
            }
            if needs_earlier_result(&rule, own_quali) && !earlier_result_exists(champ, results, &rule, (ri, li, si)) {
                out.push(at(RoundOrderUndetermined, Warning));
            }
        }
    }
}
fn needs_earlier_result(rule: &GridRule, own_quali: bool) -> bool {
    match rule {
        GridRule::Qualifying | GridRule::BestOfQualifying => !own_quali,
        GridRule::PreviousRaceOrder | GridRule::ReverseTopOfPreviousRace { .. } => true,
        _ => false,
    }
}

/// Whether the result a rule reads can exist when the race comes: run already,
/// or scheduled earlier in the season.
fn earlier_result_exists(
    champ: &Championship,
    results: &[ResultLine],
    rule: &GridRule,
    at: (usize, usize, usize),
) -> bool {
    let want_race = !rule.reads_qualifying();
    let round = at.0;
    let scheduled = champ.rounds.iter().enumerate().any(|(ri, r)| {
        r.launches.iter().enumerate().any(|(li, l)| {
            l.sessions.iter().enumerate().any(|(si, s)| {
                (ri, li, si) < at
                    && if want_race {
                        s.kind.is_race()
                    } else {
                        s.kind.is_qualifying() && ri == round
                    }
            })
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Launch, Session};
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
        crate::recommended::apply(&mut c.settings, f1().recommended.as_ref().unwrap());
        for r in &mut c.rounds {
            r.launches = c.settings.format.iter().map(|l| l.to_launch()).collect();
        }
        c
    }

    /// A clean season, which follows its ruleset's advice, has nothing to say.
    #[test]
    fn a_runnable_season_is_clean() {
        let c = advised(champ(vec![entry("me", None), entry("b", None)], vec![round("r1")]));
        assert_eq!(codes(&validate(&c, &Lib, &f1(), &[])), Vec::<IssueCode>::new());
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
            points: vec![3, 2, 1],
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

    /// CHAMP§6.2, CHAMP§8.3: a launch Quick Drive cannot start, a built grid after a
    /// qualifying, a rule with nothing to read.
    #[test]
    fn launches_and_grid_rules_are_checked() {
        let mut c = champ(vec![entry("me", None)], vec![round("r1")]);
        c.rounds[0].launches.push(Launch {
            overrides: Default::default(),
            sessions: vec![
                Session {
                    kind: SessionKind::Race,
                    duration: None,
                    grid: None,
                },
                Session {
                    kind: SessionKind::Race,
                    duration: None,
                    grid: None,
                },
            ],
        });
        c.rounds[0].launches[0].sessions[2].grid = Some(GridRule::Standings);
        let got = codes(&validate(&c, &Lib, &f1(), &[]));
        assert!(got.contains(&IssueCode::LaunchShapeUnsupported), "{got:?}");
        assert!(got.contains(&IssueCode::GridAfterQualifying), "{got:?}");

        let mut c = champ(vec![entry("me", None)], vec![round("r1")]);
        c.rounds[0].launches[0].sessions = vec![Session {
            kind: SessionKind::Race,
            duration: None,
            grid: Some(GridRule::PreviousRaceOrder),
        }];
        assert!(codes(&validate(&c, &Lib, &f1(), &[])).contains(&IssueCode::RoundOrderUndetermined));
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
            hours: Vec::new(),
        });
        assert!(missing(&c), "read for another day");
        c.rounds[0].date = Some("1998-08-29".into());
        assert!(!missing(&c), "the round's own reading");
    }
}
