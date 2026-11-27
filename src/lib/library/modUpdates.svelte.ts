// Mod updates (§4.7): which library mods have a newer version in the CUP
// registry — the one Content Manager reads — and the one-click update.
//
// Lives here, at module level, for the reason the import state does: the check
// runs in the background, its result is read by three places at once (the
// toast, the library cards, the fiche), and an update started from a fiche
// keeps going when the fiche is closed.
//
// The list follows the library between two checks: every change to it
// (`libraryVersion`) weighs the pending updates again against what is
// installed, without the network. An update the browser had to download is
// installed by dropping the archive, like any other import, and must stop
// being offered as soon as it is.
//
// The update itself is two steps the user sees as one: the backend downloads
// the archive, then the **ordinary import** takes it (`importDownloadedArchive`)
// — same report, same arbitrations, same history line as a drop on the window.
// Nothing here knows how a mod is replaced.
import { untrack } from "svelte";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { errorText } from "$lib/errors";
import { StorageKey } from "$lib/storage";
import { getUiPrefs, setUiPref } from "$lib/uiPrefs.svelte";
import { importDownloadedArchive, importState } from "$lib/workshop/importState.svelte";
import { libraryVersion } from "./libraryVersion.svelte";
import type { ModKind } from "./library";

/** Mirrors `cup::ModUpdate`. */
export interface ModUpdate {
  kind: ModKind;
  id: string;
  name: string | null;
  /** `null` when the mod's `ui_*.json` gives no version. */
  installed: string | null;
  available: string;
  /** Paid or gated content: the update opens the author's page. */
  limited: boolean;
}

/** Mirrors `cup::UpdateDetails`. */
export interface UpdateDetails {
  version: string | null;
  author: string | null;
  changelog: string | null;
  informationUrl: string | null;
  alternativeIds: string[];
}

export type DownloadOutcome =
  | { status: "archive"; path: string }
  | { status: "browser"; url: string }
  | { status: "cancelled" };

/** Mirrors `commands::updates::UpdateProgress`. */
interface UpdateProgress {
  id: string;
  received: number;
  total: number | null;
}

/** First check a minute after startup — the library is loaded and the
 * machine has settled — then once a day for as long as the app stays open.
 * The registry changes a few times a day at most, and one request a day is
 * what "without anyone thinking about it" costs. */
const FIRST_CHECK_MS = 60_000;
const CHECK_EVERY_MS = 24 * 60 * 60 * 1000;

export function updateKey(u: { kind: ModKind; id: string }): string {
  return `${u.kind}/${u.id}`;
}

export const modUpdates = $state<{
  /** Updates not ignored by the user, sorted by name. */
  list: ModUpdate[];
  /** `key → version` the user chose to skip (`StorageKey.modUpdatesIgnored`). */
  ignored: Record<string, string>;
  /** `key → version` a toast already announced (`StorageKey.modUpdatesAnnounced`). */
  announced: Record<string, string>;
  checking: boolean;
  /** Last check: when, and the error when it failed — shown in Settings. */
  lastCheck: { at: number; error: string | null } | null;
  /** The update in progress — one at a time, like the import it feeds. */
  /** `kind` is `null` for a download that is not a mod of the library yet
   * (an address of a list of links, §4.8). */
  busy: { kind: ModKind | null; id: string; name: string; phase: "download" | "import"; received: number; total: number | null } | null;
  cancelling: boolean;
  /** Per key: the download failed (message) or went to the browser. Cleared
   * at the next attempt. */
  outcome: Record<string, { error: string } | { browser: true }>;
}>({
  list: [],
  ignored: {},
  announced: {},
  checking: false,
  lastCheck: null,
  busy: null,
  cancelling: false,
  outcome: {},
});

/** Updates not announced yet — what the toast shows. */
export function unannounced(): ModUpdate[] {
  return modUpdates.list.filter((u) => modUpdates.announced[updateKey(u)] !== u.available);
}

/** The update of one mod, if there is one — for a card or a fiche. */
export function updateFor(kind: ModKind, id: string): ModUpdate | null {
  return modUpdates.list.find((u) => u.kind === kind && u.id === id) ?? null;
}

