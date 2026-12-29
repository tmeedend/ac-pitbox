import { describe, expect, it } from "vitest";
import type { ChampionshipIssue, ListItem } from "./championship";
import { arrange, seasonProblem } from "./list";

const season = (id: string, state: ListItem["state"], last_run_at: number | null = null) =>
  ({ id, state, last_run_at }) as ListItem;
const issue = (code: string, entry_id: string | null, round_id: string | null = null) =>
  ({ code, entry_id, round_id, severity: "blocking" }) as ChampionshipIssue;

describe("the list of championships (CHAMP§14.1)", () => {
  it("puts forward the active season last run, not the last one changed", () => {
    const list = [season("new", "active"), season("d", "draft"), season("old", "active", 1), season("run", "active", 2), season("f", "finished", 9)];
    const a = arrange(list);
    expect(a.current?.id).toBe("run");
    expect(a.others.map((c) => c.id)).toEqual(["old", "new"]);
    expect([a.drafts[0].id, a.finished[0].id]).toEqual(["d", "f"]);
  });

  it("has no season in progress among drafts and finished ones", () => {
    expect(arrange([season("d", "draft"), season("f", "finished", 9)]).current).toBeNull();
  });

  it("says what blocks a season, the player's own car first", () => {
    const player = { entry_id: "me", car_id: "car", skin: null };
    expect(seasonProblem({ state: "draft", round: null, blocking: [], player })).toBeNull();
    expect(seasonProblem({ state: "draft", round: null, blocking: [issue("track_missing", null, "r1"), issue("car_missing", "me")], player })).toBe(
      "championship.list.yourCarMissing",
    );
    expect(seasonProblem({ state: "draft", round: null, blocking: [issue("car_missing", "a")], player })).toBe("championship.card.carMissing");
    expect(seasonProblem({ state: "draft", round: null, blocking: [issue("real_weather_missing", null, "r0"), issue("grid_exceeds_track", null, "r1")], player })).toBe("championship.card.gridExceedsTrack");
  });

  it("says of a season under way what blocks its next round, not a later one", () => {
    const at = (id: string) => ({ round: { id } }) as ListItem["round"];
    const c = { state: "active" as const, player: null, blocking: [issue("grid_exceeds_track", null, "r9")] };
    expect(seasonProblem({ ...c, round: at("r2") })).toBeNull();
    expect(seasonProblem({ ...c, round: at("r9") })).toBe("championship.card.gridExceedsTrack");
  });
});
