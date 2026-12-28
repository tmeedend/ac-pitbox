<script lang="ts">
  // The engine curve in the Performance group (REFONTE§7.2), small but with
  // its axes: without figures it is a drawing, not an information. A click
  // opens it large.
  import type { Curve } from "$lib/detail/curve";
  import Modal from "$lib/components/ui/Modal.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import PowerCurve from "./PowerCurve.svelte";

  let { power, torque }: { power: Curve; torque: Curve } = $props();

  let open = $state(false);
</script>

<button class="thumb" type="button" onclick={() => (open = true)} title={t("detail.curveTitle")} aria-label={t("detail.curveTitle")}>
  <PowerCurve {power} {torque} height={72} />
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
    max-width: 320px;
    align-self: flex-start;
    padding: 4px;
    background: none;
    border: 1px solid transparent;
  }
  .thumb:hover {
    border-color: var(--line);
  }
</style>
