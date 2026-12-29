<script lang="ts">
  // Places gained or lost (CHAMP§14.3, CHAMP§14.4): an arrow and a number,
  // said in words to a screen reader; nothing when unknown.
  import { t } from "$lib/i18n/index.svelte";

  let { moved }: { moved: number | null } = $props();
  const text = $derived(
    moved ? t(moved > 0 ? "championship.results.gained" : "championship.results.lost", { n: Math.abs(moved) }) : "",
  );
</script>

{#if moved}
  <span class:up={moved > 0} class:down={moved < 0} title={text} aria-label={text} role="img"
    >{moved > 0 ? "▲" : "▼"}{Math.abs(moved)}</span
  >
{:else if moved === 0}
  <span class="same">=</span>
{/if}

<style>
  .up {
    color: var(--green);
  }
  .down {
    color: var(--rosso-bright);
  }
  .same {
    color: var(--faint);
  }
</style>
