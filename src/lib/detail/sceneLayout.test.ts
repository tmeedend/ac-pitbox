import { describe, expect, it } from "vitest";
import { freeArea, pictureHeight, sceneLayout, type Rect } from "./sceneLayout";

const scene = { left: 0, top: 0, right: 1600, bottom: 800 };
const grid = { left: 1350, top: 0, right: 1600, bottom: 800 };
const car = { ratio: 16 / 9, widest: Infinity, under: 100 };
const centre = (r: Rect) => ({ x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2 });
const overlap = (a: Rect, b: Rect) => a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top;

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
  it("never runs under a block, whichever corner it is in", () => {
    const blocks = [{ left: 0, top: 0, right: 500, bottom: 200 }, grid, { left: 0, top: 760, right: 150, bottom: 800 }];
    const r = freeArea(scene, blocks, car)!;
    expect(blocks.filter((b) => overlap(b, r))).toEqual([]);
  });
  it("is nothing when the blocks cover the scene", () => {
    expect(freeArea(scene, [scene], car)).toBeNull();
  });
});

describe("the layout of the scene", () => {
  const picture = { ratio: 16 / 9, widest: Infinity, framed: true };
  const name = { left: 0, top: 0, right: 520, bottom: 160 };
  const column = { left: 0, top: 160, right: 440, bottom: 740 };
  const skins = { left: 1350, top: 0, right: 1600, bottom: 300 };
  const at = (text: number, blocks = [name, skins]) => sceneLayout(scene, blocks, picture, text, column);

  it("puts a real description at the left when there is the width for it", () => {
    const l = at(1200);
    expect(l.beside).toBe(true);
    expect(l.words.left, "under the name").toBe(column.left);
    expect(l.words.bottom, "no lower than the picture").toBeLessThanOrEqual(l.picture.bottom);
    expect(l.lines, "as many lines as the column holds").toBeGreaterThan(20);
    expect([name, skins, column].filter((b) => overlap(b, l.picture))).toEqual([]);
  });
  it("lets the description down to the controls beside a car in 3D, which has no edge", () => {
    const l = sceneLayout(scene, [name, skins], { ...picture, framed: false }, 1200, column);
    expect(l.words).toEqual(column);
    expect(l.whole, "a text that holds keeps no line for Read more").toBeGreaterThan(l.lines);
  });
  it("centres the picture in the scene when the description is short or missing", () => {
    for (const text of [0, 60]) {
      const l = at(text);
      expect(l.beside).toBe(false);
      expect(centre(l.picture).x, `${text} characters`).toBe(800);
    }
  });
  it("puts the description under the picture in a narrow window", () => {
    const within = { left: 0, top: 0, right: 820, bottom: 900 };
    const blocks = [
      { left: 0, top: 0, right: 420, bottom: 200 },
      { left: 580, top: 0, right: 820, bottom: 260 },
    ];
    const l = sceneLayout(within, blocks, picture, 1200, { left: 0, top: 200, right: 300, bottom: 840 });
    expect(l.beside).toBe(false);
    expect(l.lines, "the height the picture leaves goes to the text").toBeGreaterThan(2);
  });
  it("brings the picture as near to mid-height as the name allows", () => {
    const wide = { left: 0, top: 0, right: 1200, bottom: 160 };
    const small = { ...picture, widest: 800 };
    const l = sceneLayout(scene, [wide], small, 0, column);
    expect(l.picture.top, "450 high: centred at 400, it clears the name").toBe(175);
    const taller = sceneLayout(scene, [{ ...wide, bottom: 250 }], small, 0, column);
    expect(taller.picture.top).toBe(250);
  });
  it("leaves the middle when standing there would cost the picture too much", () => {
    const within = { left: 0, top: 0, right: 820, bottom: 500 };
    const l = sceneLayout(within, [{ left: 580, top: 0, right: 820, bottom: 320 }], picture, 0, column);
    expect(pictureHeight(l.picture, { ...picture, under: 0 })).toBeGreaterThan(300);
  });
});
