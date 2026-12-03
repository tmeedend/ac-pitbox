// The list behind the mouse's back/forward buttons (§7.2bis).
import { describe, expect, it } from "vitest";
import { ScreenHistory, type Screen } from "./screenHistory";

const at = (section: string, openFull: string | null = null): Screen => ({ section, openFull, openPack: null });

describe("ScreenHistory", () => {
  it("records the same screen twice in a row as one entry", () => {
    const h = new ScreenHistory(10);
    h.record(at("cars"));
    h.record(at("cars"));
    expect(h.move(-1), "nothing behind a single entry").toBeNull();
  });

  it("walks back and forward through what was recorded", () => {
    const h = new ScreenHistory(10);
    h.record(at("cars"));
    h.record(at("cars", "a"));
    h.record(at("race"));
    expect(h.move(-1)).toEqual(at("cars", "a"));
    expect(h.move(-1)).toEqual(at("cars"));
    expect(h.move(-1), "start of the list").toBeNull();
    expect(h.move(1)).toEqual(at("cars", "a"));
  });

  it("drops the future when navigating somewhere new after going back", () => {
    const h = new ScreenHistory(10);
    h.record(at("cars"));
    h.record(at("tracks"));
    h.move(-1);
    h.record(at("race"));
    expect(h.move(1), "the old forward entry is gone").toBeNull();
    expect(h.move(-1)).toEqual(at("cars"));
  });

  it("puts the cursor back when a move is refused", () => {
    const h = new ScreenHistory(10);
    h.record(at("cars"));
    h.record(at("settings"));
    h.move(-1);
    h.undo(-1);
    expect(h.move(-1), "still on settings, cars behind").toEqual(at("cars"));
  });

  it("forgets the oldest entries past its size", () => {
    const h = new ScreenHistory(2);
    h.record(at("cars"));
    h.record(at("tracks"));
    h.record(at("race"));
    expect(h.move(-1)).toEqual(at("tracks"));
    expect(h.move(-1), "cars fell off").toBeNull();
  });
});
