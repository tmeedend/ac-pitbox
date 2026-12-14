<script lang="ts">
  // The opponents POOL: which cars the grid may draw from, how many AI, and the
  // character of the race.
  //
  // **The filter replaced the tabs.** `Same car` / `By category` / `Free` did two
  // things at once — define a set of cars, which the filter bar already does
  // better, and draw a grid from it. This block carries the **same** filter bar
  // as the library, plus three chips that pose a token and nothing else
  // (`opponentPool.ts`).
  //
  // **What a changed pool does to the grid is the grid's own state, not this
  // block's** (SESSION§3.1, `opponentGrid.svelte.ts`): an AUTO grid redraws
  // itself, a MANUAL one is left alone and its stale rows are marked. This block
  // therefore holds no draw button — `Redraw` lives in the grid's header, beside
  // the state it changes.
  //
  // The grid is **the rest of this page** (`GridBlock`), not a nested frame: the
  // generator on top, its output below, nothing between them (L5§5.1).
  import type { CardIndex, FilterDef, FilterMap } from "$lib/library/filters";
  import { chipAvailable, isChipImplied, isChipOn, toggleChip, type ChipKind } from "$lib/launch/opponentPool";
  import { poolNotice } from "$lib/launch/gridMode";
  import {
    AGGRESSION_MAX,
    AGGRESSION_MIN,
    AI_LEVEL_MAX,
    AI_LEVEL_MIN,
    type RaceSetup,
  } from "$lib/launch/launch";
  import type { ModCard } from "$lib/library/library";
  import { t } from "$lib/i18n/index.svelte";
  import FilterBar from "$lib/components/filters/FilterBar.svelte";
  import Tooltip from "$lib/components/ui/Tooltip.svelte";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import CenterSpread from "./CenterSpread.svelte";

  let {
    setup,
    opponentCount,
    defs,
    filters = $bindable(),
    pinned = $bindable(),
    query = $bindable(),
    index,
    poolCount,
    playerCard,
    oncountchange,
  }: {
    setup: RaceSetup;
    opponentCount: number;
    defs: FilterDef[];
    filters: FilterMap;
    pinned: string[];
    query: string;
    index: CardIndex;
    /** Distinct cars the filter keeps — the number both gestures work on. */
    poolCount: number;
    /** The car being driven: what the three chips take their value from. */
    playerCard: ModCard | null;
    oncountchange: (n: number) => void;
  } = $props();

  const CHIPS: { kind: ChipKind; labelKey: string }[] = [
    { kind: "model", labelKey: "launch.chipSameCar" },
    { kind: "category", labelKey: "launch.chipSameCategory" },
    { kind: "performance", labelKey: "launch.chipSamePerformance" },
  ];
  const refRatio = $derived(index.ctx.perfRef?.ratio ?? null);

  const notice = $derived(poolNotice(poolCount, opponentCount));

  /** Why a chip cannot be clicked. Three causes, three sentences: "no car
   * chosen" and "this car declares no category" are not the same problem, and
   * one of them the user can do something about. */
  function chipReason(kind: ChipKind): string {
    if (!playerCard) return t("launch.chipNoCar");
    if (kind === "performance") return t("launch.chipNoPerf");
    return t("launch.chipNoCategory");
  }
</script>

<!-- Ni carte ni en-tête : le titre de l'écran dit déjà « Course · Adversaires »,
     et un second cadre autour du générateur le détacherait du plateau qu'il
     alimente. -->
