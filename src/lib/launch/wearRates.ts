// What the game receives for tyre wear and fuel consumption (SESSION§3.3):
// the screen's rates, multiplied by the time multiplier when they follow it,
// bounded by what Content Manager accepts. The same rule as `applied_rates`
// of `quickdrive.rs`, which is what is sent: this copy only shows it.
import type { RaceSetup } from "./launch";

/** CM clamps `TyreWear` to ×5 and `FuelConsumption` to ×50 (actools'
 * `AssistsViewModelBase.cs`), in percent here. */
export const WEAR_MAX = 500;
export const FUEL_MAX = 5000;

export interface AppliedRates {
  /** How many times faster the day goes; 1 when the rates do not follow it. */
  factor: number;
  tyre: number;
  fuel: number;
}

export function appliedRates(
  s: Pick<RaceSetup, "tyre_wear" | "fuel_rate" | "time_multiplier" | "wear_follows_time" | "weather_live">,
): AppliedRates {
  // Real weather now runs on the world's clock: no faster day to follow.
  const factor = s.wear_follows_time && !s.weather_live ? Math.max(1, s.time_multiplier ?? 1) : 1;
  return {
    factor,
    tyre: Math.min(s.tyre_wear * factor, WEAR_MAX),
    fuel: Math.min(s.fuel_rate * factor, FUEL_MAX),
  };
}
