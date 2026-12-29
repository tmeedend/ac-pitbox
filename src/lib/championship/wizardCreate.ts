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
  applyRecommended,
  championshipCarClasses,
  createChampionship,
  deleteChampionship,
  deleteTeam,
  type Championship,
  generateEntries,
  saveChampionship,
  saveTeam,
  type Generator,
  type PoolMode,
  type WeatherChoice,
  type RoundWeekend,
  type Ruleset,
} from "./championship";
import { drawByClass } from "./generator";
import { addRound, applySeasonFormat, fillCrews } from "./edit";
import {
  dealField,
  fieldGroups,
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
  shiftedBands,
  teamChunks,
  teamedEntries,
  teamNameOf,
  type LiveryFacts,
  timeMultiplier,
  type FieldPlan,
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
  field: FieldPlan;
  teams: "create" | "saved" | "none";
  savedTeamIds: string[];
  playerCar: string;
  playerCategory: string | null;
  /** Where the opponents are drawn from: what the championship keeps, to
   * draw again. */
  poolMode: PoolMode;
  /** The cars of that pool in the order the field takes them. */
  pool: string[];
  /** In the same car, its liveries in the order the field takes them
   * (`liveryOrder`), and what each declares, to name the teams. */
  liveries: string[];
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

/** Team colours, in turn: data of the user's teams, not of the interface. */
const TEAM_COLORS = [
  "#c8102e",
  "#1f5fbf",
  "#e8a317",
  "#2e8b57",
  "#7b3fa0",
  "#d2691e",
  "#20a0a0",
  "#808080",
];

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

async function fill(
  c: Championship,
  w: WizardChoice,
  carName: (id: string) => string,
  madeTeams: string[],
): Promise<void> {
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
  const drawn = w.weather === "drawn" ? await drawnPlan(w.intent) : null;

  // The rounds, each weekend on its track: a race distance in its laps, a
  // short session in its minutes (CHAMP§14.1bis).
  for (const p of w.rounds) {
    if (!p.track) continue;
    const round = addRound(c, p.track.id_interne, p.layout);
    // A real round on its real date, an added one at the cadence; the others
    // are dated on save (CHAMP§5.6).
    round.date = roundDate(p);
    // The plan is the round's, drawn on its own seed (METEO§5.5).
    if (drawn) round.overrides.weather = drawn;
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

  // The field: the player's car against the pool, dealt over the categories.
  const total = Object.values(w.field.counts).reduce((a, b) => a + b, 0);
  const sameCar = w.poolMode.type === "same_car";
  const generator: Generator = {
    mode: w.poolMode,
    opponents: Math.max(0, total - 1),
    player_car: w.playerCar,
    // Named even when not chosen — the folder's first, the one an unnamed livery
    // runs —, or an opponent in the same car could take it.
    player_skin: (sameCar ? w.liveries[0] : w.liveryFacts[0]?.id) ?? null,
  };
  let classOf: Record<string, string> = {};
  if (w.field.classes) {
    classOf = await championshipCarClasses([...w.pool, w.playerCar], w.ruleset.car_classes);
    c.entries = await drawByClass(generateEntries, generator, w.pool, w.field.counts, classOf);
  } else
    c.entries = await generateEntries(sameCar ? generator : { ...generator, mode: { type: "manual", car_ids: w.pool } });
  // The same car: one livery each, in the order that keeps a team's together.
  if (sameCar && w.liveries.length)
    c.entries.forEach((e, k) => (e.skin = w.liveries[k % w.liveries.length]));
  c.generator = generator;
  // Each opponent at the middle of its category's band, moved by the level.
  const categories = shiftedBands(w.ruleset.categories, w.bandShift);
  const groups = fieldGroups(categories, w.field, c.entries, classOf, w.playerCategory);
  dealField(categories, groups, w.playerCategory);
  fillCrews(c.entries, w.ruleset.crew);

  if (w.teams !== "none") {
    const player = c.entries.find((e) => e.is_player)?.id ?? null;
    const chunks = groups.flatMap((g) =>
      teamChunks(
        teamedEntries(g.entries, g.teamed, g.counts[""] ?? 0).map((e) => e.id),
        player,
        g.perTeam,
      ),
    );
    const names = new Set<string>();
    for (const [i, chunk] of chunks.entries()) {
      let id = w.teams === "saved" ? w.savedTeamIds[i] : undefined;
      if (w.teams === "create") {
        const first = c.entries.find((e) => e.id === chunk[0]);
        const skins = c.entries
          .filter((e) => chunk.includes(e.id))
          .map((e) => e.skin ?? "");
        let name =
          (sameCar ? teamNameOf(skins, w.liveryFacts) : null) ??
          t("championship.wizard.teamOf", {
            car: carName(first?.car_id ?? ""),
          });
        const base = name;
        for (let n = 2; names.has(name); n++) name = `${base} ${n}`;
        names.add(name);
        id = (
          await saveTeam({
            id: "",
            name,
            color: TEAM_COLORS[i % TEAM_COLORS.length],
            has_logo: false,
          })
        ).id;
        madeTeams.push(id);
      }
      if (!id) continue;
      c.team_ids.push(id);
      for (const e of c.entries) if (chunk.includes(e.id)) e.team_id = id;
    }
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
