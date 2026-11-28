import { describe, expect, it } from "vitest";

import { seasonOfDate } from "./setupRules";

describe("seasonOfDate", () => {
  // METEO§9.1: in Live, the season tile lit is the one of the track's real date.
  it("names the season of a date by its month", () => {
    expect(seasonOfDate("2026-11-28")).toBe("autumn");
    expect(seasonOfDate("2026-12-01")).toBe("winter");
    expect(seasonOfDate("2027-02-28")).toBe("winter");
    expect(seasonOfDate("2026-03-01")).toBe("spring");
    expect(seasonOfDate("2026-07-15")).toBe("summer");
  });

  it("gives no season for a date that does not read", () => {
    expect(seasonOfDate(null)).toBe("");
    expect(seasonOfDate("not a date")).toBe("");
  });
});
