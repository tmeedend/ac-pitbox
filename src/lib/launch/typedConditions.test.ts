import { describe, expect, it } from "vitest";

import type { RaceSetup } from "./launch";
import { loadedOver, typedBySession } from "./typedConditions";

const saved = (patch: Partial<RaceSetup> = {}) =>
  ({ ambient_c: 31, road_c: 44, wind_speed_kmh: 12, wind_direction_deg: 90, ...patch }) as RaceSetup;
const live = { provider: "open_weather", real_temperature: true, real_wind: true, real_rain: true } as const;
const temps = { ambient_c: 31, road_c: 44 };
const wind = { wind_speed_kmh: 12, wind_direction_deg: 90 };

describe("loadedOver", () => {
  const plan: RaceSetup["weather_plan"] = { id: "p", last_known_name: "Rain", seed: "fresh" };

  it("does not leave the last session's plan or real weather to one that names none", () => {
    const now = loadedOver(saved({ weather_plan: plan, weather_live: live, time_multiplier: 4 }), { ambient_c: 14 });
    expect([now.weather_plan, now.weather_live, now.time_multiplier]).toEqual([null, null, null]);
    expect(now.ambient_c).toBe(14);
  });

  it("keeps the plan the session was saved with", () => {
    expect(loadedOver(saved(), { weather_plan: plan }).weather_plan).toEqual(plan);
  });
});

describe("typedBySession", () => {
  it("holds a loaded session to the air, track and wind it was saved with", () => {
    expect(typedBySession(saved())).toEqual({ temps, wind });
  });

  it("does not take what the real weather wrote for a choice of the player", () => {
    expect(typedBySession(saved({ weather_live: live }))).toEqual({ temps: null, wind: null });
    expect(typedBySession(saved({ weather_archive: {} as RaceSetup["weather_archive"] }))).toEqual({
      temps: null,
      wind: null,
    });
  });

  it("keeps what a switch of the real weather left to the player", () => {
    expect(typedBySession(saved({ weather_live: { ...live, real_wind: false } }))).toEqual({ temps: null, wind });
  });
});
