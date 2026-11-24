<script lang="ts">
  // The Championships screen (CHAMP§14): the list, a championship stacked on
  // top of it (`nav.openFull`), a round on top of that (`nav.openPack`). The
  // stack is the app's usual one, so the history and the "←" walk it.
  import { nav } from "$lib/shell/nav.svelte";
  import ChampionshipList from "./ChampionshipList.svelte";
  import ChampionshipScreen from "./ChampionshipScreen.svelte";
</script>

{#if nav.openFull}
  <ChampionshipScreen id={nav.openFull} />
{:else}
  <ChampionshipList />
{/if}
