import { describe, expect, it } from "vitest";
import type { Championship, GridRule, LaunchView, Placed, Round, Ruleset, Session, SessionKind } from "./championship";
import {
  addEntry,
  addRound,
  addDays,
  addSession,
  applySeasonFormat,
  emptyRuleset,
  fillCrews,
  gridOf,
  setCategoryShift,
  movableDays,
  moveDay,
  moveToSlot,
  newSeed,
  originLabelKey,
  ownWeekend,
  putAllBack,
  putBack,
  takeOut,
  removeSession,
  sessionDayChoices,
  sessionDays,
  setSessionStart,
  renameTable,
  originOf,
  readCondition,
  onRealDates,
  restoreRealDates,
  spaceDates,
  resetRoundFormat,
  roundLaps,
  scaleLabel,
  setOverride,
  setPlayer,
  setRoundCondition,
  setSeasonCondition,
  wearAt,
  wearChoice,
  WEAR_KEYS,
  type WearSource,
  setRoundDate,
  setRoundFormat,
  setRoundTrack,
  templateNamed,
  templateOf,
} from "./edit";

const gp: Session[] = [
  { kind: "practice", duration: null, grid: null },
  { kind: "qualifying", duration: null, grid: null },
  { kind: "race", duration: null, grid: null },
];
const raceOnly: Session[] = [{ kind: "race", duration: null, grid: null }];

function season(): Championship {
  return {
    id: "c",
    name: "c",
    description: "",
    notes: "",
    author: "",
    state: "draft",
    ruleset_id: "builtin-gp-2025",
    team_ids: [],
    settings: {
      format: gp,
      spread: false,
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
      rule_107: false,
      ai_level: 95,
      ai_spread: 0,
      aggression: 0,
      aggression_spread: 0,
      music: null,
    },
    generator: null,
    source: null,
    rounds: [],
    entries: [],
  };
}

describe("a round's track", () => {
  // CHAMP§5.2: the driver swaps the track for one installed under another id.
  it("takes the new track on its main layout, and forgets the old place's weather", () => {
    const c = season();
    const r = addRound(c, "interlagos", "gp");
    r.real_weather = {} as never;
    setRoundTrack(r, "acu_interlagos", ["", "short"]);
    expect(r.track_id).toBe("acu_interlagos");
    expect(r.track_layout).toBeNull();
    expect(r.real_weather).toBeNull();
  });

  it("falls back on the first layout when there is no main one", () => {
    const r = addRound(season(), "a", null);
    setRoundTrack(r, "b", ["gp", "national"]);
    expect(r.track_layout).toBe("gp");
  });

  it("keeps everything when the same track is picked again", () => {
    const r = addRound(season(), "spa", "gp");
    setRoundTrack(r, "spa", ["", "gp"]);
    expect(r.track_layout).toBe("gp");
  });
});

describe("the season's weekend", () => {
  // CHAMP§6.1: a model applies to the season, a round with its own keeps it.
  it("reaches every round but the one that has its own", () => {
    const c = season();
    const a = addRound(c, "spa", null);
    const b = addRound(c, "monza", null);
    setRoundFormat(b, gp);
    applySeasonFormat(c, raceOnly);
    expect(a.sessions.map((s) => s.kind)).toEqual(["race"]);
    expect(b.sessions).toHaveLength(3);
    resetRoundFormat(c, b);
    expect(b.format_overridden).toBe(false);
    expect(b.sessions.map((s) => s.kind)).toEqual(["race"]);
  });

  it("gives a round that comes back to it its real hours again", () => {
    const c = season();
    const r = addRound(c, "spa", null);
    setRoundFormat(r, raceOnly);
    const sourced = { day: 0, start_hours: 15, placed: "sourced" as const };
    const none = { day: null, start_hours: null, placed: null };
    resetRoundFormat(c, r, [none, none, sourced]);
    expect(r.sessions.map((s) => s.start_hours)).toEqual([null, null, 15]);
    expect(r.sessions[2].placed, "still an hour nobody typed").toBe("sourced");
  });

  // CHAMP§6.3: a round that follows the season carries no day of its own —
  // the season's spread decides — and takes them as its own before an edit.
  it("leaves the days to the season until the round edits its weekend", () => {
    const c = season();
    applySeasonFormat(c, [
      { kind: "practice", duration: null, grid: null, day: -1, start_hours: 11 },
      { kind: "race", duration: null, grid: null, day: 0, start_hours: 14 },
    ]);
    const r = addRound(c, "spa", null);
    expect(r.sessions.map((s) => [s.day, s.start_hours])).toEqual([
      [null, null],
      [null, null],
    ]);
    ownWeekend(c, r);
    expect(r.sessions.map((s) => [s.day, s.start_hours])).toEqual([
      [null, null],
      [null, null],
    ]);
    c.settings.spread = true;
    const s = addRound(c, "monza", null);
    ownWeekend(c, s);
    expect(s.format_overridden).toBe(true);
    expect(s.sessions.map((x) => [x.day, x.start_hours])).toEqual([
      [-1, 11],
      [0, 14],
    ]);
  });
});

