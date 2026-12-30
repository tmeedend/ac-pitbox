<script lang="ts">
  // Édition groupée (§6.3bis/§6.3ter) : panneau bas en surimpression quand
  // plusieurs mods sont sélectionnés (Ctrl/Maj-clic, Ctrl+A) — il flotte
  // par-dessus la grille sans en réduire la largeur.
  //
  // Il ne garde que **ce qu'un menu contextuel ne peut pas porter** : un champ
  // de saisie (catégorie, tag) et une paire de boutons sans argument (favori).
  // Activer, désactiver, exporter et « envoyer en adversaires » sont partis au
  // clic droit, qui agit désormais sur toute la sélection — deux endroits pour
  // la même action, c'était un endroit de trop pour la chercher. Seule
  // exception, « Supprimer… », aux deux : on ne pensait pas au clic droit.
  // La progression et le rapport d'un lot vivent dans la pile de
  // notifications (`BulkToasts`), pas ici : un rapport enfermé dans ce panneau
  // partait avec lui.
  //
  // N'expose que les champs communs à tout mod — jamais ceux propres à un type
  // (specs voiture, skin piloté, version active), réservés à la fiche détail.
  import type { ModCard } from "$lib/library/library";
  import type { ModContextItem } from "$lib/library/modContextActions";
  import { bulkSetFavorite, bulkAddTag, bulkRemoveTag } from "$lib/library/bulkEdit";
  import { applyCategoryOp, listCategoryChoices, type CategoryOp } from "$lib/library/categoryDecision";
  import { className } from "$lib/library/carClasses.svelte";
  import { classIdOfName } from "$lib/library/carClasses";
  import CategoryPicker from "$lib/components/detail/CategoryPicker.svelte";
  import { t } from "$lib/i18n/index.svelte";

  import { errorText } from "$lib/errors";
  interface Props {
    ids: string[];
    cards: ModCard[];
    /** The context menu's own "Delete…", `null` when nothing can be deleted. */
    deletion: ModContextItem | null;
    onclose: () => void;
    onchange: () => void;
  }
  let { ids, cards, deletion, onclose, onchange }: Props = $props();

  let busy = $state(false);
  let error = $state("");
  let tagInput = $state("");

  // The group panel belongs to one library screen, so one kind (REGLES§3 level 4):
  // a car takes a forced category, a track takes categories added and taken off.
  const isCar = $derived(cards.every((c) => c.kind === "Car"));
  /** A selection that mixes cars and tracks has no category gesture to offer. */
  const oneKind = $derived(cards.length > 0 && cards.every((c) => c.kind === cards[0].kind));
  /** The selected cars whose class is a guess, "to confirm". */
  const toConfirm = $derived(cards.filter((c) => c.kind === "Car" && c.class_deduced).length);
  /** The categories the selected tracks carry now: what can be taken off. */
  const onSelection = $derived([...new Set(cards.flatMap((c) => c.categories))]);

  // Ces quatre actions sont quelques écritures SQLite : pas de progression, pas
  // de rapport — une barre y serait un clignotement (§6.3bis).
  async function run(action: () => Promise<void>) {
    busy = true;
    error = "";
    try {
      await action();
      onchange();
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }

  const markFavorite = () => run(() => bulkSetFavorite(ids, true));
  const unmarkFavorite = () => run(() => bulkSetFavorite(ids, false));

  const categoryOp = (op: CategoryOp) => run(() => applyCategoryOp(ids, op));

  function addTag() {
    const tag = tagInput.trim();
    if (!tag) return;
    tagInput = "";
    run(() => bulkAddTag(ids, tag));
  }

  function removeTag() {
    const tag = tagInput.trim();
    if (!tag) return;
    tagInput = "";
    run(() => bulkRemoveTag(ids, tag));
  }
</script>

<aside class="panel">
  <header>
    <h2>{t("bulkEdit.title", { count: ids.length })}</h2>
    <ul class="chips">
      {#each cards as c (c.id_interne)}
        <li>{c.display_name ?? c.id_interne}</li>
      {/each}
    </ul>
    {#if deletion}
      <button class="btn" type="button" onclick={deletion.onclick} disabled={busy}>{deletion.label}</button>
    {/if}
    <button class="btn-ghost close" type="button" onclick={onclose} title={t("bulkEdit.clearTooltip")}>✕</button>
  </header>

  {#if error}<div class="errbox">{error}</div>{/if}

  <div class="sections">
    <section>
      <h3 class="lbl">{t("bulkEdit.favoriteSection")}</h3>
      <div class="row">
        <button class="btn" type="button" onclick={markFavorite} disabled={busy}>{t("bulkEdit.markFavorite")}</button>
        <button class="btn" type="button" onclick={unmarkFavorite} disabled={busy}>{t("bulkEdit.unmarkFavorite")}</button>
      </div>
    </section>

    {#if oneKind}
    <section>
      <h3 class="lbl">{t(isCar ? "bulkEdit.classSection" : "bulkEdit.categorySection")}</h3>
      <div class="row">
        {#if isCar}
          {#if toConfirm > 0}
            <button class="btn" type="button" onclick={() => categoryOp({ op: "confirm" })} disabled={busy}>
              {t("classDeduced.confirmSelection", { count: toConfirm })}
            </button>
          {/if}
          <CategoryPicker
            choices={() => listCategoryChoices("Car")}
            placement="up"
            labelOf={className}
            parseNew={(draft, ids) => classIdOfName(draft, ids, t)}
            newKey="classDecision.new"
            placeholderKey="classDecision.newPlaceholder"
            onpick={(tag) => categoryOp({ op: "force", tag })}
          >
            {#snippet trigger(toggle)}
              <button class="btn" type="button" onclick={toggle} disabled={busy}>
                {t("classDecision.set")}
              </button>
            {/snippet}
          </CategoryPicker>
        {:else}
          <CategoryPicker
            choices={() => listCategoryChoices("Track")}
            placement="up"
            onpick={(tag) => categoryOp({ op: "add", tag })}
          >
            {#snippet trigger(toggle)}
              <button class="btn" type="button" onclick={toggle} disabled={busy}>
                {t("categoryDecision.add")}
              </button>
            {/snippet}
          </CategoryPicker>
          <CategoryPicker
            choices={() => onSelection}
            allowNew={false}
            placement="up"
            onpick={(tag) => categoryOp({ op: "remove", tag })}
          >
            {#snippet trigger(toggle)}
              <button class="btn" type="button" onclick={toggle} disabled={busy || !onSelection.length}>
                {t("categoryDecision.remove")}
              </button>
            {/snippet}
          </CategoryPicker>
        {/if}
        <button
          class="btn"
          type="button"
          onclick={() => categoryOp({ op: "reset" })}
          disabled={busy}
          title={t("categoryDecision.resetToComputed")}
          aria-label={t("categoryDecision.resetToComputed")}>↺</button
        >
      </div>
    </section>
    {/if}

    <section>
      <h3 class="lbl">{t("bulkEdit.tagsSection")}</h3>
      <div class="row">
        <input
          class="input"
          autocomplete="off"
          placeholder={t("bulkEdit.tagPlaceholder")}
          bind:value={tagInput}
          onkeydown={(e) => e.key === "Enter" && addTag()}
        />
        <button class="btn" type="button" onclick={addTag} disabled={busy || !tagInput.trim()}>{t("bulkEdit.addTagToAll")}</button>
        <button class="btn" type="button" onclick={removeTag} disabled={busy || !tagInput.trim()}>{t("bulkEdit.removeTagFromAll")}</button>
      </div>
    </section>
  </div>
</aside>

<style>
  /* Bandeau bas en surimpression (§6.3ter) : ancré au bas de `.main-wrap`
     (non-scrollant, voir Library.svelte) — flotte par-dessus la grille sans
     jamais réduire sa largeur, contrairement à l'ancien panneau latéral droit. */
  .panel {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    max-height: 46%;
    display: flex;
    flex-direction: column;
    border-top: 1px solid var(--rosso-border);
    background: var(--panel2);
    box-shadow: 0 -10px 28px rgba(0, 0, 0, 0.55);
    z-index: 9;
  }
  header {
    flex: none;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 16px;
    border-bottom: 1px solid var(--line);
  }
  h2 {
    font-size: 13px;
    font-weight: 600;
    flex: none;
  }
  .close {
    font-size: 14px;
    padding: 4px 8px;
    margin-left: auto;
  }
  .chips {
    list-style: none;
    display: flex;
    gap: 6px;
    overflow-x: auto;
    font-size: 11px;
    color: var(--txt2);
    flex: 1;
    min-width: 0;
  }
  .chips li {
    padding: 3px 8px;
    background: var(--raised);
    border: 1px solid var(--line);
    white-space: nowrap;
    flex: none;
  }
  .errbox {
    margin: 10px 16px 0;
    flex: none;
  }
  .sections {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: 20px;
    padding: 14px 16px;
  }
  section {
    flex: none;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 6px;
    flex-wrap: wrap;
  }
  .row .input {
    width: 160px;
  }
  .btn {
    background: var(--raised);
    color: var(--txt2);
    border: 1px solid var(--line);
    font-size: 11px;
    padding: 6px 10px;
    flex: none;
  }
  .btn:hover {
    border-color: var(--rosso-border);
    color: var(--rosso-bright);
  }
  .btn:disabled {
    opacity: 0.5;
  }
</style>
