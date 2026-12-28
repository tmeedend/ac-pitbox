import { describe, expect, it } from "vitest";
import { freeArea } from "./freeArea";

const scene = { left: 0, top: 0, right: 1600, bottom: 800 };
const grid = { left: 1350, top: 0, right: 1600, bottom: 800 };
const car = { ratio: 16 / 9, widest: Infinity, under: 100 };

describe("the room left to the car or the track", () => {
  it("is the whole scene when nothing is laid over it", () => {
    expect(freeArea(scene, [], car)).toEqual(scene);
  });
  it("stands beside a short name, at full height", () => {
    const name = { left: 0, top: 0, right: 350, bottom: 200 };
    expect(freeArea(scene, [name], car)).toEqual({ left: 350, top: 0, right: 1600, bottom: 800 });
  });
  it("goes under a long name", () => {
    const name = { left: 0, top: 0, right: 1200, bottom: 150 };
    expect(freeArea(scene, [name, grid], car)).toEqual({ left: 0, top: 150, right: 1350, bottom: 800 });
  });
  it("stays at mid-height when a small picture holds beside the name as well as under it", () => {
    const name = { left: 0, top: 0, right: 700, bottom: 200 };
    const r = freeArea(scene, [name], { ...car, widest: 850 });
    expect((r.top + r.bottom) / 2).toBe(400);
  });
  it("never runs under a block, whichever corner it is in", () => {
    const blocks = [{ left: 0, top: 0, right: 500, bottom: 200 }, grid, { left: 0, top: 760, right: 150, bottom: 800 }];
    const r = freeArea(scene, blocks, car);
    for (const t of blocks) {
      expect(t.left < r.right && t.right > r.left && t.top < r.bottom && t.bottom > r.top).toBe(false);
    }
  });
  it("gives the whole scene rather than nothing when the blocks cover it", () => {
    expect(freeArea(scene, [scene], car)).toEqual(scene);
  });
});
