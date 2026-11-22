// Typed bridge to the weather plans (docs/SPEC-meteo.md). The types mirror the
// `pitbox-weather` crate, whose serde names they follow (snake_case).
import { invoke } from "@tauri-apps/api/core";

/** The seven controllers Pit Box knows (METEO§3); anything else is listed without settings. */
export type KnownController =
  | "base"
  | "base_schedule"
  | "base_live"
  | "pure_ctrl"
  | "pure_ctrl_static"
  | "sol2"
  | "sol2_static";

export interface ControllerInfo {
  /** Folder name under `extension/weather-controllers/`. */
  id: string;
  /** `[ABOUT] NAME` of its manifest. */
  display_name: string;
  known: KnownController | null;
}

/** METEO§10: "config_not_downloaded" is fixable (the track was never launched), "not_supported" is not. */
export type RainFxSupport = "supported" | "not_supported" | "config_not_downloaded";

export interface WeatherContext {
  /** CSP build, `null` without CSP. */
  csp_version: number | null;
  controllers: ControllerInfo[];
  track: { track_id: string; rain_fx: RainFxSupport };
}

/** What a weather plan is validated against on this track (METEO§10). `trackId` is the folder, without layout. */
export function weatherContext(trackId: string): Promise<WeatherContext> {
  return invoke<WeatherContext>("weather_context", { trackId });
}
