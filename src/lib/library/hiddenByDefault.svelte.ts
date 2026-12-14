// State of the "hidden by default" exclusions (§7.5): what is persisted, and
// whether the user lifted them for the moment on one screen.
//
// Held here rather than read through `peekUiPref` on each render: that cache
// is replaced at every write anywhere in the app, and the library's predicate
// would be rebuilt - the whole list refiltered - each time a sort or a column
// is saved. One `$state` per kind, written only when the exclusions change.

import { untrack } from "svelte";
import { getUiPrefs, setUiPref } from "$lib/uiPrefs.svelte";
import { StorageKey } from "$lib/storage";
import type { FilterMap } from "./filters";
import type { ModKind } from "./library";
import { parseHidden, serializeHidden } from "./hiddenByDefault";
import { classAliases, loadClassAliases } from "./carClasses.svelte";

const KINDS: ModKind[] = ["Car", "Track"];

const state = $state<{ hidden: Record<ModKind, FilterMap>; lifted: Record<ModKind, boolean> }>({
  hidden: { Car: {}, Track: {} },
  // Not persisted, on purpose: lifting the mask is a gesture of the moment
  // ("let me see the traffic cars just now"), not a setting. A restart puts
  // the mask back, which is what the settings say.
  lifted: { Car: false, Track: false },
});

let loading: Promise<void> | null = null;

/** Reads both libraries' exclusions once; later calls share the first. */
export function loadHiddenByDefault(): Promise<void> {
  loading ??= Promise.all([getUiPrefs(KINDS.map((k) => StorageKey.libraryHidden(k))), loadClassAliases()]).then(([saved]) => {
    for (const kind of KINDS) state.hidden[kind] = parseHidden(saved[StorageKey.libraryHidden(kind)], kind, classAliases());
  });
  return loading;
}

/** The exclusions set for one library. */
export function hiddenByDefault(kind: ModKind): FilterMap {
  return state.hidden[kind];
}

/** Replaces one library's exclusions and writes them. `untrack`ed like
 * `setUiPref`: called from an effect, the read of the current map would
 * otherwise subscribe that effect to what it just wrote. */
export function setHiddenByDefault(kind: ModKind, hidden: FilterMap): void {
  untrack(() => {
    state.hidden[kind] = hidden;
    setUiPref(StorageKey.libraryHidden(kind), serializeHidden(hidden));
  });
}

/** Whether the user lifted the exclusions on this library for now. */
export function hiddenLifted(kind: ModKind): boolean {
  return state.lifted[kind];
}

export function setHiddenLifted(kind: ModKind, lifted: boolean): void {
  state.lifted[kind] = lifted;
}
