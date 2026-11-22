//! The known CSP weather controllers (METEO§3): a closed list, coded
//! explicitly. An unknown controller is listed without settings, never
//! interpreted (METEO§3.4).
//!
//! Limits and option values below come from each controller's `settings.ini`
//! (CSP's own and Pure's), read on a real install.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KnownController {
    Base,
    BaseSchedule,
    BaseLive,
    PureCtrl,
    PureCtrlStatic,
}

impl KnownController {
    pub const ALL: [KnownController; 5] = [
        KnownController::Base,
        KnownController::BaseSchedule,
        KnownController::BaseLive,
        KnownController::PureCtrl,
        KnownController::PureCtrlStatic,
    ];

    /// Folder name under `extension/weather-controllers/`, which is also the
    /// value of `__CM_WEATHER_CONTROLLER` in race.ini.
    pub fn id(self) -> &'static str {
        match self {
            KnownController::Base => "base",
            KnownController::BaseSchedule => "base-schedule",
            KnownController::BaseLive => "base-live",
            KnownController::PureCtrl => "pureCtrl",
            KnownController::PureCtrlStatic => "pureCtrl static",
        }
    }

    /// `[ABOUT] NAME` of its manifest — the middle field of a preset's
    /// `WeatherId` (METEO§11.1). Used when the manifest could not be read.
    pub fn default_display_name(self) -> &'static str {
        match self {
            KnownController::Base => "Default",
            KnownController::BaseSchedule => "Schedule",
            KnownController::BaseLive => "Live",
            KnownController::PureCtrl => "Pure",
            KnownController::PureCtrlStatic => "Pure Static",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.id() == id)
    }

    /// The controller ignores the weather chosen for the session (manifest:
    /// `FOLLOWS_SELECTED_WEATHER = 0`), so the condition tiles have no effect
    /// (METEO§3.3).
    pub fn overrides_session_weather(self) -> bool {
        matches!(self, KnownController::PureCtrl | KnownController::BaseLive)
    }
}

/// base-schedule: `SLOTS` goes "from 1 slot(s) to 5".
pub const SCHEDULE_MAX_SLOTS: usize = 5;
/// base-schedule: `TIME_PER_SLOT` goes "from 1 min to 30".
pub const SCHEDULE_SLOT_MINUTES: std::ops::RangeInclusive<u16> = 1..=30;

/// One folder of `extension/weather-controllers/`, as collected from disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControllerInfo {
    /// Folder name: "base", "base-schedule", "pureCtrl", …
    pub id: String,
    /// `[ABOUT] NAME` of the manifest.
    pub display_name: String,
    /// Known from METEO§3, or unknown (listed without settings).
    pub known: Option<KnownController>,
}

impl ControllerInfo {
    pub fn new(id: &str, display_name: &str) -> Self {
        ControllerInfo {
            id: id.to_string(),
            display_name: display_name.to_string(),
            known: KnownController::from_id(id),
        }
    }
}

/// pureCtrl `START_WETNESS`: "auto" is 1 … "under water" is 6.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartWetness {
    #[default]
    Auto,
    None,
    Low,
    Wet,
    Slippery,
    UnderWater,
}

impl StartWetness {
    pub fn setting_value(self) -> u8 {
        self as u8 + 1
    }
}

/// pureCtrl `START_PUDDLES`: "auto" is 1 … "full" is 5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartPuddles {
    #[default]
    Auto,
    None,
    Some,
    More,
    Full,
}

impl StartPuddles {
    pub fn setting_value(self) -> u8 {
        self as u8 + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// METEO§3: the folder id round-trips, the one with a space included.
    #[test]
    fn known_controllers_are_recognised_by_folder_name() {
        for k in KnownController::ALL {
            assert_eq!(KnownController::from_id(k.id()), Some(k), "{k:?} round-trips");
        }
        assert_eq!(
            KnownController::from_id("pureCtrl static"),
            Some(KnownController::PureCtrlStatic),
            "the space is part of the id"
        );
        assert_eq!(
            ControllerInfo::new("someone-elses", "Theirs").known,
            None,
            "unknown stays unknown"
        );
    }

    /// pureCtrl's option lists are 1-based ("auto" is 1).
    #[test]
    fn pure_start_options_are_one_based() {
        assert_eq!(StartWetness::Auto.setting_value(), 1, "auto is 1");
        assert_eq!(StartWetness::UnderWater.setting_value(), 6, "under water is 6");
        assert_eq!(StartPuddles::Full.setting_value(), 5, "full is 5");
    }
}
