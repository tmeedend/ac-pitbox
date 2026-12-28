<script lang="ts">
  // The engine curve in the Performance group (REFONTE§7.2), small but with
  // its axes: without figures it is a drawing, not an information. A click
  // opens it large.
  import type { Curve } from "$lib/detail/curve";
  import Modal from "$lib/components/ui/Modal.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { zoomFactor } from "$lib/shell/zoom.svelte";
  import PowerCurve from "./PowerCurve.svelte";

  let { power, torque }: { power: Curve; torque: Curve } = $props();

  let open = $state(false);

  /** As high as the window allows without taking the scene's room, and only as
   * wide as that height bears: stretched, a curve reads flat (reported on
   * screen). */
  let windowHeight = $state(900);
  const height = $derived(Math.round(Math.min(130, Math.max(72, (0.1 * windowHeight) / zoomFactor()))));
  /** The plot, and around it its axes and the button's margins. */
  const width = $derived(Math.round(1.7 * height) + 76);
</script>

<svelte:window bind:innerHeight={windowHeight} />

<button class="thumb" style:max-width="{width}px" type="button" onclick={() => (open = true)} title={t("detail.curveTitle")} aria-label={t("detail.curveTitle")}>
  <PowerCurve {power} {torque} {height} />
</button>

{#if open}
  <Modal title={t("detail.curveTitle")} width="760px" trapFocus onclose={() => (open = false)}>
    <PowerCurve {power} {torque} height={240} />
    {#snippet footer()}
      <button class="btn" type="button" onclick={() => (open = false)}>{t("common.close")}</button>
    {/snippet}
  </Modal>
{/if}

<style>
  .thumb {
    flex: 1 1 200px;
    min-width: 180px;
    align-self: flex-start;
    padding: 4px;
    background: none;
    border: 1px solid transparent;
  }
  .thumb:hover {
    border-color: var(--line);
  }
</style>
