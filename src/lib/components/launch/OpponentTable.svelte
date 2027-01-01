<script lang="ts">
  // The rows of an opponents grid: one per opponent, its cells editable, the
  // car picker opened by the row, the livery picker by its thumbnail, the
  // country list by its nationality cell. It knows rows and nothing of what
  // holds them: the session screen frames it with its own gestures
  // (`GridBlock`: choose from the pool, save and load a grid), and
  // a story's event with its own.
  //
  // `identity` replaces the driver and nationality cells, for a grid whose
  // drivers come from elsewhere than a typed name — a story's roster. It
  // renders the two cells, in that order, at the widths of their headers.
  //
  // `extra` adds a cell after them for what only the grid's own screen knows (a
  // championship's class and crew); it is called with `null` for its header.
  // `you` is the row the user drives, on a grid that holds it: neither named
  // nor set like an AI. A row's click opens the picker, or, without
  // `onopenpicker`, looks at the row (`onlook`); with both, looking has its own
  // button.
  //
  // The aggression column shows only when `onsetaggression` is given: a
  // story's opponents take theirs from the roster's driver, and a cell there
  // would accept a value the event has nowhere to keep.
  import type { Snippet } from "svelte";
  import { formatRatio } from "$lib/detail/carSpecs";
  import type { CardIndex } from "$lib/library/filters";
  import {
    AGGRESSION_MAX,
    AGGRESSION_MIN,
    AI_LEVEL_MAX,
    AI_LEVEL_MIN,
    type Nationality,
    type Opponent,
    type SkinItem,
  } from "$lib/launch/launch";
  import type { OpponentColumn } from "$lib/launch/opponent";
  import { BALLAST_MAX, RESTRICTOR_MAX } from "$lib/launch/playerHandicap.svelte";
  import { previewSrc, type ModCard } from "$lib/library/library";
  import { t } from "$lib/i18n/index.svelte";
  import AnchoredPopover from "$lib/components/filters/AnchoredPopover.svelte";
  import NationalityPicker from "./NationalityPicker.svelte";

  interface Props {
    opponents: Opponent[];
    carPool: ModCard[];
    skinsByCarId: Record<string, SkinItem[]>;
    /** Where the kg/bhp of a row is read. */
    index: CardIndex;
    /** Les nationalités que le jeu connaît, avec leur drapeau. */
    nationalityList: Nationality[];
    identity?: Snippet<[Opponent, number]>;
    extra?: Snippet<[number | null]>;
    you?: number | null;
    /** The columns left out; all show without it. */
    hidden?: ReadonlySet<OpponentColumn>;
    /** The row looked at. */
    current?: number | null;
    onlook?: (index: number) => void;
    /** The rows ticked, for a change made to several at once. Without
     * `onpick`, no tick; Ctrl or Shift+click on a row ticks it too. */
    picked?: ReadonlySet<number>;
    onpick?: (index: number, range: boolean) => void;
    /** Rows whose car left the grid's pool (MANUAL grid): dimmed and tagged. */
    outside?: Set<number>;
    onremove?: (index: number) => void;
    onduplicate?: (index: number) => void;
    onsetlevel: (index: number, level: number | null) => void;
    /** A row's aggression, `null` for `Auto`; without it, no column. */
    onsetaggression?: (index: number, aggression: number | null) => void;
    onsetcell: (index: number, patch: Partial<Opponent>) => void;
    onopenpicker?: (index: number) => void;
  }
  const {
    opponents,
    carPool,
    skinsByCarId,
    index,
    nationalityList,
    identity,
    extra,
    you = null,
    hidden,
    current = null,
    onlook,
    picked,
    onpick,
    outside,
    onremove,
    onduplicate,
    onsetlevel,
    onsetaggression,
    onsetcell,
    onopenpicker,
  }: Props = $props();

  const shows = (column: OpponentColumn) => !hidden?.has(column);
  const open = (i: number) => (onopenpicker ?? onlook)?.(i);
  function onRowClick(i: number, e: MouseEvent) {
    if (onpick && (e.ctrlKey || e.shiftKey)) onpick(i, e.shiftKey);
    else open(i);
  }

  /** An emptied number cell is `Auto`, the gesture for « I don't decide ». */
  const orAutoNumber = (v: string): number | null => (v.trim() === "" ? null : Number(v));

  // Bornes de la force d'une ligne : celles du curseur de Content Manager.
  const RANGE_MIN = AI_LEVEL_MIN;
  const RANGE_MAX = AI_LEVEL_MAX;

  // --- Columns: all of them on the session's page -------------------------------------
  //
  // (`hidden` serves the grids that share their width with a sheet beside them.)
  // Le menu de colonnes est parti, et avec lui la préférence qu'il gardait. Il
  // existait parce que le plateau vivait dans une colonne d'écran : à 700 px,
  // huit colonnes ne tenaient pas, et il fallait choisir. La page dédiée a
  // supprimé la contrainte — la table a toute la largeur de l'écran —, donc
  // aussi la question. Un menu qui cache des colonnes dont on a la place est un
  // geste de plus pour un problème qui n'existe plus, et un réglage à retrouver
  // quand on cherche une valeur qui « a disparu ».
  //
  // Corollaire : plus de largeur à économiser, donc plus d'abréviations. `Nat.`
  // et `Str.` étaient les deux seules, et elles ne se lisaient que parce qu'on
  // savait déjà ce qu'elles disaient.

  /** kg/bhp d'un adversaire, `—` quand sa fiche est illisible — jamais estimé.
   * Lu dans l'index du vivier, donc analysé une fois par chargement de liste et
   * pas une fois par ligne rendue. */
  function opponentRatio(carId: string): string {
    const card = carPool.find((c) => c.id_interne === carId);
    return formatRatio(card ? index.ctx.ratioOf(card) : null);
  }

  /** La nationalité **n'est pas un champ libre** : le jeu en tient la liste, et
   * en affiche le drapeau. C'est ce que fait Content Manager, et c'est ce que
   * la cellule faisait passer pour du texte quelconque. */
  const flagByName = $derived(new Map(nationalityList.map((n) => [n.name.toLowerCase(), n.flag])));
  function flagOf(name: string | null | undefined): string | null {
    if (!name) return null;
    return previewSrc(flagByName.get(name.toLowerCase()) ?? null);
  }

  /** Une saisie vidée rend la cellule à `Auto` (§4.1). */
  const orAuto = (v: string): string | null => (v.trim() === "" ? null : v.trim());

  /** La livrée d'une ligne, quand elle est connue. */
  function skinOf(opp: Opponent): SkinItem | undefined {
    return opp.car_skin ? skinsByCarId[opp.car_id]?.find((sk) => sk.id === opp.car_skin) : undefined;
  }

  /** Ce qu'une cellule `Auto` vaut **réellement** : ce que la livrée déclare,
   * et donc ce que le jeu mettra. Afficher un « Auto » creux là où la donnée
   * existe cachait au lecteur le nom qui allait s'afficher en course — y
   * compris quand deux lignes portaient le même. */
  function autoDriver(opp: Opponent): string {
    const sk = skinOf(opp);
    const number = sk?.number ? `${sk.number} ` : "";
    return sk?.driver ? `${number}${sk.driver}` : t("launch.autoCell");
  }
  function autoNationality(opp: Opponent): string {
    return skinOf(opp)?.country ?? t("launch.autoCell");
  }

  /** Ballast and restrictor: never `Auto`, "none" is 0. */
  const clampCell = (v: string, max: number): number => Math.max(0, Math.min(max, Math.round(Number(v) || 0)));

  function opponentName(carId: string): string {
    return carPool.find((c) => c.id_interne === carId)?.display_name ?? carId;
  }
  /** Vignette de l'adversaire : `preview.jpg` du skin d'abord, `livery.png`
   * seulement en dernier recours.
   *
   * C'est l'inverse de l'ordre du sélecteur de livrée de la barre latérale, et
   * l'inversion est **locale à ce composant** : les deux ne posent pas la même
   * question. Là-bas c'est « quelle peinture ? », et une pastille de couleur y
   * répond ; ici c'est « quelle voiture ? », et quatre pastilles de couleur n'y
   * répondent pas. La preview montre la voiture *portant* le skin, donc elle
   * répond aux deux à la fois — y compris pour deux adversaires « même
   * voiture », qui doivent rester distinguables. */
  function opponentPreview(opp: Opponent): string | null {
    const skin = opp.car_skin ? skinsByCarId[opp.car_id]?.find((s) => s.id === opp.car_skin) : null;
    const modPreview = carPool.find((c) => c.id_interne === opp.car_id)?.preview ?? null;
    return previewSrc(skin?.preview ?? modPreview ?? skin?.livery ?? null);
  }
  /** Voiture et livrée en toutes lettres, pour l'infobulle de la ligne. */
  function opponentFullName(opp: Opponent): string {
    const skin = opponentSkinName(opp);
    return skin ? `${opponentName(opp.car_id)} · ${skin}` : opponentName(opp.car_id);
  }

  // --- Choix de la livrée d'un adversaire -----------------------------------
  //
  // Il n'y en avait aucun : le `+` dupliquait une ligne avec une autre livrée,
  // mais rien ne permettait d'en désigner une. La vignette est la cible
  // naturelle — c'est l'image de la livrée, donc l'endroit où l'on pense à la
  // changer — et elle évite un bouton de plus dans une ligne qui en porte déjà
  // deux.
  let skinRow = $state<number | null>(null);
  let skinAnchor = $state<HTMLElement | null>(null);
  const skinChoices = $derived(skinRow == null ? [] : (skinsByCarId[opponents[skinRow]?.car_id] ?? []));

  function openSkins(index: number, anchor: HTMLElement) {
    // Deuxième clic sur la même vignette : on referme, comme tout menu.
    if (skinRow === index) {
      closeSkins();
      return;
    }
    skinRow = index;
    skinAnchor = anchor;
  }
  function closeSkins() {
    skinRow = null;
    skinAnchor = null;
  }
  // --- Choix de la nationalité (`NationalityPicker`) ------------------------
  let natRow = $state<number | null>(null);
  let natAnchor = $state<HTMLElement | null>(null);

  function openNat(index: number, anchor: HTMLElement) {
    if (natRow === index) {
      closeNat();
      return;
    }
    natRow = index;
    natAnchor = anchor;
  }
  function closeNat() {
    natRow = null;
    natAnchor = null;
  }
  function pickNat(name: string | null) {
    if (natRow != null) onsetcell(natRow, { nationality: name });
    closeNat();
  }

  function pickSkin(id: string) {
    if (skinRow != null) onsetcell(skinRow, { car_skin: id });
    closeSkins();
  }

  function opponentSkinName(opp: Opponent): string | undefined {
    return opp.car_skin ? skinsByCarId[opp.car_id]?.find((s) => s.id === opp.car_skin)?.name : undefined;
  }
