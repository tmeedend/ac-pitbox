// Where the table views keep their columns (SPEC §7.4): `library_columns.json`
// of `app_config_dir`, written on the Rust side, one key per screen (`cars`,
// `tracks`, `online`, the championship's `entries`) — golden rule 6: never
// `localStorage`.
//
// The file is read once and kept here; a save changes one screen in that copy
// and writes the whole of it. Reading it again before each write let two saves
// in a row (a column shown, then resized) each start from the same old file,
// the second writing back over the first. The write never fails in silence:
// retried once, then shown by `PrefsToast` (`durableWriter`).
import { invoke } from "@tauri-apps/api/core";
import { durableWriter } from "$lib/durableWrite.svelte";
import { invokeSafe } from "$lib/invokeSafe";
import type { ColumnsPrefs, TableScreen } from "$lib/tableColumns";

type AllPrefs = Partial<Record<TableScreen, Partial<ColumnsPrefs>>>;

/** The file as read, or `null` while it has not been: a slow or failed read
 * leaves the defaults on screen and is tried again by the next save. */
let all: Promise<AllPrefs | null> | null = null;

function read(): Promise<AllPrefs | null> {
  // A read that fails gives no saved columns — the defaults — rather than a
  // screen stuck waiting.
  all ??= invokeSafe<AllPrefs | null>("get_library_columns", undefined, null).then((prefs) => {
    if (!prefs) all = null;
    return prefs;
  });
  return all;
}

/** A save is the whole file: it is never built on a file that was not read,
 * or the other screens' columns would go with it (golden rule 6). A read that
 * fails here fails the save, which `durableWriter` retries and then shows. */
const writer = durableWriter<{ screen: TableScreen; prefs: ColumnsPrefs }>("save_library_columns", async (change) => {
  let current = await read();
  if (!current) {
    current = await invoke<AllPrefs>("get_library_columns");
    all = Promise.resolve(current);
  }
  current[change.screen] = change.prefs;
  await invoke<void>("save_library_columns", { prefs: { ...current } });
});

/** The saved prefs of a screen, untouched: `undefined` when it has none yet. */
export async function loadSavedPrefs(screen: TableScreen): Promise<Partial<ColumnsPrefs> | undefined> {
  return (await read())?.[screen];
}

export function saveTablePrefs(screen: TableScreen, prefs: ColumnsPrefs): Promise<void> {
  writer.save({ screen, prefs });
  return Promise.resolve();
}

export function tablePrefsWriteFailure() {
  return writer.failure;
}
