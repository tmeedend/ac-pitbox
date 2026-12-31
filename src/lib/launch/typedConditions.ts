// The air, track and wind the player holds to, against the ones suggested for
// a weather, a season and an hour (SESSION§3.3, METEO§9.1). Pure, for Vitest.
import type { RaceSetup } from "./launch";

export type TypedTemps = Pick<RaceSetup, "ambient_c" | "road_c">;
export type TypedWind = Pick<RaceSetup, "wind_speed_kmh" | "wind_direction_deg">;

export const tempsOf = (s: RaceSetup): TypedTemps => ({ ambient_c: s.ambient_c, road_c: s.road_c });
export const windOf = (s: RaceSetup): TypedWind => ({
  wind_speed_kmh: s.wind_speed_kmh,
  wind_direction_deg: s.wind_direction_deg,
});

/** The setup once a saved session is loaded over `current`. What an older
 * session does not name of the weather or the track, it did not have: the plan
 * or the real weather of the session before would play instead of its own. */
export const loadedOver = (current: RaceSetup, saved: Partial<RaceSetup>): RaceSetup => ({
  ...current,
  // Read back from its grip alone, as a session from before track states.
  track_state: null,
  weather_plan: null,
  weather_live: null,
  weather_archive: null,
  weather_minutes: null,
  weather_pure_start: undefined,
  time_multiplier: null,
  wear_follows_time: undefined,
  ...saved,
});

/** What a loaded session holds to: its own values, as if typed - the file does
 * not say which were suggested, and it must run as it was saved. Not those the
 * real weather had written, which are nobody's choice. */
export function typedBySession(s: RaceSetup): { temps: TypedTemps | null; wind: TypedWind | null } {
  const past = !s.weather_live && !!s.weather_archive;
  return {
    temps: past || s.weather_live?.real_temperature ? null : tempsOf(s),
    wind: past || s.weather_live?.real_wind ? null : windOf(s),
  };
}
