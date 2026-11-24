import { describe, expect, it } from "vitest";
import type { Championship } from "./championship";
import { generatorOf } from "./generator";

const champ = (generator: unknown): Championship =>
  ({
    entries: [{ id: "me", is_player: true, car_id: "gpl_lotus", skin: "5" }],
    generator,
  }) as Championship;

describe("the generator a season keeps", () => {
  // CHAMP§7.1, CHAMP§11.6: Content Manager's raceGridData, read as far as it maps.
  it("reads Content Manager's generator", () => {
    const g = generatorOf(champ({ ModeId: "same_brand_class", OpponentsNumber: 19, CarIds: ["a"] }));
    expect(g.mode).toEqual({ type: "same_brand_class" });
    expect(g.opponents).toBe(19);
    expect(g.player_car).toBe("gpl_lotus");
    expect(generatorOf(champ({ ModeId: "manual", CarIds: ["a", "b"] })).mode).toEqual({
      type: "manual",
      car_ids: ["a", "b"],
    });
  });

  it("keeps its own once saved, and starts from the player's car without one", () => {
    const own = generatorOf(champ({ mode: { type: "same_category" }, opponents: 5 }));
    expect(own.mode).toEqual({ type: "same_category" });
    expect(own.opponents).toBe(5);
    expect(generatorOf(champ(null)).mode).toEqual({ type: "same_car" });
  });
});
