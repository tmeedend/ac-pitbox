<script lang="ts">
  // Écran Maintenance (§10) : détection assistée des mods cassés et des
  // junctions orphelines, suppression sur confirmation.
  import {
    maintenanceScan,
    removeOrphanJunction,
    reindexLibrary,
    repairAll,
    purgeOrphanSubs,
    type BrokenMod,
    type MaintenanceReport,
    type WaitingLayer,
  } from "$lib/workshop/maintenance";
  import { runRepair, repairState } from "$lib/workshop/repairState.svelte";
  import { showGameFolderDrifts } from "$lib/gamestate/gameFolder.svelte";
  import { deleteLayer } from "$lib/library/library";
  import { deleteMods } from "$lib/library/showcase.svelte";
  import { indexStockContent } from "$lib/inventory/submods";
  import { open as openDialog, save } from "@tauri-apps/plugin-dialog";
  import { askConfirm } from "$lib/shell/dialog.svelte";
  import { exportFolderSurvey, exportSurvey } from "$lib/workshop/rules";
  import { runSurvey, surveyState } from "$lib/workshop/surveyState.svelte";
  import { exportState } from "$lib/workshop/transferState.svelte";
  import { FEATURE_LIBRARY_TRANSFER } from "$lib/features";
  import { t } from "$lib/i18n/index.svelte";
  import ExportDialog from "./ExportDialog.svelte";
  import ImportDialog from "./ImportDialog.svelte";
  import ThumbnailCopies from "$lib/components/results/ThumbnailCopies.svelte";

  import { errorText } from "$lib/errors";
  let report = $state<MaintenanceReport | null>(null);
  let scanning = $state(false);
  let busy = $state<string | null>(null);
  let error = $state("");
  let indexing = $state(false);
  let indexMsg = $state("");
  let reindexing = $state(false);
  let reindexMsg = $state("");
  let recalcSize = $state(false);
  // L'état vit dans `repairState` et non ici : la réparation survit à
  // l'écran, et le bouton doit rester désactivé si on y revient pendant.
  const repairing = $derived(repairState.running);
  let repairMsg = $state("");
  let reinstallBroken = $state(false);
  let reinstallFailures = $state<{ id: string; name: string; reason: string }[]>([]);
  let projectionFailures = $state<string[]>([]);

  async function doReindex() {
    reindexing = true;
    error = "";
    reindexMsg = "";
    try {
      const n = await reindexLibrary(recalcSize);
      reindexMsg = t("maintenance.reindexDone", { count: n });
    } catch (e) {
      error = errorText(e);
    } finally {
      reindexing = false;
    }
  }

  /** Réinitialiser aussi les saisies de l'utilisateur sur le contenu de base
   * (§5bis.3). Décoché par défaut : un réindex ordinaire ne doit jamais faire
   * perdre un renommage — c'était le cas, sans le dire. */
  let resetStockEdits = $state(false);

  // The anonymous survey (`survey.rs`): read-only on the library, written
  // where the user says, sent by him - to help the shipped rules improve. Its
  // progress and outcome are in the notification stack (`surveyState`): it
  // takes tens of seconds, and one may leave this screen meanwhile.
  /** `root`: a folder of mods to survey instead of the library - a Mod
   * Organizer `mods` folder, read as it is, nothing imported. */
  async function doSurvey(root: string | null = null) {
    const path = await save({
      title: t("maintenance.surveyTitle"),
      defaultPath: "pitbox-survey.json",
      filters: [{ name: t("maintenance.surveyFilter"), extensions: ["json"] }],
    });
    if (!path) return;
    await runSurvey(() => (root ? exportFolderSurvey(root, path) : exportSurvey(path)));
  }

  // Transferring the library (EXPORT§7.1): next to the survey, the other
  // file the library produces. Both journeys are dialogs of their own.
  let exportOpen = $state(false);
  let importPath = $state<string | null>(null);

  async function chooseImport() {
    const path = await openDialog({
      title: t("transfer.openTitle"),
      multiple: false,
      directory: false,
      filters: [{ name: t("transfer.fileFilter"), extensions: ["pitbox"] }],
    });
    if (typeof path === "string") importPath = path;
  }

  async function doIndexStock() {
    // La case seule ne suffit pas : elle se coche d'un clic, et ce qu'elle
    // efface ne se récupère pas. On dit donc ce qui va disparaître, avant.
    if (resetStockEdits) {
      const ok = await askConfirm(t("maintenance.stockResetPrompt"), {
        title: t("maintenance.stockResetTitle"),
      });
      if (!ok) return;
    }
    indexing = true;
    error = "";
    indexMsg = "";
    try {
      const n = await indexStockContent(resetStockEdits);
      indexMsg = n > 0 ? t("maintenance.stockIndexed", { count: n }) : t("maintenance.stockNoneNew");
    } catch (e) {
      error = errorText(e);
    } finally {
      indexing = false;
    }
  }

  // Nettoyage des sous-éléments sans parent (§10) : jamais automatique — ils
  // sont conservés à la suppression d'un mod pour qu'un réimport du même id les
  // retrouve, ce qui n'a plus d'intérêt une fois le parent définitivement parti.
  async function doPurgeOrphanSubs() {
    busy = "orphan-subs";
    error = "";
    try {
      await purgeOrphanSubs();
      await scan();
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = "";
    }
  }

  /** Renonce à une couche qui attend un hôte (§4.3bis). Rien à recomposer —
   * l'hôte n'est pas là — mais `deleteLayer` s'en charge tout seul. */
  async function doDeleteWaitingLayer(w: WaitingLayer) {
    const ok = await askConfirm(t("maintenance.waitingLayerDeleteConfirm", { name: w.name, host: w.parent_id }), {
      title: t("maintenance.waitingLayersTitle"),
    });
    if (!ok) return;
    busy = `waiting-${w.id}`;
    error = "";
    try {
      await deleteLayer(w.id);
      await scan();
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = "";
    }
  }

  /**
   * Lance la réparation et rend la main tout de suite.
   *
   * Passe par `runRepair` plutôt que d'appeler `repairAll` directement : c'est
   * lui qui alimente la notification de progression, seule chose visible si on
   * quitte l'Atelier pendant les quelques minutes que dure une réparation. Le
   * compte rendu détaillé reste ici — c'est le seul endroit qui sache
   * retrouver le **nom** des mods en échec.
   */
  async function doRepair() {
    error = "";
    repairMsg = "";
    reinstallFailures = [];
    projectionFailures = [];
    try {
      const r = await runRepair(() => repairAll(reinstallBroken));
      if (!r) return; // une réparation tourne déjà
      const parts = [
        t("maintenance.repairProjectionsDone", { count: r.projections.repaired, alreadyOk: r.projections.already_ok }),
      ];
      if (r.projections.failed.length) {
        parts.push(t("maintenance.repairProjectionsFailed", { count: r.projections.failed.length }));
        projectionFailures = r.projections.failed;
      }
      parts.push(t("maintenance.repairRedeployedDone", { count: r.redeployed }));
      if (r.redeploy_errors.length) {
        parts.push(t("maintenance.repairRedeployFailed", { count: r.redeploy_errors.length }));
      }
      if (reinstallBroken) {
        parts.push(t("maintenance.repairReinstalledDone", { count: r.reinstalled.length }));
        if (r.reinstall_errors.length) {
          parts.push(t("maintenance.repairReinstallFailed", { count: r.reinstall_errors.length }));
        }
      }
      repairMsg = parts.join(" ");
      // Rafraîchit toujours après une réparation : une réinstallation réussie
      // change l'état des mods cassés, et sert aussi à retrouver le nom des
      // mods en échec ci-dessous (le rapport de repairAll ne connaît que leur id).
      await scan();
      if (reinstallBroken && r.reinstall_errors.length) {
        const names = new Map((report?.broken ?? []).map((b) => [b.id, b.name ?? b.id]));
        reinstallFailures = r.reinstall_errors.map((e) => ({
          id: e.id,
          name: names.get(e.id) ?? e.id,
          reason: e.error,
        }));
      }
    } catch (e) {
      error = errorText(e);
    }
  }

  async function scan() {
    scanning = true;
    error = "";
    try {
      report = await maintenanceScan();
    } catch (e) {
      error = errorText(e);
    } finally {
      scanning = false;
    }
  }

  // Same gesture as anywhere else (ESPACE§5.1): the confirmation offers the
  // showcase, which keeps what the user entered on a mod whose files are
  // damaged — the showcase works on a folder that vanished too —, or the
  // complete deletion. It used to delete at the first click, unasked.
  async function removeBroken(b: BrokenMod) {
    busy = b.id;
    error = "";
    try {
      const kind = b.kind === "Track" ? "Track" : "Car";
      await deleteMods([{ id_interne: b.id, kind, preview: null, showcase: false }]);
      await scan();
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = null;
    }
  }

  async function removeOrphan(kind: string, id: string) {
    busy = `${kind}/${id}`;
    error = "";
    try {
      await removeOrphanJunction(kind, id);
      await scan();
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = null;
    }
  }

  // Les couches en attente n'entrent pas dans « rien à signaler » : ce n'est
  // pas un défaut de la bibliothèque, juste du contenu qui précède sa base.
  const isClean = $derived(
    report && report.broken.length === 0 && report.orphans.length === 0 && report.orphan_subs.length === 0,
  );
