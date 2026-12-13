// Typed bridge to the weather plans (docs/SPEC-meteo.md). The types mirror the
// `pitbox-weather` crate, whose serde names they follow (snake_case).
import { invoke } from "@tauri-apps/api/core";

import type { RaceSetup } from "$lib/launch/launch";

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

/** Closed vocabulary keyed by CSP's `ac.WeatherType` (METEO§7), stored by name. */
export type WeatherCondition =
  | "light_thunderstorm" | "thunderstorm" | "heavy_thunderstorm"
  | "light_drizzle" | "drizzle" | "heavy_drizzle"
  | "light_rain" | "rain" | "heavy_rain"
  | "light_snow" | "snow" | "heavy_snow"
  | "light_sleet" | "sleet" | "heavy_sleet"
  | "clear" | "few_clouds" | "scattered_clouds" | "broken_clouds" | "overcast_clouds"
  | "fog" | "mist" | "smoke" | "haze" | "sand" | "dust"
  | "squalls" | "tornado" | "hurricane" | "cold" | "hot" | "windy" | "hail";

export interface WeatherSlot {
  condition: WeatherCondition;
  /** 1..=1440 minutes. */
  duration_min: number;
}

export type WeatherIntent = "dry" | "overcast" | "wet" | "unpredictable";

export interface WeatherRecipe {
  intent: WeatherIntent;
  /** 0 = barely moves, 1 = changes often. */
  volatility: number;
  target_duration_min: number | null;
}

export type PlanContent = { fixed: WeatherSlot[] } | { generated: WeatherRecipe };

export type PlanOrigin = "pit_box" | { pure: { kind: "Daycycle" | "Timed" | "Stamp"; file_stem: string } };

export interface WeatherPlan {
  /** Empty on a plan not stored yet: saving gives it one. */
  id: string;
  name: string;
  description: string | null;
  origin: PlanOrigin;
  content: PlanContent;
  loop_at_end: boolean;
  /** The AI assistant that proposed it (MCP§9); dropped by any save from Pit Box. */
  proposed_by?: string | null;
}

/** A fixed seed is a decimal string: a JSON number would lose a u64 above 2^53 (METEO§5.5). */
export type WeatherSeed = "fresh" | { fixed: string };

/** What a session holds: a live reference, never a copy (METEO§12). */
export interface WeatherPlanRef {
  id: string;
  last_known_name: string;
  seed: WeatherSeed;
}

/** Real weather through base-live (METEO§3.2): a setting of the session, not a plan. */
export interface LiveWeather {
  provider: "open_weather" | "weatherbit" | "open_meteo";
  real_temperature: boolean;
  real_wind: boolean;
  real_rain: boolean;
}

/** What weather a session ran under, told back from what was sent (METEO§12). */
export type WeatherRun =
  | { kind: "folder"; name: string }
  | { kind: "condition"; condition: WeatherCondition }
  | { kind: "schedule"; name: string | null; slots: WeatherSlot[]; seed: string | null }
  | { kind: "pure"; plan: string | null }
  | { kind: "live"; provider: LiveWeather["provider"] | null }
  | { kind: "controller"; name: string };

/** The real weather at the track now, from Open-Meteo (METEO§9.1). */
export interface WeatherNow {
  condition: WeatherCondition | null;
  temperature_c: number;
  wind_kmh: number;
  /** Where the wind comes from, degrees. */
  wind_direction_deg: number;
  /** Where it was read: the track's position, and the town it names. */
  latitude: number;
  longitude: number;
  place?: string;
}

/** The weather a track really had on a past day (METEO§14), hour by hour.
 * Fails with an error key when the date is out of the archive or the track
 * has no known position. */
export function weatherPastDay(trackId: string, layout: string | null, date: string): Promise<WeatherArchive> {
  return invoke<WeatherArchive>("weather_past_day", { trackId, layout, date });
}

/** The town and country the track names, shown under a past day's reading;
 * `null` when it names none. */
export function weatherTrackPlace(trackId: string, layout: string | null): Promise<string | null> {
  return invoke<string | null>("weather_track_place", { trackId, layout });
}

/** `null` without an answer; fails with an error key when the track has no
 * known position. */
