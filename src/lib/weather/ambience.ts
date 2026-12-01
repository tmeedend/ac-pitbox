// The ambience behind the Conditions block (SESSION§3.3): what the chosen
// weather, hour, wind and season look like, reduced to a handful of numbers a
// CSS gradient and a small canvas can draw. Pure — the component only paints
// what this returns, so every rule here is testable without a screen.
//
// It is a mood, not a forecast: nothing here is read back by the launch, and a
// value only has to be *plausible* for the weather the player picked.
import type { Season, TrackSun } from "$lib/launch/launch";

export type Precipitation = "none" | "rain" | "snow";

/** What a weather does to the sky, before the hour is applied. */
export interface Sky {
  /** 0 = clear, 1 = fully overcast. */
  cover: number;
  /** 0 = sharp, 1 = thick fog. */
  fog: number;
  precip: Precipitation;
  /** 0..1, how much falls. */
  intensity: number;
  lightning: boolean;
}

export interface AmbienceInput {
  /** A tile id (`WEATHER_IDS`) or a CSP condition name; `null` when unknown. */
  condition: string | null;
  hour: number;
  /** The track's sun, or `null`: a generic day then (06:30–19:30). */
  sun: Pick<TrackSun, "sunrise" | "sunset" | "dawn" | "dusk" | "polarNight"> | null;
  windKmh: number | null;
  /** Meteorological: where the wind blows *from*. */
  windDeg: number | null;
  season: Season | null;
  airC: number | null;
  /** The session's date (`YYYY-MM-DD`), which the moon's phase follows;
   * `null` for today, as the game does without one (SESSION§3.3). */
  date?: string | null;
}

export interface Ambience extends Sky {
  /** 0 = night, 1 = full day. */
  daylight: number;
  /** 0..1, the warm horizon of sunrise and sunset. */
  glow: number;
  /** Horizontal drift of what falls, -1 (to the left) .. 1 (to the right). */
  drift: number;
  /** 0..1, how bright the stars are: full on a clear night, fading in at
   * dusk, none under cloud. */
  stars: number;
  /** The moon, placed like the sun but along the night; `phase` 0 = new,
   * 0.5 = full, waxing below. `null` by day, at new moon, or hidden. */
  moon: { x: number; y: number; strength: number; phase: number } | null;
  /** The sun on the banner, in fractions of its width and height (0,0 = top
   * left), and how much of it the clouds let through; `null` while it is
   * below the horizon or hidden. */
  sunDisc: { x: number; y: number; strength: number } | null;
  /** How many clouds drift across: none in a clear sky, a dozen overcast. */
  clouds: number;
  /** The colour of those clouds: white by day, warm at sunset, dark in rain. */
  cloudTone: string;
  /** Whether anything moves: a calm scene draws one frame and stops. */
  animated: boolean;
  /** Top and horizon of the sky gradient, as CSS colours. */
  top: string;
  horizon: string;
}

const CALM: Sky = { cover: 0.3, fog: 0, precip: "none", intensity: 0, lightning: false };

function sky(cover: number, fog = 0, precip: Precipitation = "none", intensity = 0, lightning = false): Sky {
  return { cover, fog, precip, intensity, lightning };
}

// Tile ids and CSP conditions side by side: the Simple tiles, the full list
// behind them and a plan's first slot all land here (METEO§9.1).
const SKIES: Record<string, Sky> = {
  clear: sky(0),
  hot: sky(0, 0.15),
  few_clouds: sky(0.25),
  scattered_clouds: sky(0.4),
  broken_clouds: sky(0.6),
  overcast: sky(0.85),
  overcast_clouds: sky(0.85),
  windy: sky(0.35),
  cold: sky(0.45),
  mist: sky(0.5, 0.45),
  haze: sky(0.3, 0.4),
  fog: sky(0.7, 0.85),
  smoke: sky(0.55, 0.6),
  sand: sky(0.5, 0.6),
  dust: sky(0.5, 0.6),
  light_drizzle: sky(0.75, 0.15, "rain", 0.18),
  drizzle: sky(0.8, 0.2, "rain", 0.28),
  heavy_drizzle: sky(0.85, 0.25, "rain", 0.4),
  light_rain: sky(0.8, 0.15, "rain", 0.35),
  rain: sky(0.9, 0.2, "rain", 0.6),
  heavy_rain: sky(0.95, 0.3, "rain", 0.85),
  squalls: sky(0.85, 0.2, "rain", 0.6),
  hail: sky(0.9, 0.2, "rain", 0.7),
  light_thunderstorm: sky(0.9, 0.2, "rain", 0.5, true),
  storm: sky(0.95, 0.25, "rain", 0.75, true),
  thunderstorm: sky(0.95, 0.25, "rain", 0.75, true),
  heavy_thunderstorm: sky(1, 0.3, "rain", 0.95, true),
  tornado: sky(1, 0.35, "rain", 0.9, true),
  hurricane: sky(1, 0.35, "rain", 1, true),
  light_snow: sky(0.75, 0.2, "snow", 0.35),
  snow: sky(0.85, 0.3, "snow", 0.6),
  heavy_snow: sky(0.95, 0.4, "snow", 0.9),
  light_sleet: sky(0.8, 0.2, "snow", 0.3),
  sleet: sky(0.85, 0.25, "snow", 0.5),
  heavy_sleet: sky(0.9, 0.3, "snow", 0.75),
};

