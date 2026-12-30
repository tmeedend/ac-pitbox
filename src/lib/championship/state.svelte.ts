// The championships list, shared by its screen and what changes a season
// (CHAMP§14.1).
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
