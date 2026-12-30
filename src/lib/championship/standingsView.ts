// What the standings and results screens compute from the view (CHAMP§9.3,
// CHAMP§14.4): the points a launch gave, the move in the standings, the value
// written after a penalty's type.
import type { ChampionshipView, DriverStanding, PenaltyKind, Round, RoundScore, Standings } from "./championship";
import { isRace } from "./edit";

/** The value shown after a penalty's type: ` +5 s`, ` −3`, nothing for a
 * disqualification or a stopped scoring. The unit is the type's label's business. */
export function penaltyValue(k: PenaltyKind): string {
  switch (k.type) {
    case "time_added":
      return ` +${k.seconds} s`;
    case "places_at_finish":
    case "grid_places":
      return ` +${k.places}`;
    case "points_deducted":
      return ` −${k.points}`;
    case "laps_lost":
      return ` −${k.laps}`;
    case "disqualified":
    case "not_scored":
      return "";
  }
}

export interface Move {
  entry_id: string;
  position: number;
  points: number;
  /** Points this launch gave. */
  gained: number;
  /** Places gained (positive) or lost since before the launch. */
  moved: number;
}

/** The standings after a launch, each line with what the launch changed
 * (CHAMP§14.4: the standings before and after). */
export function moves(before: Standings, after: Standings): Move[] {
  return after.drivers.map((d) => {
    const was = before.drivers.find((b) => b.entry_id === d.entry_id);
    return {
      entry_id: d.entry_id,
      position: d.position,
      points: d.points,
      gained: d.points - (was?.points ?? 0),
      moved: was ? was.position - d.position : 0,
    };
  });
}

/** Places gained or lost since before the last round run, by entry
 * (CHAMP§14.2), in the overall table (`-1`) or a class's; empty before a
 * second round. */
export function evolution(view: Pick<ChampionshipView, "standings" | "previous">, i: number): Record<string, number> {
  const { previous, standings } = view;
  if (!previous) return {};
  return Object.fromEntries(moves(tableOf(previous, i), tableOf(standings, i)).map((m) => [m.entry_id, m.moved]));
}

/** The rounds that have a column (CHAMP§14.2): those with a race run. */
export function roundsRun(rounds: readonly Round[], s: Standings): Round[] {
  return rounds.filter((r) => s.sessions.some((x) => x.round_id === r.id && isRace(x.kind)));
}

/** Points behind the first of the table; `null` for the first, and where a
 * final phase has set the points apart from the places (DISC§4.9). */
export function gapToLeader(s: Pick<Standings, "drivers">, d: DriverStanding): number | null {
  const gap = (s.drivers[0]?.points ?? 0) - d.points;
  return d === s.drivers[0] || gap < 0 ? null : Math.round(gap * 100) / 100;
}

/** What a round stands out for on a driver's line: its main race won, or
 * on its podium. */
export function honour(r: Pick<RoundScore, "main_position">): "win" | "podium" | null {
  if (r.main_position === null || r.main_position > 3) return null;
  return r.main_position === 1 ? "win" : "podium";
}

/** The main races finished on the podium, in the overall result or among
 * the driver's class. */
export function podiums(s: Pick<Standings, "sessions">, id: string, inClass: boolean): number {
  return s.sessions.filter(
    (x) =>
      x.kind === "race" &&
      x.cars.some((c) => {
        const place = inClass ? c.class_position : c.position;
        return c.entry_id === id && !c.dnf && !c.disqualified && place !== null && place <= 3;
      }),
  ).length;
}

/** The table the result screen follows (CHAMP§14.4): in a multiclass season,
 * the finest class the player runs in, else the overall one (`-1`). */
export function playerTable(s: Standings, player: string | null): number {
  for (let i = s.classes.length - 1; i >= 0; i--) {
    if (s.classes[i].drivers.some((d) => d.entry_id === player)) return i;
  }
  return -1;
}

/** The player's line in the table they follow: the rank and points said of them
 * everywhere (CHAMP§14.2). */
export const playerStanding = (s: Standings, player: string | null) =>
  tableOf(s, playerTable(s, player)).drivers.find((d) => d.entry_id === player);

/** The table the season's home shows (CHAMP§14.2): the overall one when the
 * ruleset keeps it (CHAMP§9.3), else the class the player follows. */
export const homeTable = (s: Standings, keepsOverall: boolean, player: string | null): number =>
  keepsOverall ? -1 : playerTable(s, player);

/** One table of the standings: the overall one (`-1`) or a class's. */
export const tableOf = (s: Standings, i: number): Standings => (i < 0 ? s : { ...s, ...s.classes[i] });

/** A driver's name, on every line of every championship screen (CHAMP§9.3):
 * `drivers` comes with the view, never empty (`championship/names.rs`); the
 * player's holds their crew alone, "you" goes in front. */
export function driverName(drivers: Record<string, string>, id: string, player: string | null | undefined, you: string): string {
  return id === player ? [you, drivers[id]].filter(Boolean).join(" / ") : drivers[id] || id;
}

/** The car beside a driver's name (CHAMP§9.3): none where the car's name
 * already stands for the driver's. */
export const carBeside = (name: string, car: string): string => (name === car || name.startsWith(`${car} `) ? "" : car);
