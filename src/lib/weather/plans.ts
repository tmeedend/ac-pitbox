// What the weather screens need to say about a plan, without the backend: labels,
// totals, and the few edits the editor offers. The rules themselves (what plays,
// what a generated plan draws) live in the `pitbox-weather` crate.
import type {
  IssueCode,
  LiveWeather,
  PlanContent,
  WeatherCondition,
  WeatherIntent,
  WeatherPlan,
  WeatherRun,
  WeatherSlot,
} from "./weather";

/** The conditions a slot can take when CSP's full list is not at hand: the
 * severity scale of METEO§5.4, plus what the simple tiles offer (mist, fog,
 * thunderstorm, snow). */
export const CONDITION_CHOICES: WeatherCondition[] = [
  "clear", "few_clouds", "scattered_clouds", "broken_clouds", "overcast_clouds",
  "mist", "fog",
  "light_drizzle", "drizzle", "heavy_drizzle",
  "light_rain", "rain", "heavy_rain", "thunderstorm",
  "light_snow", "snow",
];

// Literal keys, so `check-conventions` can see that each one exists.
const CONDITION_KEYS: Partial<Record<WeatherCondition, string>> = {
  clear: "weatherPlan.condition.clear",
  few_clouds: "weatherPlan.condition.fewClouds",
  scattered_clouds: "weatherPlan.condition.scatteredClouds",
  broken_clouds: "weatherPlan.condition.brokenClouds",
  overcast_clouds: "weatherPlan.condition.overcastClouds",
  mist: "weatherPlan.condition.mist",
  fog: "weatherPlan.condition.fog",
  light_drizzle: "weatherPlan.condition.lightDrizzle",
  drizzle: "weatherPlan.condition.drizzle",
  heavy_drizzle: "weatherPlan.condition.heavyDrizzle",
  light_rain: "weatherPlan.condition.lightRain",
  rain: "weatherPlan.condition.rain",
  heavy_rain: "weatherPlan.condition.heavyRain",
  thunderstorm: "weatherPlan.condition.thunderstorm",
  light_snow: "weatherPlan.condition.lightSnow",
  snow: "weatherPlan.condition.snow",
  light_thunderstorm: "weatherPlan.condition.lightThunderstorm",
  heavy_thunderstorm: "weatherPlan.condition.heavyThunderstorm",
  heavy_snow: "weatherPlan.condition.heavySnow",
  light_sleet: "weatherPlan.condition.lightSleet",
  sleet: "weatherPlan.condition.sleet",
  heavy_sleet: "weatherPlan.condition.heavySleet",
  smoke: "weatherPlan.condition.smoke",
  haze: "weatherPlan.condition.haze",
  sand: "weatherPlan.condition.sand",
  dust: "weatherPlan.condition.dust",
  squalls: "weatherPlan.condition.squalls",
  tornado: "weatherPlan.condition.tornado",
  hurricane: "weatherPlan.condition.hurricane",
  cold: "weatherPlan.condition.cold",
  hot: "weatherPlan.condition.hot",
  windy: "weatherPlan.condition.windy",
  hail: "weatherPlan.condition.hail",
};

/** A condition missing from this map (one a later CSP adds) still gets a
 * label rather than a raw id. */
export function conditionLabelKey(c: WeatherCondition): string {
  return CONDITION_KEYS[c] ?? "weatherPlan.condition.other";
}

/** How a slot is drawn on the band: dry sky, clouds, or something falling. */
export function conditionTone(c: WeatherCondition): "dry" | "cloud" | "wet" {
  if (c === "clear" || c === "few_clouds" || c === "hot") return "dry";
  if (c.includes("cloud") || c === "mist" || c === "fog" || c === "haze" || c === "windy" || c === "cold") return "cloud";
  return "wet";
}

export const INTENTS: WeatherIntent[] = ["dry", "overcast", "wet", "unpredictable"];

export const INTENT_KEYS: Record<WeatherIntent, string> = {
  dry: "weatherPlan.intentDry",
  overcast: "weatherPlan.intentOvercast",
  wet: "weatherPlan.intentWet",
  unpredictable: "weatherPlan.intentUnpredictable",
};

/** What each intent promises (METEO§5.3) — the line that replaces the slots,
 * which are never shown before the launch (METEO§5.6). */
export const INTENT_PROMISE_KEYS: Record<WeatherIntent, string> = {
  dry: "weatherPlan.promiseDry",
  overcast: "weatherPlan.promiseOvercast",
  wet: "weatherPlan.promiseWet",
  unpredictable: "weatherPlan.promiseUnpredictable",
};

