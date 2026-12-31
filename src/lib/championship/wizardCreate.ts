// Writes what the creation wizard planned (CHAMP§14.1bis) as one draft: the
// ruleset's advice, the weekend at its share, the rounds, the field and its
// teams. Nothing is created before this, and this is all of it.
import { t } from "$lib/i18n/index.svelte";
import { getModDetail } from "$lib/library/library";
import {
  listWeatherPlans,
  saveWeatherPlan,
  type WeatherIntent,
} from "$lib/weather/weather";
import {
  advisedSettings,
  applyRecommended,
  createChampionship,
  deleteChampionship,
  deleteTeam,
  fuelIssues,
  type Championship,
  type ChampionshipIssue,
  saveChampionship,
  saveTeam,
  type Generator,
  type PoolMode,
  type WeatherChoice,
  type RoundWeekend,
  type Ruleset,
} from "./championship";
import { addRound, applySeasonFormat, fillCrews, newId } from "./edit";
import { drawField, drawnTeams, type FieldInput } from "./fieldDraw";
import {
  ESTIMATED_LAP_METRES,
  keptSessions,
  layoutFacts,
  lapsOn,
  ownHours,
  plannedWeekend,
  realWeekendOf,
  roundEvent,
  roundPlan,
  roundDate,
  type LiveryFacts,
  timeMultiplier,
  type PlannedRound,
  type PlannedSession,
  type WeekendChoice,
} from "./wizard";

/** The season's weather (CHAMP§14.1bis): one sky for every round, a plan
 * drawn by each round on its seed, or the archives of each round's place and
 * date. */
export type WeatherKind = "fixed" | "drawn" | "real";

export interface WizardChoice {
  name: string;
  ruleset: Ruleset;
  weekend: WeekendChoice;
  /** The real calendar's weekends, by date (CHAMP§6.3). */
  roundWeekends: RoundWeekend[];
  /** Each day of the weekend runs on its own day (CHAMP§6.3). */
  spread: boolean;
  timeFollows: boolean;
  wearFollows: boolean;
  /** What the field is drawn from, as the field step showed it. */
  field: FieldInput;
  teams: "create" | "saved" | "none";
  savedTeamIds: string[];
  /** Where the opponents are drawn from: what the championship keeps, to
   * draw again. */
  poolMode: PoolMode;
  /** In the same car, what its liveries declare, to name the teams. */
  liveryFacts: LiveryFacts[];
  rounds: PlannedRound[];
  weather: WeatherKind;
  /** The drawn plan's intent. */
  intent: WeatherIntent;
  /** The generator's centre and aggression (CHAMP§7.1). */
  aiLevel: number;
  aggression: number;
  /** The fixed weather: the season's default sky, air and start
   * (CHAMP§5.3); `weather` null keeps the ruleset's. */
  fixed: { weather: string | null; airC: number; hour: number };
  /** How far the level moves the driver categories' bands (CHAMP§14.1bis). */
  bandShift: number;
}

/** A created team is named after its car. */
export const teamOfCar = (car: string): string => t("championship.wizard.teamOf", { car });

/** Creates the draft and returns its id. A step that fails takes back what
 * was already written — the draft and the teams made for it —, so that a
 * failed creation leaves nothing half-made. */
export async function createFromWizard(
  w: WizardChoice,
  carName: (id: string) => string,
): Promise<string> {
  const c = await createChampionship(w.name);
  const madeTeams: string[] = [];
  try {
    await fill(c, w, carName, madeTeams);
  } catch (e) {
    const warn = (u: unknown) => console.warn("wizard: not taken back", u);
    for (const id of madeTeams) await deleteTeam(id).catch(warn);
    await deleteChampionship(c.id).catch(warn);
    throw e;
  }
  return c.id;
}

/** The fuel warnings of the season as it would be created, nothing written
 * (CHAMP§14.1bis). */
export async function wizardFuelIssues(w: WizardChoice): Promise<ChampionshipIssue[]> {
  const settings = await advisedSettings(w.ruleset.id);
  const c = { id: "wizard", name: w.name, team_ids: [], rounds: [], entries: [], settings } as unknown as Championship;
  await layOut(c, w);
  // Real weather is read once the season exists: without it no launch is
  // built, and the sky does not change the fuel.
  c.settings.conditions.weather = { type: "simple", weather: "3_clear" };
  return fuelIssues(c);
}

