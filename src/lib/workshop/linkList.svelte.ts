// Lists of links (§4.8): a `.txt` of addresses, read into a list the user
// downloads from, and the watch of the Downloads folder while the browser
// fetches what Pit Box cannot.
//
// At module level, like the import state: a list dropped on any screen opens
// the import screen already loaded, and a selection keeps downloading when
// the screen is left.
//
// Nothing here downloads or imports by itself: an address goes through the
// download-and-import of a mod update (`downloadAndImport`, same toast, same
// cancel, same one-at-a-time), an archive found in Downloads through the
// ordinary import (`importDownloadedArchive`) — each after a click.
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import { errorText } from "$lib/errors";
import { t } from "$lib/i18n/index.svelte";
import { canStartUpdate, downloadAndImport, type DownloadOutcome } from "$lib/library/modUpdates.svelte";
import { StorageKey } from "$lib/storage";
import { peekUiPref, setUiPref } from "$lib/uiPrefs.svelte";
import { importDownloadedArchive, importState } from "./importState.svelte";

/** Mirrors `linklist::Link`. */
export interface Link {
  url: string;
  label: string | null;
  state: "refused" | "page" | "download";
  refusal: "localNetwork" | "credentials" | null;
  site: string | null;
  downloadId: string;
  knownAs: string | null;
}

/** Mirrors `downloads_watch::Arrived`. */
export interface Arrived {
  path: string;
  name: string;
  site: string | null;
}

/** What happened to one address in this session. */
export type LinkStatus =
  | { kind: "imported" }
  /** Downloaded, but it was a page: « Ouvrir » now. */
  | { kind: "page" }
  /** Opened in the browser. */
  | { kind: "opened" }
  | { kind: "error"; message: string };

/** Downloads are watched every 2 s, and for 30 minutes after the last thing
 * that happened (an address opened, an archive arrived). */
const WATCH_EVERY_MS = 2_000;
const WATCH_FOR_MS = 30 * 60 * 1000;

export const linkList = $state<{
  /** The file the list came from, for the title. `null`: no list. */
  file: string | null;
  links: Link[];
  /** By address: whether it is part of « Télécharger la sélection ». */
  checked: Record<string, boolean>;
  status: Record<string, LinkStatus>;
  /** Why the last file could not be read. */
  error: string | null;
  /** A selection is downloading. */
  running: boolean;
  stopping: boolean;
  /** The watch of the Downloads folder, when on. */
  watching: { dir: string } | null;
  /** Archives that arrived, not imported yet; `url` is the address they
   * are tied to, when their site says which. */
  arrived: (Arrived & { url: string | null })[];
}>({
  file: null,
  links: [],
  checked: {},
  status: {},
  error: null,
  running: false,
  stopping: false,
  watching: null,
  arrived: [],
});

/** The addresses opened in the browser, most recent last: an archive is tied
 * to the last one of its site. */
let opened: string[] = [];
let timer: ReturnType<typeof setInterval> | null = null;
let lastActivity = 0;

/** Whether the watch is allowed (`ui_prefs.json`, on unless switched off). */
export function watchEnabled(): boolean {
  return peekUiPref(StorageKey.linkListWatchDownloads) !== "0";
}

export function setWatchEnabled(on: boolean): void {
  setUiPref(StorageKey.linkListWatchDownloads, on ? "1" : "0");
  if (!on) void stopWatch();
}

