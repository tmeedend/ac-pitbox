import { describe, expect, it } from "vitest";
import type { ChampionshipIssue, IssueCode } from "./championship";
import { checks, linesByText, startBlocker, toLook } from "./preparation";

const issue = (code: IssueCode, severity: ChampionshipIssue["severity"], round_id: string | null = null): ChampionshipIssue => ({
  code,
  severity,
  round_id,
  session: null,
  entry_id: null,
  subject: null,
  lap: null,
  weather: null,
});

describe("preparation (CHAMP§14.2)", () => {
  it("a season without anomaly has its five checks done", () => {
    const list = checks([]);
    expect(list.map((c) => c.id), "in the tab's order").toEqual(["ruleset", "weekend", "field", "calendar", "content"]);
    expect(toLook(list)).toBe(0);
  });

  it("an anomaly falls to the check it concerns", () => {
    const list = checks([issue("player_not_entered", "blocking"), issue("track_missing", "blocking", "r3")]);
    expect(list.find((c) => c.id === "field")!.issues).toHaveLength(1);
    expect(list.find((c) => c.id === "content")!.issues, "missing content").toHaveLength(1);
    expect(toLook(list)).toBe(2);
  });

  it("an anomaly no check takes is a line of its own", () => {
    const list = checks([issue("no_ai_line", "warning", "r1"), issue("grid_exceeds_track", "blocking", "r2")]);
    expect(list.filter((c) => c.id === "issue")).toHaveLength(2);
    expect(toLook(list)).toBe(2);
  });

  // CHAMP§14.2: twenty rounds with one same anomaly are one point to look at.
  it("rounds with the same anomaly share one line", () => {
    const list = checks([
      issue("real_weather_missing", "blocking", "r1"),
      issue("no_ai_line", "warning", "r1"),
      issue("real_weather_missing", "blocking", "r2"),
      issue("no_ai_line", "warning", "r3"),
    ]);
    expect(toLook(list)).toBe(2);
    expect(list.slice(5).map((c) => [c.id, c.issues.length])).toEqual([
      ["real_weather", 2],
      ["issue", 2],
    ]);
  });

  it("a text shared by several rounds is said once, with its rounds", () => {
    expect(
      linesByText([
        { round: "R1", text: "no AI line" },
        { round: "R3", text: "no AI line" },
        { round: "R3", text: "no AI line" },
        { round: null, text: "a team is empty" },
      ]),
    ).toEqual(["R1, R3 · no AI line", "a team is empty"]);
  });

  it("a note is no point to look at", () => {
    expect(toLook(checks([issue("team_without_entries", "info"), issue("setting_away_from_ruleset", "info")]))).toBe(0);
  });

  it("starting is refused without a round, or when the round it opens cannot run", () => {
    expect(startBlocker([], null)).toBe("championship.issue.noRounds");
    expect(startBlocker([issue("track_missing", "blocking", "r1")], "r1")).toBe("championship.card.trackMissing");
    expect(startBlocker([issue("player_not_entered", "blocking")], "r1"), "a season-wide blocker").toBe(
      "championship.card.entries",
    );
  });

  it("a later round that cannot run does not keep the season from starting", () => {
    expect(startBlocker([issue("track_missing", "blocking", "r3")], "r1")).toBeNull();
  });
});
