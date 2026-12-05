//! A ruleset's recommended settings (DISC§3): copied into the season when the
//! player accepts, never linked, and the season's drift from them measured
//! setting by setting so the screen can say it under each field.

use serde::{Deserialize, Serialize};

use crate::format::Template;
use crate::grid::GridRule;
use crate::model::SeasonSettings;
use crate::ruleset::Recommended;

/// A season setting a ruleset recommends a value for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Setting {
    Format,
    Grid,
    TyreBlankets,
}

impl Setting {
    pub const ALL: [Setting; 3] = [Setting::Format, Setting::Grid, Setting::TyreBlankets];

    pub fn as_str(self) -> &'static str {
        match self {
            Setting::Format => "format",
            Setting::Grid => "grid",
            Setting::TyreBlankets => "tyre_blankets",
        }
    }
}

impl Recommended {
    /// The weekend the ruleset advises. The two-qualifying weekend of the
    /// early seasons is not built yet (DISC§9.2): one qualifying stands in.
    pub fn template(&self) -> Template {
        Template::GrandPrix
    }

    /// The weekends that count as following the advice: a season that may run
    /// sprints follows it with the Sprint weekend too.
    fn templates(&self) -> &'static [Template] {
        if self.format == "grand_prix_or_sprint" {
            &[Template::GrandPrix, Template::Sprint]
        } else {
            &[Template::GrandPrix]
        }
    }

    /// The grid the ruleset advises; the best of two qualifying sessions waits
    /// for its weekend (DISC§9.2), the qualifying stands in.
    pub fn grid(&self) -> GridRule {
        GridRule::Qualifying
    }
}

/// Copies the recommended settings into the season (DISC§3).
pub fn apply(settings: &mut SeasonSettings, r: &Recommended) {
    for s in Setting::ALL {
        reset(settings, r, s);
    }
}

/// Puts one setting back to what the ruleset recommends.
pub fn reset(settings: &mut SeasonSettings, r: &Recommended, setting: Setting) {
    match setting {
        Setting::Format => settings.format = r.template().launches(),
        Setting::Grid => settings.grid = r.grid(),
        Setting::TyreBlankets => settings.conditions.tyre_blankets = Some(r.tyre_blankets),
    }
}

/// The settings of the season that differ from the recommended ones.
pub fn drift(settings: &SeasonSettings, r: &Recommended) -> Vec<Setting> {
    Setting::ALL
        .into_iter()
        .filter(|s| match s {
            Setting::Format => !r.templates().iter().any(|t| settings.format == t.launches()),
            Setting::Grid => settings.grid != r.grid(),
            Setting::TyreBlankets => settings.conditions.tyre_blankets != Some(r.tyre_blankets),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ruleset::builtin_by_id;

    fn advice(year: u16) -> Recommended {
        builtin_by_id(&format!("builtin-gp-{year}"))
            .unwrap()
            .recommended
            .unwrap()
    }

    /// DISC§3: applying copies the advice, after which nothing drifts; a change
    /// made afterwards drifts, and a reset brings it back.
    #[test]
    fn applied_settings_drift_only_when_changed() {
        let mut s = SeasonSettings {
            format: Template::Endurance.launches(),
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

    /// A season that may run sprints follows the advice with either weekend;
    /// one that may not, only with the Grand Prix.
    #[test]
    fn a_sprint_weekend_follows_only_the_sprint_era() {
        let mut s = SeasonSettings::default();
        apply(&mut s, &advice(2022));
        s.format = Template::Sprint.launches();
        assert!(drift(&s, &advice(2022)).is_empty(), "sprints from 2021");
        assert!(drift(&s, &advice(2019)).contains(&Setting::Format), "no sprint in 2019");
    }
}
