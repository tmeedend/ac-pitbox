// The `.pitbox` waiting to be imported (PITBOX§7): set by a drop anywhere or
// an « Import » button, read by the one dialog of the shell that takes it
// (`ShareImport.svelte`), whichever kind of `.pitbox` it turns out to be.
// `imports` counts the imports done, for a screen that lists what may have
// arrived to read its list again.

export const pendingPitbox = $state<{ path: string | null; imports: number }>({ path: null, imports: 0 });

export function importPitboxFile(path: string): void {
  pendingPitbox.path = path;
}
