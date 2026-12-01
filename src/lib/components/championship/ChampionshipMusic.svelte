<script lang="ts">
  // A championship's music (CHAMP§14.6): a source per moment — season, race
  // day, result, title —, each following the settings until one is chosen,
  // and the choice of the track's music during rounds. Shown only where the
  // music assignments and the user's own music are on (§16.4).
  import { onDestroy } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { FEATURE_MUSIC_ASSIGNMENTS } from "$lib/features";
  import { loadMusicConfig, musicConfig, ownMusicOn } from "$lib/music/context.svelte";
  import { stopPreview } from "$lib/music/preview.svelte";
  import { CHAMPIONSHIP_MOMENTS, type ChampionshipMoment } from "$lib/music/resolve";
  import type { Championship } from "$lib/championship/championship";
  import { musicOf, withMoment, withoutHint } from "$lib/championship/music";
  import { edit } from "$lib/championship/open.svelte";
  import MusicSourcePicker from "$lib/components/music/MusicSourcePicker.svelte";
  import MusicSuggestion from "$lib/components/music/MusicSuggestion.svelte";

  let { championship }: { championship: Championship } = $props();

  void loadMusicConfig();
  onDestroy(() => void stopPreview());

  const music = $derived(musicOf(championship.settings.music));

  const LABEL: Record<ChampionshipMoment, string> = {
    season: "music.championship.season",
    race_day: "music.championship.raceDay",
    result: "music.championship.result",
    title: "music.championship.title",
  };

  function set(change: (raw: unknown) => unknown) {
    void edit((x) => (x.settings.music = change(x.settings.music)));
  }

  const trackDefault = $derived(musicConfig()?.championship_track_music ?? false);
  const trackValue = $derived(music.track_music == null ? "" : music.track_music ? "on" : "off");
</script>

{#if FEATURE_MUSIC_ASSIGNMENTS && ownMusicOn()}
  <section class="blk card">
    <div class="blk-h"><span class="blk-t">{t("music.label")}</span></div>
    <div class="blk-b grid">
      {#each CHAMPIONSHIP_MOMENTS as m (m)}
        {@const slot = music[m]}
        <span class="name">{t(LABEL[m])}</span>
        <div>
          <MusicSourcePicker
            value={slot?.source ?? null}
            defaultLabel={t("music.championship.followsSettings")}
            label={t(LABEL[m])}
            onchange={(s) => set((raw) => withMoment(raw, m, s))}
          />
          {#if !slot?.source && slot?.hint}
            <MusicSuggestion
              hint={slot.hint}
              onpick={(s) => set((raw) => withMoment(raw, m, s))}
              ondismiss={() => set((raw) => withoutHint(raw, m))}
            />
          {/if}
        </div>
      {/each}
      <span class="name">{t("music.championship.trackMusicShort")}</span>
      <select
        class="input track"
        value={trackValue}
        onchange={(e) => {
          const v = e.currentTarget.value;
          set((raw) => ({ ...musicOf(raw), track_music: v === "" ? null : v === "on" }));
        }}
      >
        <option value="">
          {t("music.championship.asSettings", { value: trackDefault ? t("music.championship.yes") : t("music.championship.no") })}
        </option>
        <option value="on">{t("music.championship.yes")}</option>
        <option value="off">{t("music.championship.no")}</option>
      </select>
    </div>
  </section>
{/if}

<style>
  /* A card in the season tab's grid, which carries the spacing. */
  .card {
    margin-bottom: 0;
  }
  .grid {
    display: grid;
    grid-template-columns: minmax(110px, max-content) minmax(0, 1fr);
    align-items: center;
    gap: 8px 16px;
  }
  .name {
    font-size: 12px;
    color: var(--txt2);
  }
  .track {
    width: auto;
    justify-self: start;
  }
</style>
