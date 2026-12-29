import { describe, expect, it } from "vitest";
import { fitScene, freeArea, LEAST_HEIGHT, pictureHeight, sceneLayout, type Rect } from "./sceneLayout";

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
  const words = (length: number) => "x".repeat(length);
  const picture = { ratio: 16 / 9, widest: Infinity, framed: true };
  const name = { left: 0, top: 0, right: 520, bottom: 160 };
  const column = { left: 0, top: 160, right: 440, bottom: 740 };
  const skins = { left: 1350, top: 0, right: 1600, bottom: 300 };
  const at = (text: string, blocks = [name, skins]) => sceneLayout(scene, blocks, picture, text, column);

  it("puts a real description at the left when there is the width for it", () => {
    const l = at(words(1200));
    expect(l.beside).toBe(true);
    expect(l.words.left, "under the name").toBe(column.left);
    expect(l.words.bottom, "no lower than the picture").toBeLessThanOrEqual(l.picture.bottom);
    expect(l.lines, "as many lines as the column holds").toBeGreaterThan(20);
    expect([name, skins, column].filter((b) => overlap(b, l.picture))).toEqual([]);
  });
  it("puts the picture beside a description level with the controls, not above them", () => {
    const controls = { left: 0, top: 740, right: 320, bottom: 800 };
    expect(at(words(1200), [name, skins, controls]).picture.bottom).toBe(800);
  });
  it("lets the description down to the controls beside a car in 3D, which has no edge", () => {
    const l = sceneLayout(scene, [name, skins], { ...picture, framed: false }, words(1200), column);
    expect(l.words).toEqual(column);
    expect(l.whole, "a text that holds keeps no line for Read more").toBeGreaterThan(l.lines);
  });
  it("centres the picture in the scene when the description is short or missing", () => {
    for (const text of [0, 60]) {
      const l = at(words(text));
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
    const l = sceneLayout(within, blocks, picture, words(1200), { left: 0, top: 200, right: 300, bottom: 840 });
    expect(l.beside).toBe(false);
    expect(l.lines, "the height the picture leaves goes to the text").toBeGreaterThan(2);
  });
  it("brings the picture as near to mid-height as the name allows", () => {
    const wide = { left: 0, top: 0, right: 1200, bottom: 160 };
    const small = { ...picture, widest: 800 };
    const l = sceneLayout(scene, [wide], small, "", column);
    expect(l.picture.top, "450 high: centred at 400, it clears the name").toBe(175);
    const taller = sceneLayout(scene, [{ ...wide, bottom: 250 }], small, "", column);
    expect(taller.picture.top).toBe(250);
  });
  it("leaves the middle when standing there would cost the picture too much", () => {
    const within = { left: 0, top: 0, right: 820, bottom: 500 };
    const l = sceneLayout(within, [{ left: 580, top: 0, right: 820, bottom: 320 }], picture, "", column);
    expect(pictureHeight(l.picture, { ...picture, under: 0 })).toBeGreaterThan(300);
  });
  it("cut by what it does not need, shows the same picture, level with the bottom", () => {
    const high = { ...scene, bottom: 1000 };
    const tall = { ...column, bottom: 940 };
    const side = { ...skins, bottom: 1000 };
    for (const text of ["", words(600)]) {
      const l = sceneLayout(high, [name, side], picture, text, tall);
      expect(l.slack).toBeGreaterThan(0);
      const cut = { ...high, bottom: high.bottom - l.slack };
      const after = sceneLayout(cut, [name, side], picture, text, { ...tall, bottom: tall.bottom - l.slack });
      const seen = (r: Rect) => pictureHeight(r, { ...picture, under: 0 });
      expect(seen(after.picture)).toBeCloseTo(seen(l.picture));
      expect((after.beside ? after.picture : after.words).bottom).toBeCloseTo(cut.bottom);
      expect(after.slack).toBeCloseTo(0);
    }
  });
  it("is as high for a short name as for a long one", () => {
    const slack = (right: number) =>
      sceneLayout({ ...scene, bottom: 1000 }, [{ ...name, right }, skins], picture, words(1200), { ...column, bottom: 940 }).slack;
    expect(slack(200)).toBeCloseTo(slack(1000));
    expect(slack(200)).toBeGreaterThan(0);
  });
  it("keeps the height a long description needs, rather than cut it", () => {
    const short = at(words(600)).slack;
    const long = at(words(1500)).slack;
    expect(long).toBeLessThan(short);
    expect(at(words(5000)).slack).toBe(0);
  });
});

describe("the height of the scene", () => {
  const car3d = { ratio: 16 / 9, widest: Infinity, framed: false };
  const picture = { ...car3d, framed: true };
  const measured = {
    width: 1600,
    drawn: 800,
    full: 800,
    identity: { left: 32, top: 24, right: 500, bottom: 140 },
    commands: { left: 32, top: 740, right: 200, bottom: 776 },
    grid: { left: 1350, top: 24, right: 1568, bottom: 400 },
  };
  const shown = { picture, reference: picture, text: "", has3d: true };

  it("is the same in 3D and not, so that the switch stays under the pointer", () => {
    const flat = fitScene(measured, shown);
    const model = fitScene(measured, { ...shown, picture: car3d });
    expect(model.size).toEqual(flat.size);
  });
  it("is never under the least, in a window too low", () => {
    const low = { ...measured, drawn: LEAST_HEIGHT, full: 200, commands: { left: 32, top: 320, right: 200, bottom: 356 } };
    expect(fitScene(low, shown).size.height).toBe(LEAST_HEIGHT);
  });
  it("does not depend on the height the scene had when measured", () => {
    // The controls hang from the bottom, wherever it was: measured again once
    // resized, the scene must not move a second time.
    const lifted = { left: 32, top: 540, right: 200, bottom: 576 };
    expect(fitScene({ ...measured, drawn: 600, commands: lifted }, shown)).toEqual(fitScene(measured, shown));
  });
  it("keeps the picture clear of every block and their space", () => {
    const { layout } = fitScene(measured, shown);
    const blocks = [measured.identity, measured.commands, measured.grid];
    expect(blocks.filter((b) => overlap(b, layout.picture))).toEqual([]);
  });
});
