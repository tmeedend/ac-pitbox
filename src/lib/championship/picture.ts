// The championship's own picture (CHAMP§14.1), chosen from the header's menu
// and from the settings.
import { open } from "@tauri-apps/plugin-dialog";
import { t } from "$lib/i18n/index.svelte";
import { setChampionshipImage } from "./championship";
import { reload } from "./open.svelte";

export async function pickChampionshipImage(id: string): Promise<void> {
  const picked = await open({
    multiple: false,
    title: t("championship.season.pickImage"),
    filters: [{ name: "Image", extensions: ["jpg", "jpeg", "png", "webp"] }],
  });
  if (!picked || typeof picked !== "string") return;
  await setChampionshipImage(id, picked);
  await reload();
}
