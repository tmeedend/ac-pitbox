import { describe, expect, it } from "vitest";
import { appliedRates } from "./wearRates";
import { LIVE_DEFAULTS } from "$lib/weather/weather";

// SESSION§3.3: the rates follow the time multiplier only when asked, and
// never beyond what Content Manager accepts.
describe("appliedRates", () => {
  const base = { tyre_wear: 100, fuel_rate: 100, time_multiplier: 4, wear_follows_time: false, weather_live: null };
  it("leaves the rates alone when they do not follow the time", () => {
    expect(appliedRates(base)).toEqual({ factor: 1, tyre: 100, fuel: 100 });
  });
  it("multiplies them by the time multiplier when they follow it", () => {
    expect(appliedRates({ ...base, wear_follows_time: true })).toEqual({ factor: 4, tyre: 400, fuel: 400 });
  });
  it("bounds tyre wear at ×5, as Content Manager does", () => {
    expect(appliedRates({ ...base, time_multiplier: 8, wear_follows_time: true }).tyre).toBe(500);
    expect(appliedRates({ ...base, time_multiplier: 8, wear_follows_time: true }).fuel).toBe(800);
  });
  it("keeps the real clock's rates under real weather now", () => {
    const live = LIVE_DEFAULTS;
    expect(appliedRates({ ...base, wear_follows_time: true, weather_live: live }).factor).toBe(1);
  });
  it("reads real time without a multiplier", () => {
    expect(appliedRates({ ...base, time_multiplier: null, wear_follows_time: true }).factor).toBe(1);
  });
});
