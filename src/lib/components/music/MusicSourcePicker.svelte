<script lang="ts">
  // A music source picker (§16.8): one list — the default, the recent sources,
  // the Steam soundtracks —, Browse… for a folder, a file or a YouTube address
  // (§16.11), and ▶ to listen.
  // The same control on every line that takes a music: MENU and GRID, each
  // screen, each term of Classement.
  //
  // It only reports the choice (`onchange`); writing it is the caller's job —
  // the Music settings save on their button, Classement writes at once.
  import { open } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import ContextMenu from "$lib/components/ui/ContextMenu.svelte";
  import Modal from "$lib/components/ui/Modal.svelte";
  import { musicConfig, setMusicLink } from "$lib/music/context.svelte";
  import { safeLink } from "$lib/music/hint";
  import {
    listMusicTracks,
    listSteamSoundtracks,
    scanMusicSource,
    sourceName,
    trackName,
    type SourceInfo,
    type Soundtrack,
  } from "$lib/music/music";
  import { previewing, togglePreview } from "$lib/music/preview.svelte";
  import { formatTime, isYoutube, parseTime, parseYoutube, youtubeAddress } from "$lib/music/youtube";

  interface Props {
    /** The source chosen, `null` for the default. */
    value: string | null;
    /** What `null` means here: "Follows screen", "Menu ambience"… */
    defaultLabel: string;
    /** The source `null` plays, for ▶ — absent when the default has nothing
     * of its own to listen to (it follows another line). */
    defaultSource?: string | null;
    onchange: (source: string | null) => void;
    /** Volume of the preview, 0–1: the one being set, on the settings. */
    volume?: number;
    label?: string;
    /** The links being edited, where they are saved with a button (the Music
     * settings); absent, the shared `music.json` is written at once. */
    links?: Record<string, string>;
    onlink?: (source: string, url: string | null) => void;
  }
  let { value, defaultLabel, defaultSource = null, onchange, volume, label, links, onlink }: Props = $props();

  // The page to find the chosen source again (§16.10): it leaves with the
  // source's hint when the music is shared.
  let linking = $state<string | null>(null);
  const currentLink = $derived(value ? ((links ?? musicConfig()?.links ?? {})[value] ?? "") : "");
  const linkValid = $derived(linking === "" || safeLink(linking) !== null);
  function saveLink() {
    if (!value || linking === null || !linkValid) return;
    const url = linking.trim() || null;
    if (onlink) onlink(value, url);
    else setMusicLink(value, url).catch((e) => (error = errorText(e)));
    linking = null;
  }

  // The Steam soundtracks are read at the first opening of a list, once per
  // run (§16.7) — never at mount: a screen of twenty pickers would scan every
  // Steam library on arrival.
  let steam = $state<Soundtrack[] | null>(null);
  let steamAsked = false;
  function askSteam() {
    if (steamAsked) return;
    steamAsked = true;
    listSteamSoundtracks()
      .then((list) => (steam = list))
      .catch((e) => {
        steamAsked = false;
        console.warn("music: Steam soundtracks not listed", e);
      });
  }

  /** What a list shows of a source: its file or folder name, or for a
   * YouTube address, what it plays and from when to when. */
  function nameOf(source: string): string {
    const yt = isYoutube(source) ? parseYoutube(source) : null;
    if (!yt) return sourceName(source);
    const what = yt.video ? t("music.youtube.video", { id: yt.video }) : t("music.youtube.playlist", { id: yt.list ?? "" });
    if (!yt.start && !yt.end) return what;
    return t("music.youtube.part", {
      what,
      from: formatTime(yt.start ?? 0),
      to: yt.end ? formatTime(yt.end) : "…",
    });
  }

  const recent = $derived((musicConfig()?.recent_sources ?? []).filter((r) => r !== value));
  const inSteam = $derived(steam?.some((s) => s.path === value) ?? false);
  /** The whole name of the choice: a long file name is cut in the list. */
  const chosenName = $derived(
    value ? (steam?.find((s) => s.path === value)?.name ?? nameOf(value)) : defaultLabel,
  );

  let info = $state<SourceInfo | null>(null);
  $effect(() => {
    const source = value ?? defaultSource;
    info = null;
    // A YouTube address holds no file to count (§16.11).
    if (!source || isYoutube(source)) return;
    scanMusicSource(source)
      .then((i) => {
        if ((value ?? defaultSource) === source) info = i;
      })
      .catch((e) => console.warn("music: source not scanned", e));
  });

  let menu = $state<{ x: number; y: number } | null>(null);
  /** The tracks of the source, unfolded from its count (§16.8): picking one
   * makes it the source, played alone in a loop. */
  let tracks = $state<{ x: number; y: number; list: string[] } | null>(null);

  async function openTracks(button: HTMLElement) {
    const source = value ?? defaultSource;
    if (!source) return;
    const r = button.getBoundingClientRect();
    try {
      const list = await listMusicTracks(source);
      // Opened once the click is over, for the same reason as Browse… below.
      setTimeout(() => (tracks = { x: r.left, y: r.bottom + 2, list }));
    } catch (e) {
      error = errorText(e);
    }
  }
  let error = $state("");

  // A YouTube address being typed (§16.11), and the part of the video to
  // play: one chapter of a long video, in a loop. The times live in their
  // fields only — the address field holds the video or playlist alone, so a
  // time cleared is really gone.
  let ytEdit = $state<{ address: string; start: string; end: string } | null>(null);
  function openYoutube() {
    const yt = value && isYoutube(value) ? parseYoutube(value) : null;
    ytEdit = {
      address: yt ? youtubeAddress({ ...yt, start: null, end: null }) : "",
      start: yt?.start ? formatTime(yt.start) : "",
      end: yt?.end ? formatTime(yt.end) : "",
    };
  }
  const ytParsed = $derived(ytEdit ? parseYoutube(ytEdit.address) : null);
  const ytStart = $derived(ytEdit?.start.trim() ? parseTime(ytEdit.start) : null);
  const ytEnd = $derived(ytEdit?.end.trim() ? parseTime(ytEdit.end) : null);
  const ytTimesValid = $derived(
    !!ytEdit &&
      (!ytEdit.start.trim() || ytStart != null) &&
      (!ytEdit.end.trim() || ytEnd != null) &&
      (ytEnd == null || ytEnd > (ytStart ?? 0)),
  );
  /** A pasted address that carries a start (`t=`) fills the start field. */
  function pastedAddress(text: string) {
    if (!ytEdit) return;
    ytEdit.address = text;
    const start = parseYoutube(text)?.start;
    if (start && !ytEdit.start.trim()) ytEdit.start = formatTime(start);
  }
  function saveYoutube() {
    if (!ytEdit || !ytParsed || !ytTimesValid) return;
    const video = ytParsed.video != null;
    onchange(youtubeAddress({ ...ytParsed, start: video ? ytStart : null, end: video ? ytEnd : null }));
    ytEdit = null;
  }

  async function browse(directory: boolean) {
    const picked = await open({
      directory,
      multiple: false,
      defaultPath: value && !isYoutube(value) ? value : undefined,
      filters: directory ? undefined : [{ name: t("music.audioFiles"), extensions: ["mp3", "flac", "ogg", "wav"] }],
    });
    if (typeof picked === "string") onchange(picked);
  }

  const playable = $derived(value ?? defaultSource);
  const playingHere = $derived(playable != null && previewing() === playable);

  async function listen() {
    error = "";
    if (!playable) return;
    try {
      await togglePreview(playable, volume ?? musicConfig()?.music_volume ?? 0.45);
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

<div class="wrap">
<div class="picker">
  <select
    class="input"
    aria-label={label ?? defaultLabel}
    title={chosenName}
    value={value ?? ""}
    onfocus={askSteam}
    onpointerdown={askSteam}
    onchange={(e) => onchange(e.currentTarget.value || null)}
  >
    <option value="">{defaultLabel}</option>
    {#if value && !inSteam}
      <!-- The source chosen, shown by its name whether or not it is still in
           the recent list. -->
      <option {value} title={nameOf(value)}>{nameOf(value)}</option>
    {/if}
    {#if recent.length}
      <optgroup label={t("music.recent")}>
        {#each recent as r (r)}<option value={r} title={nameOf(r)}>{nameOf(r)}</option>{/each}
      </optgroup>
    {/if}
    {#if steam?.length}
      <optgroup label={t("music.steamSoundtracks")}>
        {#each steam as s (s.path)}<option value={s.path} title={s.name}>{s.name}</option>{/each}
      </optgroup>
    {/if}
  </select>
  <button
    class="btn"
    type="button"
    onclick={(e) => {
      const r = e.currentTarget.getBoundingClientRect();
      // After the click has finished bubbling: the menu closes on any click
      // outside it, and opened right away it caught the very click that
      // opened it — Browse… then seemed to do nothing (reported).
      setTimeout(() => (menu = { x: r.left, y: r.bottom + 2 }));
    }}>{t("pathfield.browse")}</button
  >
  <button
    class="btn play"
    type="button"
    title={t("music.preview")}
    aria-pressed={playingHere}
    disabled={!info?.track_count}
    onclick={listen}>{playingHere ? "■" : "▶"}</button
  >
  {#if info && !info.missing && !info.is_file && info.track_count > 1}
    <!-- A folder: its count unfolds its tracks, one of which can be picked
         on its own. A file is already one track, and stays a count. -->
    <button
      class="count mono"
      type="button"
      title={t("music.pickTrack")}
      aria-haspopup="menu"
      onclick={(e) => void openTracks(e.currentTarget)}
      >{t("music.trackCount", { count: info.track_count })} ▾</button
    >
  {:else if isYoutube(playable)}
    <span class="meta mono">{t("music.youtube.meta")}</span>
  {:else}
    <span class="meta mono" class:missing={info?.missing}>
      {#if info?.missing}{t("music.missing")}{:else if info}{t("music.trackCount", { count: info.track_count })}{/if}
    </span>
  {/if}
</div>
{#if error}<div class="errbox">{error}</div>{/if}
</div>

{#if tracks}
  <ContextMenu
    x={tracks.x}
    y={tracks.y}
    onclose={() => (tracks = null)}
    items={tracks.list.map((p) => ({ label: trackName(p), title: trackName(p), onclick: () => onchange(p) }))}
  />
{/if}

{#if menu}
  <ContextMenu
    x={menu.x}
    y={menu.y}
    onclose={() => (menu = null)}
    items={[
      { label: t("music.browseFolder"), onclick: () => void browse(true) },
      { label: t("music.browseFile"), onclick: () => void browse(false) },
      { label: t("music.youtube.pick"), onclick: openYoutube },
      // A YouTube address is its own link: nothing more to find it again by.
      ...(value && !isYoutube(value) ? [{ label: t("music.link.edit"), onclick: () => (linking = currentLink) }] : []),
    ]}
  />
{/if}

{#if ytEdit}
  <Modal title={t("music.youtube.title")} onclose={() => (ytEdit = null)} width="480px">
    <label class="link">
      <span class="lbl">{t("music.youtube.address")}</span>
      <input
        class="input mono"
        value={ytEdit.address}
        oninput={(e) => pastedAddress(e.currentTarget.value)}
        placeholder="https://www.youtube.com/watch?v=…"
      />
    </label>
    {#if ytEdit.address.trim() && !ytParsed}<p class="warnbox">{t("music.youtube.invalid")}</p>{/if}
    {#if ytParsed?.video}
      <div class="times">
        <label class="link">
          <span class="lbl">{t("music.youtube.start")}</span>
          <input class="input mono" bind:value={ytEdit.start} placeholder="0:00" />
        </label>
        <label class="link">
          <span class="lbl">{t("music.youtube.end")}</span>
          <input class="input mono" bind:value={ytEdit.end} placeholder="—" />
        </label>
      </div>
      {#if !ytTimesValid}<p class="warnbox">{t("music.youtube.badTime")}</p>{/if}
    {/if}
    {#snippet footer()}
      <button class="btn" type="button" onclick={() => (ytEdit = null)}>{t("common.cancel")}</button>
      <button class="btn btn-primary" type="button" disabled={!ytParsed || !ytTimesValid} onclick={saveYoutube}
        >{t("settings.save")}</button
      >
    {/snippet}
  </Modal>
{/if}

{#if linking !== null}
  <Modal title={t("music.link.title")} onclose={() => (linking = null)} width="480px">
    <label class="link">
      <span class="lbl">{t("music.link.label")}</span>
      <input class="input mono" bind:value={linking} placeholder="https://" />
    </label>
    {#if !linkValid}<p class="warnbox">{t("music.link.httpsOnly")}</p>{/if}
    {#snippet footer()}
      <button class="btn" type="button" onclick={() => (linking = null)}>{t("common.cancel")}</button>
      <button class="btn btn-primary" type="button" disabled={!linkValid} onclick={saveLink}>{t("settings.save")}</button>
    {/snippet}
  </Modal>
{/if}

<style>
  .wrap {
    min-width: 0;
  }
  .picker {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .picker select {
    flex: 0 1 280px;
    min-width: 0;
  }
  .play {
    flex: none;
    width: 38px;
    justify-content: center;
    padding: 8px 0;
  }
  .meta {
    font-size: 11px;
    color: var(--muted2);
    white-space: nowrap;
  }
  .meta.missing {
    color: var(--yellow);
  }
  /* A button, drawn as one: the count is where one looks for the tracks. */
  .count {
    flex: none;
    font-size: 11px;
    color: var(--txt2);
    background: none;
    border: 1px solid var(--line);
    border-radius: 2px;
    padding: 4px 8px;
    white-space: nowrap;
    cursor: pointer;
  }
  .count:hover {
    border-color: var(--faint2);
    color: var(--txt);
  }
  .count:focus-visible {
    outline: 2px solid var(--rosso);
    outline-offset: 2px;
  }
  .errbox {
    margin-top: 6px;
  }
  .link {
    display: flex;
    flex-direction: column;
  }
  .warnbox {
    margin: 8px 0 0;
  }
  .times {
    display: flex;
    gap: 12px;
    margin-top: 12px;
  }
  .times .link {
    flex: 1;
  }
</style>