/** The name a link is shown under. */
export function linkName(l: Link): string {
  const last = l.url.split(/[?#]/)[0].split("/").filter(Boolean).pop() ?? l.url;
  let decoded = last;
  try {
    decoded = decodeURIComponent(last);
  } catch {
    // A malformed escape: the segment as written.
  }
  return l.label ?? l.knownAs ?? decoded;
}

/** Puts `links` on the screen under `title`, replacing the list open: every
 * address to download checked, except those already imported. */
async function showLinks(title: string, links: Link[]): Promise<void> {
  await stopWatch();
  opened = [];
  linkList.file = title;
  linkList.links = links;
  linkList.checked = Object.fromEntries(links.map((l) => [l.url, l.state === "download" && !l.knownAs]));
  linkList.status = {};
  linkList.arrived = [];
  linkList.error = null;
}

/** Puts a list that comes from elsewhere than a file — the sources of a
 * championship (MCP§8) — replacing the one open, refused while a selection
 * downloads. Returns whether it was shown. */
export async function loadLinks(title: string, links: Link[]): Promise<boolean> {
  if (linkList.running) {
    linkList.error = t("linkList.busy");
    return false;
  }
  await showLinks(title, links);
  return true;
}

/** Reads a list, replacing the one open — refused while a selection
 * downloads. Returns whether it was read. */
export async function loadLinkList(path: string): Promise<boolean> {
  if (linkList.running) {
    linkList.error = t("linkList.busy");
    return false;
  }
  try {
    const links = await invoke<Link[]>("read_link_list", { path });
    await showLinks(path.split(/[\\/]/).pop() ?? path, links);
    return true;
  } catch (e) {
    linkList.error = errorText(e);
    return false;
  }
}

export async function pickLinkList(): Promise<void> {
  const sel = await open({ multiple: false, filters: [{ name: t("linkList.fileFilter"), extensions: ["txt"] }] });
  if (typeof sel === "string") await loadLinkList(sel);
}

export async function closeLinkList(): Promise<void> {
  if (linkList.running) return;
  await stopWatch();
  opened = [];
  linkList.file = null;
  linkList.links = [];
  linkList.checked = {};
  linkList.status = {};
  linkList.arrived = [];
  linkList.error = null;
}

function setStatus(url: string, s: LinkStatus): void {
  linkList.status = { ...linkList.status, [url]: s };
}

/** Downloads one address, then imports it. A page is not opened: the line
 * turns to « Ouvrir ». Returns false when the run must stop (cancelled). */
async function fetchOne(l: Link): Promise<boolean> {
  try {
    const done = await downloadAndImport({ kind: null, id: l.downloadId, name: linkName(l) }, () =>
      invoke<DownloadOutcome>("download_link", { url: l.url, id: l.downloadId }),
    );
    if (done.status === "cancelled") return false;
    setStatus(l.url, done.status === "browser" ? { kind: "page" } : { kind: "imported" });
  } catch (e) {
    setStatus(l.url, { kind: "error", message: errorText(e) });
  }
  return true;
}

export async function downloadLink(l: Link): Promise<void> {
  if (!canStartUpdate() || linkList.running) return;
  linkList.running = true;
  try {
    await fetchOne(l);
  } finally {
    linkList.running = false;
  }
}

/** The checked addresses, one after the other. */
export async function downloadSelection(): Promise<void> {
  if (!canStartUpdate() || linkList.running) return;
  linkList.running = true;
  linkList.stopping = false;
  try {
    for (const l of linkList.links) {
      if (linkList.stopping) break;
      if (l.state !== "download" || !linkList.checked[l.url]) continue;
      // Imported, or known to be a page: nothing more to fetch here.
      if (["imported", "page", "opened"].includes(linkList.status[l.url]?.kind ?? "")) continue;
      if (!(await fetchOne(l))) break;
    }
  } finally {
    linkList.running = false;
    linkList.stopping = false;
  }
}

/** The selection goes no further; the current download is stopped from its
 * toast. */
export function stopSelection(): void {
  if (linkList.running) linkList.stopping = true;
}

/** Opens an address in the browser, and starts watching Downloads for what
 * it brings (§4.8). Never a refused one. */
export async function openLink(l: Link): Promise<void> {
  if (l.state === "refused") return;
  try {
    await openUrl(l.url);
  } catch (e) {
    setStatus(l.url, { kind: "error", message: errorText(e) });
    return;
  }
  opened = [...opened.filter((u) => u !== l.url), l.url];
  if (linkList.status[l.url]?.kind !== "imported") setStatus(l.url, { kind: "opened" });
  lastActivity = Date.now();
  if (watchEnabled()) await startWatch();
}

export async function startWatch(): Promise<void> {
  lastActivity = Date.now();
  if (linkList.watching) return;
  try {
    const dir = await invoke<string>("watch_downloads_start");
    linkList.watching = { dir };
    linkList.error = null;
    timer = setInterval(() => void poll(), WATCH_EVERY_MS);
  } catch (e) {
    linkList.error = errorText(e);
  }
}

export async function stopWatch(): Promise<void> {
  if (timer) clearInterval(timer);
  timer = null;
  if (!linkList.watching) return;
  linkList.watching = null;
  await invoke("watch_downloads_stop").catch((e) => console.error("watch_downloads_stop", e));
}

async function poll(): Promise<void> {
  if (Date.now() - lastActivity > WATCH_FOR_MS) {
    await stopWatch();
    return;
  }
  let arrived: Arrived[];
  try {
    arrived = await invoke<Arrived[]>("watch_downloads_poll");
  } catch (e) {
    console.error("watch_downloads_poll", e);
    return;
  }
  if (!arrived.length) return;
  lastActivity = Date.now();
  linkList.arrived = [...linkList.arrived, ...arrived.map((a) => ({ ...a, url: tiedTo(a) }))];
}

/** The last address opened on the site the archive came from. */
function tiedTo(a: Arrived): string | null {
  if (!a.site) return null;
  for (let i = opened.length - 1; i >= 0; i--) {
    const link = linkList.links.find((l) => l.url === opened[i]);
    if (link?.site === a.site) return link.url;
  }
  return null;
}

/** Imports an archive the browser dropped in Downloads — the ordinary
 * import; the file stays where it is. */
export async function importArrived(a: Arrived & { url: string | null }): Promise<void> {
  if (importState.importing || linkList.running) return;
  try {
    const done = await importDownloadedArchive(a.path);
    if (!done) return;
    linkList.arrived = linkList.arrived.filter((x) => x.path !== a.path);
    if (a.url) setStatus(a.url, { kind: "imported" });
  } catch (e) {
    if (a.url) setStatus(a.url, { kind: "error", message: errorText(e) });
  }
}

export function dismissArrived(path: string): void {
  linkList.arrived = linkList.arrived.filter((x) => x.path !== path);
}