describe("the days of a weekend", () => {
  const days = (...d: number[]) => new Map(d.map((x, rank) => [rank, x] as const));

  // CHAMP§6.3: a day moves between its neighbours, never past race day.
  it("offers only the days between its neighbours", () => {
    expect(movableDays([-2, -1, 0], -1)).toEqual([-1]);
    expect(movableDays([-2, 0], -2)).toEqual([-5, -4, -3, -2, -1]);
    expect(movableDays([-2, 0], 0)).toEqual([-1, 0]);
  });

  it("moves a day with its sessions and what it overrides", () => {
    const c = season();
    const r = addRound(c, "spa", null);
    r.days["-1"] = { ambient_c: 30 };
    moveDay(r, days(-1, -1, 0), -1, -2);
    expect(r.sessions.map((s) => s.day)).toEqual([-2, -2, 0]);
    expect(r.days).toEqual({ "-2": { ambient_c: 30 } });
  });

  // A session added to a day goes after that day's last one; removed, the
  // next keeps the day it had.
  it("adds a session at the end of its day and removes one without moving the next", () => {
    const c = season();
    const r = addRound(c, "spa", null);
    expect(addSession(r, days(-1, -1, 0), -1, "practice")).toBe(2);
    expect(r.sessions.map((s) => s.kind)).toEqual(["practice", "qualifying", "practice", "race"]);
    removeSession(r, days(-1, -1, -1, 0), 2);
    expect(r.sessions.map((s) => [s.kind, s.day ?? null])).toEqual([
      ["practice", null],
      ["qualifying", null],
      ["race", 0],
    ]);
  });
});

