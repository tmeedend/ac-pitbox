<script lang="ts">
  // Le **plateau** : une ligne par adversaire, ses cellules éditables, et les
  // deux gestes qui le sauvegardent.
  //
  // **La sortie du générateur, pas son enfant.** Le plateau vivait dans un cadre
  // à l'intérieur du cadre « Adversaires ». Les deux sont pourtant deux objets —
  // c'est toute la conception du CIBLE§3.3 : le filtre définit le vivier, jamais le
  // plateau, et il faut un geste explicite pour passer de l'un à l'autre.
  //
  // Depuis le lot 5 les deux ont leur **page**, en pleine largeur, et plus aucun
  // cadre entre eux : le générateur en haut, le plateau dessous, dans un seul
  // enchaînement. La hauteur de la table est plafonnée à une dizaine de lignes
  // avec défilement interne (L5§5.3) — c'est le seul défilement imbriqué autorisé
  // dans l'app, et une table de données est précisément le composant pour lequel
  // cette convention existe : sans lui, la hauteur de la page serait fonction du
  // nombre d'IA, et le cas normal d'une course GT3 en aligne 24.
  //
  // **Two states, always visible in the header** (SESSION§3.1): AUTO, the grid
  // follows the pool; MANUAL, the user edited a row and the grid is theirs. In
  // MANUAL a pool change leaves the grid alone and the rows that no longer match
  // are marked here, with the two ways out (`Remove them`, `Redraw`).
  //
  // Presentation only: generation and the livery cache live in
  // `$lib/launch/opponentGrid.svelte.ts`, which `Launch.svelte` also drives
  // from elsewhere (presets, saved sessions). The rows themselves are
  // `OpponentTable`, which a story's event grid shares.
  import type { CardIndex } from "$lib/library/filters";
  import type { GridMode } from "$lib/launch/gridMode";
  import AnchoredPopover from "$lib/components/filters/AnchoredPopover.svelte";
  import type { Nationality, Opponent, RaceSetup, SkinItem } from "$lib/launch/launch";
  import type { ModCard } from "$lib/library/library";
  import { t } from "$lib/i18n/index.svelte";
  import { scrollIntoContainer } from "$lib/shell/shellScroll";
  import CarSheet from "./CarSheet.svelte";
  import OpponentTable from "./OpponentTable.svelte";

  let {
    setup,
    carPool,
    skinsByCarId,
    index,
    poolCount,
    nationalityList,
    duplicateDrivers,
    mode,
    outside,
    onredraw,
    onremoveoutside,
    onchoose,
    onremove,
    onduplicate,
    onsetlevel,
    onsetaggression,
    onsetcell,
    onsavegrid,
    onloadgrid,
    onopenpicker,
  }: {
    setup: RaceSetup;
    carPool: ModCard[];
    skinsByCarId: Record<string, SkinItem[]>;
    index: CardIndex;
    /** Le vivier, pour le libellé de « Choisir dans le vivier · N voitures » :
     * c'est le geste qui relie les deux blocs. */
    poolCount: number;
    /** Les nationalités que le jeu connaît, avec leur drapeau. */
    nationalityList: Nationality[];
    /** Deux pilotes sous la même identité (SETUP§1.9). Calculé par l'écran et non
     * ici depuis que l'alerte doit aussi remonter sur l'entrée de navigation
     * (L5§1.3) : une seule source, deux lecteurs. */
    duplicateDrivers: boolean;
    mode: GridMode;
    /** Rows whose car left the pool — only ever non-empty in MANUAL. */
    outside: number[];
    /** Throws the grid away and draws it again from the pool: back to AUTO. */
    onredraw: () => void;
    onremoveoutside: () => void;
    onchoose: () => void;
    onremove: (index: number) => void;
    onduplicate: (index: number) => void;
    onsetlevel: (index: number, level: number | null) => void;
    onsetaggression: (index: number, aggression: number | null) => void;
    onsetcell: (index: number, patch: Partial<Opponent>) => void;
    onsavegrid: () => void;
    onloadgrid: () => void;
    onopenpicker: (index: number) => void;
  } = $props();

  /** The row whose sheet is open: none until asked (SESSION§3.2). */
  let looked = $state<number | null>(null);
  const seen = $derived(looked == null ? null : (setup.opponents[looked] ?? null));

  /** The sheet follows its row when one above goes or comes. */
  function remove(i: number) {
    if (looked === i) looked = null;
    else if (looked != null && i < looked) looked -= 1;
    onremove(i);
  }
  function duplicate(i: number) {
    if (looked != null && i < looked) looked += 1;
    onduplicate(i);
  }

  const outsideSet = $derived(new Set(outside));

  // `Saved grids ▾`: one menu for the two gestures that move a grid in and out
  // of the library, so that the header no longer holds four buttons that read
  // as one family with `Save session…` (which saves the whole screen).
  let menuBtn = $state<HTMLElement | null>(null);
  let menuOpen = $state(false);
  function pickMenu(action: () => void) {
    menuOpen = false;
    action();
  }
