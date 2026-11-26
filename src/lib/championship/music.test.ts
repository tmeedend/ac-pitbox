import { describe, expect, it } from "vitest";
import { sourcesOf, withMoment, withoutHint } from "./music";

const hint = { kind: "file" as const, name: "x", title: null, artist: null, album: null, tracks: null, steam: null, link: null };

describe("a championship's music (CHAMP§14.6)", () => {
  it("reads its sources, nothing from an older season", () => {
    expect(sourcesOf(null)).toEqual({ season: null, race_day: null, result: null, title: null });
    expect(sourcesOf({ season: { source: "D:/m", hint: null } }).season).toBe("D:/m");
  });

  // §16.10: choosing a source answers the suggestion; going back to the
  // settings keeps it.
  it("drops a suggestion once a source is chosen, and on dismissal", () => {
    const imported = { season: { source: null, hint } };
    expect(withMoment(imported, "season", "D:/m").season).toEqual({ source: "D:/m", hint: null });
    expect(withMoment(imported, "season", null).season?.hint).toEqual(hint);
    expect(withoutHint(imported, "season").season).toEqual({ source: null, hint: null });
  });
});
