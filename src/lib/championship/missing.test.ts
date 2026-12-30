import { describe, expect, it } from "vitest";
import type { ChampionshipIssue, IssueCode } from "./championship";
import { WEATHER_READING, cardProblem, missingContent } from "./missing";

function issue(code: IssueCode, subject: string | null, round_id: string | null, severity: ChampionshipIssue["severity"] = "blocking"): ChampionshipIssue {
  return { code, severity, round_id, session: null, entry_id: null, subject, lap: null, weather: null };
}

describe("missing content, for the whole championship", () => {
  // CHAMP§5.2: each missing car listed once, with how many entries need it.
  it("lists each id once, with its uses", () => {
    const m = missingContent([
      issue("car_missing", "gpl67_lotus_49", null),
      issue("car_missing", "gpl67_lotus_49", null),
      issue("car_missing", "gpl67_honda", null),
      issue("track_missing", "bugatti67", "r6"),
      issue("skin_missing", "red", null, "warning"),
    ]);
    expect(m.cars).toEqual([
      { id: "gpl67_honda", uses: 1 },
      { id: "gpl67_lotus_49", uses: 2 },
    ]);
    expect(m.tracks).toEqual([{ id: "bugatti67", uses: 1 }]);
    expect(m.skins).toHaveLength(1);
  });
});

describe("a round card's problem", () => {
  // A car missing blocks every round: the card says so, not "cannot run".
  it("names the missing content first, the track and the cars together", () => {
    const cars = [issue("car_missing", "a", null)];
    expect(cardProblem(cars, "r1")).toBe("championship.card.carMissing");
    expect(cardProblem([...cars, issue("track_missing", "t", "r1")], "r1")).toBe("championship.card.trackAndCarsMissing");
    expect(cardProblem([issue("track_missing", "t", "r2")], "r1")).toBeNull();
    expect(cardProblem([issue("layout_missing", "gp", "r1")], "r1")).toBe("championship.card.layoutMissing");
    expect(cardProblem([issue("skin_missing", "x", null, "warning")], "r1")).toBeNull();
    expect(cardProblem([issue("player_not_entered", null, null)], "r1")).toBe("championship.card.entries");
  });

  // CHAMP§5.5: a weather being read is no failure.
  it("says a weather is being read, and any other blocker first", () => {
    const weather = issue("real_weather_missing", null, "r1");
    expect(cardProblem([weather], "r1")).toBe("championship.card.weather");
    expect(cardProblem([weather], "r1", true)).toBe(WEATHER_READING);
    expect(cardProblem([weather, issue("no_entries", null, null)], "r1", true)).toBe("championship.card.entries");
  });

  // CHAMP§13: content kept in showcase is not missing — the card says where
  // it is, and the missing-content list (what to download) leaves it out.
  it("says content in showcase is in showcase, not missing", () => {
    const kept = [issue("car_in_showcase", "a", null)];
    expect(cardProblem(kept, "r1")).toBe("championship.card.inShowcase");
    expect(cardProblem([issue("track_in_showcase", "t", "r1")], "r1")).toBe("championship.card.inShowcase");
    expect(missingContent(kept).cars).toEqual([]);
  });
});
