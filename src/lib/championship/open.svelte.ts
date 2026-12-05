// The championship open on screen (CHAMP§14.2): its view as the backend
// computed it, and the way every tab changes it — a change on a copy, saved
// whole, then the view read again. The view is never patched locally: the
// standings, the anomalies and the inherited values all come from the one
// place that computes them.
import { errorText } from "$lib/errors";
import { championshipView, saveChampionship, type Championship, type ChampionshipView } from "./championship";
import { refreshChampionships } from "./state.svelte";

export const opened = $state<{ id: string | null; view: ChampionshipView | null; error: string | null; busy: boolean }>({
  id: null,
  view: null,
  error: null,
  busy: false,
});

/** Saves are queued: two edits in a row land in the order they were made,
 * and a failed one does not freeze those after it. */
let queue: Promise<void> = Promise.resolve();

export async function openChampionship(id: string): Promise<void> {
  if (opened.id !== id) {
    opened.view = null;
    opened.error = null;
  }
  opened.id = id;
  await reload();
}

export async function reload(): Promise<void> {
  const id = opened.id;
  if (!id) return;
  opened.busy = true;
  try {
    const view = await championshipView(id);
    // Another championship opened meanwhile: this answer is stale.
    if (opened.id === id) {
      opened.view = view;
      opened.error = null;
    }
  } catch (e) {
    if (opened.id === id) opened.error = errorText(e);
  } finally {
    opened.busy = false;
  }
}

/** Reads the view again once the saves already queued have landed: read
 * before them, it would put back the values the driver just changed. For a
 * change from outside the championship — a track imported (CHAMP§5.2). */
export function reloadAfterSaves(): void {
  queue = queue.then(reload);
}

/** Changes the open championship: `change` works on a plain copy, which is
 * saved and then read back. */
export function edit(change: (c: Championship) => void): Promise<void> {
  const view = opened.view;
  if (!view) return Promise.resolve();
  const copy: Championship = structuredClone($state.snapshot(view.championship));
  change(copy);
  // Shown at once, before the round trip: the field the user typed in does
  // not jump back while the save runs.
  view.championship = copy;
  const run = queue.then(async () => {
    try {
      await saveChampionship(copy);
      await reload();
      void refreshChampionships();
    } catch (e) {
      opened.error = errorText(e);
      console.warn("championship not saved", e);
    }
  });
  queue = run.catch(() => {});
  return run;
}
