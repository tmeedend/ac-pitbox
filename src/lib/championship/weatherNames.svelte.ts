// The weathers a season can pick, and their names (CHAMP§5.1): the simple
// weathers of this installation, and the plans of the library. Read once per
// visit of the screen.
import { t } from "$lib/i18n/index.svelte";
import { weatherOptions, type WeatherOption } from "$lib/launch/launch";
import { WEATHER_LABEL_KEYS } from "$lib/launch/weatherIntents";
import { intentInName } from "./weatherIntent";
import { conditionLabelKey, tileOfPlan } from "$lib/weather/plans";
import { listWeatherPlans, type WeatherCondition, type WeatherPlan } from "$lib/weather/weather";
import { ambienceOf, type AmbienceScene } from "$lib/weather/ambience";
import type { DaySky, WeatherChoice } from "./championship";

export const weathers = $state<{ options: WeatherOption[]; plans: WeatherPlan[]; loaded: boolean }>({
  options: [],
  plans: [],
  loaded: false,
});

export async function loadWeathers(): Promise<void> {
  try {
    const [options, plans] = await Promise.all([weatherOptions(), listWeatherPlans()]);
    weathers.options = options.filter((o) => o.available && o.weather);
    weathers.plans = plans;
    weathers.loaded = true;
  } catch (e) {
    console.warn("weathers not read", e);
  }
}

/** What a card or a field shows of a weather: the option's label, the plan's
 * name. An imported season may name a folder this installation does not have
 * (`sol_02_few_clouds`): it is named by the intent its name carries — the
 * same one that gives it its picture —, and only a folder that carries none
 * shows as written. */
export function weatherName(w: WeatherChoice): string {
  if (w.type === "real") return t("championship.cond.realWeather");
  if (w.type === "plan") return weathers.plans.find((p) => p.id === w.id)?.name ?? w.name;
  const option = weathers.options.find((o) => o.weather === w.weather);
  if (option) return optionName(option);
  const intent = intentInName(w.weather);
  return intent ? t(WEATHER_LABEL_KEYS[intent]) : w.weather;
}

/** A simple weather's name, by its intent (`weatherIntents.ts`). */
export function optionName(o: WeatherOption): string {
  const key = WEATHER_LABEL_KEYS[o.id];
  return key ? t(key) : (o.weather ?? o.id);
}

/** The intent of a simple weather, which the implied temperatures are read
 * from (SESSION§3.3). */
export function intentOf(w: WeatherChoice): string | null {
  return w.type === "simple" ? intentOfFolder(w.weather) : null;
}

/** The picture of a weather: a simple one's intent, or the sky a real one
 * has at the moment shown. */
export const skyIcon = (w: WeatherChoice, real: WeatherCondition | null | undefined): string | null =>
  w.type === "real" ? (real ?? null) : intentOf(w);

/** Its name, on the same terms: a real weather not read yet has only its own. */
export const skyName = (w: WeatherChoice, real: WeatherCondition | null | undefined): string =>
  w.type === "real" && real ? t(conditionLabelKey(real)) : weatherName(w);

/** The scene of a day's sky, on a generic day's sun: behind a circuit without
 * a photo (CHAMP§14). */
export function dayScenes(d: DaySky | undefined, date: string | null): AmbienceScene[] {
  if (!d) return [];
  const w = d.weather;
  const plan = w.type === "plan" ? weathers.plans.find((p) => p.id === w.id) : undefined;
  const condition = skyIcon(w, d.condition) ?? (plan ? tileOfPlan(plan) : null);
  const around = { sun: null, windKmh: null, windDeg: null, season: null, airC: d.air_c, date };
  return [{ ambience: ambienceOf({ ...around, condition: condition ?? "few_clouds", hour: d.hour }), from: 0, to: 1 }];
}

/** The intent of a weather folder: the one this installation sends for it,
 * else the one its name carries (`intentInName`). */
export function intentOfFolder(folder: string): string | null {
  return weathers.options.find((o) => o.weather === folder)?.id ?? intentInName(folder);
}
