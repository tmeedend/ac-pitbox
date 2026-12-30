<script lang="ts">
  // The gallery of session types (SESSION§1.1): the screen of the rail's
  // `Session` entry. One click does two things, as the column's list of types
  // used to: it picks the type **and** opens its settings.
  import { onMount } from "svelte";
  import SessionTypePicture from "./SessionTypePicture.svelte";
  import type { SessionType } from "$lib/launch/launch";
  import { SESSION_TYPES, pickSessionType, sessionNav } from "$lib/shell/sessionNav.svelte";
  import { requestSection } from "$lib/shell/nav.svelte";
  import { focusGamepadElement, isGamepadDriving } from "$lib/shell/gamepadNav";
  import { openHistory } from "$lib/results/historyState.svelte";
  import { t } from "$lib/i18n/index.svelte";

  let grid = $state<HTMLElement | null>(null);

  // On arrival with a controller, the cursor is on the type that will be
  // launched (§7.4bis). The Start button moves it on to the launch button.
  onMount(() => {
    if (isGamepadDriving()) focusGamepadElement(grid?.querySelector<HTMLElement>('[aria-current="true"]'));
  });

  function choose(type: SessionType) {
    pickSessionType(type);
    void requestSection("race");
  }
</script>

<div class="gallery">
  <header class="head">
    <h1 class="lbl-screen">{t("nav.session")}</h1>
    <button class="btn" type="button" onclick={() => void openHistory()}>{t("results.history")}</button>
  </header>
  <div class="grid" bind:this={grid}>
    {#each SESSION_TYPES as type (type)}
      {@const chosen = sessionNav.type === type}
      <button class="card" class:chosen type="button" aria-current={chosen ? "true" : undefined} onclick={() => choose(type)}>
        <SessionTypePicture {type} />
        <span class="name">{t(`launch.type.${type}`)}</span>
        <span class="line">{t(`launch.typeLine.${type}`)}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  .gallery {
    container: gallery / inline-size;
    /* The widest a card gets: its image is 1280 px wide, and must not be
       enlarged past that once the interface zoom and Windows' own scaling have
       multiplied this. */
    --card-max: 560px;
    --gap: 16px;
  }
  .head,
  .grid {
    max-width: calc(2 * var(--card-max) + var(--gap));
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 18px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--gap);
  }
  /* Four in a row once they fit at full width; one under the other when two
     would be too small to read. Container queries: the window ignores the
     zoom, and what the rail and the column took. */
  @container gallery (min-width: 2288px) {
    .head,
    .grid {
      max-width: calc(4 * var(--card-max) + 3 * var(--gap));
    }
    .grid {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }
  }
  @container gallery (max-width: 480px) {
    .grid {
      grid-template-columns: minmax(0, var(--card-max));
    }
  }
  .card {
    display: flex;
    flex-direction: column;
    padding: 8px;
    background: var(--cell);
    border: 1px solid var(--cell-line);
    box-shadow: var(--card-lift);
    text-align: left;
    transition: border-color 0.12s;
  }
  .card:hover {
    border-color: var(--faint);
  }
  /* The type that will be launched: level 2 of the accent scale (§7.2ter), as
     on the library's card of the session. */
  .card.chosen {
    border-color: var(--rosso);
    box-shadow: 0 0 0 1px var(--rosso), var(--card-lift);
  }
  .name {
    margin-top: 10px;
    color: var(--txt);
    font-size: 15px;
    font-weight: 600;
  }
  .line {
    margin-top: 2px;
    color: var(--muted);
    font-size: 12px;
  }
</style>
