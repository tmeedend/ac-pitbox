// The Preparation tab of a draft (CHAMP§14.2): the checks before « Start the
// season », each with what it found. The validation's anomalies (CHAMP§13)
// fall to the check they concern, the others are lines of their own. Pure,
// for Vitest.
import type { ChampionshipIssue, IssueCode } from "./championship";
import { cardProblem, isMissingContent } from "./missing";

export type CheckId = "ruleset" | "weekend" | "field" | "calendar" | "content" | "real_weather" | "issue";

export interface Check {
  id: CheckId;
  /** What there is to look at; none: done. */
  issues: ChampionshipIssue[];
}

const OF: Partial<Record<IssueCode, CheckId>> = {
  playoffs_inconsistent: "ruleset",
  no_entries: "field",
  player_not_entered: "field",
  car_in_showcase: "field",
  class_unknown: "field",
  category_missing: "field",
  crew_size: "field",
  crew_category_missing: "field",
  no_rounds: "calendar",
};

/** The checks, in the order the tab shows them: the four of the season's
 * shape, the missing content, then one line per kind of anomaly left, however
 * many rounds have it. A note (`info`) is no point to look at. */
export function checks(issues: ChampionshipIssue[]): Check[] {
  const fixed: Check[] = (["ruleset", "weekend", "field", "calendar", "content"] as const).map((id) => ({
    id,
    issues: [],
  }));
  const rest: Check[] = [];
  for (const i of issues) {
    if (i.severity === "info") continue;
    const id = isMissingContent(i) ? "content" : OF[i.code];
    if (id) fixed.find((c) => c.id === id)!.issues.push(i);
    else {
      const same = rest.find((c) => c.issues[0].code === i.code);
      if (same) same.issues.push(i);
      else rest.push({ id: i.code === "real_weather_missing" ? "real_weather" : "issue", issues: [i] });
    }
  }
  return [...fixed, ...rest];
}

/** How many checks have something to look at. */
export const toLook = (list: Check[]): number => list.filter((c) => c.issues.length > 0).length;

/** Why « Start the season » is refused, as a key: no round, or the round it
 * opens cannot run. `null` when it can start. `reading`: that round's real
 * weather is being read. */
export function startBlocker(issues: ChampionshipIssue[], firstRound: string | null, reading = false): string | null {
  if (firstRound === null) return "championship.issue.noRounds";
  return cardProblem(issues, firstRound, reading);
}

/** The rounds that share a line: « R1, R3 · its text », each round once; the
 * text alone when it concerns the whole season. */
export function linesByText(items: { round: string | null; text: string }[]): string[] {
  const by = new Map<string, Set<string>>();
  for (const { round, text } of items) {
    const rounds = by.get(text) ?? new Set();
    if (round) rounds.add(round);
    by.set(text, rounds);
  }
  return [...by].map(([text, rounds]) => (rounds.size ? `${[...rounds].join(", ")} · ${text}` : text));
}
