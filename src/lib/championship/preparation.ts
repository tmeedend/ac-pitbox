// The Preparation tab of a draft (CHAMP§14.2): the checks before « Start the
// season », each with what it found. The validation's anomalies (CHAMP§13)
// fall to the check they concern, the others are lines of their own. Pure,
// for Vitest.
import type { ChampionshipIssue, IssueCode } from "./championship";
import { cardProblem, isMissingContent } from "./missing";

export type CheckId = "ruleset" | "weekend" | "field" | "calendar" | "content" | "issue";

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
 * shape, the missing content, then one line per anomaly left. A note (`info`)
 * is no point to look at. */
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
    else rest.push({ id: "issue", issues: [i] });
  }
  return [...fixed, ...rest];
}

/** How many checks have something to look at. */
export const toLook = (list: Check[]): number => list.filter((c) => c.issues.length > 0).length;

/** Why « Start the season » is refused, as a key: no round, or the round it
 * opens cannot run. `null` when it can start. */
export function startBlocker(issues: ChampionshipIssue[], firstRound: string | null): string | null {
  if (firstRound === null) return "championship.issue.noRounds";
  return cardProblem(issues, firstRound);
}
