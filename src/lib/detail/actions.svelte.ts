// The gestures of a car or track sheet (§6.3): those of its files — activate,
// reinstall, open, delete — and the version history's activate
// and delete (§10), with the pack's uninstall (§4.4). Each one writes to disk
// through the backend, then reloads the sheet and tells the library.
//
// Out of `DetailPage.svelte`, which keeps the data and what is shown: these
// change with the mod's lifecycle (showcase, versions, archives kept), that
// with the layout of the sheet. The page hands over what it owns through
// getters (`ActionsHost`), the way `ServerFilter` reads the Online page.
import { confirm, message, open } from "@tauri-apps/plugin-dialog";
import { activateSound } from "$lib/inventory/submods";
import { t } from "$lib/i18n/index.svelte";
import { errorText } from "$lib/errors";
import { activateMod, deactivateMod, openModFolder, type ModDetail } from "$lib/library/library";
import { deleteMods } from "$lib/library/showcase.svelte";
import { showInGameFolder } from "$lib/gamestate/gameFolder.svelte";
import {
  deleteModVersion,
  deletePack,
  profilesUsingVersion,
  reinstallFromArchive,
} from "$lib/workshop/maintenance";

/** Asks what becomes of the sound mod on when the car switches to `version`:
 * kept (laid again on it) or the version's own sound. Three answers, so the
 * message dialog with named buttons rather than `confirm`. The answer is the
 * label clicked; the stock ones are accepted too, whatever the platform
 * gives back for a custom button. */
async function askSoundOnSwitch(sound: string, version: string): Promise<"keep" | "stock" | "cancel"> {
  const keep = t("detail.switchSoundKeep", { sound });
  const stock = t("detail.switchSoundStock", { version });
  const answer = await message(t("detail.switchSoundBody", { sound, version }), {
    title: t("detail.switchSoundTitle"),
    kind: "warning",
    buttons: { yes: keep, no: stock, cancel: t("common.cancel") },
  });
  if (answer === keep || answer === "Yes") return "keep";
  if (answer === stock || answer === "No") return "stock";
  return "cancel";
}

/** What the actions read from the sheet. Getters: every one of them changes
 * under it. */
export interface ActionsHost {
  readonly id: string;
  readonly detail: ModDetail | null;
  readonly isCar: boolean;
  /** The other mods of the same pack, counted in the uninstall confirmation. */
  readonly packSiblings: number;
  /** The car's sound mod switched on, if any (§8.3): a version switch takes it
   * off the version left, so the sheet asks first. */
  activeSound(): { id: string; name: string } | null;
  /** Reads the mod again (activation state, versions). */
  reload(): Promise<void>;
  /** Reads the mod and what hangs on it again (skins, layouts, sounds). */
  refresh(): Promise<void>;
  /** The library changed: its list and the session column follow. */
  changed(): void;
  close(): void;
  /** The sheet's error line; `""` clears it. */
  setError(message: string): void;
}

export class DetailActions {
  #host: ActionsHost;

  /** Activation and versions: one at a time, the history's buttons too. */
  busy = $state(false);
  deleteBusy = $state(false);
  reinstallBusy = $state(false);
  packBusy = $state(false);
  reinstallOk = $state(false);
  /** What became of a deleted version (§10) — recycle bin or permanent
   * deletion. A notice, not an error. */
  versionNotice = $state("");

  constructor(host: ActionsHost) {
    this.#host = host;
  }

