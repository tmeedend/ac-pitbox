// The intent a weather folder's name carries (CHAMP§5.1): an imported season
// names the folders of its author's installation (`sol_02_few_clouds`), and
// its picture comes from the intent in that name. Pure, for Vitest.
import { WEATHER_IDS } from "$lib/launch/weatherIntents";

/** The intents, longest id first: `light_rain` is looked for before `rain`. */
const BY_LENGTH = [...WEATHER_IDS].sort((a, b) => b.length - a.length);

/** The option that stands for a weather folder: the one that sends it, else
 * the one of the intent its name carries — a ruleset advises `3_clear`, this
 * installation sends its own folder for it. */
export function optionOf<T extends { id: string; weather: string | null }>(options: readonly T[], folder: string): T | null {
  const intent = intentInName(folder);
  return options.find((o) => o.weather === folder) ?? options.find((o) => o.id === intent) ?? null;
}

/** `null` when the name carries none. */
export function intentInName(folder: string): string | null {
  const name = folder.toLowerCase();
  return BY_LENGTH.find((id) => name.includes(id)) ?? null;
}