/** The sky of a weather; an unknown one (a condition a later CSP adds) is a
 * calm, partly cloudy sky rather than nothing. */
export function skyOf(condition: string | null, season: Season | null = null, airC: number | null = null): Sky {
  const base = (condition && SKIES[condition]) || CALM;
  // Rain in a winter at freezing point falls as snow on the banner: the
  // season alone does not make it snow (a mild winter rain stays rain).
  if (base.precip === "rain" && season === "winter" && airC !== null && airC <= 2) {
    return { ...base, precip: "snow" };
  }
  return base;
}

const clamp01 = (x: number) => Math.max(0, Math.min(1, x));
/** Hours from `a` forward to `b`, on a 24 h clock. */
const ahead = (a: number, b: number) => (((b - a) % 24) + 24) % 24;

/** Brightness of the hour: 0 deep night, about 0.35 at sunrise and sunset,
 * 1 from 40 minutes after sunrise to 40 minutes before sunset. Follows the
 * same entries as the day band under the slider, so the two never disagree. */
export function daylightAt(hour: number, sun: AmbienceInput["sun"]): number {
  if (sun && (sun.sunrise === null || sun.sunset === null)) return sun.polarNight ? 0 : 1;
  const rise = sun?.sunrise ?? 6.5;
  const set = sun?.sunset ?? 19.5;
  const dawnLen = Math.max(0.1, ahead(sun?.dawn ?? rise - 0.5, rise));
  const duskLen = Math.max(0.1, ahead(set, sun?.dusk ?? set + 0.5));
  const RAMP = 0.7;
  const TWILIGHT = 0.35;
  const sinceRise = ahead(rise, hour);
  const dayLen = ahead(rise, set);
  if (sinceRise <= dayLen) {
    const edge = Math.min(sinceRise, dayLen - sinceRise);
    return TWILIGHT + (1 - TWILIGHT) * clamp01(edge / RAMP);
  }
  const sinceSet = sinceRise - dayLen;
  const toRise = 24 - sinceRise;
  return TWILIGHT * Math.max(clamp01(1 - sinceSet / duskLen), clamp01(1 - toRise / dawnLen));
}

/** Warmth of the horizon: full at sunrise and sunset, gone 75 minutes away. */
export function glowAt(hour: number, sun: AmbienceInput["sun"]): number {
  if (sun && (sun.sunrise === null || sun.sunset === null)) return 0;
  const rise = sun?.sunrise ?? 6.5;
  const set = sun?.sunset ?? 19.5;
  const near = (h: number) => Math.min(ahead(h, hour), ahead(hour, h));
  return clamp01(1 - Math.min(near(rise), near(set)) / 1.25);
}

/** Where the sun is along its course, 0 at sunrise to 1 at sunset; `null` at
 * night. Under the midnight sun, noon-centred on a 24 h course. */
export function dayProgress(hour: number, sun: AmbienceInput["sun"]): number | null {
  if (sun && (sun.sunrise === null || sun.sunset === null)) return sun.polarNight ? null : ahead(0, hour) / 24;
  const rise = sun?.sunrise ?? 6.5;
  const set = sun?.sunset ?? 19.5;
  const since = ahead(rise, hour);
  const len = ahead(rise, set);
  return since <= len && len > 0 ? since / len : null;
}

/** What the banner draws: a weather, and the slice of the width it takes
 * (0..1). One scene for a single weather, one per slot for a plan. */
export interface AmbienceScene {
  ambience: Ambience;
  from: number;
  to: number;
}

/** One slot of a plan on the banner: its weather, the hour it starts at, and
 * the slice of the width it takes (0..1). */
export interface SceneSpan {
  condition: string;
  hour: number;
  from: number;
  to: number;
}