function parseMap(raw: string | null): Record<string, string> {
  if (!raw) return {};
  try {
    const v = JSON.parse(raw);
    return v && typeof v === "object" && !Array.isArray(v) ? (v as Record<string, string>) : {};
  } catch {
    return {};
  }
}

let prefsLoaded: Promise<void> | null = null;

function loadPrefs(): Promise<void> {
  prefsLoaded ??= getUiPrefs([StorageKey.modUpdatesIgnored, StorageKey.modUpdatesAnnounced]).then((p) => {
    modUpdates.ignored = parseMap(p[StorageKey.modUpdatesIgnored]);
    modUpdates.announced = parseMap(p[StorageKey.modUpdatesAnnounced]);
  });
  return prefsLoaded;
}

/** Forgets what was noted about updates that left the list: whether a toast
 * announced them, and how their last attempt ended. Without it, the "page
 * opened in the browser" note would come back if the same version were ever
 * listed again. */
function forgetResolved(before: ModUpdate[]): void {
  const still = new Set(modUpdates.list.map(updateKey));
  const gone = before.map(updateKey).filter((k) => !still.has(k));
  if (!gone.length) return;
  const outcomes = { ...modUpdates.outcome };
  for (const k of gone) delete outcomes[k];
  modUpdates.outcome = outcomes;
  const announced = { ...modUpdates.announced };
  for (const k of gone) delete announced[k];
  if (Object.keys(announced).length !== Object.keys(modUpdates.announced).length) {
    modUpdates.announced = announced;
    setUiPref(StorageKey.modUpdatesAnnounced, JSON.stringify(announced));
  }
}

/** Weighs the pending updates again against the library as it is now — no
 * request, the registry's versions are still true (`cup::still_pending`).
 * Never throws: on failure the list stays as it was until the next check. */
export async function recheckModUpdates(): Promise<void> {
  const before = modUpdates.list;
  if (!before.length || modUpdates.checking) return;
  try {
    const left = await invoke<ModUpdate[]>("recheck_mod_updates", { pending: $state.snapshot(before) });
    // A registry check that landed meanwhile has the fresher answer.
    if (modUpdates.list !== before) return;
    modUpdates.list = left;
    forgetResolved(before);
  } catch (e) {
    console.error("recheck_mod_updates", e);
  }
}

/** Asks the registry now. Never throws: a failed check keeps the previous
 * list (an update known this morning is still real tonight) and records the
 * error for the Settings screen. */
export async function checkModUpdates(): Promise<void> {
  if (modUpdates.checking) return;
  modUpdates.checking = true;
  try {
    await loadPrefs();
    const found = await invoke<ModUpdate[]>("check_mod_updates");
    modUpdates.list = found.filter((u) => modUpdates.ignored[updateKey(u)] !== u.available);
    // Only what is still pending stays announced: once a mod is updated, its
    // entry would otherwise sit in the file forever.
    const current = new Set(found.map(updateKey));
    const kept = Object.fromEntries(Object.entries(modUpdates.announced).filter(([k]) => current.has(k)));
    if (Object.keys(kept).length !== Object.keys(modUpdates.announced).length) {
      modUpdates.announced = kept;
      setUiPref(StorageKey.modUpdatesAnnounced, JSON.stringify(kept));
    }
    modUpdates.lastCheck = { at: Date.now(), error: null };
  } catch (e) {
    console.error("check_mod_updates", e);
    modUpdates.lastCheck = { at: Date.now(), error: errorText(e) };
  } finally {
    modUpdates.checking = false;
  }
}

/** The toast was closed: what it showed will not be announced again. The
 * updates stay on the cards and fiches until installed or ignored. */
export function markAnnounced(): void {
  const next = { ...modUpdates.announced };
  for (const u of modUpdates.list) next[updateKey(u)] = u.available;
  modUpdates.announced = next;
  setUiPref(StorageKey.modUpdatesAnnounced, JSON.stringify(next));
}

/** Skips this version of this mod. A newer one is announced again — the same
 * "ignore this update" as Content Manager's. */
export function ignoreUpdate(u: ModUpdate): void {
  const next = { ...modUpdates.ignored, [updateKey(u)]: u.available };
  modUpdates.ignored = next;
  setUiPref(StorageKey.modUpdatesIgnored, JSON.stringify(next));
  modUpdates.list = modUpdates.list.filter((x) => updateKey(x) !== updateKey(u));
}

