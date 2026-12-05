// The words of the championships' screens: every code the backend sends,
// mapped to its i18n key here once — written in full so the conventions check
// can verify each key exists.
import { ISSUE_KEYS as WEATHER_ISSUE_KEYS } from "$lib/weather/plans";
import { t } from "$lib/i18n/index.svelte";
import type {
  ChampionshipIssue,
  ChampionshipState,
  GridRule,
  IssueCode,
  PenaltyKind,
  PoolMode,
  RoundState,
  Ruleset,
  SessionKind,
  Template,
} from "./championship";

export const STATE_KEYS: Record<ChampionshipState, string> = {
  draft: "championship.state.draft",
  active: "championship.state.active",
  finished: "championship.state.finished",
};

export const ROUND_STATE_KEYS: Record<RoundState, string> = {
  run: "championship.round.run",
  next: "championship.round.next",
  upcoming: "championship.round.upcoming",
  blocked: "championship.round.blocked",
};

export const SESSION_KEYS: Record<SessionKind, string> = {
  practice: "championship.session.practice",
  qualifying: "championship.session.qualifying",
  qualifying_by_exit: "championship.session.qualifyingByExit",
  race: "championship.session.race",
  sprint_race: "championship.session.sprintRace",
};

export const TEMPLATE_KEYS: Record<Template, string> = {
  grand_prix: "championship.template.grandPrix",
  sprint: "championship.template.sprint",
  race_only: "championship.template.raceOnly",
  endurance: "championship.template.endurance",
  oval: "championship.template.oval",
};
export const TEMPLATES: Template[] = ["grand_prix", "sprint", "race_only", "endurance", "oval"];

export const GRID_KEYS: Record<GridRule["type"], string> = {
  qualifying: "championship.grid.qualifying",
  standings: "championship.grid.standings",
  reverse_standings: "championship.grid.reverseStandings",
  reverse_top_of_previous_race: "championship.grid.reverseTop",
  previous_race_order: "championship.grid.previousRace",
  random: "championship.grid.random",
  fixed: "championship.grid.fixed",
};
export const GRID_TYPES: GridRule["type"][] = [
  "qualifying",
  "standings",
  "reverse_standings",
  "reverse_top_of_previous_race",
  "previous_race_order",
  "random",
];

export const PENALTY_KEYS: Record<PenaltyKind["type"], string> = {
  time_added: "championship.penalty.timeAdded",
  places_at_finish: "championship.penalty.placesAtFinish",
  points_deducted: "championship.penalty.pointsDeducted",
  grid_places: "championship.penalty.gridPlaces",
  disqualified: "championship.penalty.disqualified",
};
export const PENALTY_TYPES: PenaltyKind["type"][] = [
  "time_added",
  "places_at_finish",
  "points_deducted",
  "grid_places",
  "disqualified",
];

export const POOL_KEYS: Record<PoolMode["type"], string> = {
  same_car: "championship.generator.sameCar",
  same_brand_class: "championship.generator.sameBrandClass",
  same_category: "championship.generator.sameCategory",
  manual: "championship.generator.manual",
};

const ISSUE_KEYS: Record<Exclude<IssueCode, "weather">, string> = {
  track_missing: "championship.issue.trackMissing",
  layout_missing: "championship.issue.layoutMissing",
  car_missing: "championship.issue.carMissing",
  car_in_showcase: "championship.issue.carInShowcase",
  track_in_showcase: "championship.issue.trackInShowcase",
  skin_missing: "championship.issue.skinMissing",
  no_entries: "championship.issue.noEntries",
  no_rounds: "championship.issue.noRounds",
  player_not_entered: "championship.issue.playerNotEntered",
  grid_exceeds_track: "championship.issue.gridExceedsTrack",
  points_shorter_than_grid: "championship.issue.pointsShorterThanGrid",
  team_without_entries: "championship.issue.teamWithoutEntries",
  round_order_undetermined: "championship.issue.roundOrderUndetermined",
  launch_shape_unsupported: "championship.issue.launchShapeUnsupported",
  grid_after_qualifying: "championship.issue.gridAfterQualifying",
  qualifying_by_exit_as_qualifying: "championship.issue.qualifyingByExit",
  real_weather_missing: "championship.issue.realWeatherMissing",
  no_ai_line: "championship.issue.noAiLine",
};

/** A season of a discipline, by its discipline (DISC§2). */
export const DISCIPLINE_SEASON_KEYS: Record<string, string> = {
  grand_prix: "disciplines.grandPrix.season",
};

/** A ruleset's name on screen: a built-in season is named in the player's
 * language, a copy or the user's own keeps its name. */
export function rulesetName(r: Ruleset): string {
  const key = r.builtin && r.discipline ? DISCIPLINE_SEASON_KEYS[r.discipline] : undefined;
  return key && r.season ? t(key, { year: r.season }) : r.name;
}

/** The explanation of a season's era (DISC§2): its text is under the era's
 * first year, in the discipline's keys. `null` for a ruleset of no discipline. */
export function eraTextKey(r: Ruleset): string | null {
  if (r.discipline !== "grand_prix" || !r.era) return null;
  return `disciplines.grandPrix.era.y${r.era.slice(0, 4)}`;
}

/** The line a season adds to its era's explanation, when it has one. */
export function seasonNoteKey(r: Ruleset): string | null {
  if (r.discipline !== "grand_prix" || !r.has_note || !r.season) return null;
  return `disciplines.grandPrix.note.y${r.season}`;
}

/** The key of an issue, the weather's own when it comes from the plan. */
export function issueKey(i: ChampionshipIssue): string {
  if (i.code === "weather" && i.weather) return WEATHER_ISSUE_KEYS[i.weather.code];
  return ISSUE_KEYS[i.code as Exclude<IssueCode, "weather">] ?? "championship.issue.unknown";
}
