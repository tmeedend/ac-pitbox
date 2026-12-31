<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import ConfigFields from "./ConfigFields.svelte";
  import Tabs from "$lib/components/ui/Tabs.svelte";
  import LibrariesTab from "./LibrariesTab.svelte";
  import MusicTab from "./MusicTab.svelte";
  import PreviewTab from "./PreviewTab.svelte";
  import ThumbsTab from "./ThumbsTab.svelte";
  import WikiTab from "./WikiTab.svelte";
  import AiConnectorTab from "./AiConnectorTab.svelte";
  import { FEATURE_GRID_THUMBS } from "$lib/features";
  import ConfirmBar from "./ConfirmBar.svelte";
  import {
    emptyConfig,
    getConfig,
    updateConfig,
    updatePrefs,
    validateConfig,
    type AppConfig,
    type ConfigValidation,
    type Prefs,
  } from "$lib/config";
  import { t, setLocale, availableLocales, localeNames } from "$lib/i18n/index.svelte";
  import { ZOOM_LEVELS } from "$lib/shell/zoom.svelte";
  import { applyZoomFor, bigPictureState, bigPictureView, forcedViewFor } from "$lib/shell/bigpicture.svelte";
  import { nav, setSectionGuard } from "$lib/shell/nav.svelte";
  import { preview3dDirty, revertPreview3dPrefs, savePreview3dPrefs } from "$lib/preview3d/preview3dPrefs.svelte";
  import { gridThumbsDirty, revertGridThumbPrefs, saveGridThumbPrefs } from "$lib/gridthumbs/gridThumbPrefs.svelte";
  import { listShowrooms, type ShowroomOption } from "$lib/launch/launch";
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { resolveProfile, type ProfileSource } from "$lib/shell/gamepadNav";
  import {
    controllers,
    deviceRecords,
    forgetDevice,
    gamepadEnabled,
    openControllerSetup,
    setDeviceUse,
    setGamepadEnabled,
  } from "$lib/shell/gamepadDevices.svelte";
  import { checkModUpdates, modUpdates } from "$lib/library/modUpdates.svelte";
  import { onlineWatchOn } from "$lib/online/watch.svelte";
  import { peekUiPref, setUiPref } from "$lib/uiPrefs.svelte";
  import { StorageKey } from "$lib/storage";

  import { errorText } from "$lib/errors";

  // Découpage en onglets (§ chantier "harmonisation" — Réglages était un seul
  // écran de 250+ lignes empilant chemins, préférences et, désormais,
  // musique).
  //
  // **One rule for saving, §11**: a setting is written the moment it changes,
  // except on three tabs — Paths, Thumbnails, 3D preview — which ask for a
  // confirmation through the same bar (`ConfirmBar`) and the same question on
  // leaving the tab. The tabs used to do it each their own way, and one of
  // them (Wikipedia) bound `config` with no Save button at all: its switch
  // only reached the disk through the leave prompt.
  // General and Paths still share `config.json`: General writes `config` as
  // it goes, Paths edits a draft (`draft`) merged in on confirmation.
  // « Import » n'est plus ici : les préférences d'une opération se consultent
  // à côté de l'opération (SPEC §7.2quater) — deux noms quasi identiques dans
  // deux endroits différents, l'un l'action et l'autre ses préférences,
  // produisaient des allers-retours. Elles vivent désormais en section
  // repliable au pied de l'écran `Atelier › Importer`.
  // « Vignettes » est un onglet à part de « Aperçu », et c'est le §6.1 de
  // `SPEC-grille.md` : les deux règlent une caméra, mais l'un n'engage rien et
  // l'autre régénère 312 images. C'est cette asymétrie qui rend acceptable
  // qu'un écran affiche une facture — et qui interdit de la faire apparaître
  // dans celui qui n'en a pas besoin.
  // « Bibliothèques » (§7.5) : ce que les écrans Voitures et Circuits masquent
  // par défaut. Un onglet à lui plutôt qu'une ligne de Général : il est la
  // cible du lien posé sur l'écran de la bibliothèque, et l'éditeur de valeurs
  // a besoin de place.
  const ALL_TAB_IDS = ["general", "paths", "libraries", "preview", "thumbs", "music", "wiki", "ai"] as const;
  // L'onglet « Vignettes » disparaît avec son interrupteur de fonctionnalité :
  // un onglet qui existe mais ne mène à rien d'utilisable n'est pas une
  // fonctionnalité éteinte, c'en est une cassée (`features.ts`).
  const TAB_IDS: readonly SettingsTab[] = ALL_TAB_IDS.filter((id) => id !== "thumbs" || FEATURE_GRID_THUMBS);
  type SettingsTab = (typeof ALL_TAB_IDS)[number];
  // Onglet demandé depuis ailleurs (raccourci « régler l'aperçu » de la fiche
  // voiture), consommé une fois : sans la remise à `null`, revenir plus tard
  // dans les Réglages rouvrirait toujours le même onglet.
  const requested = TAB_IDS.find((id) => id === nav.settingsTab);
  nav.settingsTab = null;
  let activeTab = $state<SettingsTab>(requested ?? "general");
  // Libellés recalculés à chaque changement de langue (`t` est réactif) — un
  // tableau `const` de clés figées les aurait laissés dans l'ancienne langue.
  const tabItems = $derived(
    TAB_IDS.map((id) => ({ id, label: t(`settings.tab${id[0].toUpperCase()}${id.slice(1)}`) })),
  );

  /** `config.json` as written: General changes it and writes it at once. */
  let config = $state<AppConfig>(emptyConfig());
  /** What the Paths tab edits, written only on confirmation. A full copy so
   * `ConfigFields` and `validate_config` keep working on an `AppConfig`; only
   * the fields of `PATH_FIELDS` and the deploy mode are taken from it. */
  let draft = $state<AppConfig>(emptyConfig());
  let validation = $state<ConfigValidation | null>(null);
  /** General writes in flight: the update check reads the SAVED switch, so it
   * waits for them. */
  let writing = $state(0);
  let pathsSaving = $state(false);
  let pathsSaved = $state(false);
  let error = $state("");

  const PATH_FIELDS = [
    "ac_install_path",
    "library_path",
    "content_manager_exe",
    "sevenzip_exe",
    "quickbms_exe",
    "acd_bms_script",
  ] as const;

  const pathsDirty = $derived(
    PATH_FIELDS.some((k) => (draft[k] ?? "") !== (config[k] ?? "")) ||
      draft.prefs.deploy_mode !== config.prefs.deploy_mode,
  );

  // Scènes de showroom installées dans AC (aperçu 3D). Lues une fois au montage,
  // depuis le dossier AC **enregistré** — changer le chemin ici ne rafraîchit la
  // liste qu'au prochain passage sur l'écran.
  let installedShowrooms = $state<ShowroomOption[]>([]);
  // Une scène choisie puis désinstallée doit rester visible dans la liste,
  // sinon le select s'affiche vide et donne l'illusion d'un réglage perdu.
  const showrooms = $derived.by(() => {
    const chosen = config.prefs.showroom_scene;
    if (!chosen || installedShowrooms.some((s) => s.id === chosen)) return installedShowrooms;
    return [...installedShowrooms, { id: chosen, name: `${chosen} (?)` }];
  });

  onMount(async () => {
    const read = await getConfig();
    config = read;
    draft = structuredClone(read);
    installedShowrooms = await listShowrooms().catch(() => []);
  });

  // Périphérique de contrôle (§7.4) : réglages indépendants de `config`
  // (persistés via ui_prefs.json, pas config.json) ; written at once like
  // the rest of General, by their own module.
  //
  // Réglages ne garde que ce qui est rattrapable : le coupe-circuit global, la
  // liste des périphériques connus (débranchés compris — le label est
  // mémorisé) et de quoi revenir sur une réponse. Le tableau de diagnostic en
  // direct, lui, vit dans le panneau, replié sous « Détails techniques » : il
  // ne sert qu'au cas où la calibration échoue.
  const sourceLabels: Record<ProfileSource, string> = {
    calibrated: "controller.settings.sourceCalibrated",
    override: "controller.settings.sourceOverride",
    standard: "controller.settings.sourceStandard",
    none: "controller.settings.sourceNone",
  };

  const knownDevices = $derived.by(() => {
    const live = new Map(controllers.live.map((d) => [d.key, d]));
    return Object.values(deviceRecords()).map((r) => {
      const d = live.get(r.key);
      // `label` est le `Gamepad.id` brut : la résolution du profil marche donc
      // aussi pour un périphérique débranché (le mapping, lui, reste inconnu
      // tant qu'il n'est pas là — on ne prétend pas qu'il est standard).
      return {
        ...r,
        connected: !!d,
        source: resolveProfile({ id: r.label, mapping: d?.mapping ?? "" }, r).source,
      };
    });
  });

  // --- The three tabs that ask (§11) -----------------------------------------

  type Pending = { label: string; save: () => Promise<boolean>; discard: () => void };

  /** What `tab` holds unconfirmed, and how to keep or drop it; `null` when
   * nothing is waiting (every other tab has written its changes already). */
  function pendingOn(tab: SettingsTab): Pending | null {
    if (tab === "paths" && pathsDirty) {
      return { label: t("settings.save"), save: savePaths, discard: discardPaths };
    }
    if (tab === "preview" && preview3dDirty()) {
      return { label: t("settings.save"), save: () => written(savePreview3dPrefs), discard: revertPreview3dPrefs };
    }
    if (tab === "thumbs" && gridThumbsDirty()) {
      return { label: t("settings.gridThumbsApply"), save: () => written(saveGridThumbPrefs), discard: revertGridThumbPrefs };
    }
    return null;
  }

  /** Runs a confirmation; a failure is shown and keeps the user on the tab. */
  async function written(save: () => Promise<void>): Promise<boolean> {
    try {
      await save();
      return true;
    } catch (e) {
      error = errorText(e);
      return false;
    }
  }

  /** Asks what to do with `tab`'s unconfirmed changes before leaving it.
   * `false` keeps the user on the tab: a confirmation that could not be
   * written (paths that do not validate) must not be walked away from. */
  async function settleTab(tab: SettingsTab): Promise<boolean> {
    const pending = pendingOn(tab);
    if (!pending) return true;
    const keep = await confirm(t("settings.unsavedPrompt"), {
      title: t("settings.unsavedTitle"),
      okLabel: pending.label,
      cancelLabel: t("settings.discard"),
    });
    if (keep) return pending.save();
    pending.discard();
    return true;
  }

  async function selectTab(next: SettingsTab) {
    if (next === activeTab) return;
    if (await settleTab(activeTab)) activeTab = next;
  }

  // Leaving Réglages asks the same question. Every tab is checked, the active
  // one first, though leaving a tab already settled it: `setSectionGuard` has
  // a single slot, so this guard is the only one.
  setSectionGuard(async () => {
    const order = [activeTab, ...TAB_IDS.filter((id) => id !== activeTab)];
    for (const tab of order) {
      if (!(await settleTab(tab))) {
        activeTab = tab;
        return false;
      }
    }
    return true;
  });
  onDestroy(() => setSectionGuard(null));

  $effect(() => {
    JSON.stringify(draft);
    pathsSaved = false;
    const t = setTimeout(async () => {
      validation = await validateConfig(draft);
    }, 250);
    return () => clearTimeout(t);
  });

  /** Writes the paths of the draft into `config.json`, and nothing else. */
  async function savePaths(): Promise<boolean> {
    if (!validation?.is_valid) return false;
    pathsSaving = true;
    error = "";
    const paths = $state.snapshot(draft);
    try {
      const next = await updateConfig((current) => {
        const edited: AppConfig = { ...current, prefs: { ...current.prefs, deploy_mode: paths.prefs.deploy_mode } };
        for (const k of PATH_FIELDS) edited[k] = paths[k];
        return edited;
      });
      // Only what this write changed: a General switch flipped meanwhile is
      // queued behind it and must not be undone on screen.
      for (const k of PATH_FIELDS) config[k] = next[k];
      config.prefs = { ...config.prefs, deploy_mode: next.prefs.deploy_mode };
      pathsSaved = true;
      return true;
    } catch (e) {
      error = errorText(e);
      return false;
    } finally {
      pathsSaving = false;
    }
  }

  function discardPaths() {
    draft = structuredClone($state.snapshot(config));
  }

  // --- General: written at once --------------------------------------------

  /** Changes General settings and writes them. Rejected when the write failed
   * twice; the error is shown either way. */
  async function setPrefs(patch: Partial<Prefs>): Promise<void> {
    config.prefs = { ...config.prefs, ...patch };
    writing += 1;
    try {
      await updatePrefs(patch);
      error = "";
    } catch (e) {
      error = errorText(e);
      throw e;
    } finally {
      writing -= 1;
    }
  }

  /** Fire and forget: the failure is already on screen through `error`. */
  function setPref<K extends keyof Prefs>(key: K, value: Prefs[K]): void {
    setPrefs({ [key]: value } as Partial<Prefs>).catch(() => {});
  }

  function onLanguageChange(value: string) {
    setPref("language", value || null);
    setLocale(config.prefs.language);
  }

  // Applied and written at once, like everything on General. An extreme zoom
  // stays within reach: this field is the second of the tab, and 200 % is the
  // highest level offered.
  function onZoomChange(value: string) {
    setPref("ui_zoom", value ? Number(value) : null);
    applyZoomFor(config.prefs);
  }

  /** At once too, and that is the whole point: this zoom is only ever judged
   * from inside Big Picture. */
  function onBigPictureZoomChange(value: string) {
    setPref("bigpicture_zoom", value ? Number(value) : null);
    applyZoomFor(config.prefs);
  }

  /** Les vues proposées, plus « garder la vue en cours ». */
  const BIGPICTURE_VIEWS = ["comfortable", "dense", "table", "keep"] as const;

  /** Same reason as the zoom next to it: judged from Big Picture only. */
  function onBigPictureViewChange(value: string) {
    setPref("bigpicture_view", value || null);
    if (bigPictureState.active) bigPictureView.forced = forcedViewFor(config.prefs.bigpicture_view);
  }

  /** The update check follows the switch at once (§4.7): off, what was
   * announced disappears; on, the registry is asked without waiting a day —
   * once the switch is on disk, since that is what the backend reads. */
  async function onModUpdatesChange(on: boolean) {
    try {
      await setPrefs({ mod_updates_online: on });
    } catch {
      return;
    }
    if (on) void checkModUpdates();
    else modUpdates.list = [];
  }