// CHAMP§6.3: each session to come has its day and its hour, between its
// neighbours'; an hour nobody typed waits for a season that spreads.
describe("a session's own day and hour", () => {
  const session = (kind: SessionKind, day: number, start: number | null, placed: Placed | null = "typical"): Session => ({
    kind, duration: null, grid: null, day, start_hours: start, placed,
  });
  /** A start of one-hour sessions, chained. */
  const start = (day: number, hour: number, ...sessions: number[]) =>
    ({
      sessions, day, start_hours: hour, time_multiplier: 1,
      timeline: sessions.map((_, i) => ({ start_min: i * 60, duration_min: 60, estimated: false })),
    }) as unknown as LaunchView;
  /** Practice then a chained qualifying on Saturday, the race on Sunday. */
  function weekend() {
    const c = season();
    const r = addRound(c, "spa", null);
    r.format_overridden = true;
    r.sessions = [session("practice", -1, 11), session("qualifying", -1, null), session("race", 0, 14)];
    return { r, launches: [start(-1, 11, 0, 1), start(0, 14, 2)] };
  }
  const placed = (r: Round) => r.sessions.map((s) => [s.day, s.start_hours, s.placed ?? null]);

  it("offers the days between its neighbours', never after the race's", () => {
    const { launches } = weekend();
    const days = sessionDays(launches);
    expect(sessionDayChoices(days, 0)).toEqual([-4, -3, -2, -1]);
    expect(sessionDayChoices(days, 1)).toEqual([-1, 0]);
    expect(sessionDayChoices(days, 2)).toEqual([-1, 0]);
  });

  it("moves one session, the one behind it keeping its day and its hour", () => {
    const { r, launches } = weekend();
    setSessionStart(r, launches, 0, -2, 11, true);
    expect(placed(r)).toEqual([[-2, 11, null], [-1, 12, null], [0, 14, "typical"]]);
  });

  it("holds the hour between the previous session's end and the next start", () => {
    const { r, launches } = weekend();
    setSessionStart(r, launches, 1, -1, 9, true);
    expect(r.sessions[1].start_hours, "not before the practice ends").toBe(12);
    const other = weekend();
    setSessionStart(other.r, other.launches, 1, 0, 16, true);
    expect(placed(other.r)[1], "over an hour before the race").toEqual([0, 13, null]);
  });

  it("leaves the other sessions' waiting hours alone when the season does not spread", () => {
    const { r } = weekend();
    setSessionStart(r, [start(0, 13, 0, 1, 2)], 0, -1, 13, false);
    expect(placed(r)).toEqual([[-1, 13, null], [0, 14, null], [0, 14, "typical"]]);
  });

  it("holds an hour against the ones just typed, not the ones the starts were read with", () => {
    const { r, launches } = weekend();
    setSessionStart(r, launches, 0, -1, 9, true);
    setSessionStart(r, launches, 1, -1, 10.5, true);
    expect(r.sessions[1].start_hours, "the practice now ends at 10:00").toBe(10.5);
    setSessionStart(r, launches, 0, -1, 10, true);
    expect(r.sessions[0].start_hours, "an hour before the qualifying just typed").toBe(9.5);
  });

  it("keeps the hour typed on a session when the one before it is removed", () => {
    const { r } = weekend();
    r.sessions[1] = { ...session("qualifying", 0, 15, null), day: null };
    removeSession(r, new Map([[0, -1], [1, -1], [2, 0]]), 0);
    expect(placed(r)[0], "still typed").toEqual([-1, 15, null]);
    const other = weekend();
    other.r.sessions[1].day = null;
    removeSession(other.r, new Map([[0, -1], [1, -1], [2, 0]]), 0);
    expect(placed(other.r)[0], "no hour of its own: on the day of the one removed").toEqual([-1, null, "typical"]);
  });

  it("keeps a round's real hours when the season's weekend changes only its lengths", () => {
    const c = season();
    const r = addRound(c, "spa", null);
    Object.assign(r.sessions[0], { day: -2, start_hours: 11.5, placed: "sourced" });
    applySeasonFormat(c, c.settings.format.map((s) => ({ ...s, duration: 7 })));
    expect(r.sessions[0]).toMatchObject({ day: -2, start_hours: 11.5, duration: 7 });
    applySeasonFormat(c, c.settings.format.slice(1));
    expect(r.sessions[0].day, "another weekend: the season's").toBeNull();
  });
});

