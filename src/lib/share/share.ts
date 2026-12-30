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
  | "layer"
  | "sound"
  | "skin"
  | "other"
  | "unknown";

export const KIND_KEYS: Record<ItemKind, string> = {
  library: "share.kind.library",
  championship: "share.kind.championship",
  ruleset: "share.kind.ruleset",
  weather_plan: "share.kind.weatherPlan",
  rules: "share.kind.rules",
  grid: "share.kind.grid",
  session: "share.kind.session",
  profile: "share.kind.profile",
  thumb_preset: "share.kind.thumbPreset",
  car: "share.kind.car",
  track: "share.kind.track",
  layer: "share.kind.layer",
  sound: "share.kind.sound",
  skin: "share.kind.skin",
  other: "share.kind.other",
  unknown: "share.kind.unknown",
};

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

export const CARRY_KEYS: Record<Exclude<Carry, "yes">, string> = {
  protected: "share.carry.protected",
  no_files: "share.carry.noFiles",
  not_here: "share.carry.notHere",
};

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
export function exportFileName(name: string, ext: "pitbox" | "zip"): string {
  const clean = name.replace(/[<>:"/\\|?*]/g, "").trim();
  return `${clean || "Pit Box"}.${ext}`;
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

// --- Cars, tracks and what attaches to them, as a plain `.zip` (PITBOX§7.1)

export type EntityKind = "MOD" | "SUB_MOD" | "OTHER" | "LAYER";

/** Who made a content item and where it lives (PITBOX§2.2). */
export interface About {
  author?: string | null;
  version?: string | null;
  page_url?: string | null;
  update_url?: string | null;
}

/** The car or track something was made for. */
export interface Original {
  kind: ItemKind;
  id: string;
  name: string;
  author?: string | null;
  version?: string | null;
  url?: string | null;
}

export interface ContentAbout {
  uid: string | null;
  about: About;
  original: Original | null;
}

export const ABOUT_FIELDS: { key: keyof About; label: string; url: boolean }[] = [
  { key: "author", label: "detail.authorLabel", url: false },
  { key: "version", label: "share.version", url: false },
  { key: "page_url", label: "share.pageUrl", url: true },
  { key: "update_url", label: "share.updateUrl", url: true },
];

/** The backend drops any other address: it ends up behind a link. */
export function isWebAddress(value: string): boolean {
  return /^https?:\/\/\S+$/.test(value.trim());
}

/** A component an archive can hold; the first is what is exported. */
export interface PartView {
  entity: EntityKind;
  id: string;
  kind: ItemKind;
  name: string;
  about: About;
  original: Original | null;
  active: boolean;
  carry: Carry;
  bytes: number;
}

export interface ContentReport {
  archive: string;
  included: string[];
  /** `key`: `share.warn.<key>`. */
  warnings: { key: string; name: string }[];
}

export function contentAbout(entity: EntityKind, id: string): Promise<ContentAbout> {
  return invoke<ContentAbout>("content_about", { entity, id });
}

export function contentParts(entity: EntityKind, id: string): Promise<PartView[]> {
  return invoke<PartView[]>("content_parts", { entity, id });
}

export function contentExport(
  parts: { entity: EntityKind; id: string; about: About; optional: boolean }[],
  path: string,
): Promise<ContentReport> {
  return invoke<ContentReport>("content_export", { parts, path });
}
