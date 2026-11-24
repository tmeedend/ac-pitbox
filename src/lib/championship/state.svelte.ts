// The championships list, shared by its screen and the rail (CHAMP§5.2,
// CHAMP§14.1): the rail's entry carries a mark as soon as one season under way
// has a round that cannot run — one does not discover it at the start line.
import { FEATURE_CHAMPIONSHIPS } from "$lib/features";
import { listChampionships, type ListItem } from "./championship";

export const championships = $state<{ list: ListItem[]; loaded: boolean }>({ list: [], loaded: false });

/** Reads the list again; a failure keeps the last one, with a trace. */
export async function refreshChampionships(): Promise<void> {
  if (!FEATURE_CHAMPIONSHIPS) return;
  try {
    championships.list = await listChampionships();
    championships.loaded = true;
  } catch (e) {
    console.warn("championships not listed", e);
  }
}

/** A season under way (not finished) with a blocked round. */
export function championshipAlert(): boolean {
  return championships.list.some((c) => c.blocked && c.state !== "finished");
}
