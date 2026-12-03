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

  // §7.2bis: the filters of a library are steps of their own.
  it("makes a change of a screen's own state a step back", () => {
    const h = new ScreenHistory(10);
    h.record(at("cars"));
    h.noteLocal("cars", "index");
    h.noteLocal("cars", "family:gt3");
    expect(h.move(-1), "back to the index").toEqual({ ...at("cars"), local: "index" });
  });

  it("folds a replace into the current step", () => {
    const h = new ScreenHistory(10);
    h.record(at("cars"));
    h.noteLocal("cars", "index");
    h.noteLocal("cars", "q:f");
    h.noteLocal("cars", "q:fe", true);
    expect(h.move(-1)).toEqual({ ...at("cars"), local: "index" });
    expect(h.move(1), "the search as last typed").toEqual({ ...at("cars"), local: "q:fe" });
  });

  it("gives a screen recorded on arrival the state its section last had", () => {
    const h = new ScreenHistory(10);
    h.record(at("cars"));
    h.noteLocal("cars", "family:gt3");
    h.record(at("race"));
    h.record(at("cars"));
    expect(h.localOf("cars")).toBe("family:gt3");
    expect(h.move(-1)).toEqual({ ...at("race"), local: undefined });
    expect(h.move(-1)).toEqual({ ...at("cars"), local: "family:gt3" });
  });

  it("does not record a state noted while another section is shown", () => {
    const h = new ScreenHistory(10);
    h.record(at("race"));
    h.noteLocal("cars", "family:gt3");
    expect(h.move(-1), "no step added").toBeNull();
    expect(h.localOf("cars"), "remembered for the next arrival").toBe("family:gt3");
  });
});
