<script lang="ts">
  // The YouTube account of the music (§16.11): whether Pit Box plays YouTube
  // as someone — a Premium account plays without ads — and the way in or
  // out. Google's own page, in a window of the app that closes by itself; the
  // credentials are typed there, never seen by Pit Box.
  import { onMount } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { youtubeAccount, youtubeSignedIn } from "$lib/music/youtubePlayer.svelte";

  /** `null` until read. */
  let signedIn = $state<boolean | null>(null);
  let error = $state("");
  let stopListening: (() => void) | null = null;

  async function check() {
    try {
      signedIn = await youtubeSignedIn();
      error = "";
    } catch (e) {
      error = errorText(e);
    }
  }

  async function open(signIn: boolean) {
    stopListening?.();
    try {
      stopListening = await youtubeAccount(signIn, t(signIn ? "music.youtube.signIn" : "music.youtube.signOut"), () => {
        stopListening?.();
        stopListening = null;
        void check();
      });
    } catch (e) {
      error = errorText(e);
    }
  }

  onMount(() => {
    void check();
    return () => stopListening?.();
  });
</script>

<section class="account">
  <div class="label">{t("music.youtube.account")}</div>
  <div class="row">
    {#if signedIn !== null}
      <span class="state">{t(signedIn ? "music.youtube.signedIn" : "music.youtube.signedOut")}</span>
      <button class="btn" type="button" onclick={() => void open(!signedIn)}>
        {t(signedIn ? "music.youtube.signOut" : "music.youtube.signIn")}
      </button>
    {/if}
  </div>
  {#if error}<div class="errbox">{error}</div>{/if}
</section>

<style>
  /* The look of the ambience blocks above it in the Music settings. */
  .account {
    margin-bottom: 22px;
    padding-bottom: 18px;
    border-bottom: 1px solid var(--line);
  }
  .label {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.5px;
    color: var(--txt2);
    text-transform: uppercase;
    margin-bottom: 8px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .state {
    font-size: 12px;
    color: var(--muted);
  }
  .errbox {
    margin-top: 6px;
  }
</style>
