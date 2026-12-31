//! A ruleset's recommended settings (DISC§3): copied into the season when the
//! player accepts, never linked, and the season's drift from them measured
//! setting by setting so the screen can say it under each field.

use serde::{Deserialize, Serialize};

use crate::format::{SessionKind, Template};
use crate::grid::GridRule;
use crate::model::{SeasonSettings, Session};
use crate::real_weekend::{advised_format, renumber};
use crate::ruleset::{Recommended, Ruleset};

/// The weekends a ruleset may advise (`Recommended::format`).
pub const ADVISED_FORMATS: [&str; 29] = [
    "grand_prix",
    "grand_prix_two_qualifying",
    "grand_prix_or_sprint",
    "grand_prix_knockout",
    "grand_prix_knockout_or_sprint",
    "grand_prix_one_lap",
    "grand_prix_one_lap_single",
    "one_make_single",
    "one_make_double",
    "one_make_double_two_practices",
    "one_make_reverse_grid",
    "endurance_by_driver",
    "endurance",
    "touring_two_races",
    "touring_sprint_feature",
    "sprint_feature_top10",
    "sprint_feature_top12",
    "feature_sprint_top8",
    "three_races_reversed",
    "regional_two_races",
    "regional_three_races",
    "formula_four_three_races",
    "heats_and_final",
    "touring_single",
    "touring_two_stage",
    "oval",
    "oval_heats_and_final",
    "karting_international",
    "karting_monotype",
];
/// The grids a ruleset may advise (`Recommended::grid`).
pub const ADVISED_GRIDS: [&str; 4] = ["qualifying", "best_of_two_qualifying", "average_qualifying", "by_class"];

/// A season setting a ruleset recommends a value for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Setting {
    Format,
    Grid,
    Rule107,
    TyreBlankets,
}

impl Setting {
    pub const ALL: [Setting; 4] = [Setting::Format, Setting::Grid, Setting::Rule107, Setting::TyreBlankets];

    pub fn as_str(self) -> &'static str {
        match self {
            Setting::Format => "format",
            Setting::Grid => "grid",
            Setting::Rule107 => "rule_107",
            Setting::TyreBlankets => "tyre_blankets",
        }
    }
}

impl Recommended {
    /// The weekend the ruleset advises. Under the 107 % rule the race runs in
    /// a launch of its own: only a grid Pit Box builds can apply it (DISC§9.3).
    pub fn template(&self) -> Template {
        match self.format.as_str() {
            "grand_prix_two_qualifying" => Template::GrandPrixTwoQualifying,
            "grand_prix_knockout" | "grand_prix_knockout_or_sprint" => Template::GrandPrixKnockout,
            "grand_prix_one_lap" => Template::GrandPrixOneLap,
            "grand_prix_one_lap_single" => Template::GrandPrixOneLapSingle,
            "one_make_double" => Template::OneMakeDouble,
            "one_make_double_two_practices" => Template::OneMakeDoubleTwoPractices,
            "one_make_reverse_grid" => Template::OneMakeReverseGrid,
            "endurance_by_driver" => Template::EnduranceByDriver,
            "endurance" => Template::Endurance,
            "touring_two_races" => Template::TouringTwoRaces,
            "touring_sprint_feature" => Template::TouringSprintFeature,
            "sprint_feature_top10" => Template::SprintFeatureTop10,
            "sprint_feature_top12" => Template::SprintFeatureTop12,
            "feature_sprint_top8" => Template::FeatureSprintTop8,
            "three_races_reversed" => Template::ThreeRacesReversed,
            "regional_two_races" => Template::RegionalTwoRaces,
            "regional_three_races" => Template::RegionalThreeRaces,
            "formula_four_three_races" => Template::FormulaFourThreeRaces,
            "heats_and_final" => Template::HeatsAndFinal,
            "touring_two_stage" => Template::TouringTwoStage,
            "oval" => Template::Oval,
            "oval_heats_and_final" => Template::OvalHeatsAndFinal,
            "karting_international" => Template::KartingInternational,
            "karting_monotype" => Template::KartingMonotype,
            _ if self.rule_107 => Template::GrandPrixRaceApart,
            _ => Template::GrandPrix,
        }
    }

