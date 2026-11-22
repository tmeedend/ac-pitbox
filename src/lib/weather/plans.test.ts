import { describe, expect, it } from "vitest";

import { conditionOfTile, conditionTone, equalisedDuration, hasUnequalDurations, totalMinutes } from "./plans";
import type { WeatherSlot } from "./weather";

const slot = (duration_min: number): WeatherSlot => ({ condition: "clear", duration_min });

describe("weather plans", () => {
  it("switching from a simple tile keeps its weather as the first slot (METEO§9)", () => {
    expect(conditionOfTile("overcast")).toBe("overcast_clouds");
    expect(conditionOfTile("storm")).toBe("thunderstorm");
    expect(conditionOfTile("unknown_tile")).toBe("clear");
  });

  it("equalising keeps the total and stays within base-schedule's 1–30 minutes (METEO§10.1)", () => {
    expect(equalisedDuration([slot(20), slot(10), slot(12), slot(18)])).toBe(15);
    expect(equalisedDuration([slot(60), slot(60)])).toBe(30);
    expect(equalisedDuration([])).toBe(1);
  });

  it("only equal durations are playable", () => {
    expect(hasUnequalDurations([slot(10), slot(10)])).toBe(false);
    expect(hasUnequalDurations([slot(10), slot(12)])).toBe(true);
  });

  it("a generated plan has no total, explicit slots add up", () => {
    expect(totalMinutes({ fixed: [slot(20), slot(25)] })).toBe(45);
    expect(totalMinutes({ generated: { intent: "wet", volatility: 0.5, target_duration_min: null } })).toBeNull();
  });

  it("rain, snow and drizzle are drawn wet; clouds and fog are not", () => {
    expect(conditionTone("light_drizzle")).toBe("wet");
    expect(conditionTone("snow")).toBe("wet");
    expect(conditionTone("overcast_clouds")).toBe("cloud");
    expect(conditionTone("fog")).toBe("cloud");
    expect(conditionTone("clear")).toBe("dry");
  });
});
