// Opening a track's detail straight on its position editor (§6.5): what the
// weather offers when it cannot read a track it does not know the position
// of. The detail clears the request once it has opened the editor; "back"
// returns to the screen that asked, as from any detail.
import { openInSection } from "$lib/shell/nav.svelte";

export const positionRequest = $state<{ trackId: string | null }>({ trackId: null });

export async function placeTrack(trackId: string): Promise<void> {
  positionRequest.trackId = trackId;
  if (!(await openInSection("tracks", trackId))) positionRequest.trackId = null;
}
