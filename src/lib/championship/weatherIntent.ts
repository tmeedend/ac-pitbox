// The intent a weather folder's name carries (CHAMP§5.1): an imported season
// names the folders of its author's installation (`sol_02_few_clouds`), and
// its picture comes from the intent in that name. Pure, for Vitest.
import { WEATHER_IDS } from "$lib/launch/weatherIntents";

/** The intents, longest id first: `light_rain` is looked for before `rain`. */
const BY_LENGTH = [...WEATHER_IDS].sort((a, b) => b.length - a.length);

/** `null` when the name carries none. */
export function intentInName(folder: string): string | null {
  const name = folder.toLowerCase();
  return BY_LENGTH.find((id) => name.includes(id)) ?? null;
}
