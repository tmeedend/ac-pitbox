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