/** The season's settings, rounds and field, on `c`; returns the field drawn. */
async function layOut(c: Championship, w: WizardChoice): Promise<ReturnType<typeof drawField>> {
  c.ruleset_id = w.ruleset.id;
  c.settings = await applyRecommended(w.ruleset.id, c.settings);
  c.settings.ai_level = w.aiLevel;
  c.settings.aggression = w.aggression;
  // Without categories there is no band to move: a level away from the advised
  // one would otherwise move the bands of a ruleset chosen later.
  c.settings.category_shift = w.ruleset.categories.length ? w.bandShift : 0;

  // The season's weekend on the estimated lap; each round counts it again on
  // its own track. Dropped practices leave the format.
  const format = c.settings.format;
  const kept = keptSessions(format, w.weekend.practice);
  c.settings.spread = w.spread;
  const real = realWeekendOf(w.ruleset);
  const base = { ...c.settings.conditions };
  const planned = plannedWeekend(format, base, real, w.weekend);
  applySeasonFormat(
    c,
    kept.map((s, i) => ({
      ...s,
      duration: durationOf(planned[i], ESTIMATED_LAP_METRES) ?? s.duration,
    })),
  );
  const cond = c.settings.conditions;
  cond.time_multiplier = w.timeFollows ? timeMultiplier(w.weekend.share) : 1;
  cond.wear_follows_time = w.timeFollows && w.wearFollows;
  if (w.weather === "real") cond.weather = { type: "real" };
  if (w.weather === "fixed") {
    if (w.fixed.weather) cond.weather = { type: "simple", weather: w.fixed.weather };
    cond.ambient_c = w.fixed.airC;
    cond.time_hours = w.fixed.hour;
  }

  // The rounds, each weekend on its track: a race distance in its laps, a
  // short session in its minutes (CHAMP§14.1bis).
  for (const p of w.rounds) {
    if (!p.track) continue;
    const round = addRound(c, p.track.id_interne, p.layout);
    // The event keeps its name on another circuit (CHAMP§5.1).
    round.name = p.real?.name ?? null;
    // A real round on its real date, an added one at the cadence; the others
    // are dated on save (CHAMP§5.6).
    round.date = roundDate(p);
    round.real_date = p.real?.date ?? null;
    const { metres } = await trackFacts(p.track.id_interne, p.layout);
    // A round of its own length runs it, and scores at its event (CHAMP§7).
    round.event = roundEvent(w.ruleset.events, p.real) ?? round.event;
    const plan = roundPlan(format, real, w.roundWeekends, p.real);
    const lengths = plannedWeekend(plan.format, base, plan.real, w.weekend, metres);
    round.format_overridden = plan.own;
    round.sessions = keptSessions(plan.format, w.weekend.practice).map((s, i) => ({
      ...s,
      ...(plan.own ? {} : ownHours(s, kept[i])),
      duration: durationOf(lengths[i], metres) ?? s.duration,
    }));
  }
  const first = w.rounds.find((r) => r.track);
  c.settings.first_date = first ? roundDate(first) : null;

  // The field the step showed: the same input draws the same one.
  const draw = drawField(w.field);
  for (const e of draw.entries) e.id = newId("e");
  c.entries = draw.entries;
  c.generator = {
    mode: w.poolMode,
    opponents: Math.max(0, Object.values(w.field.plan.counts).reduce((a, b) => a + b, 0) - 1),
    player_car: w.field.playerCar,
    player_skin: draw.entries[0].skin,
  } satisfies Generator;
  fillCrews(c.entries, w.ruleset.crew);
  return draw;
}

async function fill(
  c: Championship,
  w: WizardChoice,
  carName: (id: string) => string,
  madeTeams: string[],
): Promise<void> {
  const draw = await layOut(c, w);
  // The plan is each round's, drawn on its own seed (METEO§5.5).
  if (w.weather === "drawn") {
    const drawn = await drawnPlan(w.intent);
    for (const round of c.rounds) round.overrides.weather = drawn;
  }

  const named = drawnTeams(draw.units, w.field.sameCar && w.liveryFacts, (id) => teamOfCar(carName(id)));
  for (const [i, unit] of draw.units.filter((u) => u.team).entries()) {
    let id = w.teams === "saved" ? w.savedTeamIds[i] : undefined;
    if (w.teams === "create") {
      id = (await saveTeam({ id: "", ...named[i], has_logo: false })).id;
      madeTeams.push(id);
    }
    if (!id) continue;
    c.team_ids.push(id);
    for (const e of unit.entries) e.team_id = id;
  }

  await saveChampionship(c);
}

/** A planned session's duration on a lap of `metres`: its minutes, its
 * laps, its distance in laps; null for a one-lap qualifying. */
function durationOf(p: PlannedSession, metres: number): number | null {
  return p.minutes ?? p.laps ?? (p.km === null ? null : lapsOn(p.km, metres));
}

/** An installed track's layout: its lap, the estimated one if unread, and
 * the cars it can start. */
export async function trackFacts(
  trackId: string,
  layout: string | null,
): Promise<ReturnType<typeof layoutFacts>> {
  try {
    const detail = await getModDetail(trackId);
    return layoutFacts(detail?.track?.layouts ?? [], layout);
  } catch (e) {
    console.warn("track not read", e);
    return layoutFacts([], layout);
  }
}

/** The generated plan of `intent` the wizard's seasons share, saved once in
 * the user's plans under its name (METEO§5). */
async function drawnPlan(intent: WeatherIntent): Promise<WeatherChoice> {
  const name = t(`championship.wizard.planName.${intent}`);
  const plans = await listWeatherPlans();
  let plan = plans.find(
    (p) =>
      p.origin === "pit_box" &&
      "generated" in p.content &&
      p.content.generated.intent === intent &&
      p.name === name,
  );
  plan ??= await saveWeatherPlan({
    id: "",
    name,
    description: null,
    origin: "pit_box",
    content: {
      generated: { intent, volatility: 0.5, target_duration_min: null },
    },
    loop_at_end: false,
  });
  return { type: "plan", id: plan.id, name: plan.name };
}
