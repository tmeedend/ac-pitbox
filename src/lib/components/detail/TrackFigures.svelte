<script lang="ts">
  // The first group of a track's band (REFONTE§7.2): the length of the
  // selected layout, its pit boxes, and where the track is, with its map link
  // (§6.5). What is unknown is left out, except the place, which one can give.
  // The number of layouts is the grid's, the country and the odometer are the
  // identity's: each appears once on the tab.
  import type { LayoutItem, ModDetail } from "$lib/library/library";
  import { trackLength } from "$lib/detail/trackLength";
  import { t } from "$lib/i18n/index.svelte";
  import { untrack } from "svelte";
  import Pencil from "$lib/components/ui/Pencil.svelte";
  import TrackPositionEditor from "./TrackPositionEditor.svelte";
  import BandGroup from "./BandGroup.svelte";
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

<BandGroup title={t("detail.trackGroup")}>
  <div class="figs">
    {#if length}
      <div>
        <div class="lbl-key">{t("detail.lengthLabel")}</div>
        <div class="v">{length}</div>
      </div>
    {/if}
    {#if layout?.pit_boxes != null}
      <div title={t("detail.pitBoxesHint")}>
        <div class="lbl-key">{t("detail.pitBoxes")}</div>
        <div class="v">{layout.pit_boxes}</div>
      </div>
    {/if}
    {#if position}
      <div>
        <div class="lbl-key pos-k">
          {t("detail.position.label")}
          <Pencil label={t("detail.position.edit")} onclick={() => (editing = true)} />
        </div>
        <div class="v words">
          {#if placed}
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
    {/if}
  </div>
</BandGroup>

{#if editing && position}
  <TrackPositionEditor
    trackId={detail.id_interne}
    current={position}
    onclose={() => (editing = false)}
    onsaved={() => (reads += 1)}
  />
{/if}

<style>
  .figs {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 40px;
  }
  .lbl-key {
    text-transform: uppercase;
    margin-bottom: 3px;
  }
  .v {
    font-family: var(--mono);
    font-size: 25px;
    line-height: 1.1;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .pos-k {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  /* A place is words, not a figure: the size of the body, in the row's line. */
  .v.words {
    font-family: inherit;
    font-size: 14px;
    line-height: 27px;
  }
  /* Same weight as the values: a link, not a button. */
  .map {
    margin-left: 6px;
    padding: 0;
    background: none;
    border: none;
    color: var(--muted);
    font-size: 12px;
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
