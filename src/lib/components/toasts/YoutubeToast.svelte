<script lang="ts">
  // The YouTube mini-player (§16.11): the video, its title, and ✕ — which
  // stops the music. Nothing else: the player's own controls serve the user,
  // and the engine drives the rest (`youtubePlayer.svelte.ts`).
  //
  // **Shown for exactly as long as YouTube plays**, and never hidden then:
  // YouTube's terms allow the embedded player only visible, at least 200×200.
  // It cannot fold, unlike the other toasts of the stack.
  import Toast from "./Toast.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { attachHost, closeYoutube, youtube } from "$lib/music/youtubePlayer.svelte";

  /** Hands the player's place over, and takes it back when the toast goes. */
  function playerHost(el: HTMLElement) {
    attachHost(el);
    return { destroy: () => attachHost(null) };
  }
</script>

{#if youtube.active}
  <Toast
    title={youtube.title || t("music.youtube.player")}
    icon="▶"
    truncate
    onclose={closeYoutube}
    closeLabel={t("music.youtube.stop")}
  >
    <div class="player" use:playerHost></div>
    {#if youtube.unavailable}<p class="unavailable">{t("music.youtube.unavailable")}</p>{/if}
  </Toast>
{/if}

<style>
  /* 16:9 within the toast's 380 px; the minimum YouTube allows is 200×200. */
  .player {
    width: 356px;
    height: 200px;
    background: #000;
  }
  .unavailable {
    margin: 8px 0 0;
    font-size: 11px;
    color: var(--yellow);
  }
</style>
