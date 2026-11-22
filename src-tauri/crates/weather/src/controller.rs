//! The known CSP weather controllers (METEO§3): a closed list, coded
//! explicitly. An unknown controller is listed without settings, never
//! interpreted (METEO§3.4).
//!
//! Limits and option values below come from each controller's `settings.ini`
//! and manifest — CSP's own and Pure's read on a real install, Sol's in its
//! 2.2.9 archive.
//!
//! Pure and Sol are by the same author and mirror each other: `pureCtrl` ↔
//! `sol2` (dynamic, playing their planner app's own plans) and
//! `pureCtrl static` ↔ `sol2static` (fixed weather). `sol`, Sol's legacy 2.0
//! controller, is deliberately left unknown (METEO§3.4).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KnownController {
    Base,
    BaseSchedule,
    BaseLive,
    PureCtrl,
    PureCtrlStatic,
    Sol2,
    Sol2Static,
}

impl KnownController {
    pub const ALL: [KnownController; 7] = [
        KnownController::Base,
        KnownController::BaseSchedule,
        KnownController::BaseLive,
        KnownController::PureCtrl,
        KnownController::PureCtrlStatic,
        KnownController::Sol2,
        KnownController::Sol2Static,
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
            KnownController::Sol2 => "sol2",
            KnownController::Sol2Static => "sol2static",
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
            KnownController::Sol2 => "Sol 2.5 (Sol Planner) dynamic",
            KnownController::Sol2Static => "Sol 2.5 (Sol Planner) static",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.id() == id)
    }

    /// The controller plays its own weather source — live data, or its planner
    /// app's plans — instead of the session's, so the condition tiles have no
    /// effect (METEO§3.3). base-schedule's manifest also says
    /// `FOLLOWS_SELECTED_WEATHER = 0`, but what it plays are Pit Box's slots.
    pub fn overrides_session_weather(self) -> bool {
        matches!(
            self,
            KnownController::PureCtrl | KnownController::BaseLive | KnownController::Sol2
        )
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

/// `START_WETNESS` of pureCtrl and sol2 — the same list in both: "auto" is 1 …
/// "under water" is 6.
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

/// `START_PUDDLES` of pureCtrl and sol2 — the same list in both: "auto" is 1 …
/// "full" is 5.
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

    /// METEO§3: Sol's two current controllers are known, its legacy one is
    /// not; only the dynamic ones replace the session's weather — the static
    /// ones follow it (`FOLLOWS_SELECTED_WEATHER = 1` in their manifests).
    #[test]
    fn sol_mirrors_pure_and_its_legacy_controller_stays_unknown() {
        assert_eq!(KnownController::from_id("sol2"), Some(KnownController::Sol2));
        assert_eq!(
            KnownController::from_id("sol2static"),
            Some(KnownController::Sol2Static)
        );
        assert_eq!(
            KnownController::from_id("sol"),
            None,
            "Sol 2.0 is listed without settings"
        );
        for (dynamic, fixed) in [
            (KnownController::PureCtrl, KnownController::PureCtrlStatic),
            (KnownController::Sol2, KnownController::Sol2Static),
        ] {
            assert!(dynamic.overrides_session_weather(), "{dynamic:?} plays its own plans");
            assert!(!fixed.overrides_session_weather(), "{fixed:?} follows the session");
        }
    }

    /// pureCtrl's option lists are 1-based ("auto" is 1).
    #[test]
    fn pure_start_options_are_one_based() {
        assert_eq!(StartWetness::Auto.setting_value(), 1, "auto is 1");
        assert_eq!(StartWetness::UnderWater.setting_value(), 6, "under water is 6");
        assert_eq!(StartPuddles::Full.setting_value(), 5, "full is 5");
    }
}