<div class="oppo-setup">
  <!-- **Un seul bandeau, deux groupes, un filet entre eux.** Le vivier et le
       tirage occupaient trois rangées empilées — la barre de filtres, les trois
       puces, puis le générateur — sur une page qui a désormais toute la largeur
       de l'écran. Ils tiennent côte à côte, et le filet dit ce que
       l'empilement disait mal : à gauche **à qui on a le droit de piocher**, à
       droite **ce qu'on en tire**. Chaque groupe se replie sur lui-même quand
       la largeur manque, et le groupe de droite passe dessous en dernier
       recours. -->
  <div class="topline">
    <div class="pool">
      <!-- The library's own filter bar, third consumer. The chips row below is
           not a second way of filtering: it poses tokens INTO this bar, which
           is why a chip lights up when the matching token is posed by hand.

           `inlineCount` : le décompte du vivier se lit collé aux puces. Calé à
           droite de la barre, il se retrouvait seul à l'autre bout de la ligne,
           sans rien pour dire qu'il est la conséquence du filtre. -->
      <FilterBar
        {defs}
        bind:filters
        bind:pinned
        bind:query
        optionsFor={index.optionsFor}
        presets={index.yearPresets}
        resultCount={poolCount}
        countKey="launch.poolCount"
        perfRef={index.ctx.perfRef}
        perfUnreadable={index.perfUnreadable}
        inlineCount
      />

      <!-- Three shortcuts, not three modes. They exist for the one-click
           gesture and for what tokens alone do not offer: reading the pool at a
           glance.

           The row keeps its height whatever the bar above it does (tokens
           appearing, wrapping), and an implied chip stays in place, dashed:
           removing it would move its neighbours. -->
      <div class="chips">
        {#each CHIPS as chip (chip.kind)}
          {@const on = isChipOn(filters, chip.kind, playerCard)}
          {@const implied = isChipImplied(filters, chip.kind, playerCard)}
          {@const can = chipAvailable(chip.kind, playerCard, refRatio)}
          <!-- `aria-disabled`, not `disabled`: CIBLE§3.4 asks the chip to EXPLAIN
               why it cannot be clicked, and a disabled button fires no mouse
               event, so its tooltip never appears and the keyboard cannot reach
               it either. It stays focusable and says its reason; the click is
               what is refused. -->
          <button
            type="button"
            class="chip"
            class:on={on || implied}
            class:implied
            class:off={!can && !implied}
            aria-pressed={on || implied}
            aria-disabled={implied || !can}
            title={implied ? t("launch.chipImplied") : can ? undefined : chipReason(chip.kind)}
            onclick={() => can && !implied && (filters = toggleChip(filters, chip.kind, playerCard))}
            >{#if on || implied}<span class="tick" aria-hidden="true">✓</span>{/if}{t(chip.labelKey)}</button
          >
        {/each}
      </div>
    </div>

    <div class="vsep" aria-hidden="true"></div>

    <!-- How many, the random draw, and the difficulty the draw spreads over. -->
    <div class="draw">
      <!-- Libellé AU-DESSUS, comme les deux réglages voisins : trois contrôles
           d'une même rangée avec deux placements de libellé se lisent en
           zigzag, et c'est ce qui donnait à la rangée son air désaligné. -->
      <label class="field">
        <span class="fk lbl-key">{t("launch.aiCount")}</span>
        <NumberStepper min={0} max={30} value={opponentCount} onchange={(v) => oncountchange(v)} />
      </label>

      <CenterSpread
        label={t("launch.aiRangeLabel")}
        center={setup.ai_level}
        spread={setup.ai_spread}
        min={AI_LEVEL_MIN}
        max={AI_LEVEL_MAX}
        onchange={(c, sp) => {
          setup.ai_level = c;
          setup.ai_spread = sp;
        }}
      >
        {#snippet info()}
          <!-- L'explication permanente vit dans le ⓘ, jamais dans un encart
               jaune : celui-ci est réservé à ce qui appelle une action. -->
          <Tooltip text={t("launch.explicitStrengthNote")} align="left"
            ><button type="button" class="info-i">ⓘ</button></Tooltip
          >
        {/snippet}
      </CenterSpread>

      <!-- Même composant, mêmes gestes : ce sont les deux réglages qui décident
           du caractère de la course, ils ne peuvent pas se manipuler autrement
           l'un que l'autre. -->
      <CenterSpread
        label={t("launch.aggressionLabel")}
        center={setup.aggression}
        spread={setup.aggression_spread}
        min={AGGRESSION_MIN}
        max={AGGRESSION_MAX}
        onchange={(c, sp) => {
          setup.aggression = c;
          setup.aggression_spread = sp;
        }}
      />
    </div>
  </div>

  <!-- A statement, not an alert: a pool smaller than the grid is what a one-make
       race IS (`poolNotice`). Only an empty pool asks for something, so only it
       is yellow. -->
  {#if notice?.kind === "empty"}
    <p class="warnbox thin">{t("launch.poolEmpty")}</p>
  {:else if notice?.kind === "oneMake"}
    <p class="note thin"><b>{t("launch.oneMakeTag")}</b> · {t("launch.oneMake", { count: notice.count })}</p>
  {:else if notice?.kind === "thin"}
    <p class="note thin">{t("launch.poolThinFew", { count: notice.pool })}</p>
  {/if}
</div>

<style>
  /* The two groups of the band, on a GRID and not a wrapping flex row: sized by
     its content, the pool group changed width as tokens came and went, and the
     right-hand group wrapped under it or climbed back — the whole page jumped
     when a chip was switched. The pool takes what the settings leave, tokens
     wrap inside it, and the settings keep their place. `align-items: start`:
     the right-hand group sits at the top rather than centring on a left side
     that grows with every wrapped token. */
  .topline {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 1px auto;
    align-items: start;
    gap: 18px;
  }
  .pool {
    min-width: 0;
  }
  /* The bar carries its own bottom margin, made for a screen where a list
     follows it: here the chips follow closely. */
  .pool > :global(.filters) {
    margin-bottom: 0;
  }
  /* The rule between "who we draw from" and "what we draw". It goes when the
     two groups stack: a vertical line between two stacked blocks separates
     nothing. */
  .vsep {
    align-self: stretch;
    width: 1px;
    min-height: 44px;
    background: var(--line);
  }
  @container session (max-width: 980px) {
    .topline {
      grid-template-columns: minmax(0, 1fr);
    }
    .vsep {
      display: none;
    }
  }
  /* Three shortcuts under the token row, close enough to read as its
     complement. A height of their own, whatever wraps above. */
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 9px;
    min-height: 26px;
  }
  /* Two states, readable at a glance. ON: the dimmed red ground, the red border
     and a tick (level 2 of the scale, §7.2ter — a selection, never a filled
     red). OFF: a plain grey border and nothing else. A red OUTLINE alone is
     kept for an action (`Redraw`), so a chip never looks like one. */
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    border: 1px solid var(--faint2);
    background: transparent;
    color: var(--muted);
    font-size: 10.5px;
    padding: 4px 9px;
  }
  .chip:hover:not(.off):not(.implied) {
    border-color: var(--muted2);
    color: var(--txt);
  }
  .chip.on {
    border-color: var(--rosso-border);
    background: var(--rosso-dim);
    color: var(--rosso-bright);
  }
  .tick {
    font-size: 10px;
    line-height: 1;
  }
  /* Said by another chip (`Same car` implies `Same class`): dashed, and not
     clickable. It keeps its place and its ON look, dimmed. */
  .chip.implied {
    border-style: dashed;
    opacity: 0.7;
    cursor: default;
  }
  .chip.off {
    color: var(--faint);
    cursor: not-allowed;
  }
  /* Même ⓘ que SIMULATION : l'explication permanente vit là, jamais dans un
     encart jaune. */
  .info-i {
    background: transparent;
    border: none;
    padding: 0 0 0 4px;
    color: var(--muted2);
    font-size: 10px;
    line-height: 1;
  }
  .info-i:hover {
    color: var(--txt2);
  }
  /* `.warnbox` carries the colours; only the spacing is local. */
  .thin {
    margin-top: 10px;
  }
  /* Information, in the blue the toasts give it: nothing to do, nothing wrong. */
  .note {
    background: var(--blue-dim);
    border: 1px solid var(--blue-border);
    color: var(--blue);
    font-size: 11.5px;
    padding: 7px 10px;
  }
  .note b {
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  /* Compteur d'adversaires, tirage et difficulté : tout sur une ligne (retombe
     seulement si la largeur manque).

     `flex-end` et non `flex-start` : ces réglages ne portent pas le même
     nombre de lignes au-dessus de leur contrôle — un libellé seul pour le
     compteur, un libellé **et** la valeur lue pour les deux fourchettes. Alignés
     par le haut, le compteur et le bouton flottaient donc une soixantaine de
     pixels au-dessus des curseurs. **Ce que l'œil aligne, c'est la rangée de
     contrôles**, pas le coin supérieur des blocs — même leçon que le bloc
     Simulation, qui l'avait déjà apprise sur ses cases à cocher. */
  .draw {
    /* Ne rétrécit jamais : ses contrôles ont des largeurs fixes, les comprimer
       ne ferait que les rendre inutilisables. C'est le vivier qui se replie. */
    flex: 0 0 auto;
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 16px 20px;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  /* Couleur/taille/interlettrage viennent de `.lbl-key` (global, harmonisation
     §chantier libellés) : ne reste ici que ce que `.lbl-key` ne couvre pas. */
  .fk {
    text-transform: uppercase;
  }

</style>