export const ISSUE_KEYS: Record<IssueCode, string> = {
  csp_missing: "weatherPlan.issue.cspMissing",
  rain_not_supported_by_csp: "weatherPlan.issue.rainNotSupportedByCsp",
  track_has_no_rain_fx: "weatherPlan.issue.trackHasNoRainFx",
  track_config_not_downloaded: "weatherPlan.issue.trackConfigNotDownloaded",
  no_controller_for_plan: "weatherPlan.issue.noControllerForPlan",
  pure_plan_but_pure_missing: "weatherPlan.issue.purePlanButPureMissing",
  unseeded_generated_plan: "weatherPlan.issue.unseededGeneratedPlan",
  unequal_slot_durations: "weatherPlan.issue.unequalSlotDurations",
  too_many_slots: "weatherPlan.issue.tooManySlots",
  slot_duration_out_of_range: "weatherPlan.issue.slotDurationOutOfRange",
  plan_shorter_than_launch: "weatherPlan.issue.planShorterThanLaunch",
  race_duration_unknown: "weatherPlan.issue.raceDurationUnknown",
  controller_overrides_weather: "weatherPlan.issue.controllerOverridesWeather",
};

/** The simple tile's intent as a slot condition: switching from Simple to Plan
 * loses nothing, the tile becomes the first slot (METEO§9). */
export function conditionOfTile(tile: string): WeatherCondition {
  const byTile: Record<string, WeatherCondition> = {
    clear: "clear",
    few_clouds: "few_clouds",
    overcast: "overcast_clouds",
    fog: "fog",
    light_rain: "light_rain",
    rain: "rain",
    storm: "thunderstorm",
    snow: "snow",
  };
  return byTile[tile] ?? "clear";
}

/** The simple tile closest to a condition: what the suggested air and wind of
 * a plan are computed from, by the same backend rule as the tiles. */
export function tileOfCondition(c: WeatherCondition): string {
  if (c === "clear" || c === "hot") return "clear";
  if (c === "few_clouds" || c === "scattered_clouds" || c === "windy") return "few_clouds";
  if (c === "broken_clouds" || c === "overcast_clouds" || c === "haze" || c === "cold") return "overcast";
  if (c === "mist" || c === "fog" || c === "smoke" || c === "dust" || c === "sand") return "fog";
  if (c.includes("drizzle") || c === "light_rain") return "light_rain";
  if (c === "rain" || c === "heavy_rain" || c === "squalls") return "rain";
  if (c.includes("thunderstorm") || c === "hail" || c === "tornado" || c === "hurricane") return "storm";
  return "snow";
}

/** What a plan's suggested air and wind come from (METEO§9.1): the weather
 * when the cars take the track — its first slot — or, for a generated plan
 * whose slots are drawn only at launch, a typical condition of its intent. */
export function tileOfPlan(plan: WeatherPlan): string {
  if ("fixed" in plan.content) return tileOfCondition(plan.content.fixed[0]?.condition ?? "clear");
  const byIntent: Record<WeatherIntent, string> = {
    dry: "clear",
    overcast: "overcast",
    wet: "light_rain",
    unpredictable: "overcast",
  };
  return byIntent[plan.content.generated.intent];
}

/** Total of explicit slots, `null` for a generated plan. */
export function totalMinutes(content: PlanContent): number | null {
  return "fixed" in content ? content.fixed.reduce((sum, s) => sum + s.duration_min, 0) : null;
}

/** The only shape base-schedule plays (METEO§10.1): every slot as long as the first. */
export function hasUnequalDurations(slots: WeatherSlot[]): boolean {
  return slots.some((s) => s.duration_min !== slots[0].duration_min);
}

/** The duration "Equalise" proposes: the same total spread evenly, within the
 * 1–30 minutes base-schedule accepts. */
export function equalisedDuration(slots: WeatherSlot[]): number {
  if (slots.length === 0) return 1;
  const even = Math.round(slots.reduce((sum, s) => sum + s.duration_min, 0) / slots.length);
  return Math.max(1, Math.min(30, even));
}

/** The real-weather sources, by brand: not translated, the same in every language. */
export const LIVE_PROVIDERS: { value: LiveWeather["provider"]; name: string }[] = [
  { value: "open_weather", name: "OpenWeather" },
  { value: "weatherbit", name: "Weatherbit" },
  { value: "open_meteo", name: "Open-Meteo" },
];

/** The words of a weather a session ran under (METEO§12): an i18n key and its
 * values, or, for a folder and an unknown controller, their own name. */
export function runLabel(run: WeatherRun): { key: string; values?: Record<string, string> } | { text: string } {
  switch (run.kind) {
    case "folder":
      return { text: run.name };
    case "controller":
      return { text: run.name };
    case "condition":
      return { key: conditionLabelKey(run.condition) };
    case "schedule":
      return run.name ? { key: "weatherPlan.runPlan", values: { name: run.name } } : { key: "weatherPlan.runSchedule" };
    case "pure":
      return run.plan ? { key: "weatherPlan.runPure", values: { name: run.plan } } : { key: "weatherPlan.runPureUnnamed" };
    case "live": {
      const provider = LIVE_PROVIDERS.find((p) => p.value === run.provider)?.name;
      return provider ? { key: "weatherPlan.runLive", values: { provider } } : { key: "weatherPlan.runLiveUnnamed" };
    }
  }
}

/** A new plan, its first slot taken from the simple weather. */
export function newPlan(name: string, first: WeatherCondition): WeatherPlan {
  return {
    id: "",
    name,
    description: null,
    origin: "pit_box",
    content: { fixed: [{ condition: first, duration_min: 20 }] },
    loop_at_end: false,
  };
}
