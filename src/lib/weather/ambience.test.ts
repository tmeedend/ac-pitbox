// The ambience banner of the Conditions block (SESSION§3.3): the rules that
// turn a weather, an hour, a wind and a season into what is drawn.
import { describe, expect, it } from "vitest";

import { WEATHER_IDS } from "$lib/launch/weatherIntents";
import { CONDITION_CHOICES } from "./plans";
import { ambienceOf, daylightAt, driftOf, glowAt, moonPhase, nightProgress, planSpans, realSky, scenesFor, skyOf } from "./ambience";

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

describe("moonPhase", () => {
  it("follows the calendar, and today without a date", () => {
    const p = moonPhase("2024-01-11");
    expect(Math.min(p, 1 - p), "new moon").toBeLessThan(0.04);
    expect(moonPhase("2024-01-18"), "first quarter").toBeCloseTo(0.25, 1);
    expect(moonPhase(null, Date.UTC(2024, 0, 25))).toBeCloseTo(0.5, 1);
    expect(moonPhase("not a date", Date.UTC(2024, 0, 25)), "unreadable falls back to now").toBeCloseTo(0.5, 1);
  });
});

describe("nightProgress", () => {
  it("runs from sunset to sunrise across midnight, and is null by day", () => {
    expect(nightProgress(19, SUN)).toBe(0);
    expect(nightProgress(1, SUN)).toBeCloseTo(0.5);
    expect(nightProgress(13, SUN)).toBeNull();
  });
});

describe("scenesFor", () => {
  const around = { sun: SUN, windKmh: 0, windDeg: 0, season: "" as const, airC: 20 };

  it("draws one scene for a condition or a single slot, a column per slot otherwise", () => {
    expect(scenesFor({ condition: "rain" }, 13, around)).toHaveLength(1);
    expect(scenesFor({ slots: [{ condition: "rain", duration_min: 10 }] }, 13, around)[0].ambience.precip).toBe("rain");
    const two = scenesFor(
      { slots: [{ condition: "clear", duration_min: 10 }, { condition: "rain", duration_min: 10 }] },
      13,
      around,
    );
    expect(two.map((s) => s.ambience.precip)).toEqual(["none", "rain"]);
  });

  it("falls back to a lightly clouded sky for a plan without slots", () => {
    expect(scenesFor({ slots: [] }, 13, around)[0].ambience.clouds).toBe(scenesFor({ condition: "few_clouds" }, 13, around)[0].ambience.clouds);
  });
});

describe("planSpans", () => {
  it("gives each slot a width in proportion to its length and the hour it starts at", () => {
    const spans = planSpans(
      [
        { condition: "clear", duration_min: 30 },
        { condition: "rain", duration_min: 90 },
      ],
      23.5,
    );
    expect(spans.map((s) => [s.from, s.to])).toEqual([
      [0, 0.25],
      [0.25, 1],
    ]);
    expect(spans[1].hour, "wraps past midnight").toBeCloseTo(0);
  });

  it("is empty for a plan without slots", () => {
    expect(planSpans([], 12)).toEqual([]);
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
  it("keeps only a clear night still", () => {
    expect(ambienceOf({ ...base, hour: 1 }).animated, "clear night").toBe(false);
    expect(ambienceOf(base).animated, "the sun breathes").toBe(true);
    expect(ambienceOf({ ...base, hour: 1, condition: "few_clouds" }).animated, "clouds drift at night").toBe(true);
  });

  it("puts the sun high at noon, low at its ends, and nowhere at night", () => {
    const noon = ambienceOf(base).sunDisc;
    const evening = ambienceOf({ ...base, hour: 18.5 }).sunDisc;
    expect(noon?.x).toBeCloseTo(0.5, 1);
    expect(evening!.y, "lower in the evening").toBeGreaterThan(noon!.y);
    expect(evening!.x, "further right in the evening").toBeGreaterThan(noon!.x);
    expect(ambienceOf({ ...base, hour: 23 }).sunDisc).toBeNull();
  });

  it("hides the sun behind an overcast sky and adds clouds with the cover", () => {
    expect(ambienceOf({ ...base, condition: "overcast" }).sunDisc).toBeNull();
    expect(ambienceOf(base).clouds, "clear").toBe(0);
    const few = ambienceOf({ ...base, condition: "few_clouds" }).clouds;
    expect(few).toBeGreaterThan(0);
    expect(ambienceOf({ ...base, condition: "overcast" }).clouds).toBeGreaterThan(few);
  });

  it("animates rain, a storm and fog", () => {
    expect(ambienceOf({ ...base, condition: "rain" }).animated).toBe(true);
    expect(ambienceOf({ ...base, condition: "storm" }).lightning).toBe(true);
    expect(ambienceOf({ ...base, condition: "fog" }).animated).toBe(true);
  });

  it("shows stars on a clear night, fewer through clouds, none by day", () => {
    expect(ambienceOf({ ...base, hour: 1 }).stars, "clear night").toBe(1);
    expect(ambienceOf({ ...base, hour: 1, condition: "few_clouds" }).stars, "dimmed").toBeLessThan(1);
    expect(ambienceOf({ ...base, hour: 1, condition: "overcast" }).stars, "overcast").toBe(0);
    expect(ambienceOf({ ...base, hour: 13 }).stars, "noon").toBe(0);
  });

  it("puts the moon in the night sky at its phase, never by day or overcast", () => {
    const fullMoon = { ...base, hour: 1, date: "2024-01-25" };
    expect(ambienceOf(fullMoon).moon?.phase, "25 January 2024 was a full moon").toBeCloseTo(0.5, 1);
    expect(ambienceOf({ ...fullMoon, hour: 13 }).moon, "noon").toBeNull();
    expect(ambienceOf({ ...fullMoon, condition: "overcast" }).moon, "overcast").toBeNull();
    expect(ambienceOf({ ...fullMoon, date: "2024-01-11" }).moon, "new moon, 11 January 2024").toBeNull();
  });

  it("lets clouds swallow the sunset", () => {
    const clear = ambienceOf({ ...base, hour: 19 });
    const grey = ambienceOf({ ...base, hour: 19, condition: "overcast" });
    expect(grey.glow).toBeLessThan(clear.glow);
  });
});

describe("realSky", () => {
  // METEO§14, CHAMP§5.5: before the start, the sky is the one of the start;
  // the rest of the plan shows only once asked for.
  const slots = [
    { condition: "clear", duration_min: 20 },
    { condition: "rain", duration_min: 40 },
  ];
  it("shows only the start until the plan is shown", () => {
    expect(realSky(slots, false)).toEqual({ condition: "clear" });
  });
  it("shows every slot once asked", () => {
    expect(realSky(slots, true)).toEqual({ slots });
  });
  it("has nothing to show without a slot", () => {
    expect(realSky(null, true)).toBeNull();
    expect(realSky([], false)).toBeNull();
  });
});