export function weatherNow(trackId: string, layout: string | null): Promise<WeatherNow | null> {
  return invoke<WeatherNow | null>("weather_now", { trackId, layout });
}

/** base-live's own defaults. */
export const LIVE_DEFAULTS: LiveWeather = {
  provider: "open_weather",
  real_temperature: true,
  real_wind: true,
  real_rain: true,
};

/** Start options of a Pure plan (METEO§3.2). */
export interface PureStartOptions {
  wetness: "auto" | "none" | "low" | "wet" | "slippery" | "under_water";
  puddles: "auto" | "none" | "some" | "more" | "full";
}

/** A plan of Pure, read in place (METEO§4.1). Its segments stay Pure's. */
export interface PurePlanSummary {
  /** `pure:<Kind>/<name>`: what a session refers to it by. */
  id: string;
  kind: "Daycycle" | "Timed" | "Stamp";
  file_stem: string;
  segments: number;
  /** Game minutes. */
  total_min: number;
  loops: boolean;
  /** Pure runs its own clock (METEO§4). */
  time_multiplier: number | null;
}

export function listPurePlans(): Promise<PurePlanSummary[]> {
  return invoke<PurePlanSummary[]>("list_pure_plans");
}

export function listWeatherPlans(): Promise<WeatherPlan[]> {
  return invoke<WeatherPlan[]>("list_weather_plans");
}

/** Creates (empty id) or replaces a plan; resolves to the plan as stored. */
export function saveWeatherPlan(plan: WeatherPlan): Promise<WeatherPlan> {
  return invoke<WeatherPlan>("save_weather_plan", { plan });
}

export function deleteWeatherPlan(id: string): Promise<void> {
  return invoke<void>("delete_weather_plan", { id });
}

/** One AC session of a launch on the minutes axis (METEO§2.2). */
export interface SessionSpan {
  kind: "free_practice" | "qualifying" | "race";
  start_min: number;
  /** 0 with `estimated` when a race in laps has no lap history. */
  duration_min: number;
  estimated: boolean;
}

export type IssueCode =
  | "csp_missing" | "rain_not_supported_by_csp" | "track_has_no_rain_fx" | "track_config_not_downloaded"
  | "no_controller_for_plan" | "pure_plan_but_pure_missing" | "unseeded_generated_plan"
  | "unequal_slot_durations" | "too_many_slots" | "slot_duration_out_of_range"
  | "plan_shorter_than_launch" | "race_duration_unknown";

/** No text: the screen derives the message from the code (METEO§10.1). */
export interface WeatherPlanIssue {
  code: IssueCode;
  severity: "blocking" | "warning" | "info";
  slot_index: number | null;
  remedy: unknown;
}

export interface WeatherPreview {
  /** The setup names a plan the library still has. */
  found: boolean;
  timeline: SessionSpan[];
  /** The slots of a plan made for this launch (a round's real weather). */
  slots: WeatherSlot[] | null;
  issues: WeatherPlanIssue[];
  /** The launch has no known end of its own: the screen asks how long its
   * weather runs (METEO§2.2). */
  open_length: boolean;
}

/** One hour of a past day at a track (CHAMP§5.5), local time. */
export interface ArchiveHour {
  /** WMO weather code. */
  code: number | null;
  temperature_c: number;
  wind_kmh: number;
  wind_direction_deg: number;
}

/** A past day's real weather at a track: `hours[0]` is midnight of the day
 * `days_before` days before `date` — a championship round reads its whole
 * weekend (CHAMP§5.5). */
export interface WeatherArchive {
  track_id: string;
  track_layout: string | null;
  date: string;
  /** Absent in a reading kept before weekends were read whole. */
  days_before?: number;
  hours: ArchiveHour[];
}

/** An example of a season drawn by round: one opening sky per round (CHAMP§14.1bis). */
export function weatherSampleSkies(intent: WeatherIntent, count: number): Promise<WeatherCondition[]> {
  return invoke<WeatherCondition[]>("weather_sample_skies", { intent, count });
}

/** The sessions band and the issues of the setup's plan, as the launch will see them. */
export function weatherPreview(setup: RaceSetup): Promise<WeatherPreview> {
  return invoke<WeatherPreview>("weather_preview", { setup });
}
