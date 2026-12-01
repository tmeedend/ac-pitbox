import { describe, expect, it } from "vitest";
import type { Championship, LaunchSpec, Ruleset } from "./championship";
import {
  addRaceLaunch,
  addRound,
  applySeasonFormat,
  moveRound,
  newSeed,
  nextKinds,
  originLabelKey,
  originOf,
  readCondition,
  resetRoundFormat,
  scaleLabel,
  setOverride,
  setRoundFormat,
} from "./edit";

const gp: LaunchSpec[] = [
  {
    sessions: [
      { kind: "practice", duration: null, grid: null },
      { kind: "qualifying", duration: null, grid: null },
      { kind: "race", duration: null, grid: null },
    ],
  },
];
const raceOnly: LaunchSpec[] = [{ sessions: [{ kind: "race", duration: null, grid: null }] }];

function season(): Championship {
  return {
    id: "c",
    name: "c",
    description: "",
    author: "",
    state: "draft",
    ruleset_id: "builtin-f1-modern",
    team_ids: [],
    settings: {
      format: gp,
      conditions: {
        practice_min: 20,
        qualifying_min: 10,
        race_laps: 10,
        weather: { type: "simple", weather: "3_clear" },
        time_hours: 13,
        ambient_c: null,
        road_c: null,
        track_state: null,
        time_multiplier: null,
        weather_minutes: null,
        wear_follows_time: null,
      },
      grid: { type: "qualifying" },
      reverse_second_race_only: false,
      carry_grid_penalties: false,
      ai_level: 95,
      ai_spread: 0,
      aggression: 0,
      aggression_spread: 0,
      penalties: true,
      jump_start: 1,
      music: null,
    },
    generator: null,
    source: null,
    rounds: [],
    entries: [],
  };
}

describe("the season's weekend", () => {
  // CHAMP§6.1: a model applies to the season, a round with its own keeps it.
  it("reaches every round but the one that has its own", () => {
    const c = season();
    const a = addRound(c, "spa", null);
    const b = addRound(c, "monza", null);
    setRoundFormat(b, gp);
    applySeasonFormat(c, raceOnly);
    expect(a.launches[0].sessions.map((s) => s.kind)).toEqual(["race"]);
    expect(b.launches[0].sessions).toHaveLength(3);
    resetRoundFormat(c, b);
    expect(b.format_overridden).toBe(false);
    expect(b.launches[0].sessions.map((s) => s.kind)).toEqual(["race"]);
  });

  // CHAMP§6.2: a second race is a second launch, and the round has its own weekend.
  it("takes a second race as a second launch", () => {
    const c = season();
    const r = addRound(c, "spa", null);
    addRaceLaunch(r);
    expect(r.launches).toHaveLength(2);
    expect(r.format_overridden).toBe(true);
    expect(nextKinds(r.launches[0])).toEqual([]);
    expect(nextKinds({ overrides: {}, sessions: [] })).toEqual([
      "practice",
      "qualifying",
      "qualifying_by_exit",
      "race",
      "sprint_race",
    ]);
  });
});

describe("the calendar", () => {
  it("moves a round without changing its id", () => {
    const c = season();
    const ids = ["spa", "monza", "imola"].map((t) => addRound(c, t, null).id);
    moveRound(c, 2, 0);
    expect(c.rounds.map((r) => r.id)).toEqual([ids[2], ids[0], ids[1]]);
    moveRound(c, 0, 9);
    expect(c.rounds.map((r) => r.id)).toEqual([ids[2], ids[0], ids[1]]);
  });

  // METEO§5.5: a seed beyond 2^53 is kept as text, never a rounded number.
  it("draws seeds as decimal text", () => {
    const s = newSeed();
    expect(s).toMatch(/^\d+$/);
    expect(BigInt(s).toString()).toBe(s);
  });
});

describe("where a value comes from", () => {
  // CHAMP§5.3: launch, then round, then season; clearing goes back up.
  it("names the nearest override", () => {
    const c = season();
    const r = addRound(c, "spa", null);
    const l = r.launches[0];
    expect(originOf(r, l, "time_hours")).toBe("season");
    setOverride(r.overrides, "time_hours", 18);
    expect(originOf(r, l, "time_hours")).toBe("round");
    setOverride(l.overrides, "time_hours", 9);
    expect(originOf(r, l, "time_hours")).toBe("launch");
    setOverride(l.overrides, "time_hours", undefined);
    expect(originOf(r, l, "time_hours")).toBe("round");
    expect("time_hours" in l.overrides).toBe(false);
  });
});

describe("the scale", () => {
  // CHAMP§9.2: shown up to the last position that scores.
  it("stops at the last position that scores", () => {
    const r = { points: [9, 6, 4, 3, 2, 1, 0, 0, 0] } as Ruleset;
    expect(scaleLabel(r)).toBe("9·6·4·3·2·1");
    expect(scaleLabel({ points: [] as number[] } as Ruleset)).toBe("");
  });
});

describe("reading a condition", () => {
  // CHAMP§5.3: a launch reads its own override, else the round's, else the
  // season's — and the line under the field says which.
  it("takes the nearest override and says where it came from", () => {
    const c = season();
    const r = addRound(c, "spa", null);
    const l = r.launches[0];
    const cond = c.settings.conditions;
    expect(readCondition(cond, null, null, "time_hours")).toEqual({ value: cond.time_hours, from: "season" });
    setOverride(r.overrides, "time_hours", 18);
    expect(readCondition(cond, r, l, "time_hours")).toEqual({ value: 18, from: "round" });
    setOverride(l.overrides, "time_hours", 9);
    expect(readCondition(cond, r, l, "time_hours")).toEqual({ value: 9, from: "launch" });
    expect(readCondition(cond, r, null, "time_hours")).toEqual({ value: 18, from: "round" });
  });

  it("calls a value set at the level being edited an override", () => {
    expect(originLabelKey("round", "round")).toBe("championship.origin.override");
    expect(originLabelKey("season", "launch")).toBe("championship.origin.season");
    expect(originLabelKey("round", "launch")).toBe("championship.origin.round");
  });
});
