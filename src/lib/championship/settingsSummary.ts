// What the settings tab says of the rounds beside a season setting (CHAMP§5.3):
// how many rounds have a value of their own.
import type { ConditionOverrides, Round } from "./championship";
import { isSprintWeekend } from "./weekend";

export type OwnKey = keyof ConditionOverrides;

/** The rounds with a value of their own for one of `keys`, on the round or on
 * one of its days. */
export function roundsWithOwn(rounds: readonly Round[], keys: readonly OwnKey[]): number {
  const has = (o: ConditionOverrides) => keys.some((k) => o[k] !== undefined);
  return rounds.filter((r) => has(r.overrides) || Object.values(r.days).some(has)).length;
}

/** The rounds with a weekend of their own, and whether they are all sprint
 * ones in a season that is not made of them. */
export function ownWeekends(
  rounds: readonly Pick<Round, "format_overridden" | "sessions">[],
  format: readonly { kind: Round["sessions"][number]["kind"] }[],
): { count: number; sprint: boolean } {
  const own = rounds.filter((r) => r.format_overridden);
  return {
    count: own.length,
    sprint: own.length > 0 && !isSprintWeekend(format) && own.every((r) => isSprintWeekend(r.sessions)),
  };
}
