//! What a weather plan is validated against, read from the AC install
//! (METEO§10): the CSP build, the installed weather controllers, and whether
//! the track has RainFX. Reading only — the decisions live in the
//! `pitbox-weather` crate, which never touches the disk.

use std::path::Path;

use pitbox_weather::controller::ControllerInfo;
use pitbox_weather::validate::{RainFxSupport, TrackWeatherSupport, WeatherContext};

/// Reads the context for one track. `track_id` is the track's folder name,
/// without layout: CSP keys its track configs by folder (`loaded/spa.ini`).
///
/// Never fails: what cannot be read is reported as absent, and logged when it
/// exists but does not read — an empty controller list or an unknown RainFX
/// state is something validation knows how to say.
pub fn collect_weather_context(ac_root: &Path, track_id: &str) -> WeatherContext {
    WeatherContext {
        csp_version: crate::online::readiness::csp_build(ac_root),
        controllers: installed_controllers(ac_root),
        track: TrackWeatherSupport {
            track_id: track_id.to_string(),
            rain_fx: rain_fx_support(ac_root, track_id),
        },
        // Pit Box does not write Pure's stamp plan yet (METEO§4.1, METEO§4.2):
        // its own slots never go to pureCtrl.
        pit_box_plans_on_pure: false,
    }
}

/// One entry per folder of `extension/weather-controllers/`, sorted by id.
/// The display name is the manifest's `[ABOUT] NAME` — the middle field CM
/// writes in a preset's `WeatherId` (METEO§11.1) — or the folder name when the
/// manifest says nothing.
fn installed_controllers(ac_root: &Path) -> Vec<ControllerInfo> {
    let dir = ac_root.join("extension").join("weather-controllers");
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(e) => {
            if e.kind() != std::io::ErrorKind::NotFound {
                log::warn!("weather controllers: {} unreadable — {e}", dir.display());
            }
            return Vec::new();
        }
    };
    let mut controllers: Vec<ControllerInfo> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .map(|entry| {
            let id = entry.file_name().to_string_lossy().into_owned();
            let name = read_optional(&entry.path().join("manifest.ini"))
                .and_then(|text| crate::cardata::ini_value(&text, "[ABOUT]", "NAME").map(str::to_string))
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| id.clone());
            ControllerInfo::new(&id, &name)
        })
        .collect();
    controllers.sort_by(|a, b| a.id.cmp(&b.id));
    controllers
}

/// METEO§10: `[RAIN_FX]` is searched in CSP's downloaded config for the track,
/// then in the track's own `ext_config.ini`. Neither file at all means the
/// track was never launched with CSP — fixable, unlike a config without rain.
fn rain_fx_support(ac_root: &Path, track_id: &str) -> RainFxSupport {
    let sources = [
        ac_root
            .join("extension")
            .join("config")
            .join("tracks")
            .join("loaded")
            .join(format!("{track_id}.ini")),
        ac_root
            .join("content")
            .join("tracks")
            .join(track_id)
            .join("extension")
            .join("ext_config.ini"),
    ];
    let mut any_config = false;
    for source in &sources {
        if let Some(text) = read_optional(source) {
            any_config = true;
            if crate::inspect::declares_rain_fx(&text) {
                return RainFxSupport::Supported;
            }
        }
    }
    if any_config {
        RainFxSupport::NotSupported
    } else {
        RainFxSupport::ConfigNotDownloaded
    }
}

/// The text of a file that may legitimately be absent; any other failure is
/// logged, since it would otherwise pass for "absent".
fn read_optional(path: &Path) -> Option<String> {
    match std::fs::read(path) {
        // CSP configs are not always UTF-8 (comments in Latin-1 occur).
        Ok(bytes) => Some(String::from_utf8_lossy(&bytes).into_owned()),
        Err(e) => {
            if e.kind() != std::io::ErrorKind::NotFound {
                log::warn!("weather context: {} unreadable — {e}", path.display());
            }
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pitbox_weather::controller::KnownController;

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// METEO§10: controllers are listed by folder, named by their manifest,
    /// recognised when known — the one whose id has a space included — and
    /// listed anyway when unknown (METEO§3.4).
    #[test]
    fn controllers_are_listed_with_their_manifest_name() {
        let ac = crate::testutil::temp_dir("weather-ctx-controllers");
        let wc = ac.join("extension").join("weather-controllers");
        write(
            &wc.join("base-schedule").join("manifest.ini"),
            "[ABOUT]\nNAME = Schedule\nAUTHOR = x4fab\n",
        );
        write(
            &wc.join("pureCtrl static").join("manifest.ini"),
            "[ABOUT]\nNAME = Pure Static\n",
        );
        write(&wc.join("someone-elses").join("controller.lua"), "-- no manifest");
        write(&wc.join("readme.txt"), "a stray file, not a controller");

        let controllers = installed_controllers(&ac);
        let summary: Vec<(&str, &str, Option<KnownController>)> = controllers
            .iter()
            .map(|c| (c.id.as_str(), c.display_name.as_str(), c.known))
            .collect();
        assert_eq!(
            summary,
            vec![
                ("base-schedule", "Schedule", Some(KnownController::BaseSchedule)),
                ("pureCtrl static", "Pure Static", Some(KnownController::PureCtrlStatic)),
                ("someone-elses", "someone-elses", None),
            ],
            "sorted, named by manifest, the folder name as a fallback, files skipped"
        );
    }

    /// METEO§10: the downloaded CSP config is read first, then the track's own;
    /// no config at all is told apart from a config without rain.
    #[test]
    fn rain_fx_is_found_in_either_config_and_its_absence_is_qualified() {
        let ac = crate::testutil::temp_dir("weather-ctx-rainfx");
        assert_eq!(
            rain_fx_support(&ac, "spa"),
            RainFxSupport::ConfigNotDownloaded,
            "no config anywhere: never launched"
        );

        let own = ac.join("content/tracks/spa/extension/ext_config.ini");
        write(&own, "[GRASS_FX]\nGRASS_MATERIALS=grass\n");
        assert_eq!(
            rain_fx_support(&ac, "spa"),
            RainFxSupport::NotSupported,
            "a config, no rain"
        );

        write(
            &ac.join("extension/config/tracks/loaded/spa.ini"),
            "[RAIN_FX]\nPUDDLES_MATERIALS=road\n",
        );
        assert_eq!(
            rain_fx_support(&ac, "spa"),
            RainFxSupport::Supported,
            "the downloaded config has it"
        );

        let other = ac.join("content/tracks/magione/extension/ext_config.ini");
        write(&other, "[RAIN_FX]\n");
        assert_eq!(
            rain_fx_support(&ac, "magione"),
            RainFxSupport::Supported,
            "the track's own config is enough"
        );
    }

    /// Without CSP, no build and no controller: validation then says only that.
    #[test]
    fn an_install_without_csp_collects_nothing() {
        let ac = crate::testutil::temp_dir("weather-ctx-vanilla");
        let ctx = collect_weather_context(&ac, "spa");
        assert_eq!(ctx.csp_version, None, "no CSP build");
        assert!(ctx.controllers.is_empty(), "no controller");
        assert_eq!(ctx.track.track_id, "spa", "the track is named");
    }
}
