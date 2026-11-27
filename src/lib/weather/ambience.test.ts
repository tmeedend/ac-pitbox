// The ambience banner of the Conditions block (SESSION§3.3): the rules that
// turn a weather, an hour, a wind and a season into what is drawn.
import { describe, expect, it } from "vitest";

import { WEATHER_IDS } from "$lib/launch/weatherIntents";
import { CONDITION_CHOICES } from "./plans";
import { ambienceOf, daylightAt, driftOf, glowAt, skyOf } from "./ambience";

const SUN = { sunrise: 7, sunset: 19, dawn: 6.5, dusk: 19.5, polarNight: false };
const base = { condition: "clear", hour: 13, sun: SUN, windKmh: 0, windDeg: 0, season: "" as const, airC: 20 };

describe("skyOf", () => {
  it("knows every tile and every condition a plan can pick", () => {
    for (const id of [...WEATHER_IDS, ...CONDITION_CHOICES]) {
      expect(skyOf(id), `${id} has a sky of its own`).not.toEqual(skyOf("an_unknown_condition"));
    }
  });

  it("makes only a freezing winter rain fall as snow", () => {
    expect(skyOf("rain", "winter", 0).precip, "winter at 0 °C").toBe("snow");
    expect(skyOf("rain", "winter", 8).precip, "mild winter rain stays rain").toBe("rain");
    expect(skyOf("rain", "summer", 0).precip, "only winter turns it").toBe("rain");
  });
});

describe("daylightAt", () => {
  it("is full at noon, dark at midnight and dim at sunrise", () => {
    expect(daylightAt(13, SUN)).toBe(1);
    expect(daylightAt(0, SUN)).toBe(0);
    expect(daylightAt(7, SUN)).toBeCloseTo(0.35);
  });

  it("follows a day that spans midnight", () => {
    const north = { sunrise: 1.5, sunset: 23.6, dawn: 1, dusk: 0.1, polarNight: false };
    expect(daylightAt(12, north), "midday").toBe(1);
    expect(daylightAt(0.6, north), "the short night").toBeLessThan(0.35);
  });

  it("stays dark in polar night and bright under the midnight sun", () => {
    expect(daylightAt(12, { sunrise: null, sunset: null, dawn: null, dusk: null, polarNight: true })).toBe(0);
    expect(daylightAt(0, { sunrise: null, sunset: null, dawn: null, dusk: null, polarNight: false })).toBe(1);
  });
});

describe("glowAt", () => {
  it("peaks at sunset and is gone at noon", () => {
    expect(glowAt(19, SUN)).toBe(1);
    expect(glowAt(13, SUN)).toBe(0);
  });
});

describe("driftOf", () => {
  it("pushes to the right with a west wind, and not at all without wind", () => {
    expect(driftOf(30, 270)).toBeCloseTo(0.5);
    expect(driftOf(30, 90)).toBeCloseTo(-0.5);
    expect(driftOf(0, 270)).toBe(0);
    expect(driftOf(200, 270), "capped").toBe(1);
  });
});

describe("ambienceOf", () => {
  it("does not animate a calm sunny sky", () => {
    expect(ambienceOf(base).animated).toBe(false);
  });

  it("animates rain, a storm and fog", () => {
    expect(ambienceOf({ ...base, condition: "rain" }).animated).toBe(true);
    expect(ambienceOf({ ...base, condition: "storm" }).lightning).toBe(true);
    expect(ambienceOf({ ...base, condition: "fog" }).animated).toBe(true);
  });

  it("shows stars only on a clear night", () => {
    expect(ambienceOf({ ...base, hour: 1 }).stars).toBe(true);
    expect(ambienceOf({ ...base, hour: 1, condition: "overcast" }).stars).toBe(false);
    expect(ambienceOf({ ...base, hour: 13 }).stars).toBe(false);
  });

  it("lets clouds swallow the sunset", () => {
    const clear = ambienceOf({ ...base, hour: 19 });
    const grey = ambienceOf({ ...base, hour: 19, condition: "overcast" });
    expect(grey.glow).toBeLessThan(clear.glow);
  });
});
