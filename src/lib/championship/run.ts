// Running a launch of a round (CHAMP§2, CHAMP§14.3): the session the backend
// builds from the season, laid on the player's own race settings — assists,
// damage, fuel, what the session screen remembers — and sent through the
// session screen's own launch, so the driver, the Steam gate and the result
// screen are the same as for any session.
import { launchSetup } from "./championship";
import { weatherConditions } from "$lib/launch/launch";
import { startSession } from "$lib/launch/launchSequence.svelte";
import { loadLaunchState } from "$lib/launch/launchState.svelte";
import { defaultSetup } from "$lib/launch/setupRules";
import { readPreset } from "$lib/launch/typePresets";
import { intentOf, loadWeathers, weathers } from "./weatherNames.svelte";

export async function startLaunch(championshipId: string, roundId: string, launch: number): Promise<void> {
  const { presets } = await loadLaunchState();
  let base = defaultSetup();
  if (presets.race) {
    const p = readPreset(presets.race);
    base = { ...base, ...p.setup, abs: p.abs, traction_control: p.tractionControl };
  }
  const { setup, detail } = await launchSetup(championshipId, roundId, launch, base);
  // No temperature set: the weather's, as on the session screen (SESSION§3.3).
  if (setup.ambient_c == null && !setup.weather_plan) {
    if (!weathers.loaded) await loadWeathers();
    const intent = intentOf({ type: "simple", weather: setup.weather });
    if (intent) {
      const c = await weatherConditions(intent, setup.time_hours, null);
      setup.ambient_c = c.ambient;
      setup.road_c = setup.road_c ?? c.road;
      setup.wind_speed_kmh = c.wind_speed_kmh;
      setup.wind_direction_deg = c.wind_direction_deg;
    }
  }
  await startSession(setup, "championship", null, detail);
}
