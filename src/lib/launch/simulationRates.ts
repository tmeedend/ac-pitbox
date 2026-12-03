// The three rates of the simulation (SESSION§3.3) - damage, fuel, tyre wear -
// as both the session screen and a championship's conditions set them
// (CHAMP§5.3). One list, so the two screens cannot drift on a label, a bound
// or which rates follow the time multiplier.
import type { AppliedRates } from "./wearRates";

export type RateKey = "damage" | "fuel_rate" | "tyre_wear";

export interface RateDef {
  key: RateKey;
  /** i18n key of the label. */
  label: string;
  max: number;
  /** Multiplied by the time multiplier when the rates follow it. */
  follows: boolean;
}

export const SIMULATION_RATES: readonly RateDef[] = [
  { key: "damage", label: "launch.damageLabel", max: 100, follows: false },
  { key: "fuel_rate", label: "launch.fuelLabel", max: 200, follows: true },
  { key: "tyre_wear", label: "launch.tyreLabel", max: 200, follows: true },
];

/** What a rate reads beside its slider: the base, and what the game gets
 * when the time multiplier changes it. */
export function rateDisplay(def: RateDef, base: number, rates: AppliedRates): string {
  if (!def.follows || rates.factor <= 1) return `${base}%`;
  const applied = def.key === "fuel_rate" ? rates.fuel : rates.tyre;
  return `${base}% → ${applied}%`;
}
