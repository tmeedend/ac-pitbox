<script lang="ts">
  // A discipline's car (CHAMP§14.1bis): it says « single-seater » or
  // « saloon » faster than a name does. The body takes the text's grey, as
  // the families' silhouettes do; `bright` lifts it for a chosen tile.
  import { disciplineIcon } from "$lib/championship/disciplineIcons";

  let { discipline, bright = false }: { discipline: string | null | undefined; bright?: boolean } = $props();
  const icon = $derived(disciplineIcon(discipline));
</script>

{#if icon}<svg class="car" class:bright viewBox="0 0 120 52" aria-hidden="true">{@html icon}</svg>{/if}

<style>
  .car {
    display: block;
    width: 100%;
    height: 100%;
    fill: var(--txt2);
    transition: fill 0.12s;
  }
  .car.bright {
    fill: var(--txt);
  }
</style>
