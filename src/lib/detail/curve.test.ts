import { describe, expect, it } from "vitest";
import { curvePath, niceMax, valueAt } from "./curve";

describe("engine curve", () => {
  it("ends an axis on a round number, never below the maximum", () => {
    expect([0, 7, 510, 777, 1000, 8250, 17950].map(niceMax)).toEqual([1, 8, 600, 800, 1000, 10000, 20000]);
  });
  it("puts the origin at the lower left and the maximum at the upper right", () => {
    const box = { left: 10, bottom: 100, width: 200, height: 80 };
    expect(curvePath([[0, 0], [50, 20]], { x: 50, y: 20 }, box)).toBe("M10.0,100.0 L210.0,20.0");
  });
  it("draws nothing from a single point", () => {
    expect(curvePath([[1, 1]], { x: 1, y: 1 }, { left: 0, bottom: 1, width: 1, height: 1 })).toBe("");
  });
  it("reads between two points, and nothing past the ends", () => {
    const curve: [number, number][] = [[1000, 100], [2000, 200], [4000, 100]];
    expect([1000, 1500, 3000, 4000].map((x) => valueAt(curve, x))).toEqual([100, 150, 150, 100]);
    expect([500, 4500].map((x) => valueAt(curve, x))).toEqual([null, null]);
  });
});
