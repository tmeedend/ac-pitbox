import type { EntityKind } from "./share";

// The `.pitbox` waiting to be imported (PITBOX§7): set by a drop anywhere or
// an « Import » button, read by the one dialog of the shell that takes it
// (`ShareImport.svelte`), whichever kind of `.pitbox` it turns out to be.
// `imports` counts the imports done, for a screen that lists what may have
// arrived to read its list again.

export const pendingPitbox = $state<{ path: string | null; imports: number }>({ path: null, imports: 0 });

export function importPitboxFile(path: string): void {
  pendingPitbox.path = path;
}

/** What is being exported as a `.zip` (PITBOX§7.1), read by the one dialog of
 * the shell (`ContentExportDialog.svelte`). `exports` counts those done, for a
 * sheet to read again what was typed there. */
export const pendingExport = $state<{ target: { entity: EntityKind; id: string } | null; exports: number }>({
  target: null,
  exports: 0,
});

export function openContentExport(entity: EntityKind, id: string): void {
  pendingExport.target = { entity, id };
}
