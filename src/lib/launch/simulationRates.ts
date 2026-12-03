// The three rates of the simulation (SESSION§3.3) - damage, fuel, tyre wear -
// as both the session screen and a championship's conditions set them
// (CHAMP§5.3). One list, so the two screens cannot drift on a label, a bound
// or which rates follow the time multiplier.
import { FUEL_MAX, WEAR_MAX } from "./wearRates";

export type RateKey = "damage" | "fuel_rate" | "tyre_wear";

export interface RateDef {
  key: RateKey;
  /** i18n key of the label. */
  label: string;
  max: number;
  /** Multiplied by the time multiplier when the rates follow it. */
  follows: boolean;
}

/** The game's normal rate, which a double-click on any of the three puts
 * back: 100 % is real-life wear, consumption and damage. */
export const RATE_NORMAL = 100;

export const SIMULATION_RATES: readonly RateDef[] = [
  { key: "damage", label: "launch.damageLabel", max: 100, follows: false },
  { key: "fuel_rate", label: "launch.fuelLabel", max: 200, follows: true },
  { key: "tyre_wear", label: "launch.tyreLabel", max: 200, follows: true },
];

/** What a rate reads beside its slider: the base, and what the game gets
 * when the time multiplier (`factor`, from `appliedRates`) changes it. From
 * the base given and not from the saved one, so a slider being dragged reads
 * true. */
export function rateDisplay(def: RateDef, base: number, factor: number): string {
  if (!def.follows || factor <= 1) return `${base}%`;
  const cap = def.key === "fuel_rate" ? FUEL_MAX : WEAR_MAX;
  return `${base}% → ${Math.min(base * factor, cap)}%`;
}
