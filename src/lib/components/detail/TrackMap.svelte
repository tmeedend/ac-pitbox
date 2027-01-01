<script lang="ts">
  // The small map beside a track's position (§6.5): a click opens the same
  // place on OpenStreetMap. Without a map (offline, switched off), the link
  // alone stays.
  import { convertFileSrc } from "@tauri-apps/api/core";
  import { MAP_ZOOM, mapTile, mapTiles, mapUrl, TILE } from "$lib/detail/trackPosition";
  import { t } from "$lib/i18n/index.svelte";
  import { openExternal } from "$lib/links";

  interface Props {
    latitude: number;
    longitude: number;
  }
  let { latitude, longitude }: Props = $props();

  const WIDTH = 200;
  const HEIGHT = 112;

  let tiles = $state<{ src: string; left: number; top: number }[]>([]);
  $effect(() => {
    const wanted = mapTiles(latitude, longitude, MAP_ZOOM, WIDTH, HEIGHT);
    let stale = false;
    tiles = [];
    void Promise.all(wanted.map((w) => mapTile(MAP_ZOOM, w.x, w.y)))
      .then((paths) => {
        // Whole or not at all: a hole in it reads as a broken map.
        if (stale || paths.some((p) => p === null)) return;
        tiles = wanted.map((w, i) => ({ src: convertFileSrc(paths[i]!), left: w.left, top: w.top }));
      })
      .catch((e) => console.warn("track map not read", e));
    return () => {
      stale = true;
    };
  });

  const open = () => openExternal(mapUrl(latitude, longitude));
</script>

{#if tiles.length}
  <button
    class="map"
    type="button"
    style:width="{WIDTH}px"
    style:--height="{HEIGHT}px"
    title={t("detail.position.map")}
    aria-label={t("detail.position.map")}
    onclick={open}
  >
    <span class="center">
      {#each tiles as tile (tile.src)}
        <img src={tile.src} alt="" width={TILE} height={TILE} style:left="{tile.left}px" style:top="{tile.top}px" />
      {/each}
      <span class="dot"></span>
    </span>
    <span class="credit">{t("detail.position.mapCredit")}</span>
  </button>
{:else}
  <button class="link" type="button" onclick={open}>{t("detail.position.map")}</button>
{/if}

<style>
  .map {
    position: relative;
    flex: none;
    /* The band keeps its height in a low window: whatever it takes, the scene
       loses. */
    height: min(var(--height), calc(11 * var(--vh)));
    padding: 0;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: 4px;
    background: none;
  }
  /* The position itself: tiles are laid from it, and cut by the frame. */
  .center {
    position: absolute;
    left: 50%;
    top: 50%;
  }
  img {
    position: absolute;
    max-width: none;
    /* A white map would be the brightest thing on the sheet. */
    filter: brightness(0.8);
  }
  .dot {
    position: absolute;
    width: 10px;
    height: 10px;
    transform: translate(-50%, -50%);
    border: 2px solid #fff;
    border-radius: 50%;
    background: var(--rosso);
  }
  .credit {
    position: absolute;
    right: 0;
    bottom: 0;
    padding: 1px 4px;
    font-size: 9px;
    color: #fff;
    background: rgb(0 0 0 / 60%);
  }
  .link {
    align-self: end;
    padding: 0;
    background: none;
    color: var(--muted);
    font-size: 12px;
    line-height: 27px;
    text-decoration: underline;
  }
  .link:hover {
    color: var(--txt2);
  }
</style>
