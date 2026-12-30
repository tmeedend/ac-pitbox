// What the settings tab says of the rounds beside a season setting (CHAMP§5.3):
// how many rounds have a value of their own.
import type { ConditionOverrides, Round } from "./championship";
import { isSprintWeekend } from "./weekend";

export type OwnKey = keyof ConditionOverrides;

const LENGTH_KEYS: readonly OwnKey[] = ["practice_min", "qualifying_min", "race_laps"];

/** The rounds with a value of their own for one of `keys`, on the round or on
 * one of its days; for the lengths, also a length set on a session, which the
 * season's never reaches. */
export function roundsWithOwn(rounds: readonly Round[], keys: readonly OwnKey[]): number {
  const has = (o: ConditionOverrides) => keys.some((k) => o[k] !== undefined);
  const timed = keys.some((k) => LENGTH_KEYS.includes(k));
  return rounds.filter(
    (r) => has(r.overrides) || Object.values(r.days).some(has) || (timed && r.sessions.some((s) => s.duration !== null)),
  ).length;
}

/** The year the real dates of the rounds are in, "2025–2026" for a season
 * over two: the dates say it, whatever ruleset the season is on now. */
export function calendarYears(dates: Iterable<string>): string {
  const years = [...new Set([...dates].map((d) => d.slice(0, 4)))].sort();
  return years.length > 1 ? `${years[0]}–${years.at(-1)}` : (years[0] ?? "");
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
