// Writes what the creation wizard planned (CHAMP§14.1bis) as one draft: the
// ruleset's advice, the weekend at its share, the rounds, the field and its
// teams. Nothing is created before this, and this is all of it.
import { t } from "$lib/i18n/index.svelte";
import { trackMetres } from "$lib/detail/trackLength";
import { getModDetail } from "$lib/library/library";
import {
  applyRecommended,
  createChampionship,
  generateEntries,
  saveChampionship,
  saveTeam,
  type Generator,
  type Ruleset,
} from "./championship";
import { addRound, applySeasonFormat, fillCrews } from "./edit";
import {
  dealByCounts,
  ESTIMATED_LAP_METRES,
  lapsOn,
  plannedWeekend,
  realWeekendOf,
  teamChunks,
  timeMultiplier,
  type FieldPlan,
  type PlannedRound,
} from "./wizard";

export interface WizardChoice {
  name: string;
  ruleset: Ruleset;
  share: number;
  express: boolean;
  timeFollows: boolean;
  wearFollows: boolean;
  field: FieldPlan;
  teams: "create" | "saved" | "none";
  savedTeamIds: string[];
  playerCar: string;
  playerCategory: string | null;
  /** The cars the field is drawn from; empty: the player's category. */
  pool: string[];
  rounds: PlannedRound[];
  realWeather: boolean;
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

/** Creates the draft and returns its id. */
export async function createFromWizard(
  w: WizardChoice,
  carName: (id: string) => string,
): Promise<string> {
  const c = await createChampionship(w.name);
  c.ruleset_id = w.ruleset.id;
  c.settings = await applyRecommended(w.ruleset.id, c.settings);

  // The weekend at its share: the express one without its practices.
  const kept = c.settings.format.filter(
    (s) => !(w.express && s.kind === "practice"),
  );
  const planned = plannedWeekend(
    kept,
    c.settings.conditions,
    realWeekendOf(w.ruleset),
    w.share,
    false,
  );
  applySeasonFormat(
    c,
    kept.map((s, i) => ({
      ...s,
      duration:
        planned[i].minutes ??
        planned[i].laps ??
        lapsOrNull(planned[i].km) ??
        s.duration,
    })),
  );
  const cond = c.settings.conditions;
  cond.time_multiplier = w.timeFollows ? timeMultiplier(w.share) : 1;
  cond.wear_follows_time = w.timeFollows && w.wearFollows;
  if (w.realWeather) cond.weather = { type: "real" };

  // The rounds; a race given as a distance is counted in laps of its track.
  for (const p of w.rounds) {
    if (!p.track) continue;
    const round = addRound(c, p.track.id_interne, p.layout);
    if (planned.some((s) => s.km !== null)) {
      const metres = await lapLength(p.track.id_interne, p.layout);
      planned.forEach((s, i) => {
        if (s.km !== null) round.sessions[i].duration = lapsOn(s.km, metres);
      });
    }
  }
  c.settings.first_date = w.rounds.find((r) => r.track)?.real?.date ?? null;

  // The field: the player's car against the pool, dealt over the categories.
  const total = Object.values(w.field.counts).reduce((a, b) => a + b, 0);
  const generator: Generator = {
    mode: w.pool.length
      ? { type: "manual", car_ids: w.pool }
      : { type: "same_category" },
    opponents: Math.max(0, total - 1),
    player_car: w.playerCar,
    player_skin: null,
  };
  c.entries = await generateEntries(generator);
  c.generator = generator;
  dealByCounts(
    c.entries,
    w.ruleset.categories,
    w.field.counts,
    w.playerCategory,
  );
  fillCrews(c.entries, w.ruleset.crew);

  if (w.teams !== "none") {
    const teamed = c.entries.filter(
      (e) => w.field.teamed === null || e.category === w.field.teamed,
    );
    const player = c.entries.find((e) => e.is_player)?.id ?? null;
    const chunks = teamChunks(
      teamed.map((e) => e.id),
      player,
      w.field.perTeam,
    );
    const names = new Set<string>();
    for (const [i, chunk] of chunks.entries()) {
      let id = w.teams === "saved" ? w.savedTeamIds[i] : undefined;
      if (w.teams === "create") {
        const first = c.entries.find((e) => e.id === chunk[0]);
        let name = t("championship.wizard.teamOf", {
          car: carName(first?.car_id ?? ""),
        });
        for (let n = 2; names.has(name); n++)
          name = `${t("championship.wizard.teamOf", { car: carName(first?.car_id ?? "") })} ${n}`;
        names.add(name);
        id = (
          await saveTeam({
            id: "",
            name,
            color: TEAM_COLORS[i % TEAM_COLORS.length],
            has_logo: false,
          })
        ).id;
      }
      if (!id) continue;
      c.team_ids.push(id);
      for (const e of c.entries) if (chunk.includes(e.id)) e.team_id = id;
    }
  }

  await saveChampionship(c);
  return c.id;
}

/** A distance as laps of the estimated lap, for the season's own weekend;
 * each round counts it again on its track. */
const lapsOrNull = (km: number | null) =>
  km === null ? null : lapsOn(km, ESTIMATED_LAP_METRES);

/** The length of a track's layout in metres, else the estimated lap. */
async function lapLength(
  trackId: string,
  layout: string | null,
): Promise<number> {
  try {
    const detail = await getModDetail(trackId);
    const l = detail?.track?.layouts.find((x) => x.id === (layout ?? ""));
    return trackMetres(l?.length) ?? ESTIMATED_LAP_METRES;
  } catch (e) {
    console.warn("track length not read", e);
    return ESTIMATED_LAP_METRES;
  }
}