    /// The weekends that count as following the advice: a season that may run
    /// sprints follows it with the Sprint weekend too.
    fn templates(&self) -> Vec<Template> {
        let mut out = vec![self.template()];
        if matches!(
            self.format.as_str(),
            "grand_prix_or_sprint" | "grand_prix_knockout_or_sprint"
        ) {
            out.push(Template::Sprint);
        }
        // A season made before the knockout or the one lap was run (DISC§9.4,
        // DISC§9.5) keeps its single qualifying without being told it drifts.
        if self.format.starts_with("grand_prix_knockout") || self.format.starts_with("grand_prix_one_lap") {
            out.extend([Template::GrandPrix, Template::GrandPrixRaceApart]);
        }
        out
    }

    /// The grid the ruleset advises.
    pub fn grid(&self) -> GridRule {
        match self.grid.as_str() {
            "best_of_two_qualifying" => GridRule::BestOfQualifying,
            "average_qualifying" => GridRule::AverageOfQualifying,
            "by_class" => GridRule::ByClass,
            _ => GridRule::Qualifying,
        }
    }
}

/// The settings a new season of this ruleset starts from: the defaults with
/// its advice copied in, as the creation wizard shows them (CHAMP§14.1bis).
pub fn advised(rules: &Ruleset) -> SeasonSettings {
    let mut settings = SeasonSettings::default();
    apply(&mut settings, rules);
    settings
}

/// Copies the recommended settings into the season (DISC§3); a ruleset that
/// advises nothing changes nothing.
pub fn apply(settings: &mut SeasonSettings, rules: &Ruleset) {
    for s in Setting::ALL {
        reset(settings, rules, s);
    }
}

/// Puts one setting back to what the ruleset recommends.
pub fn reset(settings: &mut SeasonSettings, rules: &Ruleset, setting: Setting) {
    let Some(r) = &rules.recommended else { return };
    match setting {
        // The real season's weekend over the template (CHAMP§6.3). The season
        // keeps its days and times whether it spreads
        // its weekend or not: its switch decides whether they apply (CHAMP§6.3).
        Setting::Format => settings.format = advised_format(rules),
        Setting::Grid => settings.grid = r.grid(),
        Setting::Rule107 => settings.rule_107 = r.rule_107,
        Setting::TyreBlankets => settings.conditions.tyre_blankets = Some(r.tyre_blankets),
    }
}

/// The settings of the season that differ from the recommended ones.
pub fn drift(settings: &SeasonSettings, rules: &Ruleset) -> Vec<Setting> {
    let Some(r) = &rules.recommended else { return Vec::new() };
    Setting::ALL
        .into_iter()
        .filter(|s| match s {
            Setting::Format => {
                let mine = shape(&settings.format);
                mine != shape(&advised_format(rules)) && !r.templates().iter().any(|t| mine == shape(&t.sessions()))
            }
            Setting::Grid => settings.grid != r.grid(),
            Setting::Rule107 => settings.rule_107 != r.rule_107,
            Setting::TyreBlankets => settings.conditions.tyre_blankets != Some(r.tyre_blankets),
        })
        .collect()
}

