// What the standings and results screens compute from the view (CHAMP§9.3,
// CHAMP§14.4): the points a launch gave, the move in the standings, the value
// written after a penalty's type.
import type { Championship, PenaltyKind, Standings } from "./championship";

/** The value shown after a penalty's type: ` +5 s`, ` −3`, nothing for a
 * disqualification. The unit is the type's label's business. */
export function penaltyValue(k: PenaltyKind): string {
  switch (k.type) {
    case "time_added":
      return ` +${k.seconds} s`;
    case "places_at_finish":
    case "grid_places":
      return ` +${k.places}`;
    case "points_deducted":
      return ` −${k.points}`;
    case "disqualified":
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

/** The table the result screen follows (CHAMP§14.4): in a multiclass season,
 * the finest class the player runs in, else the overall one (`-1`). */
export function playerTable(s: Standings, player: string | null): number {
  for (let i = s.classes.length - 1; i >= 0; i--) {
    if (s.classes[i].drivers.some((d) => d.entry_id === player)) return i;
  }
  return -1;
}

/** One table of the standings: the overall one (`-1`) or a class's. */
export const tableOf = (s: Standings, i: number): Standings => (i < 0 ? s : { ...s, ...s.classes[i] });

/** A driver's name as the screens show it: the player is "you", an `Auto`
 * name falls back on the car; a crew is one line, its drivers' names
 * together (CHAMP§9.3). */
export function driverName(c: Pick<Championship, "entries">, entryId: string, you: string, carName: (id: string) => string): string {
  const e = c.entries.find((x) => x.id === entryId);
  if (!e) return entryId;
  const own = e.is_player ? you : e.driver_name.trim() || carName(e.car_id);
  return [own, ...e.crew.map((m) => m.name.trim()).filter(Boolean)].join(" / ");
}

/** The car beside a driver's name (CHAMP§9.3): none where the car's name
 * already stands for an `Auto` driver. */
export function driverCar(c: Pick<Championship, "entries">, entryId: string, carName: (id: string) => string): string {
  const e = c.entries.find((x) => x.id === entryId);
  return e && (e.is_player || e.driver_name.trim()) ? carName(e.car_id) : "";
}
