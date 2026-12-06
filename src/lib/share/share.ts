// The `.pitbox` file (PITBOX§): the typed bridge to `commands/share.rs`.
import { invoke } from "@tauri-apps/api/core";

export type ItemKind =
  | "library"
  | "championship"
  | "ruleset"
  | "weather_plan"
  | "rules"
  | "grid"
  | "session"
  | "profile"
  | "thumb_preset"
  | "car"
  | "track"
  | "unknown";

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

/** What a `.pitbox` turned out to be: the library (EXPORT§), or
 * items with the error key that keeps them out, if any. */
export type Opened =
  | { container: "library" }
  | { container: "items"; manifest: Manifest; refusal: string | null };

export type Outcome = "added" | "already_here" | "copied" | "merged";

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

/** What the user asks to export, from the screen where it lives (PITBOX§7). */
export type ExportRequest =
  | { kind: "championship"; id: string; with_results: boolean }
  | { kind: "ruleset"; id: string }
  | { kind: "weather_plan"; id: string }
  | { kind: "grid"; name: string }
  | { kind: "session"; path: string }
  | { kind: "profile"; id: string }
  | { kind: "thumb_preset"; id: string };

/** Whether a mod can travel in the file (PITBOX§5.9), and if not why. */
export type Carry = "yes" | "protected" | "no_files" | "not_here";

export interface Candidate {
  kind: ItemKind;
  id: string;
  name: string;
  carry: Carry;
  bytes: number;
}

/** What an import did, and what is left to the frontend: the mods to import
 * from their waiting folder, the thumbnail presets to add. */
export interface Imported {
  landed: Landed[];
  mod_folders: string[];
  thumb_presets: unknown[];
}

/** The mods an export of `request` needs, each with whether it can travel. */
export function shareCandidates(request: ExportRequest): Promise<Candidate[]> {
  return invoke<Candidate[]>("share_candidates", { request });
}

export function shareExport(request: ExportRequest, mods: string[], path: string): Promise<void> {
  return invoke<void>("share_export", { request, mods, path });
}

export function importPitbox(path: string): Promise<Imported> {
  return invoke<Imported>("share_import", { path });
}

export const PITBOX_FILTERS = [{ name: "Pit Box", extensions: ["pitbox"] }];

/** The file name an export proposes: the item's name, without what Windows
 * refuses in a file name. */
export function pitboxFileName(name: string): string {
  const clean = name.replace(/[<>:"/\\|?*]/g, "").trim();
  return `${clean || "Pit Box"}.pitbox`;
}

/** The mods the file's items need and do not carry, counted once each, and
 * those it carries (PITBOX§5.9). */
export function requiredMods(manifest: Manifest): { cars: number; tracks: number; carried: number } {
  const carried = new Set(manifest.items.filter((i) => i.kind === "car" || i.kind === "track").map((i) => i.id));
  const cars = new Set<string>();
  const tracks = new Set<string>();
  for (const item of manifest.items) {
    for (const c of item.requires.cars ?? []) if (!carried.has(c.id)) cars.add(c.id);
    for (const tr of item.requires.tracks ?? []) if (!carried.has(tr.id)) tracks.add(tr.id);
  }
  return { cars: cars.size, tracks: tracks.size, carried: carried.size };
}
