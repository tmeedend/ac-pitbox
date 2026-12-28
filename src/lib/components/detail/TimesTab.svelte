<script lang="ts">
  // The « My times and notes » tab of a car or a track (REFONTE§7.4): what the
  // user did with it, and what they want to remember of it. The note stands
  // beside the times, under them when there is no room, and takes their place
  // when there are none.
  import type { ModDetail } from "$lib/library/library";
  import type { ComboTimes } from "$lib/results/results";
  import MyTimes from "$lib/components/results/MyTimes.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import NoteBlock from "./NoteBlock.svelte";

  interface Props {
    detail: ModDetail;
    isCar: boolean;
    times: ComboTimes[];
    onnote: (value: string | null) => void;
  }
  let { detail, isCar, times, onnote }: Props = $props();
</script>

<div class="times" class:alone={!times.length}>
  {#if times.length}
    <MyTimes rows={times} {isCar} {detail} />
  {:else}
    <p class="none">{isCar ? t("results.noTimeCar") : t("results.noTimeTrack")}</p>
  {/if}
  <div class="note"><NoteBlock value={detail.notes_user} onsave={onnote} /></div>
</div>

<style>
  .times {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(260px, 26%);
    align-items: start;
    gap: 24px 56px;
    padding: 24px 32px;
  }
  .times.alone {
    grid-template-columns: minmax(0, 640px);
  }
  @container detail (max-width: 1000px) {
    .times {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  .none {
    color: var(--muted);
    font-size: 13px;
  }
  /* The note's card, without its box: this tab has no other card to line it
     up with. `:global` because the card is a child component. */
  .note :global(.blk) {
    background: none;
    border: none;
    margin: 0;
  }
  .note :global(.blk-h) {
    align-items: center;
    min-height: 32px;
    padding: 0 0 6px;
    border-bottom: none;
  }
  .note :global(.blk-b) {
    padding: 0;
  }
</style>
