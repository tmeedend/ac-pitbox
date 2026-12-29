import { describe, expect, it, vi } from "vitest";

// The backend, answered by command: a blank draft, the settings as given, no
// field, and the championship as saved.
const saved: { championship: unknown }[] = [];
const drawn: { mode: unknown; player_skin: string | null }[] = [];
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(async (cmd: string, args: Record<string, unknown>) => {
    switch (cmd) {
      case "championship_create":
        return {
          id: "c",
          name: args.name,
          team_ids: [],
          entries: [],
          rounds: [],
          settings: {
            format: [{ kind: "race", duration: null, grid: null }],
            conditions: { time_hours: 13 },
          },
        };
      case "championship_apply_recommended":
        return args.settings;
      case "championship_generate":
        drawn.push(args.generator as (typeof drawn)[number]);
        return [];
      case "championship_save":
        saved.push({ championship: args.championship });
        return args.championship;
      default:
        return null;
    }
  }),
}));
vi.mock("$lib/i18n/index.svelte", () => ({ t: (key: string) => key }));
// No track detail: each round counts on the estimated lap.
vi.mock("$lib/library/library", () => ({ getModDetail: async () => null, listLibrary: async () => [] }));

const { createFromWizard } = await import("./wizardCreate");
import { emptyRuleset } from "./edit";
import type { Championship, RealRound, Session } from "./championship";
import type { ModCard } from "$lib/library/library";
import type { WizardChoice } from "./wizardCreate";

const real = (track: string, date: string): RealRound => ({ track, layout: null, date });

function choice(rounds: RealRound[]): WizardChoice {
  return {
    name: "Real season",
    ruleset: { ...emptyRuleset("r"), real: { weekend: [], field: null, calendar: rounds } },
    weekend: { share: 1, practice: "real", qualifying: "real" },
    roundWeekends: [],
    spread: false,
    timeFollows: false,
    wearFollows: false,
    field: { counts: { "": 1 }, perTeam: 2, teamed: null },
    teams: "none",
    savedTeamIds: [],
    playerCar: "car",
    playerCategory: null,
    poolMode: { type: "same_category" },
    pool: [],
    liveries: [],
    liveryFacts: [],
    rounds: rounds.map((r) => ({
      track: { id_interne: r.track } as ModCard,
      layout: null,
      real: r,
      status: "installed",
    })),
    weather: "fixed",
    intent: "dry",
    aiLevel: 95,
    aggression: 0,
    bandShift: 0,
    fixed: { weather: null, airC: 22, hour: 14 },
  } as WizardChoice;
}

describe("createFromWizard", () => {
  // CHAMP§5.6, CHAMP§7: a real season keeps each round's real date, not a
  // fortnight after the first — Le Mans on 15 June, not on 13 April.
  it("dates each round of a real season on its real date", async () => {
    const calendar = [
      real("losail", "2024-03-02"),
      real("imola", "2024-04-21"),
      real("le_mans", "2024-06-15"),
      real("bahrain", "2024-11-02"),
    ];
    await createFromWizard(choice(calendar), (id) => id);
    const c = saved.at(-1)?.championship as Championship;
    expect(
      c.rounds.map((r) => [r.track_id, r.date]),
      "each round on its real date",
    ).toEqual(calendar.map((r) => [r.track, r.date]));
  });

  // CHAMP§14.1bis: the field is drawn from the cars in the wizard's order,
  // the closest to the season's year first; the season keeps the choice made.
  it("draws the field in the pool's order and keeps the pool chosen", async () => {
    await createFromWizard({ ...choice([]), pool: ["car_2026", "car_2020"] }, (id) => id);
    expect(drawn.at(-1)?.mode, "as listed").toEqual({ type: "manual", car_ids: ["car_2026", "car_2020"] });
    expect((saved.at(-1)?.championship as Championship).generator, "to draw again").toMatchObject({
      mode: { type: "same_category" },
    });
  });

  // CHAMP§6.3: each round runs its real days and hours, a sprint round its
  // own weekend; « short » keeps the one practice before the qualifying.
  it("gives each round its real weekend, one practice at the short choice", async () => {
    const at = (kind: string, day: number, start: number | null, placed = "sourced") =>
      ({ kind, duration: null, grid: null, day, start_hours: start, placed }) as Session;
    const calendar = [real("suzuka", "2026-03-29"), real("shanghai", "2026-03-15")];
    const w = choice(calendar);
    w.weekend.practice = "short";
    w.spread = true;
    w.roundWeekends = [
      { date: "2026-03-29", real: [], own: false, sessions: [at("race", 0, 14)] },
      {
        date: "2026-03-15",
        real: [],
        own: true,
        sessions: [
          at("practice", -2, 11.5),
          at("qualifying", -2, 15.5),
          at("practice", -1, 9),
          at("sprint_race", -1, 11),
          { ...at("race", 0, 15), grid: { type: "session_result", session: 3 } },
        ],
      },
    ];
    await createFromWizard(w, (id) => id);
    const c = saved.at(-1)?.championship as Championship;
    expect(c.settings.spread).toBe(true);
    expect(c.rounds.map((r) => r.format_overridden)).toEqual([false, true]);
    expect(c.rounds[0].sessions[0], "the round's own hour").toMatchObject({ day: 0, start_hours: 14, placed: "sourced" });
    expect(c.rounds[1].sessions.map((s) => [s.kind, s.day, s.start_hours])).toEqual([
      ["practice", -2, 11.5],
      ["qualifying", -2, 15.5],
      ["sprint_race", -1, 11],
      ["race", 0, 15],
    ]);
    expect(c.rounds[1].sessions[3].grid, "still read from the sprint").toEqual({ type: "session_result", session: 2 });
  });

  // CHAMP§7.1: the player's livery is never given to an opponent, chosen or not.
  it("names the player's livery, so that no opponent in the same car takes it", async () => {
    const liveryFacts = [{ id: "00_first", team: null }, { id: "01_second", team: null }];
    await createFromWizard({ ...choice([]), pool: ["car"], liveryFacts }, (id) => id);
    expect(drawn.at(-1)?.player_skin, "the folder's first").toBe("00_first");
  });

  // CHAMP§7.3: the season keeps the shift of its categories' bands, and only
  // when its ruleset has categories to move.
  it("keeps the bands' shift only under a ruleset with driver categories", async () => {
    const w = { ...choice([]), bandShift: -5 };
    await createFromWizard(w, (id) => id);
    expect((saved.at(-1)?.championship as Championship).settings.category_shift, "no category").toBe(0);
    w.ruleset = { ...w.ruleset, categories: [{ id: "pro", ai_level: [95, 100] }] };
    await createFromWizard(w, (id) => id);
    expect((saved.at(-1)?.championship as Championship).settings.category_shift, "Pro moved").toBe(-5);
  });
});