/** A plan's slots side by side, each as wide as it lasts and seen at the hour
 * it starts — a morning plan brightens from left to right. Empty for a plan
 * without slots. */
export function planSpans(slots: { condition: string; duration_min: number }[], startHour: number): SceneSpan[] {
  const total = slots.reduce((sum, s) => sum + Math.max(0, s.duration_min), 0);
  if (total <= 0) return [];
  let elapsed = 0;
  return slots.map((s) => {
    const from = elapsed / total;
    const hour = (startHour + elapsed / 60) % 24;
    elapsed += Math.max(0, s.duration_min);
    return { condition: s.condition, hour, from, to: elapsed / total };
  });
}

/** What a weather gives the banner: one condition, or the fixed slots of a
 * plan. */
export type AmbienceWeather = { condition: string } | { slots: { condition: string; duration_min: number }[] };

/** What the banner shows of a plan made from the real weather (METEO§14,
 * CHAMP§5.5): the sky one would see before the start, its first slot, until
 * the driver asks for the whole plan. `null` without a slot. */
export function realSky(slots: { condition: string; duration_min: number }[] | null, shown: boolean): AmbienceWeather | null {
  if (!slots || slots.length === 0) return null;
  return shown ? { slots } : { condition: slots[0].condition };
}

/** The scenes of a weather at an hour, around the conditions they share: one
 * scene for a condition or a single slot, one column per slot otherwise, each
 * seen at the hour it starts (SESSION§3.3). */
export function scenesFor(
  weather: AmbienceWeather,
  hour: number,
  around: Omit<AmbienceInput, "condition" | "hour">,
): AmbienceScene[] {
  const at = (condition: string, h: number) => ambienceOf({ ...around, condition, hour: h });
  if ("slots" in weather && weather.slots.length > 1) {
    return planSpans(weather.slots, hour).map((s) => ({ ambience: at(s.condition, s.hour), from: s.from, to: s.to }));
  }
  const condition = "slots" in weather ? (weather.slots[0]?.condition ?? null) : weather.condition;
  return [{ ambience: at(condition ?? "few_clouds", hour), from: 0, to: 1 }];
}

/** Where the night stands, 0 at sunset to 1 at sunrise; `null` by day. In
 * polar night, midnight-centred on a 24 h course. */
export function nightProgress(hour: number, sun: AmbienceInput["sun"]): number | null {
  if (sun && (sun.sunrise === null || sun.sunset === null)) return sun.polarNight ? ahead(12, hour) / 24 : null;
  const rise = sun?.sunrise ?? 6.5;
  const set = sun?.sunset ?? 19.5;
  const since = ahead(set, hour);
  const len = ahead(set, rise);
  return since <= len && len > 0 ? since / len : null;
}

const SYNODIC_DAYS = 29.530588853;
/** A new moon of reference: 6 January 2000, 18:14 UTC. */
const NEW_MOON_MS = Date.UTC(2000, 0, 6, 18, 14);

/** The moon's phase on a date, 0 = new, 0.5 = full, rising in between —
 * the mean synodic month, within a day of the real one, which is all a
 * picture needs. Today without a date, or with one that does not parse. */
export function moonPhase(date: string | null | undefined, now: number = Date.now()): number {
  const parsed = date ? Date.parse(`${date}T12:00:00Z`) : NaN;
  const at = Number.isNaN(parsed) ? now : parsed;
  const days = (at - NEW_MOON_MS) / 86_400_000;
  return (((days / SYNODIC_DAYS) % 1) + 1) % 1;
}

/** Wind as a sideways push: a wind *from* the west pushes to the right. Full
 * at 60 km/h; the screen has no north, so only the east–west part counts. */
export function driftOf(kmh: number | null, deg: number | null): number {
  if (!kmh || deg === null) return 0;
  return Math.max(-1, Math.min(1, (-Math.sin((deg * Math.PI) / 180) * kmh) / 60));
}

type Rgb = [number, number, number];
const mix = (a: Rgb, b: Rgb, t: number): Rgb => [0, 1, 2].map((i) => a[i] + (b[i] - a[i]) * clamp01(t)) as Rgb;
const css = (c: Rgb) => `rgb(${c.map((v) => Math.round(v)).join(" ")})`;

