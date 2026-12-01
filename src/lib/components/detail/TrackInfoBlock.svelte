<script lang="ts">
  // What a track is, in one card (mockup screen 7): length, layouts,
  // country, odometer, pit boxes and position (§6.5). The layout's **name**
  // is not in it: the picker a few pixels above says it, and changes it. The
  // odometer is here as it is in a car's tech sheet: the "Distance" card that
  // held it apart only existed because a track had no data card to put it in.
  import type { LayoutItem, ModDetail } from "$lib/library/library";
  import { countryLabel, flagFor, loadFlags } from "$lib/flags.svelte";
  import { odometerText } from "$lib/detail/odometer";
  import { trackLength } from "$lib/detail/trackLength";
  import { t } from "$lib/i18n/index.svelte";
  import { untrack } from "svelte";
  import Pencil from "$lib/components/ui/Pencil.svelte";
  import TrackPositionEditor from "./TrackPositionEditor.svelte";
  import { mapUrl, trackPosition, type TrackPosition } from "$lib/detail/trackPosition";
  import { positionRequest } from "$lib/detail/positionRequest.svelte";
  import { openExternal } from "$lib/links";

  interface Props {
    detail: ModDetail;
    /** The selected layout, whose length is shown. */
    layout: LayoutItem | undefined;
    /** How many layouts come from an active layer (REFONTE§7.7). */
    addedLayouts: number;
  }
  let { detail, layout, addedLayouts }: Props = $props();

  const layoutCount = $derived(detail.track?.layouts.length ?? 0);

  // Table des drapeaux : la fiche d'un circuit montre son pays sans passer par
  // `TechSheet`, qui la charge de son côté. Idempotent, donc chaque composant
  // qui montre un drapeau la demande plutôt que de compter sur un voisin.
  $effect(() => {
    void loadFlags();
  });

  // Where the track is (§6.5): read per track and layout — a layout may be
  // the only one to carry geotags — and again after an edit.
  let position = $state<TrackPosition | null>(null);
  let reads = $state(0);
  $effect(() => {
    const id = detail.id_interne;
    const layoutId = layout?.id || null;
    void reads;
    let stale = false;
    trackPosition(id, layoutId)
      .then((p) => {
        if (!stale) position = p;
      })
      .catch((e) => {
        console.warn("track position not read", e);
        if (!stale) position = null;
      });
    return () => {
      stale = true;
    };
  });
  const placed = $derived(position?.latitude != null && position?.longitude != null);

  let editing = $state(false);
  // Asked from the weather of a track it could not place: the editor opens
  // with the detail, once.
  // A request whose track never opened (no card for it) is dropped by the
  // next track opened, rather than surprising it later.
  $effect(() => {
    const asked = positionRequest.trackId;
    const id = detail.id_interne;
    if (!asked || (asked === id && !position)) return;
    untrack(() => {
      positionRequest.trackId = null;
      if (asked === id) editing = true;
    });
  });
</script>

<section class="blk">
  <header class="blk-h"><span class="blk-t">{t("detail.trackInfo")}</span></header>
  <div class="specgrid" style="grid-template-columns:1fr 1fr;">
    <div>
      <div class="k lbl-key">{t("detail.lengthLabel")}</div>
      <div class="v">{trackLength(layout?.length) ?? "—"}</div>
    </div>
    <div>
      <div class="k lbl-key">{t("detail.layoutsLabel")}</div>
      <div class="v">
        {layoutCount}
        {#if addedLayouts}<span class="v-sub">{t("detail.layoutsAdded", { count: addedLayouts })}</span>{/if}
      </div>
    </div>
    <!-- Même pastille que la fiche technique d'une voiture : un circuit
         déclare son pays comme elle, et se reconnaît de même. -->
    <div>
      <div class="k lbl-key">{t("columns.country")}</div>
      <div class="v">
        {#if detail.country}{@const flag = flagFor(detail.country)}
          {#if flag}<img class="flag" src={flag} alt="" />{/if}{countryLabel(detail.country)}
        {:else}—{/if}
      </div>
    </div>
    <div><div class="k lbl-key">{t("detail.odometer")}</div><div class="v">{odometerText(detail)}</div></div>
    <div title={t("detail.pitBoxesHint")}>
      <div class="k lbl-key">{t("detail.pitBoxes")}</div>
      <div class="v">{layout?.pit_boxes ?? "—"}</div>
    </div>
    <div>
      <div class="k lbl-key pos-k">
        {t("detail.position.label")}
        {#if position}<Pencil label={t("detail.position.edit")} onclick={() => (editing = true)} />{/if}
      </div>
      <div class="v">
        {#if !position}—
        {:else if placed}
          <span class="place">{position.place ?? t("detail.position.placedByHand")}</span>
          <button
            class="map"
            type="button"
            onclick={() => openExternal(mapUrl(position!.latitude!, position!.longitude!))}
          >
            {t("detail.position.map")}
          </button>
        {:else}<span class="unknown">{t("detail.position.unknown")}</span>
        {/if}
      </div>
    </div>
  </div>
</section>

{#if editing && position}
  <TrackPositionEditor
    trackId={detail.id_interne}
    current={position}
    onclose={() => (editing = false)}
    onsaved={() => (reads += 1)}
  />
{/if}

<style>
  .specgrid {
    display: grid;
    grid-template-columns: 1fr 1fr 1fr;
    background: var(--line);
    gap: 1px;
  }
  .specgrid > div {
    background: var(--panel2);
    padding: 7px 10px;
  }
  .specgrid .k {
    margin-bottom: 3px;
  }
  /* Complément d'une valeur, dans la même cellule : « 2 » puis « dont 1
     ajouté ». Un second champ l'aurait séparé du chiffre qu'il qualifie. */
  .specgrid .v-sub {
    color: var(--muted);
    font-size: 10px;
    margin-left: 5px;
  }
  .pos-k {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  /* Same weight as the values: a link, not a button. */
  .map {
    margin-left: 6px;
    padding: 0;
    background: none;
    border: none;
    color: var(--muted);
    font-size: 10px;
    text-decoration: underline;
    cursor: pointer;
  }
  .map:hover {
    color: var(--txt2);
  }
  .unknown {
    color: var(--yellow);
  }
  .specgrid .v {
    color: var(--txt2);
    font-size: 11px;
    font-family: var(--mono);
  }
  /* Mêmes valeurs que la fiche technique, les filtres et le plateau : une
     seule taille de drapeau dans l'app, et un filet parce que beaucoup ont du
     blanc sur un bord. Le CSS des composants étant scopé, la ressemblance se
     réécrit, elle ne s'hérite pas. */
  .specgrid .flag {
    width: 16px;
    height: 12px;
    object-fit: cover;
    border: 1px solid var(--line);
    vertical-align: -1px;
    margin-right: 5px;
  }
</style>