</script>

<!-- Back from the Windows settings: Developer Mode may have changed. -->
<svelte:window onfocus={() => void validateConfig(draft).then((v) => (validation = v))} />

<div class="settings">
  <header>
    <h2 class="lbl-screen">{t("settings.title")}</h2>
  </header>

  <Tabs tabs={tabItems} active={activeTab} onselect={(v) => void selectTab(v as SettingsTab)} />

  <div class="tab-content" class:wide={activeTab === "preview" || activeTab === "thumbs"}>
  <!-- Above the tab and not in it: a General write can fail from Wikipedia's
       switch too, and Paths reports its own confirmation here. -->
  {#if error}<div class="errbox">{error}</div>{/if}

  {#if activeTab === "ai"}
    <!-- L'interrupteur a sa propre commande (`mcp_set_enabled`), hors de `config`. -->
    <AiConnectorTab />
  {:else if activeTab === "wiki"}
    <p class="lbl-sub">{t("settings.tabWikiHint")}</p>
    <WikiTab online={config.prefs.wiki_online} ononlinechange={(on) => setPref("wiki_online", on)} />
  {:else if activeTab === "libraries"}
    <p class="lbl-sub">{t("settings.tabLibrariesHint")}</p>
    <LibrariesTab />
  {:else if activeTab === "music"}
    <MusicTab />
  {:else if activeTab === "thumbs"}
    <p class="lbl-sub">{t("settings.tabThumbsHint")}</p>
    <ThumbsTab />
  {:else if activeTab === "preview"}
    <p class="lbl-sub">{t("settings.tabPreviewHint")}</p>
    <PreviewTab />
  {:else}
    {#if activeTab === "general"}
      <p class="lbl-sub">{t("settings.tabGeneralHint")}</p>

      <section class="lang-section">
        <label>
          <span>{t("settings.language")}</span>
          <select class="input" value={config.prefs.language ?? ""} onchange={(e) => onLanguageChange(e.currentTarget.value)}>
            <option value="">{t("settings.languageAuto")}</option>
            {#each availableLocales as code}
              <option value={code}>{localeNames[code]}</option>
            {/each}
          </select>
        </label>
        <p class="hint">{t("settings.languageHint")}</p>
      </section>

      <section class="lang-section">
        <label>
          <span>{t("settings.zoom")}</span>
          <select class="input" value={config.prefs.ui_zoom ?? ""} onchange={(e) => onZoomChange(e.currentTarget.value)}>
            <option value="">{t("settings.zoomDefault")}</option>
            {#each ZOOM_LEVELS as level}
              <option value={level}>{level}%</option>
            {/each}
          </select>
        </label>
        <p class="hint">{t("settings.zoomHint")}</p>
      </section>

      <section class="lang-section">
        <label>
          <span>{t("settings.bigpictureZoom")}</span>
          <select
            class="input"
            value={config.prefs.bigpicture_zoom ?? ""}
            onchange={(e) => onBigPictureZoomChange(e.currentTarget.value)}
          >
            <option value="">{t("settings.bigpictureZoomDefault")}</option>
            {#each ZOOM_LEVELS as level}
              <option value={level}>{level}%</option>
            {/each}
          </select>
        </label>
        <p class="hint">{t("settings.bigpictureZoomHint")}</p>
      </section>

      <section class="lang-section">
        <label>
          <span>{t("settings.bigpictureView")}</span>
          <select
            class="input"
            value={config.prefs.bigpicture_view ?? "comfortable"}
            onchange={(e) => onBigPictureViewChange(e.currentTarget.value)}
          >
            {#each BIGPICTURE_VIEWS as id (id)}
              <option value={id}>{t(`settings.bigpictureViewOption.${id}`)}</option>
            {/each}
          </select>
        </label>
        <p class="hint">{t("settings.bigpictureViewHint")}</p>
      </section>

      <section class="lang-section">
        <label>
          <span>{t("settings.showroomScene")}</span>
          <select
            class="input"
            value={config.prefs.showroom_scene ?? ""}
            onchange={(e) => setPref("showroom_scene", e.currentTarget.value || null)}
          >
            <option value="">{t("settings.showroomSceneDefault")}</option>
            {#each showrooms as s (s.id)}
              <option value={s.id}>{s.name}</option>
            {/each}
          </select>
        </label>
        <p class="hint">{t("settings.showroomSceneHint")}</p>
      </section>

      <section class="lang-section">
        <label>
          <span>{t("settings.backupFrequency")}</span>
          <select
            class="input"
            value={config.prefs.backup_frequency}
            onchange={(e) => setPref("backup_frequency", e.currentTarget.value as Prefs["backup_frequency"])}
          >
            <option value="startup">{t("settings.backupStartup")}</option>
            <option value="daily">{t("settings.backupDaily")}</option>
            <option value="weekly">{t("settings.backupWeekly")}</option>
          </select>
        </label>
        <p class="hint">{t("settings.backupHint")}</p>
      </section>

      <section class="lang-section">
        <label class="check">
          <input
            type="checkbox"
            checked={config.prefs.mod_updates_online}
            onchange={(e) => void onModUpdatesChange(e.currentTarget.checked)}
          />
          <span>{t("modUpdates.settingOnline")}</span>
        </label>
        <p class="hint">{t("modUpdates.settingHint")}</p>
        {#if config.prefs.mod_updates_online}
          <div class="upd-check">
            <!-- The backend reads the SAVED switch: checking while a fresh
                 "on" is still being written would ask nothing. -->
            <button
              class="btn"
              type="button"
              disabled={modUpdates.checking || writing > 0}
              onclick={() => void checkModUpdates()}
            >
              {modUpdates.checking ? t("modUpdates.checking") : t("modUpdates.checkNow")}
            </button>
            {#if modUpdates.lastCheck?.error}
              <span class="upd-err">{modUpdates.lastCheck.error}</span>
            {:else if modUpdates.lastCheck}
              <span class="hint">
                {modUpdates.list.length
                  ? t("modUpdates.foundCount", { n: modUpdates.list.length })
                  : t("modUpdates.upToDate")}
              </span>
            {/if}
          </div>
        {/if}
      </section>

      <!-- Applied at once, like the gamepad switch below: the watch reads it
           at every round, there is nothing to save. -->
      <section class="lang-section">
        <label class="check">
          <input
            type="checkbox"
            checked={onlineWatchOn()}
            onchange={(e) => setUiPref(StorageKey.onlineWatch, e.currentTarget.checked ? "1" : "0")}
          />
          <span>{t("online.settingWatch")}</span>
        </label>
        <p class="hint">{t("online.settingWatchHint")}</p>
      </section>

      <!-- Applied at once: the banner reads it as it draws (SESSION§3.3). -->
      <section class="lang-section">
        <label class="check">
          <input
            type="checkbox"
            checked={peekUiPref(StorageKey.weatherAnimations) !== "0"}
            onchange={(e) => setUiPref(StorageKey.weatherAnimations, e.currentTarget.checked ? "1" : "0")}
          />
          <span>{t("settings.weatherAnimations")}</span>
        </label>
        <p class="hint">{t("settings.weatherAnimationsHint")}</p>
      </section>

      <section class="lang-section">
        <label class="check">
          <input
            type="checkbox"
            checked={gamepadEnabled()}
            onchange={(e) => setGamepadEnabled(e.currentTarget.checked)}
          />
          <span>{t("controller.settings.enabled")}</span>
        </label>
        <p class="hint">{t("controller.settings.enabledHint")}</p>

        <div class="lbl device-lbl">{t("controller.settings.known")}</div>
        {#if knownDevices.length}
          <div class="devices">
            {#each knownDevices as d (d.key)}
              <div class="device">
                <div class="dev-b">
                  <div class="dev-name" class:off={!d.connected}>
                    {d.label}{#if !d.connected}<span class="dim"> ({t("controller.settings.disconnected")})</span>{/if}
                  </div>
                  <div class="dev-id mono">{d.key} · {t(sourceLabels[d.source])}</div>
                </div>
                <button class="btn" type="button" onclick={() => setDeviceUse(d.key, d.label, !d.use)}>
                  {d.use ? t("controller.settings.used") : t("controller.settings.unused")}
                </button>
                <button class="btn" type="button" disabled={!d.connected} onclick={() => openControllerSetup(d.key)}>
                  {t("controller.settings.calibrate")}
                </button>
                <button class="btn" type="button" onclick={() => forgetDevice(d.key)}>
                  {t("controller.settings.forget")}
                </button>
              </div>
            {/each}
          </div>
        {:else}
          <p class="hint">{t("controller.settings.noneKnown")}</p>
        {/if}
        <button class="btn open-setup" type="button" onclick={() => openControllerSetup()}>
          {t("controller.settings.open")}
        </button>
      </section>
    {:else if activeTab === "paths"}
      <p class="lbl-sub">{t("settings.tabPathsHint")}</p>
      <ConfigFields bind:config={draft} {validation} />
      <ConfirmBar
        dirty={pathsDirty}
        busy={pathsSaving}
        saved={pathsSaved}
        blocked={!validation?.is_valid}
        confirmLabel={t("settings.save")}
        onconfirm={() => void savePaths()}
        ondiscard={discardPaths}
      />
    {/if}
  {/if}
  </div>
</div>

<style>
  /* The tab's content only: the strip above takes the width it needs. */
  .tab-content {
    max-width: 640px;
  }
  /* L'onglet Aperçu prend toute la largeur : il porte un aperçu 3D et treize
     curseurs, et le but est de voir l'effet d'un réglage **sans scroller**.
     Les autres onglets restent en colonne étroite — un formulaire large est
     plus difficile à lire, pas plus facile. */
  .tab-content.wide {
    max-width: none;
  }
  header {
    margin-bottom: 22px;
  }
  /* 12px comme les autres sous-titres d'écran (voir Profiles.svelte). */
  .lang-section {
    margin-bottom: 22px;
    padding-bottom: 18px;
    border-bottom: 1px solid var(--line);
  }
  .lang-section label {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
    color: var(--txt2);
    max-width: 260px;
  }
  .lang-section label.check {
    flex-direction: row;
    align-items: center;
    gap: 8px;
    max-width: none;
    cursor: pointer;
  }
  .lang-section .hint {
    margin-top: 8px;
    font-size: 11px;
    color: var(--muted);
    line-height: 1.5;
  }
  .upd-check {
    display: flex;
    align-items: baseline;
    gap: 10px;
    margin-top: 8px;
  }
  /* Its `.hint` sits beside the button, not under a field. */
  .upd-check .hint {
    margin-top: 0;
  }
  .upd-err {
    font-size: 11px;
    color: var(--rosso-bright);
  }
  .device-lbl {
    margin-top: 16px;
    margin-bottom: 8px;
  }
  .devices {
    border: 1px solid var(--line);
  }
  .device {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    background: var(--panel2);
  }
  .device + .device {
    border-top: 1px solid var(--line);
  }
  .dev-b {
    flex: 1;
    min-width: 0;
  }
  .dev-name {
    font-size: 11.5px;
    color: var(--txt);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* Débranché : le périphérique reste listé (son label est mémorisé), grisé
     pour qu'on ne le confonde pas avec ce qui est là maintenant. */
  .dev-name.off {
    color: var(--muted);
  }
  .dim {
    color: var(--faint);
  }
  .dev-id {
    font-size: 9px;
    color: var(--muted);
    margin-top: 2px;
  }
  .open-setup {
    margin-top: 12px;
  }
  .errbox {
    margin: 12px 0;
  }
</style>
