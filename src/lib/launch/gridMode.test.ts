import { describe, expect, it } from "vitest";
import type { Opponent } from "$lib/launch/opponent";
import { gridAlert, gridModeOf, isAuto, modeAfter, onPoolChange, outsidePool, poolNotice, withoutOutside } from "./gridMode";

const opp = (car_id: string): Opponent => ({
  car_id,
  ai_level: null,
  aggression: null,
  car_skin: null,
  driver_name: null,
  nationality: null,
  ballast: 0,
  restrictor: 0,
});

describe("gridModeOf", () => {
  // A session or a preset saved before the mode existed holds a grid someone
  // built: it must not be redrawn on the next pool change.
  it("reads an old file, which has no mode, as MANUAL", () => {
    const oldPreset: { grid_filters: string; grid_auto?: boolean } = { grid_filters: "#gt3" };
    expect(gridModeOf(oldPreset.grid_auto)).toBe("manual");
  });
  it("reads what the file says when it says it", () => {
    expect(gridModeOf(true)).toBe("auto");
    expect(gridModeOf(false)).toBe("manual");
    expect(isAuto("auto")).toBe(true);
    expect(isAuto("manual")).toBe(false);
  });
});

describe("modeAfter", () => {
  it("passes to MANUAL on any edit of a row, from either state", () => {
    expect(modeAfter("auto", "edit")).toBe("manual");
    expect(modeAfter("manual", "edit")).toBe("manual");
  });
  it("returns to AUTO on a draw, which throws the user's grid away on purpose", () => {
    expect(modeAfter("manual", "draw")).toBe("auto");
    expect(modeAfter("auto", "draw")).toBe("auto");
  });
  it("never changes by a change of the pool alone", () => {
    expect(modeAfter("auto", "poolChange")).toBe("auto");
    expect(modeAfter("manual", "poolChange")).toBe("manual");
  });
});

describe("onPoolChange", () => {
  it("redraws an AUTO grid", () => {
    expect(onPoolChange("auto", 12)).toBe("redraw");
  });
  it("leaves a MANUAL grid alone, whatever the pool becomes", () => {
    expect(onPoolChange("manual", 12)).toBe("keep");
    expect(onPoolChange("manual", 0)).toBe("keep");
  });
  it("keeps an AUTO grid when the pool is empty: nothing to draw from", () => {
    expect(onPoolChange("auto", 0)).toBe("keep");
  });
});

describe("outsidePool", () => {
  const pool = new Set(["a", "b"]);
  it("lists the rows whose car left the pool", () => {
    expect(outsidePool([opp("a"), opp("c"), opp("b"), opp("c")], pool)).toEqual([1, 3]);
  });
  it("finds nothing when every row is in the pool", () => {
    expect(outsidePool([opp("a"), opp("b")], pool)).toEqual([]);
  });
  it("marks every row against an empty pool", () => {
    expect(outsidePool([opp("a")], new Set())).toEqual([0]);
  });
  it("removes exactly those rows and keeps the order of the others", () => {
    expect(withoutOutside([opp("a"), opp("c"), opp("b")], pool).map((o) => o.car_id)).toEqual(["a", "b"]);
  });
});

describe("poolNotice", () => {
  it("says nothing when the pool covers the grid", () => {
    expect(poolNotice(4, 4)).toBeNull();
    expect(poolNotice(30, 4)).toBeNull();
  });
  it("calls a one-car pool a one-make race, not a warning", () => {
    expect(poolNotice(1, 4)).toEqual({ kind: "oneMake", count: 4 });
  });
  it("says nothing of a one-car pool for a grid of one", () => {
    expect(poolNotice(1, 1)).toBeNull();
    expect(poolNotice(1, 0)).toBeNull();
  });
  it("informs on a pool between one car and the grid size", () => {
    expect(poolNotice(3, 8)).toEqual({ kind: "thin", pool: 3 });
  });
  it("keeps the empty pool apart: nothing can be drawn from it", () => {
    expect(poolNotice(0, 4)).toEqual({ kind: "empty" });
    expect(poolNotice(0, 0)).toEqual({ kind: "empty" });
  });
});

describe("gridAlert", () => {
  const ok = { hasGrid: true, poolCount: 5, duplicateDrivers: false, mode: "auto" as const, outsideCount: 0 };
  it("is quiet for a healthy grid", () => {
    expect(gridAlert(ok)).toBe(false);
  });
  it("is not raised by a pool smaller than the grid: one-make is a use case", () => {
    expect(gridAlert({ ...ok, poolCount: 1 })).toBe(false);
  });
  it("is raised by an empty pool and by duplicate drivers", () => {
    expect(gridAlert({ ...ok, poolCount: 0 })).toBe(true);
    expect(gridAlert({ ...ok, duplicateDrivers: true })).toBe(true);
  });
  it("is raised by rows outside the pool of a MANUAL grid only", () => {
    expect(gridAlert({ ...ok, mode: "manual", outsideCount: 2 })).toBe(true);
    expect(gridAlert({ ...ok, mode: "auto", outsideCount: 2 }), "an AUTO grid is redrawn, not flagged").toBe(false);
  });
  it("is never raised on a type with no grid", () => {
    expect(gridAlert({ ...ok, hasGrid: false, poolCount: 0 })).toBe(false);
  });
});
