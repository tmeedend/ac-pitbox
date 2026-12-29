// What a season lacks from the library (CHAMP§5.2, §13): the tracks, layouts,
// cars and liveries its anomalies name, gathered once for the whole
// championship, and the word a round card shows for what keeps it from
// running. Pure, for Vitest.
import type { ChampionshipIssue, IssueCode } from "./championship";

export interface Missing {
  /** The id the library lacks. */
  id: string;
  /** How many rounds (a track, a layout) or entries (a car, a livery) need it. */
  uses: number;
}

export interface MissingContent {
  tracks: Missing[];
  layouts: Missing[];
  cars: Missing[];
  skins: Missing[];
}

function gather(issues: ChampionshipIssue[], code: IssueCode): Missing[] {
  const by = new Map<string, number>();
  for (const i of issues) {
    if (i.code === code && i.subject) by.set(i.subject, (by.get(i.subject) ?? 0) + 1);
  }
  return [...by].map(([id, uses]) => ({ id, uses })).sort((a, b) => a.id.localeCompare(b.id));
}

export function missingContent(issues: ChampionshipIssue[]): MissingContent {
  return {
    tracks: gather(issues, "track_missing"),
    layouts: gather(issues, "layout_missing"),
    cars: gather(issues, "car_missing"),
    skins: gather(issues, "skin_missing"),
  };
}

export function hasMissing(m: MissingContent): boolean {
  return m.tracks.length + m.layouts.length + m.cars.length + m.skins.length > 0;
}

/** The issues that concern round `roundId`: its own, and those of the whole
 * season (an entry's car is missing in every round). */
export function issuesOfRound(issues: ChampionshipIssue[], roundId: string): ChampionshipIssue[] {
  return issues.filter((i) => i.round_id === roundId || i.round_id === null);
}

const CONTENT: IssueCode[] = ["track_missing", "layout_missing", "car_missing", "skin_missing"];

/** Whether an issue is missing content, listed at the championship's level
 * rather than repeated on every round. */
export const isMissingContent = (i: ChampionshipIssue) => CONTENT.includes(i.code);

/** Being read, not to fix: the one word here that is no warning. */
export const WEATHER_READING = "championship.card.weatherReading";

/** The word a round card shows for what keeps it from running, the missing
 * content named first — track, cars, or both — then the other blockers.
 * `null` when nothing blocks it. `reading`: its real weather is being read,
 * which is no failure and comes after any other blocker. */
export function cardProblem(issues: ChampionshipIssue[], roundId: string, reading = false): string | null {
  const mine = issuesOfRound(issues, roundId).filter((i) => i.severity === "blocking");
  if (mine.length === 0) return null;
  const track = mine.some((i) => i.code === "track_missing" || i.code === "layout_missing");
  const cars = mine.some((i) => i.code === "car_missing");
  if (track && cars) return "championship.card.trackAndCarsMissing";
  if (track) return mine.some((i) => i.code === "track_missing") ? "championship.card.trackMissing" : "championship.card.layoutMissing";
  if (cars) return "championship.card.carMissing";
  const first = (reading && mine.find((i) => i.code !== "real_weather_missing")) || mine[0];
  switch (first.code) {
    case "car_in_showcase":
    case "track_in_showcase":
      return "championship.card.inShowcase";
    case "grid_exceeds_track":
      return "championship.card.gridExceedsTrack";
    case "real_weather_missing":
      return reading ? WEATHER_READING : "championship.card.weather";
    case "weather":
      return "championship.card.weather";
    case "player_not_entered":
    case "no_entries":
      return "championship.card.entries";
    default:
      return "championship.round.blocked";
  }
}
