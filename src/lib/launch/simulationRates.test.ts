// What a rate reads beside its slider (SESSION§3.3).
import { describe, expect, it } from "vitest";
import { SIMULATION_RATES, rateDisplay } from "./simulationRates";

const def = (key: string) => SIMULATION_RATES.find((r) => r.key === key)!;

describe("rateDisplay", () => {
  it("shows the base alone when the clock runs at its normal speed", () => {
    expect(rateDisplay(def("fuel_rate"), 100, { factor: 1, fuel: 100, tyre: 100 })).toBe("100%");
  });

  it("shows what the game gets when the rate follows a faster clock", () => {
    expect(rateDisplay(def("fuel_rate"), 100, { factor: 4, fuel: 400, tyre: 300 })).toBe("100% → 400%");
    expect(rateDisplay(def("tyre_wear"), 75, { factor: 4, fuel: 400, tyre: 300 })).toBe("75% → 300%");
  });

  it("never multiplies the damage, which does not follow the clock", () => {
    expect(rateDisplay(def("damage"), 50, { factor: 4, fuel: 400, tyre: 300 })).toBe("50%");
  });
});