  #fail(e: unknown) {
    this.#host.setError(errorText(e));
  }

  async activate(versionId?: string) {
    const d = this.#host.detail;
    if (!d || this.busy) return;
    // Another version made active while a sound mod is on (§8.3): the backend
    // takes it off the version left, always; laying it on the version coming
    // in, made for another one, is the user's call.
    const sound = versionId && versionId !== d.active_version_id ? this.#host.activeSound() : null;
    // Busy from the question on: a second click must not open a second one.
    this.busy = true;
    let keepSound = false;
    if (sound) {
      const target = d.versions.find((v) => v.id === versionId);
      const choice = await askSoundOnSwitch(sound.name, target?.version_label ?? t("detail.noVersionNumber"));
      if (choice === "cancel") {
        this.busy = false;
        return;
      }
      keepSound = choice === "keep";
    }
    this.#host.setError("");
    try {
      await activateMod(d.id_interne, versionId);
      if (sound && keepSound) await activateSound(sound.id);
      // The sound list changed too when a sound came off.
      await (sound ? this.#host.refresh() : this.#host.reload());
      this.#host.changed();
    } catch (e) {
      this.#fail(e);
    } finally {
      this.busy = false;
    }
  }

  async deactivate() {
    const d = this.#host.detail;
    if (!d || this.busy) return;
    this.busy = true;
    this.#host.setError("");
    try {
      await deactivateMod(d.id_interne);
      await this.#host.reload();
      this.#host.changed();
    } catch (e) {
      this.#fail(e);
    } finally {
      this.busy = false;
    }
  }

  /** Deletes a stored version (§10). Two warnings come BEFORE it is
   * irreversible: the profiles that pinned it (they fall back to the version
   * in place), and the recycle bin that may refuse a large version, in which
   * case the deletion is permanent. What really happened comes back in the
   * result, and is shown. */
  async deleteVersion(versionId: string) {
    const d = this.#host.detail;
    if (!d || this.busy) return;
    const v = d.versions.find((ver) => ver.id === versionId);
    const label = v?.version_label ?? t("detail.noVersionNumber");
    let pinned: string[] = [];
    try {
      pinned = await profilesUsingVersion(versionId);
    } catch (e) {
      this.#fail(e);
      return;
    }
    const message = [
      t("detail.deleteVersionConfirm", { label }),
      pinned.length ? t("detail.deleteVersionProfiles", { profiles: pinned.join(", ") }) : "",
    ]
      .filter(Boolean)
      .join("\n\n");
    const ok = await confirm(message, { title: t("detail.deleteVersion"), kind: "warning" });
    if (!ok) return;
    this.busy = true;
    this.#host.setError("");
    this.versionNotice = "";
    try {
      const outcome = await deleteModVersion(versionId);
      this.versionNotice = outcome.recycled
        ? t("detail.deleteVersionRecycled", { label })
        : t("detail.deleteVersionPurged", { label });
      await this.#host.reload();
      this.#host.changed();
    } catch (e) {
      this.#fail(e);
    } finally {
      this.busy = false;
    }
  }

  /** Delete (ESPACE§5.1): the confirmation offers the showcase, by default,
   * or the complete deletion. The sheet stays open on a mod put in the
   * showcase — it is still there, and its banner says what became of it —
   * and closes on one deleted. */
  async delete() {
    const d = this.#host.detail;
    if (!d || this.deleteBusy) return;
    this.deleteBusy = true;
    this.#host.setError("");
    try {
      const done = await deleteMods([d]);
      if (done) this.#host.changed();
      if (done === "complete") this.#host.close();
      else if (done === "showcase") await this.#host.refresh();
    } catch (e) {
      this.#fail(e);
    } finally {
      this.deleteBusy = false;
    }
  }

  async reinstall() {
    const d = this.#host.detail;
    if (!d || this.reinstallBusy) return;
    const ok = await confirm(t("detail.reinstallConfirm", { name: d.display_name ?? d.id_interne }), {
      title: t("detail.reinstallConfirmTitle"),
      kind: "warning",
    });
    if (!ok) return;
    this.reinstallBusy = true;
    this.#host.setError("");
    this.reinstallOk = false;
    try {
      await reinstallFromArchive(d.id_interne);
      await this.#host.reload();
      this.#host.changed();
      this.reinstallOk = true;
    } catch (e) {
      this.#fail(e);
    } finally {
      this.reinstallBusy = false;
    }
  }

  /** Uninstalls the whole pack the mod came with (§4.4). The sheet closes:
   * the mod it shows is gone with the rest. */
  async uninstallPack() {
    const pack = this.#host.detail?.source_pack;
    if (!pack || this.packBusy) return;
    const ok = await confirm(t("detail.uninstallConfirm", { pack, count: this.#host.packSiblings + 1 }), {
      title: t("detail.uninstallTitle"),
      kind: "warning",
    });
    if (!ok) return;
    this.packBusy = true;
    this.#host.setError("");
    try {
      await deletePack(pack);
      this.#host.changed();
      this.#host.close();
    } catch (e) {
      this.#fail(e);
      this.packBusy = false;
    }
  }

  /** The mod's real folder in Windows Explorer — also for Kunos content,
   * read-only. */
  async openFolder() {
    const d = this.#host.detail;
    if (!d) return;
    try {
      await openModFolder(d.id_interne);
    } catch (e) {
      this.#fail(e);
    }
  }

  /** The game folder pruned to what this mod lays (DOSSIER§3.2). */
  showInGameFolder() {
    const id = this.#host.id;
    void showInGameFolder({ kind: this.#host.isCar ? "car" : "track", id }, this.#host.detail?.display_name ?? id);
  }

  /** The archive or folder kept for the active version (§10/§11), if any —
   * what the "Reinstall" gesture needs. */
  get keptArchive(): string | null {
    const d = this.#host.detail;
    return d?.versions.find((v) => v.id === d.active_version_id)?.kept_archive_path ?? null;
  }
}