// CHAMP§8.2: a race on « the result of session X » keeps reading that
// session when another is added or removed before it; one whose session is
// removed goes back to the season's rule.
describe("a grid naming a session", () => {
  const days = (...d: number[]) => new Map(d.map((x, rank) => [rank, x] as const));
  const sprint = (): Round => {
    const r = addRound(season(), "spa", null);
    r.sessions = [
      { kind: "practice", duration: null, grid: null },
      { kind: "qualifying", duration: null, grid: null },
      { kind: "sprint_race", duration: null, grid: { type: "session_result", session: 1 } },
      { kind: "race", duration: null, grid: { type: "session_result", session: 0 } },
    ];
    return r;
  };

  it("follows its session when one is removed before it", () => {
    const r = sprint();
    removeSession(r, days(0, 0, 0, 0), 0);
    expect(r.sessions[1].grid).toEqual({ type: "session_result", session: 0 });
    expect(r.sessions[2].grid, "its session is gone").toBeNull();
  });

  it("follows its session when one is added before it", () => {
    const r = sprint();
    addSession(r, days(-1, 0, 0, 0), -1, "practice");
    expect(r.sessions[3].grid).toEqual({ type: "session_result", session: 2 });
  });

  it("keeps its reversed number when it follows its session (DISC§14.2)", () => {
    const r = sprint();
    r.sessions[2].grid = { type: "reverse_top_of_session", session: 1, n: 10 };
    removeSession(r, days(0, 0, 0, 0), 0);
    expect(r.sessions[1].grid).toEqual({ type: "reverse_top_of_session", session: 0, n: 10 });
  });

  it("follows the heat whose grid it reverses (DISC§16.1)", () => {
    const r = sprint();
    r.sessions[3].grid = { type: "reverse_grid_of", session: 2 };
    removeSession(r, days(0, 0, 0, 0), 0);
    expect(r.sessions[2].grid, "the heat moved from rank 2 to 1").toEqual({ type: "reverse_grid_of", session: 1 });
  });
});

describe("the laps a card shows (CHAMP§5.1)", () => {
  const race = (duration: number | null, kind: Session["kind"] = "race"): Session => ({ kind, duration, grid: null });
  it("are those of the round's race, else of the round, else of the season", () => {
    const of = (sessions: Session[], race_laps?: number) => roundLaps({ sessions, overrides: { race_laps } }, { race_laps: 10 });
    expect(of([race(18, "qualifying"), race(53)]), "its race's own length").toBe(53);
    expect(of([race(null)], 30), "the round's").toBe(30);
    expect(of([race(null)]), "the season's").toBe(10);
    expect(of([race(17, "sprint_race"), race(52)]), "the race, not the sprint before it").toBe(52);
    expect(of([race(52), race(17, "sprint_race")]), "nor the one after").toBe(52);
    expect(of([race(17, "sprint_race")]), "a sprint alone").toBe(17);
  });
});