</script>

<!-- La table, et elle seule, défile (L5§5.3). L'en-tête de colonnes y est
     collant : une ligne d'en-tête qui sort par le haut au bout de trois
     lignes ne sert à rien. -->
<div class="oppo-rows">
  <!-- **Une seule police pour toute la rangée d'en-tête.** Les intitulés
       héritaient de la taille de LEUR colonne — 10,5 px pour le nom, 9 pour
       le kg/bhp, 8 pour les autres : trois tailles sur une même ligne, ce
       qui se voit avant même qu'on lise les mots. La taille est donc posée
       sur la rangée, une fois, et prime sur celles des colonnes.
       Les mots sont entiers : la page a la largeur, les abréviations
       n'économisaient plus rien. -->
  <div class="oppo-row oppo-th">
    {#if onpick}<span class="oppo-pick"></span>{/if}
    <span class="oppo-img th-img"></span>
    <!-- Read-only header in the dimmer grey, editable ones in the lighter:
         two greys, no third level, and the row says what can be typed into
         before one tries. -->
    <span class="oppo-n lbl-key ro">{t("columns.name")}</span>
    <span class="oppo-driver lbl-key">{t("launch.colDriver")}</span>
    {#if identity || shows("nationality")}<span class="oppo-nat lbl-key">{t("launch.colNationality")}</span>{/if}
    {@render extra?.(null)}
    {#if shows("ratio")}<span class="oppo-ratio lbl-key ro">{t("launch.colRatio")}</span>{/if}
    {#if shows("strength")}<span class="oppo-force lbl-key">{t("launch.colStrength")}</span>{/if}
    {#if onsetaggression && shows("aggression")}
      <span class="oppo-force oppo-agg lbl-key">{t("launch.colAggression")}</span>
    {/if}
    {#if shows("ballast")}<span class="oppo-bal lbl-key">{t("launch.colBallast")}</span>{/if}
    {#if shows("restrictor")}<span class="oppo-res lbl-key">{t("launch.colRestrictor")}</span>{/if}
    {#if onduplicate || onremove}<span class="th-act" class:look={onopenpicker && onlook}></span>{/if}
  </div>
  {#each opponents as opp, i}
    {@const prev = opponentPreview(opp)}
    {@const shownName = opp.nationality ?? skinOf(opp)?.country ?? null}
    <div
      class="oppo-row"
      class:outside={outside?.has(i)}
      class:you={you === i}
      class:current={current === i}
      role="button"
      tabindex="0"
      title={onopenpicker ? t("launch.opponentEditTooltip") : undefined}
      class:picked={picked?.has(i)}
      onclick={(e) => onRowClick(i, e)}
      onkeydown={(e) => (e.key === "Enter" || e.key === " ") && open(i)}
    >
      {#if onpick}
        <input
          class="oppo-pick"
          type="checkbox"
          aria-label={opponentFullName(opp)}
          checked={picked?.has(i)}
          onkeydown={(e) => e.stopPropagation()}
          onclick={(e) => {
            e.stopPropagation();
            const box = e.currentTarget;
            onpick(i, e.shiftKey);
            // A range that ends on a ticked row leaves it ticked, where the
            // browser has just unticked it.
            box.checked = picked?.has(i) ?? false;
          }}
        />
      {/if}
      <!-- La vignette ouvre le choix de **livrée** : c'est elle qu'elle
           montre, donc l'endroit où l'on pense à la changer. Le reste de la
           ligne ouvre le choix de **voiture** — deux questions, deux cibles,
           et aucun bouton de plus à caser dans la ligne. -->
      <button
        class="oppo-img"
        type="button"
        title={t("launch.pickSkinTooltip")}
        onclick={(e) => {
          e.stopPropagation();
          openSkins(i, e.currentTarget);
        }}>{#if prev}<img src={prev} alt="" />{:else}<span class="mono">🏎</span>{/if}</button
      >
      <!-- Le nom entier au survol. La colonne l'élide, et c'est précisément
           ce qu'on cherche à lire — l'aperçu en grand qui s'ouvrait ici
           recouvrait les lignes voisines pour montrer ce que la vignette
           montrait déjà. -->
      <span class="oppo-n" title={opponentFullName(opp)}
        ><span class="name">{opponentName(opp.car_id)}</span>{#if outside?.has(i)}<span class="outside-tag"
            >{t("launch.outsideTag")}</span
          >{/if}</span
      >
      {#if identity}
        {@render identity(opp, i)}
      {:else if you === i}
        <span class="oppo-driver you-n">{t("launch.you")}</span>
        {#if shows("nationality")}<span class="oppo-nat"></span>{/if}
      {:else}
        <!-- Vide = `Auto` : le nom vient alors du `ui_skin.json` de la livrée,
             ce que le jeu fait déjà. Rien à voir avec les mods de tenue de
             pilote, qui sont une apparence 3D sur leur propre axe. -->
        <input
            class="oppo-driver cell"
            class:is-auto={opp.driver_name == null}
            type="text"
            placeholder={autoDriver(opp)}
            value={opp.driver_name ?? ""}
            onclick={(e) => e.stopPropagation()}
            onchange={(e) => onsetcell(i, { driver_name: orAuto(e.currentTarget.value) })}
        />
        <!-- **Le drapeau ET le nom.** Le drapeau seul tenait dans trente
             pixels, à l'époque où la colonne se disputait la largeur avec sept
             autres dans un rail d'écran ; le nom vivait en infobulle, c'est-à-
             dire à peu près nulle part. La page dédiée a la place, et un
             drapeau seul se reconnaît mal au-delà d'une dizaine de pays. Les
             plus longs s'élident, le drapeau reprenant alors la
             reconnaissance. -->
        {#if shows("nationality")}
          <button
            class="oppo-nat natcell"
            type="button"
            title={shownName ?? t("launch.autoCell")}
            aria-label={t("launch.colNationality")}
            onclick={(e) => {
              e.stopPropagation();
              openNat(i, e.currentTarget);
            }}
          >
            {#if flagOf(shownName)}
              <img class="flag" src={flagOf(shownName)} alt="" />
            {:else}
              <span class="flag flag-none"></span>
            {/if}
            <span class="nat-name" class:is-auto={!opp.nationality}>{shownName ?? t("launch.autoCell")}</span>
          </button>
        {/if}
      {/if}
      {@render extra?.(i)}
      {#if shows("ratio")}<span class="oppo-ratio mono">{opponentRatio(opp.car_id)}</span>{/if}
      <!-- `Auto` is not a value we draw: it is the absence of an override,
           and the game draws inside the global range. Hence a placeholder
           rather than a number — emptying the field is the gesture that puts
           the cell back to `Auto`, which is why no menu is needed here. -->
      {#if shows("strength")}
        <input
          class="oppo-force mono"
          class:none={you === i}
          disabled={you === i}
          class:is-auto={opp.ai_level == null}
          type="number"
          min={RANGE_MIN}
          max={RANGE_MAX}
          placeholder={t("launch.autoCell")}
          value={opp.ai_level ?? ""}
          title={t("launch.opponentLevelTooltip")}
          onclick={(e) => e.stopPropagation()}
          onchange={(e) => onsetlevel(i, orAutoNumber(e.currentTarget.value))}
        />
      {/if}
      {#if onsetaggression && shows("aggression")}
        <!-- Same cell as the strength: empty is `Auto`, the global band. -->
        <input
          class="oppo-force oppo-agg mono"
          class:none={you === i}
          disabled={you === i}
          class:is-auto={opp.aggression == null}
          type="number"
          min={AGGRESSION_MIN}
          max={AGGRESSION_MAX}
          placeholder={t("launch.autoCell")}
          value={opp.aggression ?? ""}
          title={t("launch.opponentAggressionTooltip")}
          onclick={(e) => e.stopPropagation()}
          onchange={(e) => onsetaggression(i, orAutoNumber(e.currentTarget.value))}
        />
      {/if}
      {#if shows("ballast")}
        <input
          class="oppo-bal cell mono"
          class:is-zero={!opp.ballast}
          type="number"
          min="0"
          max={BALLAST_MAX}
          value={opp.ballast}
          onclick={(e) => e.stopPropagation()}
          onchange={(e) => onsetcell(i, { ballast: clampCell(e.currentTarget.value, BALLAST_MAX) })}
        />
      {/if}
      {#if shows("restrictor")}
        <input
          class="oppo-res cell mono"
          class:is-zero={!opp.restrictor}
          type="number"
          min="0"
          max={RESTRICTOR_MAX}
          value={opp.restrictor}
          onclick={(e) => e.stopPropagation()}
          onchange={(e) => onsetcell(i, { restrictor: clampCell(e.currentTarget.value, RESTRICTOR_MAX) })}
        />
      {/if}
      {#if onlook && onopenpicker}
        <button
          class="oppo-look"
          type="button"
          title={t("launch.lookAtCar")}
          aria-label={t("launch.lookAtCar")}
          aria-pressed={current === i}
          onclick={(e) => { e.stopPropagation(); onlook(i); }}>›</button
        >
      {/if}
      {#if onduplicate}
        <button
          class="oppo-dup"
          type="button"
          title={t("launch.opponentDuplicateTooltip")}
          aria-label={t("launch.opponentDuplicate")}
          onclick={(e) => { e.stopPropagation(); onduplicate(i); }}
        >
          <svg viewBox="0 0 16 16" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.3" aria-hidden="true">
            <rect x="5.5" y="5.5" width="8.5" height="8.5" rx="1.5" />
            <path d="M3.5 10.5h-.3A1.7 1.7 0 0 1 1.5 8.8V3.2c0-.9.8-1.7 1.7-1.7h5.6c.9 0 1.7.8 1.7 1.7v.3" />
          </svg>
        </button>
      {/if}
      {#if onremove}<button class="oppo-x" type="button" title={t("common.remove")} aria-label={t("common.remove")} onclick={(e) => { e.stopPropagation(); onremove(i); }}>✕</button>{/if}
    </div>
  {/each}
</div>
{#if natRow != null && natAnchor}
  <AnchoredPopover anchor={natAnchor} minWidth={244} onclose={closeNat}>
    <NationalityPicker
      {nationalityList}
      current={opponents[natRow]?.nationality ?? null}
      autoLabel={autoNationality(opponents[natRow])}
      onpick={pickNat}
    />
  </AnchoredPopover>
{/if}

{#if skinRow != null && skinAnchor}
  <AnchoredPopover anchor={skinAnchor} minWidth={228} onclose={closeSkins}>
    <div class="skins">
      {#if skinChoices.length}
        {#each skinChoices as sk (sk.id)}
          {@const img = previewSrc(sk.livery ?? sk.preview)}
          <button
            class="skin"
            class:on={opponents[skinRow]?.car_skin === sk.id}
            type="button"
            onclick={() => pickSkin(sk.id)}
          >
            <span class="skin-img">{#if img}<img src={img} alt="" />{/if}</span>
            <span class="skin-n">{sk.name}</span>
          </button>
        {/each}
      {:else}
        <p class="skin-none">{t("launch.noSkinsForCar")}</p>
      {/if}
    </div>
  </AnchoredPopover>
{/if}

<style>
  /* Le second des deux gris, et il n'y en a pas de troisième : une colonne en
     lecture seule s'annonce plus éteinte que celles qui se saisissent. */
  .oppo-th .ro {
    color: var(--faint);
  }
  /* Liste de livrées du popover : `livery.png` d'abord (le motif seul, lisible
     à 34 px) et la photo en repli — l'inverse de la vignette de ligne, qui
     répond à « quelle voiture ? » et non à « quelle peinture ? ». */
  .skins {
    display: flex;
    flex-direction: column;
    max-height: 320px;
    overflow-y: auto;
    padding: 4px;
  }
  .skin {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 4px 6px;
    background: transparent;
    border: 1px solid transparent;
    color: var(--txt2);
    font-size: 11px;
    text-align: left;
  }
  .skin:hover {
    background: var(--raised);
    color: var(--txt);
  }
  .skin.on {
    border-color: var(--rosso-border);
    background: var(--rosso-dim);
    color: var(--rosso-bright);
  }
  .skin-img {
    flex: none;
    width: 34px;
    height: 20px;
    border: 1px solid var(--line);
    background: var(--bg);
    overflow: hidden;
  }
  .skin-img img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .skin-n {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .skin-none {
    padding: 8px 6px;
    font-size: 11px;
    color: var(--muted);
  }
  /* Une dizaine de lignes, puis on défile — la hauteur de la page cesse ainsi
     d'être fonction du nombre d'IA (L5§5.3). Une ligne fait 58 px (vignette 45 +
     deux fois 6 de marge + le filet). */
  .oppo-rows {
    max-height: 580px;
    overflow-y: auto;
  }
  /* Collante : sans ça l'en-tête sort par le haut au bout de trois lignes, et
     les colonnes optionnelles redeviennent des nombres sans nom.
     Sélecteur descendant et non `.oppo-th` seul : la rangée porte AUSSI la
     classe `.oppo-row`, qui se pose en `relative` — à spécificité égale c'est
     l'ordre dans la feuille qui tranche, et il donnait « relative ». Constaté
     à l'écran, l'en-tête partait par le haut. */
  .oppo-rows .oppo-th {
    position: sticky;
    top: 0;
    z-index: 1;
  }
  /* `relative` porte la bulle de survol, et son absence ne se voit pas comme
     un défaut de style : un enfant `absolute` se cale sur le premier ancêtre
     positionné, ici le conteneur de défilement de tout l'écran — la bulle
     partait donc en bas de la page, hors champ, et le survol semblait n'avoir
     aucun effet. */
  .oppo-row {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 6px 10px;
    border-top: 1px solid var(--line);
    background: var(--panel2);
    cursor: pointer;
    position: relative;
  }
  .oppo-row:hover {
    background: var(--raised);
  }
  .oppo-row.you {
    background: var(--rosso-dim);
  }
  .oppo-row.current {
    background: var(--raised);
    box-shadow: inset 2px 0 0 var(--rosso);
  }
  .oppo-row.picked {
    background: var(--raised);
  }
  .oppo-pick {
    flex: none;
    width: 15px;
    height: 15px;
    margin: 0;
  }
  .you-n {
    flex: none;
    font-size: 12px;
    padding: 0 5px;
  }
  /* The user's own row has no AI: the cell keeps its width, not its look. */
  .oppo-force.none {
    visibility: hidden;
  }
  /* 16:9, le format de `preview.jpg`. La ligne ne grandit que de quelques
     pixels et la surface double : à 34x22 on voyait une couleur, pas une
     voiture. Recadrage plutôt que dézoom — le cadrage Kunos est constant et la
     plupart des mods le reprennent, la voiture est donc toujours au même
     endroit dans l'image. */
  /* Bouton et non plus `div` : elle ouvre le choix de livrée. Rien d'un bouton
     au repos — c'est une image, et le cadre du survol suffit à dire qu'elle se
     clique, comme les cellules de la ligne. */
  /* **Plus grande depuis que l'aperçu au survol a disparu** : elle est devenue
     la seule vue de la voiture, et le plateau en pleine largeur a la place. Le
     16:9 reste celui de `preview.jpg`. Chaque pixel de hauteur ici se paie une
     fois par ligne, donc ce n'est pas un réglage à pousser — 80×45 rallonge la
     ligne d'une quinzaine de pixels, pas du double. */
  .oppo-img {
    padding: 0;
    cursor: pointer;
    width: 80px;
    height: 45px;
    border: 1px solid var(--line);
    background: var(--bg);
    display: flex;
    align-items: center;
    justify-content: center;
    flex: none;
    overflow: hidden;
  }
  .oppo-img img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: center 60%;
  }
  .oppo-row:hover .oppo-img {
    border-color: var(--faint2);
  }
  /* Plafonné : sans ça toute la largeur gagnée lui revient, et l'écart entre
     lui et le nom de pilote devient assez grand pour qu'on perde la ligne en la
     parcourant des yeux. La place restante va au vide en fin de ligne plutôt
     qu'à une colonne arbitraire. */
  .oppo-n {
    font-size: 12.5px;
    /* Plafonné plus haut qu'avant : la page dédiée a la largeur, et le vide de
       fin de ligne valait une centaine de pixels. Plafonné quand même — sans
       cap, toute la largeur gagnée va au nom et l'écart avec le nom de pilote
       devient assez grand pour qu'on perde la ligne en la parcourant. */
    flex: 0 1 560px;
    /* A name reads or the row says nothing: past this width the table scrolls
       sideways instead. */
    min-width: 120px;
    white-space: nowrap;
  }
  .oppo-n .name {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .oppo-row::after {
    content: "";
    flex: 1;
  }
  /* A row whose car left the pool (MANUAL grid): dimmed, tagged. The tag stays
     at full strength — it is what the dimming says. Under the name and not
     beside it: as a cell of its own it shifted every column of its row and
     took the name's whole room. */
  .oppo-row.outside .oppo-img,
  .oppo-row.outside .oppo-n .name {
    opacity: 0.45;
  }
  .outside-tag {
    display: inline-block;
    margin-top: 3px;
    border: 1px solid #4a4426;
    color: var(--yellow);
    font-size: 9px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    padding: 1px 6px;
  }
  /* Toutes les cellules optionnelles ont une largeur FIXE et le nom prend ce
     qui reste : ajouter une colonne serre donc le nom. Aucune ne s'étire, sans
     quoi l'alignement d'une colonne à l'autre se perdrait d'une ligne à la
     suivante. */
  /* Right-aligned with the same 5 px inset as the cells under the editable
     headers (1 px border + 4 px padding), so a number and its header end on
     the same line. */
  .oppo-ratio {
    width: 72px;
    flex: none;
    font-size: 11px;
    color: var(--muted);
    text-align: right;
    padding: 0 5px;
  }
  /* These two give way with the name, the header's cell as much as the row's:
     an input keeps its width unless told otherwise, and the columns parted. */
  .oppo-driver,
  .oppo-driver.cell {
    flex: 0 1 156px;
    width: 156px;
    min-width: 92px;
  }
  /* Le drapeau, l'écart, et de quoi écrire un nom de pays lisible ; les plus
     longs s'élident, le drapeau reprenant alors la reconnaissance. */
  .oppo-nat {
    flex: 0 1 156px;
    width: 156px;
    min-width: 88px;
  }
  .nat-name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12px;
    color: var(--txt);
  }
  /* `Auto` n'est pas un pays : éteint, comme les cellules `Auto` voisines. */
  .nat-name.is-auto {
    color: var(--muted);
    font-style: italic;
  }
  /* Bouton, mais rien d'un bouton au repos : c'est le drapeau qu'on voit, et le
     cadre qui apparaît au survol de la ligne suffit à dire qu'il se clique —
     comme les cellules éditables voisines. */
  .natcell {
    display: flex;
    align-items: center;
    justify-content: flex-start;
    gap: 8px;
    background: transparent;
    border: 1px solid transparent;
    padding: 2px 3px;
    cursor: pointer;
    text-align: left;
  }
  .oppo-row:hover .natcell {
    background: var(--bg);
    border-color: var(--line);
  }
  /* 4:3 comme les PNG du jeu, et un filet : beaucoup de drapeaux ont du blanc
     sur un bord, qui se fondrait dans la ligne. */
  .flag {
    flex: none;
    width: 16px;
    height: 12px;
    object-fit: cover;
    border: 1px solid var(--line);
  }
  /* Place tenue quand la livrée ne déclare aucun pays : sans elle la colonne se
     replierait sur les lignes muettes et la grille danserait. */
  .flag-none {
    border-style: dashed;
  }
  .oppo-bal {
    flex: none;
    width: 64px;
    text-align: right;
  }
  .oppo-res {
    flex: none;
    width: 92px;
    text-align: right;
  }
  /* Les quatre champs de cellule partagent la même discrétion que la force :
     pas de cadre au repos, il apparaît au survol de la ligne — sans quoi
     chaque ligne devient un formulaire. */
  .cell {
    background: transparent;
    border: 1px solid transparent;
    color: var(--txt);
    font-size: 12px;
    padding: 3px 4px;
    flex: none;
    min-width: 0;
    appearance: textfield;
  }
  .oppo-row:hover .cell {
    background: var(--bg);
    border-color: var(--line);
  }
  .cell:focus {
    background: var(--bg);
    border-color: var(--line);
  }
  .cell::-webkit-outer-spin-button,
  .cell::-webkit-inner-spin-button {
    appearance: none;
    margin: 0;
  }
  /* `Auto` et 0 se lisent comme « non décidé » et « rien » : éteints tous les
     deux, mais le premier est un texte de substitution et le second une vraie
     valeur — d'où deux règles et non une. */
  /* **Two greys, no third**: a value left to the game (`Auto`, 0) is muted
     italic, a value the user set is the plain text colour. Italic is what says
     "default" without a third level of grey. */
  .cell.is-auto::placeholder {
    color: var(--muted);
    font-style: italic;
  }
  .cell.is-zero {
    color: var(--muted);
    font-style: italic;
  }
  /* Rangée d'en-tête : une ligne du plateau sans ses gestes.
     **La taille est posée ici, sur la rangée**, et non colonne par colonne :
     les intitulés héritaient sinon de la taille de leur colonne — 10,5 px,
     9 px, 8 px sur une même ligne. Le sélecteur descendant prime sur les
     règles de colonne, qui gardent la leur pour les cellules. Couleur, casse
     et interlettrage viennent toujours de `.lbl-key` (global). */
  .oppo-th {
    cursor: default;
    background: var(--bg);
    padding-top: 5px;
    padding-bottom: 5px;
  }
  /* Les cellules saisissables ont un cadre et sa marge intérieure ; les
     intitulés, non. Sans ce rattrapage, chaque en-tête de colonne éditable est
     décalé de cinq pixels par rapport aux valeurs qu'il nomme — visible sur les
     colonnes alignées à droite, où les deux bords devraient coïncider. */
  .oppo-th .oppo-driver,
  .oppo-th .oppo-bal,
  .oppo-th .oppo-res,
  .oppo-th .oppo-force {
    padding: 0 5px;
  }
  .oppo-th .oppo-nat {
    padding: 0 4px;
  }
  .oppo-th span {
    font-size: 10px;
    /* La couleur aussi : `.lbl-key` est GLOBALE, donc moins spécifique que les
       règles de colonne de ce fichier — « Force » ressortait en blanc parce
       que sa colonne se peint en `--txt` pour ses cellules. */
    color: var(--muted);
  }
  .oppo-th:hover {
    background: var(--bg);
  }
  /* **La même largeur que la vignette d'une ligne**, sinon toute la rangée
     d'en-tête est décalée de la différence — trente-deux pixels, assez pour que
     chaque intitulé désigne la colonne d'à côté. */
  .th-img {
    width: 80px;
    border: 0;
    background: transparent;
    height: auto;
  }
  .th-act {
    width: 52px;
    flex: none;
  }
  .th-act.look {
    width: 80px;
  }
  /* The strength and aggression headers share their column's class, and with
     it the 24 px height of its input: the word sat at the top of that box while
     every other header was centred in the row. A header has no input to match. */
  .oppo-th .oppo-force {
    height: auto;
  }
  /* Blanche, et sans cadre au repos : le vert était la seule occurrence de
     cette couleur dans un contrôle, et un cadre permanent faisait de chaque
     ligne un formulaire. Le cadre apparaît au survol de la ligne — c'est là
     qu'il faut savoir que la valeur s'édite, pas avant. */
  .oppo-force {
    width: 74px;
    height: 24px;
    background: transparent;
    border: 1px solid transparent;
    color: var(--txt);
    font-size: 12px;
    text-align: right;
    padding: 3px 4px;
    flex: none;
    appearance: textfield;
  }
  /* The aggression's cell, wider: its header is the longest word of the row,
     and the restrictor's 92 px is what holds it at 10 px. */
  .oppo-agg {
    width: 92px;
  }
  /* Dimmed like any `Auto` cell — the placeholder is what shows, and it must
     read as "not decided", not as a value. */
  .oppo-force.is-auto::placeholder {
    color: var(--muted);
    font-style: italic;
  }
  .oppo-row:hover .oppo-force {
    background: var(--bg);
    border-color: var(--line);
  }
  .oppo-force::-webkit-outer-spin-button,
  .oppo-force::-webkit-inner-spin-button {
    appearance: none;
    margin: 0;
  }
  /* Le focus reste jaune, celui de `global.css` : le rouge qu'il portait ici
     ne se rattache à aucun niveau du barème (§7.2ter). */
  .oppo-force:focus {
    background: var(--bg);
    border-color: var(--line);
  }
  .oppo-dup {
    display: inline-flex;
    background: transparent;
    color: var(--muted2);
    line-height: 1;
    padding: 2px 5px;
    flex: none;
  }
  .oppo-dup:hover {
    background: transparent;
    color: var(--txt);
  }
  .oppo-look {
    width: 19px;
    padding: 2px 5px;
    flex: none;
    background: transparent;
    color: var(--muted2);
    font-size: 16px;
    line-height: 1;
  }
  .oppo-look:hover,
  .oppo-row.current .oppo-look {
    background: transparent;
    color: var(--txt);
  }
  .oppo-x {
    background: transparent;
    color: var(--muted2);
    font-size: 14px;
    padding: 2px 5px;
  }
  .oppo-x:hover {
    background: transparent;
    color: var(--rosso-bright);
  }
</style>
