// The lines of the one result table (CHAMP§14.3): the round's screen and the
// return from the game show the same ones.
import type { ChampionshipView, Classified, KnockoutStage, ScoredSession } from "./championship";
import { isRace } from "./edit";

/** What stands behind the first car. */
export type Behind =
  /** The race's first car: the laps it ran. */
  | { kind: "ran"; laps: number }
  | { kind: "time"; ms: number }
  | { kind: "laps"; laps: number }
  /** Stopped on this lap. */
  | { kind: "dnf"; lap: number }
  /** The player, in a race drawn without them (CHAMP§14.4bis). */
  | { kind: "absent" }
  | { kind: "dsq" }
  /** A practice or a qualifying without a valid lap. */
  | { kind: "no_time" }
  | null;

export interface TableLine {
  car: Classified;
  /** The session the line comes from: an earlier stage for a car it knocked out. */
  session: number;
  /** `null` for a car that did not finish or is disqualified. */
  position: number | null;
  /** Places gained since the start (positive) or lost; `null`: start unknown. */
  moved: number | null;
  /** The knockout's stage it reached, from 1; `null` outside a knockout. */
  stage: number | null;
  behind: Behind;
  /** The session's best lap. */
  fastest: boolean;
}

/** A race's gap to its first car: in time on the same lap, in laps beyond;
 * the times carry the time penalties already. */
function raceBehind(car: Classified, first: Classified): Behind {
  if (car.disqualified) return { kind: "dsq" };
  if (car.absent) return { kind: "absent" };
  if (car.dnf) return { kind: "dnf", lap: car.laps + 1 };
  if (car === first) return { kind: "ran", laps: car.laps };
  if (car.laps !== first.laps) return { kind: "laps", laps: first.laps - car.laps };
  return car.total_ms > 0 && first.total_ms > 0 ? { kind: "time", ms: car.total_ms - first.total_ms } : null;
}

function lapBehind(car: Classified, first: Classified): Behind {
  if (car.disqualified) return { kind: "dsq" };
  if (car.best_lap_ms === null) return { kind: "no_time" };
  if (car === first || first.best_lap_ms === null) return null;
  return { kind: "time", ms: car.best_lap_ms - first.best_lap_ms };
}

/** A car's place and points in the table its driver follows: their class's
 * when they have one, as the list says them (`listing.rs`). */
export const followed = (car: Classified): { place: number; points: number } =>
  car.class_position === null
    ? { place: car.position, points: car.points }
    : { place: car.class_position, points: car.class_points };

/** Session `s` as its table shows it. A knockout's stage goes on with the
 * cars the earlier ones left behind, each with the stage it reached. */
export function tableLines(view: Pick<ChampionshipView, "standings" | "starts" | "rounds">, s: ScoredSession): TableLine[] {
  const race = isRace(s.kind);
  const at = (session: number) =>
    session === s.session ? s : view.standings.sessions.find((x) => x.round_id === s.round_id && x.session === session);
  const stages: KnockoutStage[] =
    view.rounds.find((r) => r.round_id === s.round_id)?.knockouts.find((k) => k.some((x) => x.session === s.session)) ?? [];
  const here = stages.findIndex((x) => x.session === s.session);

  const cars: { car: Classified; session: number }[] = s.cars.map((car) => ({ car, session: s.session }));
  for (let k = here - 1; k >= 0; k--) {
    for (const car of at(stages[k].session)?.cars ?? []) {
      if (!cars.some((x) => x.car.entry_id === car.entry_id)) cars.push({ car, session: stages[k].session });
    }
  }
  const reached = (id: string) => stages.findLastIndex((x) => at(x.session)?.cars.some((c) => c.entry_id === id)) + 1;

  const start = race ? view.starts.find((g) => g.round_id === s.round_id && g.session === s.session)?.order : undefined;
  const best = Math.min(...s.cars.map((c) => c.best_lap_ms || Infinity));
  const first = s.cars[0];
  return cars.map(({ car, session }, i) => {
    const out = car.disqualified || (race && car.dnf);
    const from = start?.indexOf(car.entry_id) ?? -1;
    return {
      car,
      session,
      position: out ? null : session === s.session ? car.position : i + 1,
      moved: out || from < 0 ? null : from + 1 - car.position,
      stage: here < 0 ? null : reached(car.entry_id),
      behind: race ? raceBehind(car, first) : lapBehind(car, first),
      fastest: session === s.session && car.best_lap_ms === best,
    };
  });
}
