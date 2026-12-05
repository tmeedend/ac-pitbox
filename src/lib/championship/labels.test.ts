import { describe, expect, it, vi } from "vitest";

// DISC§4.1: the screen says which results count on this calendar, and where
// they were transposed from when it is not the real season's length. The stub
// returns the key with its parameters.
vi.mock("$lib/i18n/index.svelte", () => ({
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