</script>

<section class="grid-blk">
  <!-- Un problème de configuration qui appelle une action, donc le jaune est à
       sa place ici — contrairement à l'explication de la force, passée au ⓘ. Il
       vit avec le plateau, qui est ce qui le produit. -->
  {#if duplicateDrivers}
    <p class="warnbox dup">{t("launch.duplicateDrivers")}</p>
  {/if}

  <!-- MANUAL only: an AUTO grid is the pool's own draw, so it cannot be outside
       it. Two ways out, and neither is taken for the user. -->
  {#if mode === "manual" && outside.length}
    <div class="warnbox dup outside-bar" role="status">
      <span class="grow">{t("launch.outsidePool", { count: outside.length })}</span>
      <button class="btn" type="button" onclick={onremoveoutside}>{t("launch.removeOutside")}</button>
      <button class="btn" type="button" disabled={poolCount === 0} onclick={onredraw}>{t("launch.redrawGrid")}</button>
    </div>
  {/if}

  <div class="oppo">
    <div class="oppo-h lbl">
      <span>{t("launch.gridHeader", { count: setup.opponents.length })}</span>
      <!-- The state is a statement, never a control by itself; the way back to
           AUTO is the `Redraw` button, and the link beside MANUAL says the same
           thing in words. -->
      <span class="state" class:manual={mode === "manual"}>
        <span class="badge">{mode === "auto" ? t("launch.gridAuto") : t("launch.gridManual")}</span>
        <span class="state-sub">{mode === "auto" ? t("launch.gridAutoSub") : t("launch.gridManualSub")}</span>
        {#if mode === "manual"}
          <button class="follow" type="button" disabled={poolCount === 0} onclick={onredraw}
            >{t("launch.followPool")}</button
          >
        {/if}
      </span>
      <span class="grow"></span>
      <!-- A red OUTLINE: the one action of this block that overwrites the grid
           (§7.2ter keeps filled red for the launch button, and a chip's red is
           a selection). Disabled with nothing to draw from. -->
      <button
        class="redraw"
        type="button"
        disabled={poolCount === 0}
        aria-label={t("launch.redrawGrid")}
        title={t("launch.redrawTooltip")}
        onclick={onredraw}
      >
        <svg viewBox="0 0 16 16" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.3" aria-hidden="true">
          <rect x="1.8" y="1.8" width="12.4" height="12.4" rx="2.4" />
          <circle cx="5.2" cy="5.2" r="0.9" fill="currentColor" stroke="none" />
          <circle cx="10.8" cy="5.2" r="0.9" fill="currentColor" stroke="none" />
          <circle cx="8" cy="8" r="0.9" fill="currentColor" stroke="none" />
          <circle cx="5.2" cy="10.8" r="0.9" fill="currentColor" stroke="none" />
          <circle cx="10.8" cy="10.8" r="0.9" fill="currentColor" stroke="none" />
        </svg>
        {t("launch.redraw")}
      </button>
      <!-- A grid is worth saving on its own, apart from the session that holds
           it: the same GT3 field on ten tracks (§5). -->
      <button
        class="oppo-regen"
        type="button"
        bind:this={menuBtn}
        aria-haspopup="menu"
        aria-expanded={menuOpen}
        onclick={() => (menuOpen = !menuOpen)}>{t("launch.savedGrids")} ▾</button
      >
    </div>

    <OpponentTable
      opponents={setup.opponents}
      {carPool}
      {skinsByCarId}
      {index}
      {nationalityList}
      outside={outsideSet}
      onremove={remove}
      onduplicate={duplicate}
      {onsetlevel}
      {onsetaggression}
      {onsetcell}
      {onopenpicker}
      current={seen ? looked : null}
      onlook={(i) => (looked = looked === i ? null : i)}
    />
    {#if seen && looked != null}
      {@const i = looked}
      <aside class="look" {@attach (el) => scrollIntoContainer(el)}>
        <CarSheet
          car={carPool.find((m) => m.id_interne === seen.car_id) ?? null}
          name={seen.car_id}
          sub={null}
          seats={[
            {
              player: false,
              driver: seen.driver_name,
              car: null,
              livery: skinsByCarId[seen.car_id]?.find((s) => s.id === seen.car_skin) ?? null,
            },
          ]}
        >
          {#snippet actions()}
            <button class="btn" type="button" onclick={() => onopenpicker(i)}>{t("launch.carSheet.replace")}</button>
            <button class="btn" type="button" onclick={() => remove(i)}>{t("common.remove")}</button>
          {/snippet}
        </CarSheet>
      </aside>
    {/if}
    <!-- The pool count in the label is the point: it says what the filter
         bought — this many rows to read instead of the whole library. -->
    <button class="oppo-add" type="button" disabled={poolCount === 0} onclick={onchoose}
      >{poolCount === 1 ? t("launch.chooseFromPoolOne") : t("launch.chooseFromPool", { count: poolCount })}</button
    >
  </div>
</section>

{#if menuOpen && menuBtn}
  <AnchoredPopover anchor={menuBtn} minWidth={180} onclose={() => (menuOpen = false)}>
    <div class="menu" role="menu">
      <button type="button" role="menuitem" disabled={!setup.opponents.length} onclick={() => pickMenu(onsavegrid)}
        >{t("launch.saveGrid")}</button
      >
      <button type="button" role="menuitem" onclick={() => pickMenu(onloadgrid)}>{t("launch.loadGrid")}</button>
    </div>
  </AnchoredPopover>
{/if}

<style>
  .dup {
    margin-bottom: 10px;
  }
  .outside-bar {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .grow {
    flex: 1;
  }
  .oppo {
    border: 1px solid var(--line);
  }
  /* Couleur/taille/interlettrage/majuscules viennent de `.lbl` (global,
     harmonisation §chantier libellés) : ne reste ici que le fond en bandeau
     et l'annulation de la marge basse (`.lbl` en prévoit une pour une
     rubrique de carte, pas pour un bandeau suivi directement des lignes). */
  .oppo-h {
    background: var(--raised);
    padding: 6px 10px;
    margin-bottom: 0;
    /* `.lbl` is already flex: the `.grow` spacer pushes the actions right. */
    align-items: center;
    gap: 12px;
  }
  /* Under the rows: the page never has the width for it beside every column.
     Laid flat, so that it takes little height: picture, facts, gestures. */
  .look {
    padding: 12px;
    border-top: 1px solid var(--line);
  }
  .look > :global(.sheet) {
    display: grid;
    grid-template-columns: 300px minmax(0, 1fr) 220px;
    column-gap: 20px;
    align-items: start;
  }
  .look :global(.sheet > *) {
    grid-column: 2;
  }
  .look :global(.sheet > .shot) {
    grid-column: 1;
    grid-row: 1 / span 3;
  }
  .look :global(.sheet > .actions) {
    grid-column: 3;
    grid-row: 1 / span 2;
  }
  .look :global(.sheet > .full) {
    grid-column: 3;
    grid-row: 3;
    justify-self: start;
  }
  /* AUTO and MANUAL: two states a glance tells apart without reading. AUTO is
     the quiet one (grey); MANUAL carries the yellow of "yours to look after". */
  .state {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    text-transform: none;
    letter-spacing: 0;
  }
  .badge {
    border: 1px solid var(--faint2);
    color: var(--muted);
    font-size: 9.5px;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    padding: 2px 7px;
  }
  .state.manual .badge {
    border-color: #4a4426;
    color: var(--yellow);
  }
  .state-sub {
    color: var(--muted);
    font-size: 11px;
  }
  .follow {
    background: transparent;
    border: none;
    padding: 0;
    color: var(--txt2);
    font-size: 11px;
    text-decoration: underline;
    text-underline-offset: 2px;
  }
  .follow:hover:not(:disabled) {
    color: var(--txt);
  }
  .follow:disabled {
    color: var(--faint);
    cursor: not-allowed;
  }
  /* The action: a red outline and no fill. A chip's red is a selection (dimmed
     ground), the launch button's is a filled one — this is neither. */
  .redraw {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    background: transparent;
    border: 1px solid var(--rosso-border);
    color: var(--rosso-bright);
    font-size: 10px;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    padding: 4px 10px;
  }
  .redraw:hover:not(:disabled) {
    border-color: var(--rosso-bright);
  }
  .redraw:disabled {
    border-color: var(--line);
    color: var(--faint);
    cursor: not-allowed;
  }
  .menu {
    display: flex;
    flex-direction: column;
    padding: 4px;
  }
  .menu button {
    background: transparent;
    border: 1px solid transparent;
    color: var(--txt2);
    font-size: 11.5px;
    text-align: left;
    padding: 6px 9px;
  }
  .menu button:hover:not(:disabled) {
    background: var(--raised);
    color: var(--txt);
  }
  .menu button:disabled {
    color: var(--faint2);
    cursor: not-allowed;
  }
  /* Bouton secondaire neutre : les grilles enregistrées ne sont pas ce qui est
     retenu pour la session, donc pas de rouge (§7.2ter). */
  .oppo-regen {
    background: transparent;
    border: 1px solid var(--line);
    color: var(--muted);
    font-size: 10px;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    padding: 4px 10px;
  }
  .oppo-regen:hover:not(:disabled) {
    background: var(--panel2);
    color: var(--txt2);
  }
  .oppo-regen:disabled {
    color: var(--faint2);
    cursor: not-allowed;
  }
  /* Action secondaire : aucun niveau du barème ne couvre un libellé rouge
     (§7.2ter), et le rouge de cet écran doit rester au bouton de lancement. */
  .oppo-add {
    background: var(--panel2);
    padding: 9px 12px;
    border-top: 1px solid var(--line);
    color: var(--txt2);
    font-size: 11.5px;
    text-align: left;
    width: 100%;
  }
  .oppo-add:hover {
    background: var(--raised);
  }
</style>
