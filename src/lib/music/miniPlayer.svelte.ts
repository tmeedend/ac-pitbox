// Where the YouTube mini-player sits (§16.11), shared by the player itself
// and the stack of notifications, which rises above it while it sits in its
// place in the corner. Kept in `ui_prefs.json`: a player moved out of the way
// stays out of the way at the next start.
import { StorageKey } from "$lib/storage";
import { peekUiPref, removeUiPref, setUiPref } from "$lib/uiPrefs.svelte";
import { parsePlace, type Place } from "./miniPlayerPlace";
import { youtube } from "./youtubePlayer.svelte";

/** The player's height in CSS px, measured by the player while it shows. */
const measured = $state({ height: 0 });

/** Where the player was dropped; `null`: its place in the corner. Reactive. */
export function miniPlayerPlace(): Place | null {
  return parsePlace(peekUiPref(StorageKey.youtubePlayerPlace));
}

export function setMiniPlayerPlace(place: Place | null): void {
  if (place) setUiPref(StorageKey.youtubePlayerPlace, JSON.stringify(place));
  else removeUiPref(StorageKey.youtubePlayerPlace);
}

export function setMiniPlayerHeight(height: number): void {
  measured.height = height;
}

/** Gap between the player and the stack above it: the stack's own. */
const GAP = 10;

/** How far the stack of notifications rises (CSS px): above the player while
 * it shows in its corner, not at all otherwise. */
export function stackLift(): number {
  return youtube.active && !miniPlayerPlace() && measured.height ? measured.height + GAP : 0;
}
