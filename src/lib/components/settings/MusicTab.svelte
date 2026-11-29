<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import {
    getMusicConfig,
    getDefaultMusicFolders,
    emptyMusicConfig,
    type MusicConfig,
    type DefaultMusicFolders,
    type PlayMode,
  } from "$lib/music/music";
  import { saveMusicSettings, withoutSuggestion } from "$lib/music/context.svelte";
  import { stopPreview } from "$lib/music/preview.svelte";
  import {
    CHAMPIONSHIP_MOMENTS,
    momentKey,
    SCREEN_KEYS,
    withAssignment,
    withRecent,
    type ChampionshipMoment,
    type ScreenKey,
    type Taxonomy,
  } from "$lib/music/resolve";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import Slider from "$lib/components/ui/Slider.svelte";
  import MusicSourcePicker from "$lib/components/music/MusicSourcePicker.svelte";
  import MusicAssignments from "$lib/components/music/MusicAssignments.svelte";
  import MusicSuggestion from "$lib/components/music/MusicSuggestion.svelte";
  import YoutubeAccount from "$lib/components/music/YoutubeAccount.svelte";
  import { FEATURE_CHAMPIONSHIPS, FEATURE_MUSIC_ASSIGNMENTS } from "$lib/features";

  // Fichier séparé de AppConfig (music.json, §16.1). Like every setting but
  // three (§11), what changes here is written at once — music per screen and
  // removing an orphan included — through the chain the lines of Classement
  // use too (`saveMusicSettings`).
  let config = $state<MusicConfig>(emptyMusicConfig());
  let defaults = $state<DefaultMusicFolders>({ menu: "", grid: "" });
  let error = $state("");
  /** The file as last sent, serialised: `null` until it is read, so the
   * defaults shown meanwhile are never written over the user's file. */
  let written: string | null = null;
  let timer: ReturnType<typeof setTimeout> | null = null;

  onMount(async () => {
    try {
      const [cfg, def] = await Promise.all([getMusicConfig(), getDefaultMusicFolders()]);
      config = cfg;
      written = JSON.stringify(cfg);
      defaults = def;
    } catch (e) {
      error = errorText(e);
    }
  });

  function flush() {
    if (timer) clearTimeout(timer);
    timer = null;
    const now = JSON.stringify(config);
    if (written === null || now === written) return;
    written = now;
    saveMusicSettings(config).then(
      () => (error = ""),
      (e) => (error = errorText(e)),
    );
  }

  // Debounced: a slider sends a value per pixel, and each write rewrites the
  // whole file and restarts the engine's config. Every field is read before
  // any early exit, so the effect follows all of them (CLAUDE.md, `$effect`).
  $effect(() => {
    JSON.stringify(config);
    if (timer) clearTimeout(timer);
    timer = setTimeout(flush, 400);
  });

  onDestroy(() => {
    // Leaving the tab mid-debounce must not lose the last move.
    flush();
    void stopPreview();
  });

  const MODES: { value: PlayMode; key: string }[] = [
    { value: "off", key: "music.modeOff" },
    { value: "big_picture", key: "music.modeBigPicture" },
    { value: "always", key: "music.modeAlways" },
  ];

  /** The label of each screen: the rail's where it has one. */
  const SCREEN_LABEL: Record<ScreenKey, string> = {
    cars: "rules.tabCars",
    tracks: "rules.tabTracks",
    driver: "driver.title",
    online: "nav.online",
    apps: "nav.apps",
    others: "nav.others",
    sorting: "nav.sorting",
    files: "nav.files",
    settings: "nav.settings",
    about: "nav.about",
    championships: "nav.championships",
  };

  /** The championships' screen only where championships exist (`features.ts`). */
  const screens = $derived(SCREEN_KEYS.filter((k) => k !== "championships" || FEATURE_CHAMPIONSHIPS));

  /** The default of every championship, by moment (CHAMP§14.6), and what it
   * falls back on when left empty. */
  const MOMENT_LABEL: Record<ChampionshipMoment, { label: string; fallback: string }> = {
    season: { label: "music.championship.season", fallback: "music.championship.seasonDefault" },
    race_day: { label: "music.championship.raceDay", fallback: "music.championship.raceDayDefault" },
    result: { label: "music.championship.result", fallback: "music.championship.resultDefault" },
    title: { label: "music.championship.title", fallback: "music.championship.titleDefault" },
  };

  function setLink(source: string, url: string | null) {
    const links = { ...config.links };
    if (url) links[source] = url;
    else delete links[source];
    config.links = links;
  }

  function pickBase(which: "menu_folder" | "grid_folder", source: string | null) {
    config[which] = source;
    if (source) {
      config.recent_sources = withRecent(config.recent_sources, source);
      config.suggestions = { ...config.suggestions, [which === "menu_folder" ? "menu" : "grid"]: null };
    }
  }

  function pickScreen(key: string, source: string | null) {
    config.assignments = withAssignment(config.assignments, "screen", key, source);
    if (source) {
      config.recent_sources = withRecent(config.recent_sources, source);
      config.suggestions = withoutSuggestion(config.suggestions, "screen", key);
    }
  }

  function removeAssignment(taxonomy: Taxonomy, id: string) {
    config.assignments = withAssignment(config.assignments, taxonomy, id, null);
  }

  function fmtSeconds(ms: number): string {
    return (ms / 1000).toFixed(1).replace(".", ",");
  }
  function pct(v: number): number {
    return Math.round(v * 100);
  }
