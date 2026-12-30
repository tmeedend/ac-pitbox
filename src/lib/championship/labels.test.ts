import { describe, expect, it, vi } from "vitest";

// DISC§4.1: the screen says which results count on this calendar, and where
// they were transposed from when it is not the real season's length. The stub
// returns the key with its parameters.
vi.mock("$lib/i18n/index.svelte", () => ({
  i18n: { locale: "en" },
  t: (key: string, params?: Record<string, string | number>) =>
    params ? `${key}(${Object.values(params).join(",")})` : key,
}));
vi.mock("$lib/weather/plans", () => ({ ISSUE_KEYS: {} }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const { transposedText } = await import("./labels");
import type { Ruleset } from "./championship";

const season1988 = { season: 1988, retained: { kind: "best", n: 11, of: 16 } } as Ruleset;

describe("transposedText", () => {
  it("states the rule as it is on the real season's length", () => {
    expect(transposedText(season1988, { kind: "best", n: 11 }, 16)).toBe("championship.retained.best(11,16)");
  });

  it("says where a shorter calendar's count was transposed from", () => {
    expect(transposedText(season1988, { kind: "best", n: 6 }, 8)).toBe(
      "championship.retained.transposed(6,8,11,16,1988)",
    );
  });

  it("says nothing when every result counts", () => {
    const all = { season: 2000, retained: { kind: "all" } } as Ruleset;
    expect(transposedText(all, { kind: "all", dropped: 0 }, 17)).toBeNull();
  });
});

const { calendarDate, outText, rulesetName, realCalendarLabel, sessionName } = await import("./labels");
import type { ChampionshipView, Round } from "./championship";

// DISC§6.6: the American series stop scoring a car, they do not disqualify it.
describe("outText", () => {
  it("never says disqualified a car scored no more", () => {
    expect(outText({ not_scored: true })).toBe("championship.results.notScored");
    expect(outText({ not_scored: false })).toBe("championship.results.dsq");
  });
});

describe("calendarDate", () => {
  it("keeps the day west of Greenwich", () => {
    vi.stubEnv("TZ", "America/New_York");
    expect(calendarDate("2026-03-08")).toBe("Mar 8, 2026");
    vi.unstubAllEnvs();
  });
});

describe("sessionName", () => {
  // CHAMP§14.3: a sprint weekend's two qualifyings are not 1 and 2.
  it("names the sprint's qualifying, the other without a number", () => {
    const kinds = ["practice", "qualifying", "sprint_race", "qualifying", "race"];
    const round = { id: "r", sessions: kinds.map((kind) => ({ kind })) } as unknown as Round;
    const q = { runs: { type: "qualifying" } };
    const view = { rounds: [{ round_id: "r", knockouts: [], grids: [null, null, q, null, q] }] } as unknown as ChampionshipView;
    expect([1, 3].map((r) => sessionName(view, round, r))).toEqual([
      "championship.session.sprintQualifying",
      "championship.session.qualifying",
    ]);
  });
});

describe("rulesetName", () => {
  // DISC§12: a season of the world championship is not a Group C season.
  it("names a world championship season by its own key, a Group C season by Group C's", () => {
    const of = (variant: string) =>
      ({ builtin: true, discipline: "prototypes", variant, season: 2024, name: "x" }) as Ruleset;
    expect(rulesetName(of("world"))).toBe("disciplines.prototypes.worldSeason(2024)");
    expect(rulesetName(of("group_c"))).toBe("disciplines.prototypes.season(2024)");
  });
});

describe("realCalendarLabel", () => {
  // CHAMP§14.1bis: « Real calendar <year> » only for a season that ships its calendar.
  it("says the real calendar of a season that ships one, nothing otherwise", () => {
    const real = (calendar: number) => ({
      season: 1991,
      real: { weekend: [], field: null, calendar: Array(calendar).fill({ track: "x", layout: null, date: "" }) },
    });
    expect(realCalendarLabel(real(16))).toBe("championship.real.calendarOf(1991)");
    expect(realCalendarLabel(real(0)), "a real field alone").toBeNull();
    expect(realCalendarLabel({ season: 1991 }), "no real season").toBeNull();
  });
});
