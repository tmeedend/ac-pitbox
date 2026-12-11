// The championship start in the game (CHAMP§14.4), for the whole app: the
// rail's entry, the season's card in the list and its round's action bar all
// show it, whatever screen it left from and after an Alt+Tab. It comes from
// the launch journal, read again each time the game starts or stops — not
// from the screen that sent it, which a navigation forgets.
import { gameSession } from "$lib/launch/gameSession.svelte";
import { openLaunch, type LaunchState } from "./championship";

const live = $state<{ launch: LaunchState | null; read: number }>({ launch: null, read: 0 });

/** The start in the game, while the game is starting or running. */
export function liveLaunch(): LaunchState | null {
  return gameSession.phase === "idle" ? null : live.launch;
}

/** Bumped each time the journal was read again: a screen showing a season's
 * last start reads it again with it. */
export function liveVersion(): number {
  return live.read;
}

/** Reads the journal again; the shell calls it at each change of the game's
 * phase. A failed read keeps what was known. */
export function refreshLive(): void {
  openLaunch()
    .then((l) => {
      live.launch = l;
      live.read += 1;
    })
    .catch((e) => console.warn("championship_open_launch", e));
}
