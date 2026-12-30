<script lang="ts">
  // Arbitrages bloquants de l'import (§4.2/§4.4) : nouvelle version d'un mod
  // déjà connu, import ambigu (mise à jour ou extension ?). Modales, parce
  // qu'elles attendent une réponse — le reste du retour d'import (progression,
  // rapport) vit dans la pile de notifications, `ImportToasts.svelte`.
  // The last one, the sound an update took off (§8.3), blocks nothing: it is
  // asked after the import, and closing it is an answer.
  import {
    importState,
    resolvePendingConflict,
    resolveAmbiguous,
    resolveFragment,
    putSoundBack,
    keepUpdateSound,
    type PendingConflict,
  } from "$lib/workshop/importState.svelte";
  import { i18n, t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import type { ConflictAction } from "$lib/library/library";

  /** Why the backend refused the last answer, shown in the dialog itself:
   * the conflict stays, and another answer is still possible. */
  let conflictError = $state<string | null>(null);

  async function answerConflict(c: PendingConflict, action: ConflictAction) {
    conflictError = null;
    try {
      await resolvePendingConflict(c, action);
    } catch (e) {
      conflictError = errorText(e);
    }
  }
</script>

{#if importState.pendingConflicts.length}
  {@const c = importState.pendingConflicts[0]}
  <div class="modal-backdrop">
    <div class="modal">
      <h3>{t("importOverlay.newVersionTitle")}</h3>
      <p>
        {t("importOverlay.modalBodyOpen")}<b>{c.newName}</b>{t("importOverlay.modalBodyMid")}<span class="mono">{c.oldId}</span>{t("importOverlay.modalBodyArrow")}<span class="mono">{c.newId}</span>{t("importOverlay.modalBodyEnd")}
      </p>
      {#if conflictError}
        <div class="errbox">{conflictError}</div>
      {/if}
      <div class="modal-actions">
        <button class="btn" type="button" onclick={() => answerConflict(c, "keep_both")}>
          {t("importOverlay.keepBoth")}
        </button>
        <button
          class="btn"
          type="button"
          title={t("importOverlay.layerOnOldHint")}
          onclick={() => answerConflict(c, "layer")}
        >
          {t("importOverlay.layerOnOld")}
        </button>
        <button class="btn btn-primary" type="button" onclick={() => answerConflict(c, "replace")}>
          {t("importOverlay.replaceOld")}
        </button>
      </div>
      {#if importState.pendingConflicts.length > 1}
        <div class="modal-rest">{t("importOverlay.modalRest", { count: importState.pendingConflicts.length - 1 })}</div>
      {/if}
    </div>
  </div>
{/if}

{#if importState.pendingAmbiguous.length && !importState.pendingConflicts.length}
  {@const a = importState.pendingAmbiguous[0]}
  <div class="modal-backdrop">
    <div class="modal">
      {#if a.twin}
        {@const twin = a.twin}
        <h3>{t("importOverlay.twinTitle")}</h3>
        <p>
          {t("importOverlay.twinBody", {
            name: a.name,
            layer: twin.name,
            date: new Date(twin.imported_at).toLocaleDateString(i18n.locale),
            shared: twin.shared,
            total: twin.total,
          })}
        </p>
        <div class="modal-actions">
          <button class="btn" type="button" onclick={() => resolveAmbiguous(a, `layer_replace:${twin.layer_id}`)}>
            {t("importOverlay.twinReplace")}
          </button>
          <button class="btn btn-primary" type="button" onclick={() => resolveAmbiguous(a, "layer_add")}>
            {t("importOverlay.keepBoth")}
          </button>
        </div>
      {:else}
        <h3>{t("importOverlay.ambiguousTitle")}</h3>
        <p>{t("importOverlay.ambiguousBody", { name: a.name, added: a.added, overwritten: a.overwritten, total: a.total })}</p>
        <div class="modal-actions">
          <button class="btn" type="button" onclick={() => resolveAmbiguous(a, "extension")}>
            {t("importOverlay.chooseExtension")}
          </button>
          <button class="btn btn-primary" type="button" onclick={() => resolveAmbiguous(a, "update")}>
            {t("importOverlay.chooseUpdate")}
          </button>
        </div>
      {/if}
      {#if importState.pendingAmbiguous.length > 1}
        <div class="modal-rest">{t("importOverlay.ambiguousRest", { count: importState.pendingAmbiguous.length - 1 })}</div>
      {/if}
    </div>
  </div>
{/if}

<!-- Fragment dont l'hôte manque (§4.3bis). Le défaut proposé est de **ne pas
     importer** : le dossier ne peut pas être chargé seul, donc l'importer tel
     quel crée une entrée que le jeu ignorera. Quand l'hôte a pu être nommé, la
     troisième issue vaut mieux que les deux autres — garder de côté ne pose
     rien dans le jeu et le contenu retrouve sa base le jour où elle arrive. -->
{#if importState.pendingFragments.length && !importState.pendingConflicts.length && !importState.pendingAmbiguous.length}
  {@const f = importState.pendingFragments[0]}
  <div class="modal-backdrop">
    <div class="modal">
      <h3>{f.isSub ? t("importOverlay.subTitle") : t("importOverlay.fragmentTitle")}</h3>
      {#if f.isSub}
        <!-- Une livrée ou un son : même question, mais rien à dire d'un modèle
             3D manquant — ce contenu se pose DANS une voiture qu'on n'a pas. -->
        <p>{t("importOverlay.subBodyKnown", { name: f.name, host: f.hostId ?? "" })}</p>
      {:else if f.hostId}
        <p>{t("importOverlay.fragmentBodyKnown", { name: f.name, host: f.hostId })}</p>
      {:else}
        <p>{t("importOverlay.fragmentBodyUnknown", { name: f.name })}</p>
      {/if}
      <div class="modal-actions">
        {#if f.hostId}
          <button class="btn" type="button" onclick={() => resolveFragment(f, "park")}>
            {t("importOverlay.fragmentPark")}
          </button>
        {:else}
          <button class="btn" type="button" onclick={() => resolveFragment(f, "standalone")}>
            {t("importOverlay.fragmentStandalone")}
          </button>
        {/if}
        <button class="btn btn-primary" type="button" onclick={() => resolveFragment(f, "skip")}>
          {t("importOverlay.fragmentSkip")}
        </button>
      </div>
      {#if importState.pendingFragments.length > 1}
        <div class="modal-rest">{t("importOverlay.fragmentRest", { count: importState.pendingFragments.length - 1 })}</div>
      {/if}
    </div>
  </div>
{/if}

<!-- A sound mod an update took off its car (§8.3). Asked last and after the
     import: nothing waits on it, and closing it is an answer - the update's
     own sound, already playing. -->
{#if importState.pendingSounds.length && !importState.pendingConflicts.length && !importState.pendingAmbiguous.length && !importState.pendingFragments.length}
  {@const s = importState.pendingSounds[0]}
  <div class="modal-backdrop">
    <div class="modal">
      <h3>{t("importOverlay.soundOffTitle")}</h3>
      <p>
        {s.version
          ? t("importOverlay.soundOffBody", { sound: s.sound.name, car: s.carName, version: s.version })
          : t("importOverlay.soundOffBodyNoVersion", { sound: s.sound.name, car: s.carName })}
      </p>
      <div class="modal-actions">
        <button class="btn" type="button" onclick={() => putSoundBack(s.carId, s.sound)}>
          {t("importOverlay.soundPutBack", { sound: s.sound.name })}
        </button>
        <button class="btn btn-primary" type="button" onclick={() => keepUpdateSound(s)}>
          {t("importOverlay.soundKeepUpdate")}
        </button>
      </div>
      {#if importState.pendingSounds.length > 1}
        <div class="modal-rest">{t("importOverlay.soundRest", { count: importState.pendingSounds.length - 1 })}</div>
      {/if}
    </div>
  </div>
{/if}

<style>
  .modal-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.6);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 90;
  }
  .modal {
    width: 440px;
    max-width: calc(90 * var(--vw));
    background: var(--panel);
    border: 1px solid var(--rosso);
    padding: 22px 24px;
  }
  .modal h3 {
    font-size: 14px;
    font-weight: 600;
    margin-bottom: 12px;
  }
  .modal p {
    font-size: 12.5px;
    line-height: 1.6;
    color: var(--txt2);
    margin-bottom: 18px;
  }
  .modal-actions {
    display: flex;
    gap: 10px;
    justify-content: flex-end;
  }
  .modal-rest {
    margin-top: 12px;
    font-size: 11px;
    color: var(--muted);
    text-align: right;
  }
</style>
