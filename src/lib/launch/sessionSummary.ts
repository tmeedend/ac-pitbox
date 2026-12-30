// The one line under the session type in the column (SESSION§1.1): what the
// type will be driven with, readable without opening its settings.
import type { RaceSetup, SessionType } from "$lib/launch/launch";

/** The settings the line speaks of, out of `RaceSetup`. */
export type SummarySettings = Pick<RaceSetup, "practice_start" | "ghost_car" | "laps" | "qualify_minutes">;

export function summarySettings(s: SummarySettings): SummarySettings {
  const { practice_start, ghost_car, laps, qualify_minutes } = s;
  return { practice_start, ghost_car, laps, qualify_minutes };
}

/** A translation key and its variables. */
export type SummaryPart = [key: string, vars?: Record<string, number>];

/** The parts of the line, empty for a type that has nothing of its own to say. */
export function sessionSummary(type: SessionType, s: SummarySettings): SummaryPart[] {
  switch (type) {
    case "practice":
      return [[`session.summary.start.${s.practice_start}`]];
    case "hotlap":
      return [[s.ghost_car ? "session.summary.ghostOn" : "session.summary.ghostOff"]];
    case "race": {
      const laps: SummaryPart = s.laps === 1 ? ["session.summary.oneLap"] : ["session.summary.laps", { count: s.laps }];
      return s.qualify_minutes > 0 ? [laps, ["session.summary.qualifying", { minutes: s.qualify_minutes }]] : [laps];
    }
    case "trackday":
      return [];
  }
}
