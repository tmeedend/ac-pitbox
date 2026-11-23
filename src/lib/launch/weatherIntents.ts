// The weathers Pit Box offers, by the intent the player picks (`weather.rs`,
// `INTENTS`): the ids are the backend's, the labels the app's. One list for
// every screen that names a weather, so a new intent is added once.

import type { ConditionChoice, WeatherOption } from "./launch";

export const WEATHER_IDS = ["clear", "few_clouds", "overcast", "fog", "light_rain", "rain", "storm", "snow"] as const;

export const WEATHER_LABEL_KEYS: Record<string, string> = {
  clear: "launch.wxClear",
  few_clouds: "launch.wxFewClouds",
  overcast: "launch.wxOvercast",
  fog: "launch.wxFog",
  light_rain: "launch.wxLightRain",
  rain: "launch.wxRain",
  storm: "launch.wxStorm",
  snow: "launch.wxSnow",
};

/** A condition of the full list as the screen picks weathers: its id is the
 * condition's name, which never clashes with a tile id meaning another weather
 * (METEO§9.1). */
export function optionOfCondition(c: ConditionChoice): WeatherOption {
  return { id: c.condition, label: "", available: true, weather: c.weather, backend: "CSP", reason: null, wet: c.wet };
}

/** The families of the full list, in the screen's order. */
export const CONDITION_FAMILIES: ConditionChoice["family"][] = ["sky", "visibility", "rain", "storm", "snow", "temperature"];

export const FAMILY_KEYS: Record<ConditionChoice["family"], string> = {
  sky: "weatherPlan.family.sky",
  visibility: "weatherPlan.family.visibility",
  rain: "weatherPlan.family.rain",
  storm: "weatherPlan.family.storm",
  snow: "weatherPlan.family.snow",
  temperature: "weatherPlan.family.temperature",
};