describe("the calendar", () => {
  const dated = () => {
    const c = season();
    const ids = ["spa", "monza", "imola"].map((t) => addRound(c, t, null).id);
    c.rounds.forEach((r, i) => (r.date = addDays("1991-03-10", 14 * i)));
    return { c, ids };
  };
  const dates = (c: Championship) => c.rounds.map((r) => r.date);

  // CHAMP§5.7: the dates belong to the slots — a round moved takes the date
  // of where it lands, the others move down a slot; ids stay.
  it("moves a round to a slot, the dates staying with the slots", () => {
    const { c, ids } = dated();
    moveToSlot(c, 2, 0);
    expect(c.rounds.map((r) => r.id)).toEqual([ids[2], ids[0], ids[1]]);
    expect(dates(c)).toEqual(["1991-03-10", "1991-03-24", "1991-04-07"]);
    moveToSlot(c, 0, 9);
    expect(c.rounds.map((r) => r.id)).toEqual([ids[2], ids[0], ids[1]]);
  });

  // CHAMP§5.6, CHAMP§5.7: changing a date moves the round; a day already
  // taken is refused.
  it("moves a round whose date changes, and refuses a day taken", () => {
    const { c, ids } = dated();
    expect(setRoundDate(c, ids[2], "1991-03-01")).toEqual({ taken: false, from: 2, to: 0 });
    expect(c.rounds[0].id).toBe(ids[2]);
    expect(setRoundDate(c, ids[0], "1991-03-24")).toEqual({ taken: true });
    expect(c.rounds.find((r) => r.id === ids[0])?.date).toBe("1991-03-10");
  });

  it("spaces the dates in the current order", () => {
    const { c } = dated();
    spaceDates(c, "1991-04-28", 7);
    expect(dates(c)).toEqual(["1991-04-28", "1991-05-05", "1991-05-12"]);
  });

  it("never moves a round already run, and spaces the next ones after it", () => {
    const { c, ids } = dated();
    const first = c.rounds[0].date;
    spaceDates(c, "1999-01-01", 7, [ids[0]]);
    expect(dates(c)).toEqual([first, addDays(first!, 7), addDays(first!, 14)]);
  });

  it("never changes the order around a round already run", () => {
    const { c, ids } = dated();
    const [first, second, third] = dates(c) as string[];
    // Run last: the first still fits ahead of it, the second does not.
    const blocked = spaceDates(c, addDays(third, -5), 7, [ids[2]]);
    expect(blocked.sort(), "the dialog says which stay").toEqual([ids[0], ids[1]].sort());
    expect(c.rounds.map((r) => r.id), "same order").toEqual(ids);
    expect(dates(c), "no room for the first two").toEqual([first, second, third]);
    spaceDates(c, addDays(third, -10), 7, [ids[2]]);
    expect(dates(c), "both fit").toEqual([addDays(third, -10), addDays(third, -3), third]);
  });

  it("puts the real dates back after spacing, on a season saved before they were kept", () => {
    const { c } = dated();
    const calendar = dates(c) as string[];
    expect(onRealDates(c, calendar), "on them to begin with").toBe(true);
    spaceDates(c, "1999-01-01", 7, [], calendar);
    expect(onRealDates(c, calendar), "no longer").toBe(false);
    restoreRealDates(c, [], calendar);
    expect(dates(c)).toEqual(calendar);
  });

  it("never brings a round back across one already run", () => {
    const { c, ids } = dated();
    const calendar = dates(c) as string[];
    spaceDates(c, "1999-01-01", 7, [], calendar);
    restoreRealDates(c, [ids[0]], calendar);
    expect(dates(c), "their real dates are before the round run").toEqual(["1999-01-01", "1999-01-08", "1999-01-15"]);
    expect(c.rounds.map((r) => r.id), "same order").toEqual(ids);
  });

  it("invents no real date once the old season has left them", () => {
    const { c } = dated();
    const calendar = dates(c) as string[];
    spaceDates(c, "1999-01-01", 7);
    expect(onRealDates(c, calendar)).toBe(false);
    restoreRealDates(c, [], calendar);
    expect(dates(c)).toEqual(["1999-01-01", "1999-01-08", "1999-01-15"]);
  });

  it("adds days across a month and a year", () => {
    expect(addDays("1991-12-25", 14)).toBe("1992-01-08");
    expect(addDays("1991-04-28", -1)).toBe("1991-04-27");
  });

  // METEO§5.5: a seed beyond 2^53 is kept as text, never a rounded number.
  it("draws seeds as decimal text", () => {
    const s = newSeed();
    expect(s).toMatch(/^\d+$/);
    expect(BigInt(s).toString()).toBe(s);
  });
});

describe("where a value comes from", () => {
  // CHAMP§5.3: day, then round, then season; clearing goes back up.
  it("names the nearest override", () => {
    const c = season();
    const r = addRound(c, "spa", null);
    const l = {};
    expect(originOf(r, l, "time_hours")).toBe("season");
    setOverride(r.overrides, "time_hours", 18);
    expect(originOf(r, l, "time_hours")).toBe("round");
    setOverride(l, "time_hours", 9);
    expect(originOf(r, l, "time_hours")).toBe("day");
    setOverride(l, "time_hours", undefined);
    expect(originOf(r, l, "time_hours")).toBe("round");
    expect("time_hours" in l).toBe(false);
  });
});

