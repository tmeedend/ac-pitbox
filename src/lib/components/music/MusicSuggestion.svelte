<script lang="ts">
  // A music an imported file suggested here (§16.10): what it was, and the
  // ways to find it — the same Steam soundtrack on this machine in one click,
  // the link its owner gave, searches on the music services. It never plays:
  // the person picks a source of their own, or dismisses it.
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { t } from "$lib/i18n/index.svelte";
  import { steamSoundtracksOnce, type Soundtrack } from "$lib/music/music";
  import { hintTitle, safeLink, searchLinks, steamMatch, type MusicHint } from "$lib/music/hint";

  let {
    hint,
    onpick,
    ondismiss,
  }: {
    hint: MusicHint;
    onpick: (source: string) => void;
    ondismiss?: () => void;
  } = $props();

  let steam = $state<Soundtrack[]>([]);
  $effect(() => {
    if (!hint.steam) return;
    steamSoundtracksOnce()
      .then((list) => (steam = list))
      .catch((e) => console.warn("music: Steam soundtracks not listed", e));
  });

  const match = $derived(steamMatch(hint, steam));
  const link = $derived(safeLink(hint.link));
  const SERVICE_KEYS = {
    youtube: "music.hint.youtube",
    youtube_music: "music.hint.youtubeMusic",
    spotify: "music.hint.spotify",
    web: "music.hint.web",
  } as const;

  function go(url: string) {
    openUrl(url).catch((e) => console.error("openUrl", e));
  }
</script>

<div class="hint">
  <p class="what">
    <span class="lbl-key">{t("music.hint.suggested")}</span>
    <span class="title">{hintTitle(hint)}</span>
    <span class="kind mono">
      {hint.kind === "file" ? t("music.hint.track") : t("music.hint.folder", { count: hint.tracks ?? 0 })}
    </span>
  </p>
  <div class="ways">
    {#if match}
      <button class="btn btn-primary" type="button" onclick={() => onpick(match.path)}>
        {t("music.hint.useSteam", { name: match.name })}
      </button>
    {/if}
    {#if link}
      <button class="btn" type="button" onclick={() => go(link.url)}>{t("music.hint.openLink", { host: link.host })}</button>
    {/if}
    {#each searchLinks(hint) as s (s.service)}
      <button class="btn btn-ghost" type="button" onclick={() => go(s.url)}>{t(SERVICE_KEYS[s.service])}</button>
    {/each}
    {#if ondismiss}
      <button class="btn btn-ghost" type="button" onclick={ondismiss}>{t("music.hint.dismiss")}</button>
    {/if}
  </div>
</div>

<style>
  .hint {
    margin-top: 6px;
    border-left: 2px solid var(--line);
    padding-left: 10px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .what {
    margin: 0;
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 8px;
  }
  .title {
    font-size: 12px;
    color: var(--txt2);
  }
  .kind {
    font-size: 10px;
    color: var(--muted);
  }
  .ways {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .ways .btn {
    padding: 3px 9px;
    font-size: 11px;
  }
</style>
