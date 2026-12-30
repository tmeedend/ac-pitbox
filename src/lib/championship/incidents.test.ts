import { describe, expect, it } from "vitest";
import type { Incident } from "./championship";
import { incidentRows } from "./incidents";

const touch = (a: string, b: string, time_ms: number, session = 2): Incident => ({
  session,
  kind: "sprint_race",
  lap: 1,
  time_ms,
  entries: [a, b],
  speed_kmh: 20,
});
const said = (rows: ReturnType<typeof incidentRows>["mine"]) => rows.map((r) => [...r.entries, r.count, r.incident.time_ms]);

describe("the incidents of a launch (DISC§7.3)", () => {
  it("puts the player's first, themself named first, and those between AI drivers apart", () => {
    const { mine, others } = incidentRows([touch("a", "b", 1), touch("b", "me", 2), touch("me", "a", 3)], "me");
    expect(said(mine)).toEqual([
      ["me", "b", 1, 2],
      ["me", "a", 1, 3],
    ]);
    expect(said(others)).toEqual([["a", "b", 1, 1]]);
  });

  it("makes one line of the same two cars, whichever noted it, at its first moment", () => {
    const { mine } = incidentRows([touch("a", "me", 9), touch("me", "a", 5), touch("a", "me", 7)], "me");
    expect(said(mine)).toEqual([["me", "a", 3, 5]]);
  });

  it("keeps two sessions of a launch apart: a penalty goes to one", () => {
    expect(said(incidentRows([touch("a", "b", 1, 1), touch("a", "b", 1, 2)], null).others)).toHaveLength(2);
  });
});
