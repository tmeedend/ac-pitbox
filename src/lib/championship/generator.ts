// The generator a championship keeps beside its entries (CHAMP§7.1): Pit Box's
// own, or the one Content Manager wrote in `raceGridData`, read as far as it
// maps — its modes are the same ones.
import type { Championship, Generator, PoolMode } from "./championship";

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