/** Also asked for a mod with no pending update: the recovery panel of a mod
 * in the showcase checks whether the registry knows it at all (ESPACE§7.1). */
export function modUpdateDetails(u: Pick<ModUpdate, "kind" | "id">): Promise<UpdateDetails> {
  return invoke<UpdateDetails>("mod_update_details", { kind: u.kind, id: u.id });
}

export function cancelUpdateDownload(): void {
  modUpdates.cancelling = true;
  invoke("cancel_mod_update_download").catch((e) => console.error("cancel_mod_update_download", e));
}

/** Whether an update can start now: one at a time, and never while an import
 * runs — the download ends in an import, and the backend admits one. */
export function canStartUpdate(): boolean {
  return !modUpdates.busy && !importState.importing;
}

/**
 * Updates one mod: download, then import. When what the registry points to
 * is not an archive (a file host's page, a Patreon post), the page opens in
 * the browser instead, and the user drops the archive once they have it.
 */
export async function installUpdate(u: ModUpdate): Promise<void> {
  if (!canStartUpdate()) return;
  const key = updateKey(u);
  const outcomes = { ...modUpdates.outcome };
  delete outcomes[key];
  modUpdates.outcome = outcomes;
  try {
    const done = await downloadAndImport(u);
    if (done.status === "browser") {
      modUpdates.outcome = { ...modUpdates.outcome, [key]: { browser: true } };
      await openUrl(done.url);
    }
  } catch (e) {
    console.error("installUpdate", e);
    modUpdates.outcome = { ...modUpdates.outcome, [key]: { error: errorText(e) } };
  }
}

/**
 * The two steps of an update, and nothing around them: the registry's
 * archive is downloaded, then imported like any other. A page instead of an
 * archive is **returned, not opened** — the caller decides whether to open
 * it. Throws what the download or the import threw. The caller checks
 * `canStartUpdate` first.
 *
 * `download` fetches the archive; by default from the registry. Another
 * source goes through the same progress, cancel and import.
 */
export async function downloadAndImport(
  u: Pick<ModUpdate, "id" | "name"> & { kind: ModKind | null },
  download: () => Promise<DownloadOutcome> = () =>
    invoke<DownloadOutcome>("download_mod_update", { kind: u.kind, id: u.id }),
): Promise<{ status: "imported" } | { status: "browser"; url: string } | { status: "cancelled" }> {
  modUpdates.cancelling = false;
  modUpdates.busy = { kind: u.kind, id: u.id, name: u.name ?? u.id, phase: "download", received: 0, total: null };
  try {
    const outcome = await download();
    if (outcome.status !== "archive") return outcome;
    modUpdates.busy.phase = "import";
    const done = await importDownloadedArchive(outcome.path);
    // Kept only while an arbitration still needs it; otherwise gone at once.
    // A file left behind by a crash is swept at the next startup.
    if (!done?.stillNeeded) {
      invoke("discard_mod_update_download", { path: outcome.path }).catch((e) =>
        console.error("discard_mod_update_download", e),
      );
    }
    // Weighed again rather than the entry dropped by hand: an import that
    // stopped on a question has not updated anything yet, and only the
    // installed version can say. Awaited here, although the library change
    // triggers it too, so the banner never shows "Update" again in between.
    await recheckModUpdates();
    return { status: "imported" };
  } finally {
    modUpdates.busy = null;
    modUpdates.cancelling = false;
  }
}

/** To call once, from the app root. Schedules the checks and follows the
 * download progress; returns the cleanup. */
export function startModUpdateChecks(): () => void {
  void loadPrefs();
  const first = setTimeout(() => void checkModUpdates(), FIRST_CHECK_MS);
  const daily = setInterval(() => void checkModUpdates(), CHECK_EVERY_MS);
  const stopFollowing = $effect.root(() => {
    $effect(() => {
      libraryVersion();
      untrack(() => void recheckModUpdates());
    });
  });
  const unlisten = listen<UpdateProgress>("update:progress", (e) => {
    const busy = modUpdates.busy;
    if (!busy || busy.id !== e.payload.id) return;
    busy.received = e.payload.received;
    busy.total = e.payload.total;
  });
  return () => {
    clearTimeout(first);
    clearInterval(daily);
    stopFollowing();
    unlisten.then((f) => f());
  };
}