/// What a weekend is judged on against the advised one (DISC§3): its
/// qualifyings and races, their order and their grids. The practices and
/// every length are the player's to choose — « Short », the wizard's default,
/// is no drift.
fn shape(format: &[Session]) -> Vec<(SessionKind, Option<GridRule>)> {
    let kept: Vec<usize> = (0..format.len())
        .filter(|&i| format[i].kind != SessionKind::Practice)
        .collect();
    // A grid names a session by its rank: counted without the practices too.
    let moved = |rank: usize| kept.iter().position(|&k| k == rank);
    kept.iter()
        .map(|&i| {
            let grid = format[i].grid.clone();
            (format[i].kind, grid.and_then(|g| renumber(g, &moved)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ruleset::builtin_by_id;

    fn advice(year: u16) -> Ruleset {
        builtin_by_id(&format!("builtin-gp-{year}")).unwrap()
    }

    /// CHAMP§14.1bis: a new season starts on its advised weekend, the one an
    /// advice that names no template of its own included.
    #[test]
    fn a_new_season_starts_on_the_advised_weekend() {
        let rules = advice(2021);
        let gp = rules.recommended.clone().unwrap();
        assert_eq!(gp.format, "grand_prix_knockout_or_sprint", "a choice of two weekends");
        let own = Recommended {
            format: "grand_prix_or_sprint".into(),
            rule_107: false,
            ..gp.clone()
        };
        assert_eq!(
            own.template(),
            Template::GrandPrix,
            "the case the wizard missed: an advice that names no template of its own"
        );
        let s = advised(&rules);
        let kinds: Vec<_> = s.format.iter().map(|x| x.kind).collect();
        let expected: Vec<_> = gp.template().sessions().iter().map(|x| x.kind).collect();
        assert_eq!(kinds, expected, "the template the advice stands for");
        assert!(!s.format.is_empty(), "never an empty weekend");
        assert_eq!(
            advised(&Ruleset {
                recommended: None,
                ..rules
            })
            .format,
            SeasonSettings::default().format,
            "no advice: the defaults"
        );
    }

    /// DISC§3: applying copies the advice, after which nothing drifts; a change
    /// made afterwards drifts, and a reset brings it back.
    #[test]
    fn applied_settings_drift_only_when_changed() {
        let mut s = SeasonSettings {
            format: Template::Endurance.sessions(),
            ..SeasonSettings::default()
        };
        let r = advice(1988);
        assert!(
            drift(&s, &r).contains(&Setting::Format),
            "an endurance weekend is not 1988's"
        );
        apply(&mut s, &r);
        assert!(drift(&s, &r).is_empty(), "nothing drifts once applied");
        s.conditions.tyre_blankets = Some(false);
        assert_eq!(drift(&s, &r), [Setting::TyreBlankets], "blankets from 1985");
        reset(&mut s, &r, Setting::TyreBlankets);
        assert!(drift(&s, &r).is_empty());
    }

    /// DISC§3: a length is no drift, nor is the player's choice of practices:
    /// « Short », the wizard's default, is not announced as a change. A
    /// qualifying dropped, or another grid, is.
    #[test]
    fn the_real_weekend_of_the_season_is_no_drift() {
        let rules = advice(2026);
        let mut s = advised(&rules);
        assert!(drift(&s, &rules).is_empty(), "as advised");
        let real = &rules.real.as_ref().unwrap().weekend;
        for (x, r) in s.format.iter_mut().zip(real) {
            x.duration = r.minutes.or(Some(58));
        }
        assert!(
            drift(&s, &rules).is_empty(),
            "at the source's lengths, its race in laps"
        );
        for x in &mut s.format {
            x.duration = Some(9);
        }
        s.format.remove(0);
        s.format.remove(0);
        assert!(drift(&s, &rules).is_empty(), "« Short »: one practice, short sessions");
        s.format.remove(0);
        assert!(drift(&s, &rules).is_empty(), "« None »: no practice");
        let mut other = s.clone();
        other.format.last_mut().unwrap().grid = Some(GridRule::Random);
        assert_eq!(drift(&other, &rules), [Setting::Format], "another grid");
        s.format.remove(1);
        assert_eq!(drift(&s, &rules), [Setting::Format], "Q2 dropped");
    }

    /// DISC§3: dropping the practices moves every rank after them; a grid that
    /// names a session still reads the same one.
    #[test]
    fn dropping_the_practices_keeps_a_grid_that_names_a_session() {
        let named = |rank| Session {
            grid: Some(GridRule::SessionResult { session: rank }),
            ..Session::new(SessionKind::Race, None)
        };
        let s = |kind| Session::new(kind, None);
        let whole = [s(SessionKind::Practice), s(SessionKind::Qualifying), named(1)];
        assert_eq!(shape(&whole), shape(&[s(SessionKind::Qualifying), named(0)]));
    }

    /// A season that may run sprints follows the advice with either weekend;
    /// one that may not, only with the Grand Prix.
    #[test]
    fn a_sprint_weekend_follows_only_the_sprint_era() {
        let mut s = SeasonSettings::default();
        apply(&mut s, &advice(2022));
        s.format = Template::Sprint.sessions();
        assert!(drift(&s, &advice(2022)).is_empty(), "sprints from 2021");
        assert!(drift(&s, &advice(2019)).contains(&Setting::Format), "no sprint in 2019");
    }

    /// CHAMP§6.3: the advice gives the season its template with its days and
    /// times, and leaves the season's switch alone — a chained season stays
    /// chained, and spreading it later finds the days there.
    #[test]
    fn the_advice_keeps_the_days_and_leaves_the_spread_alone() {
        let mut s = SeasonSettings::default();
        apply(&mut s, &advice(2022));
        assert!(
            !s.spread,
            "a new season is not spread, and the advice does not spread it"
        );
        assert!(s.format.iter().any(|x| x.day.is_some()), "the template keeps its days");
    }
}
