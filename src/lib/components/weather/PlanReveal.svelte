<script lang="ts">
  // The fold over a plan made from the real weather of a past day (METEO§14,
  // CHAMP§5.5): folded by default, the session keeps its surprise, and the
  // driver can still look. Shared by the session screen and a round.
  import { t } from "$lib/i18n/index.svelte";

  let { shown = $bindable(false) }: { shown?: boolean } = $props();
</script>

<button class="reveal" type="button" aria-expanded={shown} onclick={() => (shown = !shown)}>
  <span class="chev" class:open={shown}>▸</span>
  {shown ? t("weatherPlan.hidePlan") : t("weatherPlan.showPlan")}
</button>

<style>
  .reveal {
    align-self: flex-start;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    background: none;
    border: 1px dashed var(--line);
    padding: 4px 10px;
    font: inherit;
    font-size: 11px;
    color: var(--txt2);
    cursor: pointer;
  }
  .reveal:hover {
    color: var(--txt);
  }
  .chev {
    color: var(--muted);
    transition: transform 0.15s;
  }
  .chev.open {
    transform: rotate(90deg);
  }
</style>