describe("where wear and fuel come from", () => {
  const choose = (c: Championship, source: WearSource) => {
    const values = wearChoice(source);
    for (const key of WEAR_KEYS) setSeasonCondition(c.settings.conditions, key, values[key]);
  };

  // CHAMP§5.3: one source at a time, never two multiplied.
  it("reads back the source chosen, whatever was chosen before", () => {
    const c = season();
    const cond = c.settings.conditions;
    cond.time_multiplier = 4;
    for (const source of ["own", "time", "session", "time", "own"] as const) {
      choose(c, source);
      expect(wearAt(cond, null, null).source).toBe(source);
    }
  });

  it("starts from the real rate when it follows the time, not from a rate set beside it", () => {
    const cond = season().settings.conditions;
    Object.assign(cond, { time_multiplier: 8, wear_follows_time: true, fuel_rate: 50 });
    expect(wearAt(cond, null, null)).toEqual({ source: "time", fuel_rate: 800, tyre_wear: 500 });
  });

  it("lets a round set its own rates in a season that follows the time", () => {
    const c = season();
    c.settings.conditions.time_multiplier = 4;
    choose(c, "time");
    const r = addRound(c, "spa", null);
    const values = wearChoice("own");
    for (const key of WEAR_KEYS) setRoundCondition(c.settings.conditions, r, null, [], key, values[key]);
    expect(wearAt(c.settings.conditions, r, null)).toEqual({ source: "own", fuel_rate: 100, tyre_wear: 100 });
  });
});

