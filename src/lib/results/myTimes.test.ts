import { describe, expect, it } from "vitest";
import { timeGroups } from "./myTimes";
import type { ComboTimes } from "./results";

const row = (over: Partial<ComboTimes>): ComboTimes => ({
  car_id: "car",
  car_name: "Car",
  track_id: "monza",
  track_name: "Monza",
  track_layout: null,
  best_lap_ms: 100_000,
  best_at: 0,
  last_at: 0,
  sessions: 1,
  ...over,
});
const names = { ring: { gp: "Grand Prix", nos: "Nordschleife" } };

describe("the best times of a sheet", () => {
  it("lists a car's tracks with the latest driven first", () => {
    const groups = timeGroups([row({ track_id: "a", last_at: 1 }), row({ track_id: "b", last_at: 2 })], true, {});
    expect(groups.map((g) => g.rows.map((r) => r.track_id))).toEqual([["b", "a"]]);
  });

  it("groups a track's cars by layout, the fastest first and those without a lap last", () => {
    const rows = [
      row({ track_id: "ring", track_layout: "gp", car_id: "none", best_lap_ms: null }),
      row({ track_id: "ring", track_layout: "gp", car_id: "slow", best_lap_ms: 2 }),
      row({ track_id: "ring", track_layout: "gp", car_id: "fast", best_lap_ms: 1 }),
      row({ track_id: "ring", track_layout: "nos" }),
    ];
    const groups = timeGroups(rows, false, names);
    expect(groups.map((g) => g.layout)).toEqual(["Grand Prix", "Nordschleife"]);
    expect(groups[0].rows.map((r) => r.car_id)).toEqual(["fast", "slow", "none"]);
  });

  it("gives no heading to a track driven on one layout", () => {
    expect(timeGroups([row({ track_layout: "gp" })], false, names)[0].layout).toBeNull();
  });

  it("searches the layout's name as well as the track's", () => {
    const rows = [row({ track_id: "ring", track_name: "Ring", track_layout: "nos" }), row({})];
    expect(timeGroups(rows, true, names, "nordsch").flatMap((g) => g.rows)).toHaveLength(1);
    expect(timeGroups(rows, true, names, " MONZA ").flatMap((g) => g.rows)).toHaveLength(1);
    expect(timeGroups(rows, true, names, "spa"), "nothing found is an empty list").toEqual([]);
  });
});
