<script lang="ts">
  // The engine curve in the Performance group (REFONTE§7.2), small: pointed at
  // or focused, it says its values. A click opens it large, with its axes.
  import type { Curve } from "$lib/detail/curve";
  import Modal from "$lib/components/ui/Modal.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { zoomFactor } from "$lib/shell/zoom.svelte";
  import PowerCurve from "./PowerCurve.svelte";

  let { power, torque }: { power: Curve; torque: Curve } = $props();

  let open = $state(false);
  let focused = $state(false);

  /** As high as the window allows without taking the scene's room, and only as
   * wide as that height bears: stretched, a curve reads flat (reported on
   * screen). */
  let windowHeight = $state(900);
  const height = $derived(Math.round(Math.min(130, Math.max(72, (0.1 * windowHeight) / zoomFactor()))));
  /** The plot and the margins around it. */
  const width = $derived(Math.round(1.7 * height) + 20);
</script>

<svelte:window bind:innerHeight={windowHeight} />

<!-- No `title`: the system's bubble would come over the values. -->
<button
  class="thumb"
  style:max-width="{width}px"
  type="button"
  onclick={() => (open = true)}
  onfocus={(e) => (focused = e.currentTarget.matches(":focus-visible"))}
  onblur={() => (focused = false)}
  aria-label={t("detail.curveTitle")}
>
  <PowerCurve {power} {torque} {height} atPeak={focused} />
</button>

{#if open}
  <Modal title={t("detail.curveTitle")} width="760px" trapFocus onclose={() => (open = false)}>
    <PowerCurve {power} {torque} height={240} axes />
    {#snippet footer()}
      <button class="btn" type="button" onclick={() => (open = false)}>{t("common.close")}</button>
    {/snippet}
  </Modal>
{/if}

<style>
  .thumb {
    flex: 1 1 200px;
    min-width: 160px;
    align-self: flex-start;
    padding: 4px;
    background: none;
    border: 1px solid transparent;
  }
  .thumb:hover {
    border-color: var(--line);
  }
</style>