describe("a condition set on a round", () => {
  // CHAMP§3.2: what ran keeps the value it ran with.
  it("leaves the days already run with the value they ran with", () => {
    const c = season();
    const r = addRound(c, "spa", null);
    const cond = c.settings.conditions;
    setRoundCondition(cond, r, null, [-1], "time_hours", 18);
    expect(r.overrides.time_hours, "the sessions to come").toBe(18);
    expect(r.days["-1"].time_hours, "the day run").toBe(cond.time_hours);
  });

  it("forgets a day whose last own value is given back", () => {
    const c = season();
    const r = addRound(c, "spa", null);
    setRoundCondition(c.settings.conditions, r, -1, [], "time_hours", 9);
    expect(r.days["-1"]).toEqual({ time_hours: 9 });
    setRoundCondition(c.settings.conditions, r, -1, [], "time_hours", undefined);
    expect(r.days["-1"]).toBeUndefined();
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
  // CHAMP§5.3: a day reads its own override, else the round's, else the
  // season's — and the line under the field says which.
  it("takes the nearest override and says where it came from", () => {
    const c = season();
    const r = addRound(c, "spa", null);
    const l = {};
    const cond = c.settings.conditions;
    expect(readCondition(cond, null, null, "time_hours")).toEqual({ value: cond.time_hours, from: "season" });
    setOverride(r.overrides, "time_hours", 18);
    expect(readCondition(cond, r, l, "time_hours")).toEqual({ value: 18, from: "round" });
    setOverride(l, "time_hours", 9);
    expect(readCondition(cond, r, l, "time_hours")).toEqual({ value: 9, from: "day" });
    expect(readCondition(cond, r, null, "time_hours")).toEqual({ value: 18, from: "round" });
  });

  it("calls a value set at the level being edited an override", () => {
    expect(originLabelKey("round", "round")).toBe("championship.origin.override");
    expect(originLabelKey("season", "day")).toBe("championship.origin.season");
    expect(originLabelKey("round", "day")).toBe("championship.origin.round");
  });
});

describe("templateOf", () => {
  const endurance: Session[] = [
    { kind: "practice", duration: 60, grid: null },
    { kind: "qualifying", duration: 20, grid: null },
    { kind: "race", duration: null, grid: null },
  ];
  const templates = { grand_prix: gp, endurance };

  it("names the template a weekend is, its lengths telling apart the same sessions", () => {
    expect(templateOf(gp, templates)).toBe("grand_prix");
    expect(templateOf(endurance, templates)).toBe("endurance");
  });

  it("ignores a grid rule the ruleset's advice set on the race", () => {
    const advised = structuredClone(gp);
    advised[2].grid = { type: "best_of_qualifying" };
    expect(templateOf(advised, templates)).toBe("grand_prix");
  });

  it("ignores the days and times a spread season gives", () => {
    const spread = gp.map((s, i) => ({ ...s, day: i - 2, start_hours: 10 + i }));
    expect(templateOf(spread, templates)).toBe("grand_prix");
  });

  it("finds none for a weekend of the user's making", () => {
    const own = structuredClone(gp);
    own[0].duration = 45;
    expect(templateOf(own, templates)).toBeNull();
  });

  it("still names a weekend whose lengths were changed, by the ruleset's advice when two fit", () => {
    const short = endurance.map((s) => ({ ...s, duration: 12 }));
    expect(templateNamed(short, templates, "endurance")).toBe("endurance");
    expect(templateNamed(short, templates, undefined)).toBe("grand_prix");
    expect(templateNamed(endurance, templates, "grand_prix"), "its own lengths say it").toBe("endurance");
    expect(templateNamed(short.slice(1), templates, "endurance"), "its practice dropped").toBe("endurance");
  });

  // CHAMP§5.1: a Grand Prix cut to one practice has the very sessions of an
  // endurance qualified driver by driver.
  it("names a knockout Grand Prix cut to one practice a Grand Prix, not an endurance", () => {
    const of = (...kinds: Session["kind"][]): Session[] => kinds.map((kind) => ({ kind, duration: null, grid: null }));
    const q = ["qualifying", "qualifying", "qualifying", "race"] as const;
    const all = {
      grand_prix: gp,
      grand_prix_knockout: of("practice", "practice", "practice", ...q),
      endurance_by_driver: of("practice", ...q).map((s) => ({ ...s, duration: 15 })),
    };
    for (const advised of ["grand_prix_knockout", "grand_prix_knockout_or_sprint"]) {
      for (const practices of [0, 1, 2, 3]) {
        const cut = [...of("practice", "practice", "practice").slice(0, practices), ...of(...q)];
        expect(templateNamed(cut, all, advised), `${advised}, ${practices} practices`).toBe("grand_prix_knockout");
      }
    }
    expect(templateNamed(of("practice", ...q), all, "endurance_by_driver")).toBe("endurance_by_driver");
  });

  // CHAMP§5.1: a format picked as it is keeps its name, whatever is advised.
  it("names a Grand Prix with three practices picked under a Grand Prix ruleset what it is", () => {
    const three: Session[] = [gp[0], gp[0], ...gp];
    const all = { ...templates, grand_prix_three_practices: three };
    expect(templateNamed(three, all, "grand_prix")).toBe("grand_prix_three_practices");
    expect(templateNamed(three.map((s) => ({ ...s, duration: 12 })), all, "grand_prix"), "changed: the advice").toBe("grand_prix");
  });

  it("names no weekend whose sessions are the user's own", () => {
    expect(templateNamed([...gp, gp[2]], templates, "grand_prix")).toBeNull();
  });
});

describe("the categories' bands moved for the season (CHAMP§14.1bis)", () => {
  it("moves every AI driver's level with the bands, never the player's, within the game's range", () => {
    const c = season();
    c.settings.category_shift = -2;
    const mates = [
      { name: "", ai_level: 72, human: false },
      { name: "", ai_level: null, human: true },
    ];
    c.entries = [
      { ...addEntry(c, "a"), is_player: true, ai_level: 90 },
      { ...addEntry(c, "b"), ai_level: 88, crew: mates },
      { ...addEntry(c, "c"), ai_level: null },
    ];
    setCategoryShift(c, -5);
    expect(c.settings.category_shift, "the season keeps the shift").toBe(-5);
    expect(c.entries[0].ai_level, "the player's own level").toBe(90);
    expect(c.entries[1].ai_level, "down by the 3 the bands moved").toBe(85);
    expect(c.entries[1].crew[0].ai_level, "held at the game's lowest level").toBe(70);
    expect(c.entries[1].crew[1].ai_level, "a human teammate has none").toBeNull();
    expect(c.entries[2].ai_level, "the season's level, untouched").toBeNull();
  });
});

describe("crews (CHAMP§7.4)", () => {
  it("completes each crew to the ruleset's least, and leaves a larger one", () => {
    const mate = { name: "Mate", ai_level: 84, human: false };
    const entries: Parameters<typeof fillCrews>[0] = [{ crew: [] }, { crew: [mate, mate] }];
    fillCrews(entries, { min: 2, max: 3 });
    expect(entries.map((e) => e.crew.length)).toEqual([1, 2]);
    expect(entries[0].crew[0]).toEqual({ name: "", ai_level: null, human: false });
    fillCrews(entries, null);
    expect(entries[0].crew).toHaveLength(1);
  });
});

describe("a class table renamed or removed (DISC§4.1, DISC§16.1)", () => {
  const ruleset = (): Ruleset => ({
    ...emptyRuleset("r"),
    retained_by_table: { pro_am: { kind: "best", n: 9, of: 12 }, gold: { kind: "best", n: 5, of: 12 } },
    back_of_grid: "pro_am",
  });

  it("takes its retained results and its place at the back along", () => {
    const r = ruleset();
    renameTable(r, "pro_am", "am");
    expect(Object.keys(r.retained_by_table ?? {}).sort(), "the rule follows the new id").toEqual(["am", "gold"]);
    expect(r.back_of_grid, "still at the back under its new id").toBe("am");
  });

  it("leaves nothing behind once gone", () => {
    const r = ruleset();
    renameTable(r, "pro_am", null);
    expect(Object.keys(r.retained_by_table ?? {}), "only the other table's rule").toEqual(["gold"]);
    expect(r.back_of_grid, "nobody at the back").toBeNull();
  });
});

describe("a class table renamed onto another (DISC§4.1)", () => {
  it("keeps the other table's own retained results", () => {
    const r: Ruleset = {
      ...emptyRuleset("r"),
      retained_by_table: { gt4: { kind: "best", n: 5, of: 12 }, gt3: { kind: "best", n: 9, of: 12 } },
    };
    renameTable(r, "gt4", "gt3");
    expect(r.retained_by_table, "gt3's own rule stays").toEqual({ gt3: { kind: "best", n: 9, of: 12 } });
  });
});

describe("a car taken out by mistake (CHAMP§7)", () => {
  const c = () => ({ entries: ["a", "b", "c"].map((id) => ({ id, guest: id === "b", ballast: 20 })) }) as unknown as Championship;

  it("comes back at its rank with its settings, once", () => {
    const x = c();
    const [out] = x.entries.splice(1, 1);
    putBack(x, out, 1);
    putBack(x, out, 1);
    expect(x.entries).toEqual(c().entries);
  });

  it("comes back with those taken out at the same time, each at its rank", () => {
    const x = c();
    const out = takeOut(x, new Set(["a", "b"]));
    expect(x.entries.map((e) => e.id)).toEqual(["c"]);
    putAllBack(x, out);
    expect(x.entries).toEqual(c().entries);
  });

  it("comes back last in a field that shrank since", () => {
    const x = c();
    const [out] = x.entries.splice(2, 1);
    x.entries.splice(0, 1);
    putBack(x, out, 2);
    expect(x.entries.map((e) => e.id)).toEqual(["b", "c"]);
  });

  it("the player's car is never a guest", () => {
    const x = c();
    setPlayer(x, "b");
    expect(x.entries.map((e) => [e.is_player, e.guest])).toEqual([[false, false], [true, false], [false, false]]);
  });
});

describe("the grid a race really starts on (CHAMP§8.1)", () => {
  const knockout: GridRule = { type: "knockout", last: 10 };
  const q: GridRule = { type: "qualifying" };
  const c = { settings: { grid: q } } as unknown as Championship;

  it("shows the rule taking over once its own lost its sessions", () => {
    expect(gridOf(c, knockout, { asked: knockout, runs: q, lost: true })).toEqual({ rule: q, picked: null });
    expect(gridOf(c, knockout, { asked: knockout, runs: { type: "standings" }, lost: true }).picked).toEqual({ type: "standings" });
    expect(gridOf(c, knockout, { asked: knockout, runs: knockout, lost: false }).picked).toEqual(knockout);
  });

  it("leaves out a judgement on an earlier rule", () => {
    expect(gridOf(c, { type: "random" }, { asked: knockout, runs: q, lost: true }).rule).toEqual({ type: "random" });
    expect(gridOf(c, null, undefined)).toEqual({ rule: q, picked: null });
  });
});
