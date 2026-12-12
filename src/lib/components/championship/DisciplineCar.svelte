<script lang="ts">
  // A discipline's car (CHAMP§14.1bis): it says « single-seater » or
  // « saloon » faster than a name does.
  import { disciplineCar } from "$lib/championship/disciplineCars";

  let { discipline }: { discipline: string } = $props();
  const src = $derived(disciplineCar(discipline));
</script>

{#if src}<img class="car" {src} alt="" />{/if}

<style>
  .car {
    width: 100%;
    height: 52px;
    object-fit: contain;
    object-position: left center;
  }
</style>
