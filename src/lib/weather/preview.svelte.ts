// The weather preview of the session screen, kept up to date: the sessions band
// and the issues the launch would act on (METEO§2.2, §10). Shared by the Plan
// and Live sides of the Conditions block, which show the same validation.
import { untrack } from "svelte";

import type { RaceSetup } from "$lib/launch/launch";
import { weatherPreview, type WeatherPreview } from "./weather";

/**
 * Follows `setup` and re-asks the backend whenever what the timeline or the
 * validation reads changes. Call it during a component's initialisation.
 *
 * `extra` lists what else should trigger a refresh (a list of plans that was
 * reloaded, say). Everything is read before the first await — an effect only
 * subscribes to what it read before leaving (CLAUDE.md, `$effect`).
 */
export function trackPreview(setup: () => RaceSetup, extra: () => unknown[] = () => []): { readonly value: WeatherPreview | null } {
  let current = $state<WeatherPreview | null>(null);
  $effect(() => {
    const s = setup();
    void [
      s.weather_plan?.id,
      s.weather_live?.provider,
      s.weather_live?.real_rain,
      s.session_type,
      s.laps,
      s.practice_enabled,
      s.practice_minutes,
      s.qualify_enabled,
      s.qualify_minutes,
      s.car_id,
      s.track_id,
      s.track_layout,
      // A past day's plan is cut from the hour the session starts at
      // (METEO§14): only then does the hour move the preview.
      s.weather_archive?.date,
      s.weather_archive?.track_id,
      s.weather_archive ? s.time_hours : null,
      s.weather_minutes,
      ...extra(),
    ];
    // Untracked: a snapshot reads every field, and would re-run the preview on
    // each step of the time slider.
    const snapshot = untrack(() => $state.snapshot(s)) as RaceSetup;
    let stale = false;
    weatherPreview(snapshot)
      .then((p) => {
        if (!stale) current = p;
      })
      .catch(() => {
        if (!stale) current = null;
      });
    return () => {
      stale = true;
    };
  });
  return {
    get value() {
      return current;
    },
  };
}