</script>

<div class="maint">
  <header class="head">
    <!-- Onglet de l'Atelier : le titre d'écran est porté par l'Atelier. -->
    <div>
      <p class="lbl-sub">{t("maintenance.subtitle")}</p>
    </div>
    <button class="btn btn-primary" type="button" onclick={scan} disabled={scanning}>
      {scanning ? t("maintenance.scanning") : t("maintenance.scan")}
    </button>
  </header>

  {#if error}<div class="errbox">{error}</div>{/if}

  <section class="stock-sec">
    <h3>{t("maintenance.stockTitle")}</h3>
    <p class="hint">{t("maintenance.stockHint")}</p>
    <label class="recalc-check">
      <input type="checkbox" bind:checked={resetStockEdits} />
      <span>{t("maintenance.stockReset")}</span>
    </label>
    <div class="stock-row">
      <button class="btn" type="button" onclick={doIndexStock} disabled={indexing}>
        {indexing ? t("maintenance.indexing") : t("maintenance.indexStock")}
      </button>
      {#if indexMsg}<span class="stock-msg">{indexMsg}</span>{/if}
    </div>
  </section>

  <section class="stock-sec">
    <h3>{t("maintenance.reindexTitle")}</h3>
    <p class="hint">{t("maintenance.reindexHint")}</p>
    <label class="recalc-check">
      <input type="checkbox" bind:checked={recalcSize} />
      <span>{t("maintenance.recalcSize")}</span>
    </label>
    <div class="stock-row">
      <button class="btn" type="button" onclick={doReindex} disabled={reindexing}>
        {reindexing ? t("maintenance.reindexing") : t("maintenance.reindex")}
      </button>
      {#if reindexMsg}<span class="stock-msg">{reindexMsg}</span>{/if}
    </div>
  </section>

  <section class="stock-sec">
    <h3>{t("maintenance.repairTitle")}</h3>
    <p class="hint">{t("maintenance.repairHint")}</p>
    <label class="recalc-check">
      <input type="checkbox" bind:checked={reinstallBroken} />
      <span>{t("maintenance.repairReinstallOption")}</span>
    </label>
    <div class="stock-row">
      <button class="btn" type="button" onclick={doRepair} disabled={repairing}>
        {repairing ? t("maintenance.repairing") : t("maintenance.repair")}
      </button>
      {#if repairMsg}<span class="stock-msg">{repairMsg}</span>{/if}
    </div>
    <!-- What the repair would fix, seen path by path: the game folder with
         State = drift (DOSSIER§3.2). -->
    <button class="see-drifts" type="button" onclick={() => void showGameFolderDrifts()}>{t("maintenance.seeDrifts")}</button>
    {#if projectionFailures.length}
      <ul class="list repair-fail-list">
        {#each projectionFailures as f (f)}
          <li>
            <div class="l-main">
              <span class="l-name">{f.split(": ")[0]}</span>
              <span class="l-reason">{errorText(f.split(": ").slice(1).join(": "))}</span>
            </div>
          </li>
        {/each}
      </ul>
    {/if}
    {#if reinstallFailures.length}
      <ul class="list repair-fail-list">
        {#each reinstallFailures as f (f.id)}
          <li>
            <div class="l-main">
              <span class="l-name">{f.name}</span>
              <span class="l-reason">{errorText(f.reason)}</span>
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <section class="stock-sec">
    <h3>{t("maintenance.surveyTitle")}</h3>
    <!-- Says what the file holds - and what it never holds - because it is
         meant to be sent: the user decides on that, not on a promise. -->
    <p class="hint">{t("maintenance.surveyHint")}</p>
    <div class="stock-row">
      <button class="btn" type="button" onclick={() => doSurvey()} disabled={surveyState.running}>
        {surveyState.running ? t("maintenance.surveying") : t("maintenance.survey")}
      </button>
      <button
        class="btn"
        type="button"
        disabled={surveyState.running}
        onclick={async () => {
          const root = await openDialog({ directory: true, multiple: false, title: t("maintenance.surveyFolderTitle") });
          if (typeof root === "string") await doSurvey(root);
        }}>{t("maintenance.surveyFolder")}</button
      >
    </div>
  </section>

  <ThumbnailCopies />

  {#if FEATURE_LIBRARY_TRANSFER}
    <section class="stock-sec">
      <h3>{t("transfer.title")}</h3>
      <p class="hint">{t("transfer.hint")}</p>
      <div class="stock-row">
        <button class="btn" type="button" disabled={exportState.running} onclick={() => (exportOpen = true)}>
          {exportState.running ? t("transfer.exporting") : t("transfer.export")}
        </button>
        <button class="btn" type="button" onclick={chooseImport}>{t("transfer.import")}</button>
      </div>
    </section>
    {#if exportOpen}<ExportDialog onclose={() => (exportOpen = false)} />{/if}
    {#if importPath}<ImportDialog path={importPath} onclose={() => (importPath = null)} />{/if}
  {/if}

  {#if report}
    {#if isClean}
      <div class="ok">✓ {t("maintenance.clean")}</div>
    {/if}

    {#if report.broken.length}
      <section>
        <h3>{t("maintenance.brokenTitle")} <span class="count mono">{report.broken.length}</span></h3>
        <p class="hint">{t("maintenance.brokenHint")}</p>
        <ul class="list">
          {#each report.broken as b (b.id)}
            <li>
              <div class="l-main">
                <span class="l-name">{b.name ?? b.id}</span>
                <span class="l-kind mono">{b.kind === "Track" ? t("library.typeTrack") : t("library.typeCar")}</span>
                <span class="l-reason">{t(b.reason)}</span>
              </div>
              <button class="btn danger" type="button" onclick={() => removeBroken(b)} disabled={busy === b.id}>
                {busy === b.id ? t("common.working") : t("common.delete")}
              </button>
            </li>
          {/each}
        </ul>
      </section>
    {/if}

    {#if report.orphan_subs.length}
      <section>
        <h3>{t("maintenance.orphanSubsTitle")} <span class="count mono">{report.orphan_subs.length}</span></h3>
        <p class="hint">{t("maintenance.orphanSubsHint")}</p>
        <ul class="list">
          {#each report.orphan_subs as o (o.id)}
            <li>
              <div class="l-main">
                <span class="l-name mono">{o.name}</span>
                <span class="l-kind mono">{o.sub_type}</span>
                <span class="l-path mono">{o.parent_id}</span>
              </div>
            </li>
          {/each}
        </ul>
        <div class="row">
          <button class="btn danger" type="button" onclick={doPurgeOrphanSubs} disabled={busy === "orphan-subs"}>
            {busy === "orphan-subs" ? t("common.working") : t("maintenance.purgeOrphanSubs")}
          </button>
        </div>
      </section>
    {/if}

    {#if report.waiting_layers.length}
      <!-- Pas une anomalie (§4.3bis) : une couche téléchargée avant sa base est
           rangée sous l'id qu'elle vise et l'hôte la reprendra en arrivant. Mais
           elle n'est visible nulle part ailleurs — la fiche qu'il faudrait
           ouvrir est celle d'un mod qui n'existe pas encore. D'où cette liste,
           et de quoi renoncer. -->
      <section>
        <h3>{t("maintenance.waitingLayersTitle")} <span class="count mono">{report.waiting_layers.length}</span></h3>
        <p class="hint">{t("maintenance.waitingLayersHint")}</p>
        <ul class="list">
          {#each report.waiting_layers as w (w.id)}
            <li>
              <div class="l-main">
                <span class="l-name mono">{w.name}</span>
                <span class="l-kind mono">{w.parent_kind}</span>
                <span class="l-path mono">{w.parent_id}</span>
              </div>
              <button
                class="btn danger"
                type="button"
                disabled={busy === `waiting-${w.id}`}
                onclick={() => doDeleteWaitingLayer(w)}
              >
                {busy === `waiting-${w.id}` ? t("common.working") : t("common.delete")}
              </button>
            </li>
          {/each}
        </ul>
      </section>
    {/if}

    {#if report.orphans.length}
      <section>
        <h3>{t("maintenance.orphansTitle")} <span class="count mono">{report.orphans.length}</span></h3>
        <p class="hint">{t("maintenance.orphansHint")}</p>
        <ul class="list">
          {#each report.orphans as o (o.path)}
            <li>
              <div class="l-main">
                <span class="l-name mono">{o.id}</span>
                <span class="l-kind mono">{o.kind === "Track" ? t("library.typeTrack") : t("library.typeCar")}</span>
                <span class="l-path mono">{o.path}</span>
              </div>
              <button class="btn danger" type="button" onclick={() => removeOrphan(o.kind, o.id)} disabled={busy === `${o.kind}/${o.id}`}>
                {busy === `${o.kind}/${o.id}` ? t("common.working") : t("common.remove")}
              </button>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
  {:else if !scanning}
    <div class="empty">{t("maintenance.emptyHint")}</div>
  {/if}
</div>

<style>
  .maint {
    max-width: 820px;
  }
  .head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 20px;
    margin-bottom: 20px;
  }
  /* Taille/graisse viennent de `.lbl-screen` (global, §chantier libellés). */
  .lbl-sub {
    max-width: 560px;
  }
  .errbox {
    margin-bottom: 16px;
  }
  .ok {
    background: var(--green-dim);
    border: 1px solid var(--green-border);
    color: var(--green);
    padding: 12px 14px;
    font-size: 13px;
  }
  section {
    margin-bottom: 24px;
  }
  h3 {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 1px;
    color: var(--muted);
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 6px;
  }
  .count {
    color: var(--rosso-bright);
  }
  .hint {
    font-size: 11.5px;
    color: var(--muted);
    margin-bottom: 10px;
    line-height: 1.5;
  }
  .list {
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .list li {
    display: flex;
    align-items: center;
    gap: 12px;
    border: 1px solid var(--line);
    background: var(--panel2);
    padding: 8px 12px;
  }
  .l-main {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }
  .l-name {
    font-weight: 600;
    color: var(--txt);
    font-size: 12.5px;
  }
  .l-kind {
    color: var(--muted);
    font-size: 10px;
  }
  .l-reason {
    color: var(--yellow);
    font-size: 11.5px;
  }
  .l-path {
    color: var(--muted2);
    font-size: 10px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 100%;
  }
  .btn {
    background: var(--raised);
    color: var(--txt2);
    border: 1px solid var(--line);
    font-size: 11px;
    padding: 6px 12px;
    flex: none;
  }
  .btn.btn-primary {
    background: var(--rosso);
    color: #fff;
    border-color: var(--rosso);
  }
  .btn.danger:hover {
    border-color: var(--rosso-border);
    color: var(--rosso-bright);
  }
  .btn:disabled {
    opacity: 0.5;
  }
  .empty {
    color: var(--muted);
    padding: 40px 0;
    text-align: center;
  }
  .see-drifts {
    background: none;
    padding: 0;
    margin-top: 10px;
    color: var(--blue);
    font-size: 11.5px;
  }
  .see-drifts:hover {
    text-decoration: underline;
  }
  .stock-sec {
    border: 1px solid var(--line);
    background: var(--panel2);
    padding: 12px 14px;
    margin-bottom: 20px;
  }
  .stock-row {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .recalc-check {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: var(--txt2);
    cursor: pointer;
    margin-bottom: 10px;
  }
  .stock-msg {
    color: var(--green);
    font-size: 12px;
  }
  .repair-fail-list {
    margin-top: 10px;
  }
</style>