</script>

<section class="lang-section">
  <label>
    <span>{t("music.playMode")}</span>
    <select class="input" bind:value={config.play_mode}>
      {#each MODES as m (m.value)}<option value={m.value}>{t(m.key)}</option>{/each}
    </select>
  </label>
</section>

<section class="lang-section">
  <label class="check">
    <input type="checkbox" bind:checked={config.use_custom_folders} />
    <span>{t("music.useCustomFolders")}</span>
  </label>
  <p class="hint">{t("music.useCustomFoldersHint")}</p>
</section>

{#if config.use_custom_folders}
  <section class="folder-block">
    <div class="label">{t("music.menuAmbience")}</div>
    <MusicSourcePicker
      value={config.menu_folder}
      defaultLabel={t("music.defaultFolder")}
      defaultSource={defaults.menu}
      volume={config.music_volume}
      label={t("music.menuAmbience")}
      links={config.links}
      onlink={setLink}
      onchange={(s) => pickBase("menu_folder", s)}
    />
    {#if !config.menu_folder && config.suggestions?.menu}
      <MusicSuggestion
        hint={config.suggestions.menu}
        onpick={(s) => pickBase("menu_folder", s)}
        ondismiss={() => (config.suggestions = { ...config.suggestions, menu: null })}
      />
    {/if}
  </section>

  <section class="folder-block">
    <div class="label">{t("music.gridAmbience")}</div>
    <MusicSourcePicker
      value={config.grid_folder}
      defaultLabel={t("music.defaultFolder")}
      defaultSource={defaults.grid}
      volume={config.music_volume}
      label={t("music.gridAmbience")}
      links={config.links}
      onlink={setLink}
      onchange={(s) => pickBase("grid_folder", s)}
    />
    {#if !config.grid_folder && config.suggestions?.grid}
      <MusicSuggestion
        hint={config.suggestions.grid}
        onpick={(s) => pickBase("grid_folder", s)}
        ondismiss={() => (config.suggestions = { ...config.suggestions, grid: null })}
      />
    {/if}
  </section>

  <!-- Who YouTube sources play as (§16.11). -->
  <YoutubeAccount />
{/if}

<section class="lang-section">
  <label class="check">
    <input type="checkbox" bind:checked={config.shuffle} />
    <span>{t("music.shuffle")}</span>
  </label>
</section>

<section class="lang-section">
  <label class="check">
    <input type="checkbox" bind:checked={config.show_now_playing} />
    <span>{t("music.showNowPlaying")}</span>
  </label>
</section>

<section class="lang-section">
  <Slider
    label={t("music.volume")}
    value={pct(config.music_volume)}
    min={0}
    max={100}
    display="{pct(config.music_volume)}%"
    oninput={(v) => (config.music_volume = v / 100)}
  />
</section>

<section class="lang-section">
  <Slider
    label={t("music.crossfade")}
    value={config.crossfade_ms}
    min={500}
    max={6000}
    step={250}
    display="{fmtSeconds(config.crossfade_ms)} s"
    oninput={(v) => (config.crossfade_ms = v)}
  />
</section>

{#if FEATURE_MUSIC_ASSIGNMENTS && config.use_custom_folders}
  <section class="blk">
    <div class="blk-h"><span class="blk-t">{t("music.byScreen")}</span></div>
    <div class="blk-b screens">
      {#each screens as key (key)}
        <span class="screen">{t(SCREEN_LABEL[key])}</span>
        <div>
          <MusicSourcePicker
            value={config.assignments.screen[key] ?? null}
            defaultLabel={t("music.menuAmbience")}
            volume={config.music_volume}
            label={t(SCREEN_LABEL[key])}
            links={config.links}
            onlink={setLink}
            onchange={(s) => pickScreen(key, s)}
          />
          {@render suggestion(key)}
        </div>
      {/each}
    </div>
  </section>
  {#if FEATURE_CHAMPIONSHIPS}
    <section class="blk">
      <div class="blk-h"><span class="blk-t">{t("music.championship.group")}</span></div>
      <div class="blk-b screens">
        {#each CHAMPIONSHIP_MOMENTS as m (m)}
          {@const key = momentKey(m)}
          <span class="screen">{t(MOMENT_LABEL[m].label)}</span>
          <div>
            <MusicSourcePicker
              value={config.assignments.screen[key] ?? null}
              defaultLabel={t(MOMENT_LABEL[m].fallback)}
              volume={config.music_volume}
              label={t(MOMENT_LABEL[m].label)}
              links={config.links}
              onlink={setLink}
              onchange={(s) => pickScreen(key, s)}
            />
            {@render suggestion(key)}
          </div>
        {/each}
      </div>
      <div class="blk-b">
        <label class="check">
          <input type="checkbox" bind:checked={config.championship_track_music} />
          <span>{t("music.championship.trackMusic")}</span>
        </label>
      </div>
    </section>
  {/if}

  <section class="blk">
    <div class="blk-h"><span class="blk-t">{t("music.assignments")}</span></div>
    <div class="blk-b">
      <MusicAssignments assignments={config.assignments} onremove={removeAssignment} />
    </div>
  </section>
{/if}

{#snippet suggestion(key: string)}
  {@const hint = config.assignments.screen[key] ? null : config.suggestions?.screen?.[key]}
  {#if hint}
    <MusicSuggestion
      {hint}
      onpick={(s) => pickScreen(key, s)}
      ondismiss={() => (config.suggestions = withoutSuggestion(config.suggestions, "screen", key))}
    />
  {/if}
{/snippet}

{#if error}<div class="errbox">{error}</div>{/if}

<style>
  /* Repris de Settings.svelte : le CSS Svelte est scopé par composant, ces
     classes ne traversent pas depuis l'écran parent (§ conventions projet). */
  .lang-section {
    margin-bottom: 22px;
    padding-bottom: 18px;
    border-bottom: 1px solid var(--line);
  }
  .lang-section label {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
    color: var(--txt2);
    max-width: 340px;
  }
  .lang-section label.check {
    flex-direction: row;
    align-items: center;
    gap: 8px;
    max-width: none;
    cursor: pointer;
  }
  .folder-block {
    margin-bottom: 22px;
    padding-bottom: 18px;
    border-bottom: 1px solid var(--line);
  }
  .folder-block .label {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.5px;
    color: var(--txt2);
    text-transform: uppercase;
    margin-bottom: 8px;
  }
  .screens {
    display: grid;
    grid-template-columns: minmax(90px, max-content) minmax(0, 1fr);
    align-items: center;
    gap: 8px 16px;
  }
  .screen {
    font-size: 12px;
    color: var(--txt2);
  }
  .hint {
    margin-top: 8px;
    font-size: 11px;
    color: var(--faint);
  }

  .errbox {
    margin: 12px 0;
  }
</style>
