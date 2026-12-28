import { describe, expect, it } from "vitest";
import { framingDistance, neededRatio, viewIn } from "./framing";

describe("the car framed in a part of the canvas", () => {
  it("fills the canvas when nothing is laid over it", () => {
    expect(viewIn(800, 400, null, 1.7)).toEqual({ x: 0, y: 0, width: 800, height: 400 });
  });
  it("is centred on the free part, a quarter taller, when it is wide enough", () => {
    const free = { left: 0.25, top: 0, right: 1, bottom: 0.5 };
    expect(viewIn(1000, 400, free, 1.7)).toEqual({ x: 250, y: -25, width: 750, height: 250 });
  });
  it("steps back when the free part is too narrow, and stays centred in it", () => {
    const v = viewIn(1000, 1000, { left: 0, top: 0, right: 0.5, bottom: 1 }, 2);
    expect(v).toEqual({ x: 0, y: 375, width: 500, height: 250 });
  });
  it("asks for a wider frame the closer the settings bring the camera", () => {
    const at = (zoom: number) => neededRatio(framingDistance(zoom, 20), 20);
    expect(at(200)).toBeGreaterThan(at(140));
    expect(at(140), "the default framing holds in a 16/9 panel").toBeLessThan(16 / 9);
  });
  it("does not let the lens decide of the car's size", () => {
    expect(framingDistance(140, 40)).toBeLessThan(framingDistance(140, 20));
    const seen = (fov: number) => framingDistance(140, fov) * Math.tan((fov * Math.PI) / 360);
    expect(seen(40)).toBeCloseTo(seen(20));
  });
});
