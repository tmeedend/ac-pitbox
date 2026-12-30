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

/** The season's length a session reads when it has none of its own; a one-lap
 * qualifying reads none. */
const LENGTH_OF = {
  practice: "practice_min",
  qualifying: "qualifying_min",
  qualifying_by_exit: "qualifying_min",
  one_lap_qualifying: null,
  race: "race_laps",
  sprint_race: "race_laps",
} as const;

/** The rounds the season's session lengths still reach: not run (`done`), one
 * session at least with no length of its own, on the session, its day or its
 * round. */
export function reachedByLengths(
  rounds: readonly Pick<Round, "id" | "sessions" | "overrides" | "days">[],
  done: readonly string[] = [],
): number {
  return rounds.filter((r) => !done.includes(r.id)).filter((r) =>
    r.sessions.some((s) => {
      const key = LENGTH_OF[s.kind];
      return (
        key !== null && s.duration === null && r.overrides[key] === undefined && r.days[s.day ?? 0]?.[key] === undefined
      );
    }),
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
