// The `.pitbox` file of items (PITBOX§): the typed bridge to `commands/share.rs`.
import { invoke } from "@tauri-apps/api/core";

export type ItemKind = "championship" | "ruleset" | "weather_plan" | "unknown";

export interface Requires {
  cars?: { id: string; skins?: string[] }[];
  tracks?: { id: string; layout: string | null }[];
  rulesets?: string[];
  items?: { kind: ItemKind; id: string }[];
}

export interface ManifestItem {
  kind: ItemKind;
  id: string;
  name: string;
  version: number;
  path: string;
  requires: Requires;
}

export interface Manifest {
  format: number;
  app_version: string;
  exported_at: string;
  items: ManifestItem[];
}

/** What a `.pitbox` turned out to be: the library archive (EXPORT§), or
 * items with the error key that keeps them out, if any. */
export type Opened =
  | { container: "library" }
  | { container: "items"; manifest: Manifest; refusal: string | null };

export type Outcome = "added" | "already_here" | "copied";

/** An item as it is here after the import: its id and name of this machine. */
export interface Landed {
  kind: ItemKind;
  id: string;
  name: string;
  outcome: Outcome;
}

export function openPitbox(path: string): Promise<Opened> {
  return invoke<Opened>("share_open", { path });
}

export function exportChampionship(id: string, withResults: boolean, path: string): Promise<void> {
  return invoke<void>("share_export_championship", { id, withResults, path });
}

export function exportRuleset(id: string, path: string): Promise<void> {
  return invoke<void>("share_export_ruleset", { id, path });
}

export function importPitbox(path: string): Promise<Landed[]> {
  return invoke<Landed[]>("share_import", { path });
}

/** The file name an export proposes: the item's name, without what Windows
 * refuses in a file name. */
export function pitboxFileName(name: string): string {
  const clean = name.replace(/[<>:"/\\|?*]/g, "").trim();
  return `${clean || "Pit Box"}.pitbox`;
}

/** The mods the file's items need, counted once each. */
export function requiredMods(manifest: Manifest): { cars: number; tracks: number } {
  const cars = new Set<string>();
  const tracks = new Set<string>();
  for (const item of manifest.items) {
    for (const c of item.requires.cars ?? []) cars.add(c.id);
    for (const tr of item.requires.tracks ?? []) tracks.add(tr.id);
  }
  return { cars: cars.size, tracks: tracks.size };
}
