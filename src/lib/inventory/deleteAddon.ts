// Deleting an add-on, wherever it is asked for (§7bis): the inventory's ⋮, its
// sheet, or the sheet opened from the host. One of them only closed the sheet.
import { confirm } from "@tauri-apps/plugin-dialog";
import { t } from "$lib/i18n/index.svelte";
import { deleteLayer } from "$lib/library/library";
import { bumpLibraryVersion } from "$lib/library/libraryVersion.svelte";
import { deleteOtherMod } from "./others";
import { deleteSubMod } from "./submods";

export function confirmDelete(name: string): Promise<boolean> {
  return confirm(t("others.confirmDelete", { id: name }), { title: t("common.delete"), kind: "warning" });
}

/** `uid` is the inventory row's, whose prefix says which table `id` belongs to. */
export async function deleteAddon(uid: string, id: string): Promise<void> {
  if (uid.startsWith("OTHER:")) await deleteOtherMod(id);
  else if (uid.startsWith("LAYER:")) await deleteLayer(id);
  else await deleteSubMod(id);
  bumpLibraryVersion();
}
