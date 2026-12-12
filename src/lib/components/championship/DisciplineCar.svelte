<script lang="ts">
  // A discipline's car (CHAMP§14.1bis): it says « single-seater » or
  // « saloon » faster than a name does. One drawing per discipline, cut from
  // the same sheet so they share a scale and a style.
  const CARS = import.meta.glob<string>("$lib/assets/disciplines/*.png", { eager: true, import: "default" });

  let { discipline }: { discipline: string } = $props();
  const src = $derived(Object.entries(CARS).find(([path]) => path.endsWith(`/${discipline}.png`))?.[1]);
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
