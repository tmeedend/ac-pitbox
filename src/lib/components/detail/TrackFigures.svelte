<script lang="ts">
  // A track's key figures under the scene (REFONTE§7.2): the length of the
  // selected layout, its pit boxes, the odometer, and where the track is,
  // with its map link (§6.5). Each appears once on the tab: the number of
  // layouts is the strip's "n / N", the country is in the header's subtitle,
  // the layout's name is the strip's.
  import type { LayoutItem, ModDetail } from "$lib/library/library";
  import { odometerText } from "$lib/detail/odometer";
  import { trackLength } from "$lib/detail/trackLength";
  import { t } from "$lib/i18n/index.svelte";
  import { untrack } from "svelte";
  import Pencil from "$lib/components/ui/Pencil.svelte";
  import TrackPositionEditor from "./TrackPositionEditor.svelte";
  import FigureRow from "./FigureRow.svelte";
  import { mapUrl, trackPosition, type TrackPosition } from "$lib/detail/trackPosition";
  import { positionRequest } from "$lib/detail/positionRequest.svelte";
  import { openExternal } from "$lib/links";

  interface Props {
    detail: ModDetail;
    /** The selected layout, whose length and pit boxes are shown. */
    layout: LayoutItem | undefined;
  }
  let { detail, layout }: Props = $props();

  const length = $derived(trackLength(layout?.length));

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

<FigureRow>
  <div>
    <div class="lbl-key">{t("detail.lengthLabel")}</div>
    <div class="fig-v" class:absent={!length}>{length ?? "—"}</div>
  </div>
  <div title={t("detail.pitBoxesHint")}>
    <div class="lbl-key">{t("detail.pitBoxes")}</div>
    <div class="fig-v" class:absent={layout?.pit_boxes == null}>{layout?.pit_boxes ?? "—"}</div>
  </div>
  <div>
    <div class="lbl-key">{t("detail.odometer")}</div>
    <div
      class="fig-v"
      class:words={detail.distance_km == null}
      class:absent={detail.distance_km == null && !detail.tried}
    >
      {odometerText(detail)}
    </div>
  </div>
  <div>
    <div class="lbl-key pos-k">
      {t("detail.position.label")}
      {#if position}<Pencil label={t("detail.position.edit")} onclick={() => (editing = true)} />{/if}
    </div>
    <div class="fig-v words" class:absent={!position}>
      {#if !position}—
      {:else if placed}
        <span>{position.place ?? t("detail.position.placedByHand")}</span>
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
</FigureRow>

{#if editing && position}
  <TrackPositionEditor
    trackId={detail.id_interne}
    current={position}
    onclose={() => (editing = false)}
    onsaved={() => (reads += 1)}
  />
{/if}

<style>
  .pos-k {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  /* A place, or an odometer without a distance ("Tried ✓", "Never tried"),
     is words, not a figure: the size of the body, in the row's line. Faint
     only when it says nothing: no place, never tried. */
  .fig-v.words {
    font-family: inherit;
    font-size: 13px;
    color: var(--txt2);
    line-height: 25px;
  }
  .fig-v.words.absent {
    color: var(--faint);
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
</style>