// The twilight is that of the day band under the slider (`--sky-twilight`).
// The day is brighter than the band's `--sky-day`: the banner is shown at a
// fraction of its opacity, and at the band's own blue a clear noon read as a
// dull dusk.
const NIGHT_TOP: Rgb = [7, 10, 22];
const NIGHT_HORIZON: Rgb = [14, 20, 38];
const DAY_TOP: Rgb = [46, 104, 168];
const DAY_HORIZON: Rgb = [128, 178, 222];
const GLOW_TOP: Rgb = [42, 33, 64];
const GLOW_HORIZON: Rgb = [181, 98, 44];
const GREY_DAY: Rgb = [92, 100, 112];
const GREY_NIGHT: Rgb = [16, 18, 24];
const FOG_DAY: Rgb = [140, 146, 154];
const WINTER: Rgb = [150, 172, 196];
const AUTUMN: Rgb = [138, 90, 43];
const CLOUD_DAY: Rgb = [236, 240, 246];
const CLOUD_NIGHT: Rgb = [40, 44, 56];
const CLOUD_GLOW: Rgb = [236, 156, 112];
const CLOUD_RAIN: Rgb = [70, 76, 88];

export function ambienceOf(input: AmbienceInput): Ambience {
  const s = skyOf(input.condition, input.season, input.airC);
  const daylight = daylightAt(input.hour, input.sun);
  // Clouds swallow the sunset: an overcast dusk is grey, not orange.
  const glow = glowAt(input.hour, input.sun) * (1 - s.cover * 0.8);

  let top = mix(NIGHT_TOP, DAY_TOP, daylight);
  let horizon = mix(NIGHT_HORIZON, DAY_HORIZON, daylight);
  top = mix(top, GLOW_TOP, glow * 0.7);
  horizon = mix(horizon, GLOW_HORIZON, glow);

  const grey = mix(GREY_NIGHT, GREY_DAY, daylight);
  top = mix(top, grey, s.cover * 0.85);
  horizon = mix(horizon, grey, s.cover * 0.8);
  horizon = mix(horizon, mix(GREY_NIGHT, FOG_DAY, daylight), s.fog * 0.7);
  // What falls darkens the sky, and a storm most of all.
  const gloom = s.intensity * (s.lightning ? 0.45 : 0.25);
  top = mix(top, [0, 0, 0], gloom);
  horizon = mix(horizon, [0, 0, 0], gloom * 0.8);

  if (input.season === "winter") {
    top = mix(top, WINTER, 0.1 * daylight);
    horizon = mix(horizon, WINTER, 0.15 * daylight);
  } else if (input.season === "autumn") {
    horizon = mix(horizon, AUTUMN, 0.12 * daylight);
  }

  // The sun rides an arc across the banner, low at its ends; thick cloud or
  // fog hides it altogether rather than leaving a grey smudge. The arc stays
  // in the upper part of the block, but not against its top edge: there, the
  // glow was cut by a straight line, the block's border.
  const progress = dayProgress(input.hour, input.sun);
  const strength = (1 - s.cover) * (1 - s.fog * 0.8);
  const sunDisc =
    progress !== null && strength > 0.2
      ? { x: 0.08 + progress * 0.84, y: 0.4 - Math.sin(progress * Math.PI) * 0.28, strength }
      : null;

  // The moon rides the night as the sun rides the day. Too thin a crescent
  // is not drawn (an unlit disc reads as a hole in the sky).
  const night = nightProgress(input.hour, input.sun);
  const phase = moonPhase(input.date);
  const lit = (1 - Math.cos(2 * Math.PI * phase)) / 2;
  const moonStrength = (1 - s.cover) * (1 - s.fog * 0.8) * clamp01((0.45 - daylight) / 0.25);
  const moon =
    night !== null && lit > 0.04 && moonStrength > 0.2
      ? { x: 0.08 + night * 0.84, y: 0.4 - Math.sin(night * Math.PI) * 0.28, strength: moonStrength, phase }
      : null;

  // A few scattered clouds at a quarter cover, a sky full of them overcast.
  const clouds = s.cover < 0.15 ? 0 : Math.round(2 + s.cover * 10);
  let tone = mix(CLOUD_NIGHT, CLOUD_DAY, daylight);
  tone = mix(tone, CLOUD_GLOW, glow * 0.6);
  tone = mix(tone, CLOUD_RAIN, s.intensity * 0.8);

  const drift = driftOf(input.windKmh, input.windDeg);
  return {
    ...s,
    daylight,
    glow,
    drift,
    stars: s.cover < 0.6 && s.fog < 0.4 ? clamp01(1 - daylight / 0.3) * (1 - s.cover) : 0,
    moon,
    sunDisc,
    clouds,
    cloudTone: css(tone),
    // Only a still, clear night stays still: the sun breathes, clouds drift.
    animated: s.precip !== "none" || s.lightning || s.fog >= 0.4 || clouds > 0 || sunDisc !== null,
    top: css(top),
    horizon: css(horizon),
  };
}
