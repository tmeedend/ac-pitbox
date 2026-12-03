// The classification batches the AI connector files (MCP§9, lot 5.2): pending
// until the user answers each line on the Classification screen. The state is
// the backend's (`classification-proposals.json`): this module reads it and
// sends the answers, it decides nothing.
import { invoke } from "@tauri-apps/api/core";
import { invokeSafe } from "$lib/invokeSafe";
import { errorText } from "$lib/errors";
import { bumpLibraryVersion } from "$lib/library/libraryVersion.svelte";

import type { ProposalsView } from "./proposals";

export const proposals = $state<{ view: ProposalsView; busy: boolean; error: string }>({
  view: { batches: [], names: {} },
  busy: false,
  error: "",
});

/** A READ: `invokeSafe`, a missing banner is better than a frozen shell. */
export async function loadProposals(): Promise<void> {
  proposals.view = await invokeSafe<ProposalsView>("get_classification_proposals", undefined, { batches: [], names: {} });
}

/** An answer is a WRITE: `invoke`, the error shown and logged (CLAUDE.md rule 6). */
async function answer(command: string, args: Record<string, unknown>, changesLibrary: boolean): Promise<void> {
  if (proposals.busy) return;
  proposals.busy = true;
  proposals.error = "";
  try {
    proposals.view = await invoke<ProposalsView>(command, args);
    if (changesLibrary) bumpLibraryVersion();
  } catch (e) {
    console.error(command, e);
    proposals.error = errorText(e);
  } finally {
    proposals.busy = false;
  }
}

/** Accepts these lines of a batch, all the pending ones when `ids` is omitted. */
export const acceptLines = (batch: string, ids?: number[]) =>
  answer("accept_classification_proposal", { batch, ids: ids ?? null }, true);
export const ignoreLines = (batch: string, ids: number[]) =>
  answer("ignore_classification_proposal", { batch, ids }, false);
/** Takes back what the batch changed, and removes it. */
export const cancelBatch = (batch: string) => answer("cancel_classification_proposal", { batch }, true);
/** Removes the batch from the screen; what it changed stays. */
export const closeBatch = (batch: string) => answer("close_classification_proposal", { batch }, false);
