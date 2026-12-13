// The generator a championship keeps beside its entries (CHAMP§7.1): Pit Box's
// own, or the one Content Manager wrote in `raceGridData`, read as far as it
// maps — its modes are the same ones.
import type { Championship, Entry, Generator, PoolMode } from "./championship";

/** CM's `ModeId`s, as found in the corpus, and ours. */
function modeOf(id: unknown, carIds: unknown): PoolMode | null {
  const cars = Array.isArray(carIds) ? carIds.filter((c): c is string => typeof c === "string") : [];
  switch (id) {
    case "same_car":
      return { type: "same_car" };
    case "same_brand_class":
      return { type: "same_brand_class" };
    case "same_category":
    case "same_class":
      return { type: "same_category" };
    case "manual":
      return { type: "manual", car_ids: cars };
    default:
      return cars.length ? { type: "manual", car_ids: cars } : null;
  }
}

/** The generator to start the dialog from: the one saved, else CM's, else
 * the player's car against as many opponents as there are now. */
export function generatorOf(c: Championship): Generator {
  const player = c.entries.find((e) => e.is_player);
  const fallback: Generator = {
    mode: { type: "same_car" },
    opponents: Math.max(c.entries.length - 1, 9),
    player_car: player?.car_id ?? "",
    player_skin: player?.skin ?? null,
  };
  // Either ours or CM's: both are objects, told apart by their keys.
  const g = c.generator as (Partial<Generator> & Record<string, unknown>) | null;
  if (!g || typeof g !== "object") return fallback;
  // Ours, saved by an earlier draw.
  if (g.mode && typeof g.opponents === "number") return { ...fallback, mode: g.mode, opponents: g.opponents };
  // Content Manager's.
  const mode = modeOf(g.ModeId, g.CarIds);
  return {
    ...fallback,
    mode: mode ?? fallback.mode,
    opponents: typeof g.OpponentsNumber === "number" ? g.OpponentsNumber : fallback.opponents,
  };
}

/** What a per-class field draws (CHAMP§14.1bis): each class its own cars of
 * the pool, and its count — less the player's place in theirs. A player's car
 * of no class takes its place in the first class that has cars. */
export function classDraws(
  pool: string[],
  counts: Record<string, number>,
  classOf: Readonly<Record<string, string>>,
  playerCar: string,
): { id: string; cars: string[]; opponents: number }[] {
  const own = classOf[playerCar] ?? Object.keys(counts).find((k) => counts[k] > 0);
  return Object.entries(counts).map(([id, n]) => ({
    id,
    cars: pool.filter((car) => classOf[car] === id),
    opponents: Math.max(0, n - (id === own ? 1 : 0)),
  }));
}

/** What a per-class field will hold, as `drawByClass` draws it: a class with
 * no car in the pool keeps the player alone, else stays empty (`null`). */
export function classTotals(
  pool: string[],
  counts: Record<string, number>,
  classOf: Readonly<Record<string, string>>,
  playerCar: string,
): Record<string, number | null> {
  return Object.fromEntries(
    classDraws(pool, counts, classOf, playerCar).map(({ id, cars, opponents }) => [
      id,
      cars.length || !counts[id] ? counts[id] : counts[id] - opponents || null,
    ]),
  );
}

/** The classes whose cars will repeat: fewer to draw from than their places.
 * `liveries`: in « same car », what the player's car offers instead. */
export function classRepeats(
  pool: string[],
  counts: Record<string, number>,
  classOf: Readonly<Record<string, string>>,
  playerCar: string,
  liveries?: number,
): { id: string; found: number; places: number }[] {
  return classDraws(pool, counts, classOf, playerCar)
    .map(({ id, cars, opponents }) => ({ id, found: cars.length && (liveries ?? cars.length), places: opponents }))
    .filter((c) => c.found > 0 && c.found < c.places);
}

/** A new entry list drawn class by class: the player, then each class's
 * opponents from its cars; a class without any stays empty. */
export async function drawByClass(
  generate: (g: Generator) => Promise<Entry[]>,
  g: Generator,
  pool: string[],
  counts: Record<string, number>,
  classOf: Readonly<Record<string, string>>,
): Promise<Entry[]> {
  const out = await generate({ ...g, opponents: 0 });
  for (const { cars, opponents } of classDraws(pool, counts, classOf, g.player_car)) {
    if (!cars.length || !opponents) continue;
    const drawn = await generate({ ...g, mode: { type: "manual", car_ids: cars }, opponents });
    out.push(...drawn.slice(1));
  }
  return out;
}
