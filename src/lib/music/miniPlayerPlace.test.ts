import { describe, expect, it } from "vitest";
import { clampBox, MARGIN, parsePlace, placeAfterDrop, placeStyle } from "./miniPlayerPlace";

const VW = 1600;
const VH = 900;
const W = 380;
const H = 250;
const at = (left: number, top: number) => ({ left, top, width: W, height: H });

describe("where the YouTube mini-player is dropped (§16.11)", () => {
  it("sticks to an edge it is dropped near", () => {
    expect(placeAfterDrop(at(15, 300), VW, VH)).toEqual({ x: "left", dx: MARGIN, y: "top", dy: 300 });
    expect(placeAfterDrop(at(600, 10), VW, VH)).toEqual({ x: "left", dx: 600, y: "top", dy: MARGIN });
  });

  it("stays where it is dropped away from the edges", () => {
    expect(placeAfterDrop(at(1000, 200), VW, VH)).toEqual({ x: "right", dx: 220, y: "top", dy: 200 });
  });

  it("goes back to its place when dropped in its corner", () => {
    expect(placeAfterDrop(at(VW - W - 30, VH - H - 25), VW, VH)).toBeNull();
  });

  it("is never dropped off screen", () => {
    expect(clampBox(at(-200, VH), VW, VH)).toMatchObject({ left: 0, top: VH - H });
    expect(placeAfterDrop(at(-500, -500), VW, VH)).toEqual({ x: "left", dx: MARGIN, y: "top", dy: MARGIN });
  });

  it("is written as the edges it is kept by", () => {
    expect(placeStyle({ x: "left", dx: 22, y: "top", dy: 300 })).toBe("left: 22px; top: 300px;");
  });

  it("reads back only a place it wrote", () => {
    const p = { x: "right", dx: 40, y: "top", dy: 80 } as const;
    expect(parsePlace(JSON.stringify(p))).toEqual(p);
    expect(parsePlace(null)).toBeNull();
    expect(parsePlace("not json")).toBeNull();
    expect(parsePlace(JSON.stringify({ x: "middle", dx: 1, y: "top", dy: 1 }))).toBeNull();
    expect(parsePlace(JSON.stringify({ x: "left", dx: -5, y: "top", dy: 1 }))).toBeNull();
  });
});
