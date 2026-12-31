import { describe, expect, it } from "vitest";

import { changeMoment, type ClockAside, type ClockMoment, type SessionClock } from "./realClock";

const chosen: SessionClock = { time_hours: 14, season_date: "2026-07-15" };
const real: SessionClock = { time_hours: 11.4, season_date: "2026-12-31" };

/** Goes through the moments in turn; `written` is what each one writes into
 * the session once entered. */
function walk(steps: [ClockMoment, Partial<SessionClock>?][]): SessionClock {
  let from: ClockMoment = "own";
  let clock = chosen;
  let aside: ClockAside = {};
  for (const [to, written] of steps) {
    ({ clock, aside } = changeMoment(from, to, clock, aside));
    clock = { ...clock, ...written };
    from = to;
  }
  return clock;
}

describe("changeMoment", () => {
  it("gives the hour and the date back when real weather is left from now", () => {
    expect(walk([["now", real], ["own"]])).toEqual(chosen);
  });

  it("gives the hour back on a past day, and the date only once real weather is left", () => {
    expect(walk([["now", real], ["past", { season_date: "1998-08-29" }]])).toEqual({
      time_hours: 14,
      season_date: "1998-08-29",
    });
    expect(walk([["now", real], ["past", { season_date: "1998-08-29" }], ["own"]])).toEqual(chosen);
  });

  it("keeps an hour the player picked on a past day", () => {
    expect(walk([["now", real], ["past", { time_hours: 16 }], ["own"]]).time_hours).toBe(16);
    expect(walk([["past", { time_hours: 16 }], ["now", real], ["past"]]).time_hours).toBe(16);
  });

  it("gives back no date as no date, not as the real one", () => {
    const undated = { time_hours: 14, season_date: null };
    const { aside } = changeMoment("own", "now", undated, {});
    expect(changeMoment("now", "own", real, aside).clock).toEqual(undated);
  });

  it("changes nothing when the moment stays the same", () => {
    expect(walk([["now", real], ["now"]])).toEqual(real);
  });
});
