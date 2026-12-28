<script lang="ts">
  // The engine curve as a thumbnail, in the Performance group (REFONTE§7.2):
  // its shape alone. A click opens it with its axes and its values.
  import { curvePath, niceMax, type Curve } from "$lib/detail/curve";
  import Modal from "$lib/components/ui/Modal.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import PowerCurve from "./PowerCurve.svelte";

  let { power, torque }: { power: Curve; torque: Curve } = $props();

  const W = 120;
  const H = 52;
  const box = { left: 1, bottom: H - 3, width: W - 2, height: H - 6 };
  // Each on its own scale, as on the large one: the shapes are what one reads.
  const top = (c: Curve) => niceMax(Math.max(...c.map((p) => p[1]), 1));
  const x = $derived(Math.max(...power.map((p) => p[0]), ...torque.map((p) => p[0]), 1));

  let open = $state(false);
</script>

<button type="button" onclick={() => (open = true)} title={t("detail.curveTitle")} aria-label={t("detail.curveTitle")}>
  <svg viewBox="0 0 {W} {H}" aria-hidden="true">
    <path class="floor" d="M0 {H - 1}H{W}" />
    <path class="torque" d={curvePath(torque, { x, y: top(torque) }, box)} />
    <path class="power" d={curvePath(power, { x, y: top(power) }, box)} />
  </svg>
</button>

{#if open}
  <Modal title={t("detail.curveTitle")} width="760px" onclose={() => (open = false)}>
    <PowerCurve {power} {torque} />
    {#snippet footer()}
      <button class="btn" type="button" onclick={() => (open = false)}>{t("common.close")}</button>
    {/snippet}
  </Modal>
{/if}

<style>
  button {
    flex: none;
    align-self: flex-end;
    padding: 4px;
    background: none;
    border: 1px solid transparent;
  }
  button:hover {
    border-color: var(--line);
  }
  svg {
    display: block;
    width: var(--thumb, 120px);
    height: auto;
    fill: none;
    stroke-width: 1.6;
  }
  .floor {
    stroke: var(--line);
    stroke-width: 1;
  }
  .power {
    stroke: var(--rosso-bright);
  }
  .torque {
    stroke: var(--yellow);
  }
</style>
