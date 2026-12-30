<script lang="ts">
  // The session just driven, shown when the game closes (RESULTAT§4). In
  // the place of the library, the session column beside it: not a modal —
  // going anywhere else closes it. What it says depends on the session
  // (`returnView.ts`); the replay and the screenshots are computed from its
  // times, never stored (RESULTAT§6).
  import { untrack } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { nav, requestSection } from "$lib/shell/nav.svelte";
  import { previewSrc } from "$lib/library/library";
  import { loadThumbnails } from "$lib/detail/thumbnails";
  import { CM_SETTLE_MS, keepReplay, launchReplay } from "$lib/detail/media";
  import { canStartSession, markStarting } from "$lib/launch/gameSession.svelte";
  import { LaunchSequence } from "$lib/launch/launchSequence.svelte";
  import { PAUSE_SESSION, pauseGridThumbs } from "$lib/gridthumbs/gridThumbs.svelte";
  import { openOnline } from "$lib/online/intent.svelte";
  import SteamPrompt from "$lib/components/launch/SteamPrompt.svelte";
  import Lightbox, { type LightboxItem } from "$lib/components/ui/Lightbox.svelte";
  import {
    launchAgain,
    sessionEdit,
    sessionMedia,
    sessionReturn,
    sessionView,
    type ReturnView,
    type SessionMedia,
  } from "$lib/results/results";
  import { fmtGap, fmtLap, returnContent, type LapLine } from "$lib/results/returnView";
  import { runLabel } from "$lib/weather/plans";
  import PlanBand from "$lib/components/weather/PlanBand.svelte";
  import ChampionshipReturn from "$lib/components/championship/ChampionshipReturn.svelte";
  import { FEATURE_CHAMPIONSHIPS } from "$lib/features";

  let view = $state<ReturnView | null>(null);
  let media = $state<SessionMedia>({ replay: null, screenshots: [] });
  let thumbs = $state<Record<string, string>>({});
  let lightboxIndex = $state<number | null>(null);
  let error = $state("");
  let keeping = $state(false);
  let kept = $state(false);
  let againButton = $state<HTMLButtonElement | null>(null);

  const content = $derived(returnContent(view?.result ?? null));
  /** The launch the game just closed, when it was a championship round's. */
  const championship = $derived(
    FEATURE_CHAMPIONSHIPS && nav.resultChampionship && nav.resultLaunch != null ? nav.resultLaunch : null,
  );
  const modeLabel = $derived(view ? t(`results.mode.${view.mode}`) : "");
  /** Which session is shown: the launch the game just closed, else a session
   * opened from the history (RESULTAT§7.4). */
  const key = $derived(
    nav.resultLaunch != null
      ? `l${nav.resultLaunch}`
      : nav.resultSession != null
        ? `s${nav.resultSession}`
        : null,
  );
  const combo = $derived(
    view
      ? [view.car_name ?? view.car_id, [view.track_name ?? view.track_id, view.track_layout].filter(Boolean).join(" · ")]
          .filter(Boolean)
          .join(" · ")
      : "",
  );

  async function load(k: string) {
    error = "";
    try {
      const id = Number(k.slice(1));
      const v = k.startsWith("l") ? await sessionReturn(id) : await sessionView(id);
      if (key !== k) return;
      view = v;
      if (v) void loadMedia(k, v);
    } catch (e) {
      error = errorText(e);
    }
  }

  async function loadMedia(k: string, v: ReturnView) {
    if (!v.car_id || !v.track_id) return;
    try {
      const m = await sessionMedia(v.car_id, v.track_id, v.started_at, v.ended_at ?? Date.now());
      if (key === k) media = m;
    } catch (e) {
      console.warn("session_media", e);
    }
  }

  $effect(() => {
    const k = key;
    if (k == null) return;
    untrack(() => {
      view = null;
      media = { replay: null, screenshots: [] };
      kept = false;
      void load(k);
    });
    // The replay lands as the game closes, and CM may rename it a few seconds
    // later: looked for again then, as the media tab does (§6.1). Not there
    // by then, no button and nothing said.
    const again = setTimeout(() => {
      const v = untrack(() => view);
      if (v) void loadMedia(k, v);
    }, CM_SETTLE_MS);
    return () => clearTimeout(again);
  });

  $effect(() => {
    const k = key;
    const paths = media.screenshots.map((s) => s.path);
    loadThumbnails(
      paths,
      () => key !== k,
      (path, src) => (thumbs = { ...thumbs, [path]: src }),
    );
  });

  // The main action has the focus: A on the controller is "Again".
  $effect(() => {
    if (view?.can_again && againButton) untrack(() => againButton?.focus());
  });

  const sequence = new LaunchSequence({
    canLaunch: () => !!view?.can_again,
    run: async () => {
      const id = view?.launch_id;
      if (id == null) return;
      error = "";
      // As every launch does (`launchSession`): the machine goes to the game.
      pauseGridThumbs(PAUSE_SESSION);
      try {
        await launchAgain(id);
        markStarting();
      } catch (e) {
        error = errorText(e);
      }
    },
  });

  /** Keeps the track and opens the car library. */
  function changeCar() {
    void requestSection("cars");
  }

  /** The session in the settings screen, by the saved sessions' path
   * (RESULTAT§8): what is missing is said in its yellow banner. */
  async function edit() {
    const id = view?.session_id;
    if (id == null) return;
    error = "";
    try {
      const loaded = await sessionEdit(id);
      if (!loaded) return;
      // Posed only once the screen is reached: a navigation refused (unsaved
      // settings) must not leave it waiting for the next visit.
      if (await requestSection("race")) nav.loadSession = loaded;
    } catch (e) {
      error = errorText(e);
    }
  }

  /** The server on the Online page, which asks for its password and says
   * when it no longer answers (RESULTAT§8). */
  function openServer() {
    const s = view?.server;
    if (s) void openOnline({ kind: "address", ip: s.ip, httpPort: s.http_port });
  }

  async function watchReplay() {
    if (!media.replay) return;
    error = "";
    try {
      await launchReplay(media.replay.path);
      markStarting();
    } catch (e) {
      error = errorText(e);
    }
  }

  async function keep() {
    const replay = media.replay;
    if (!replay || keeping) return;
    keeping = true;
    error = "";
    try {
      const path = await keepReplay(replay.path);
      media = { ...media, replay: { ...replay, path, autosave: false, file_name: path.split(/[\\/]/).pop() ?? path } };
      kept = true;
    } catch (e) {
      error = errorText(e);
    } finally {
      keeping = false;
    }
  }

  const lightboxItems = $derived<LightboxItem[]>(
    media.screenshots.map((s) => ({ src: previewSrc(s.path) ?? "", caption: s.file_name })),
  );

  /** The conditions in one line, when known (RESULTAT§7.4). */
  const conditions = $derived.by(() => {
    const c = view?.conditions;
    if (!c) return "";
    const hour =
      c.time_hours != null
        ? `${String(Math.floor(c.time_hours)).padStart(2, "0")}:${String(Math.round((c.time_hours % 1) * 60)).padStart(2, "0")}`
        : null;
    const run = c.weather_run;
    const label = run ? runLabel(run) : null;
    return [
      label ? ("text" in label ? label.text : t(label.key, label.values)) : c.weather,
      hour,
      c.ambient_c != null ? `${Math.round(c.ambient_c)} °C` : null,
      c.road_c != null ? t("results.road", { temp: Math.round(c.road_c) }) : null,
      c.track_state,
    ]
      .filter(Boolean)
      .join(" · ");
  });
  const when = $derived(view?.ended_at ? new Date(view.ended_at).toLocaleString() : "");
</script>

{#snippet details()}
  {#if view}
    <p class="combo">{combo}</p>
    <p class="when">{[when, conditions].filter(Boolean).join(" · ")}</p>
    <!-- What fell, slot by slot, when the session ran a schedule
         (METEO§12): the draw of a generated plan is shown here, after the
         race, and nowhere before it. -->
    {#if view.conditions?.weather_run?.kind === "schedule" && view.conditions.weather_run.slots.length > 0}
      <div class="fell"><PlanBand slots={view.conditions.weather_run.slots} timeline={[]} /></div>
    {/if}
  {/if}
{/snippet}

<div class="return" class:wide={championship != null}>
  {#if championship != null}
    <!-- The championship's screen in the place of the game's (CHAMP§14.4):
         the game's own classification is a Quick Drive's, under the livery
         names, with the race it ends a qualifying on (DISC§9.2). -->
    <ChampionshipReturn launchId={championship} fallback={modeLabel} {details} />
  {:else}
    <header class="head">
      <div>
        <h1 class="lbl-screen">{modeLabel}</h1>
        {@render details()}
      </div>
    </header>
  {/if}

  {#if error}
    <p class="errbox">{error}</p>
  {/if}

  {#if view}
    {#if championship != null}
      <!-- Nothing of the game's classification. -->
    {:else if content.kind === "race"}
      <table class="board">
        <tbody>
          {#each content.lines as line (line.standing.car)}
            <tr class:me={line.isPlayer} class:out={line.standing.dnf}>
              <td class="pos mono">{line.standing.position}</td>
              <td class="who">{line.standing.driver_name}</td>
              <td class="mono">{fmtLap(line.standing.best_lap_ms)}</td>
              <td class="mono gap">
                {#if line.standing.dnf}
                  {t("results.dnf")}
                {:else if line.gap && "laps" in line.gap}
                  {t("results.lapsDown", { count: line.gap.laps })}
                {:else if line.gap}
                  {fmtGap(line.gap.ms)}
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else if content.kind === "laps"}
      <div class="best">
        <span class="lbl">{t("results.bestLap")}</span>
        <span class="time mono">{fmtLap(content.bestMs)}</span>
        {#if view.new_best}
          <span class="pill pb">{t("results.newBest")}</span>
        {:else if view.previous_best_ms != null}
          <span class="mono vs" title={t("results.personalBest", { time: fmtLap(view.previous_best_ms) })}>
            {fmtGap(content.bestMs - view.previous_best_ms)}
          </span>
        {/if}
      </div>
      {@render lapList(content.laps)}
    {:else}
      <p class="quiet">
        {content.count > 0
          ? t("results.lineNoValidLap", { mode: modeLabel, count: content.count })
          : t("results.lineNoLap", { mode: modeLabel })}
      </p>
      {@render lapList(content.laps)}
    {/if}

    {#if media.screenshots.length > 0}
      <div class="shots">
        {#each media.screenshots as shot, i (shot.path)}
          <button class="shot" type="button" onclick={() => (lightboxIndex = i)} title={shot.file_name}>
            {#if thumbs[shot.path]}<img src={thumbs[shot.path]} alt="" />{/if}
          </button>
        {/each}
      </div>
    {/if}

    <div class="actions">
      {#if view.can_again}
        <button
          class="btn btn-primary"
          type="button"
          bind:this={againButton}
          disabled={!canStartSession() || sequence.launching}
          onclick={() => void sequence.launch()}>{t("results.again")}</button
        >
      {:else if view.kind === "online" && view.server}
        <!-- The password is not kept (RESULTAT§8): the Online page asks. -->
        <button class="btn btn-primary" type="button" onclick={openServer}>{t("results.openServer")}</button>
      {/if}
      <!-- A round is run again from the round, never from the session screen
           (CHAMP§14.4). -->
      {#if view.can_edit && championship == null}
        <button class="btn" type="button" onclick={() => void edit()}>{t("results.edit")}</button>
      {/if}
      <!-- Only on the return from the game: the column holds that session's
           track then. From the history it may hold another, and Edit is the
           way to change the car of an older session (RESULTAT§8). -->
      {#if view.kind === "session" && nav.resultLaunch != null}
        <button class="btn" type="button" onclick={changeCar}>{t("results.changeCar")}</button>
      {/if}
      {#if media.replay}
        <button class="btn" type="button" disabled={!canStartSession()} onclick={() => void watchReplay()}
          >{t("results.watchReplay")}</button
        >
        {#if media.replay.autosave}
          <button class="btn" type="button" disabled={keeping} onclick={() => void keep()}>{t("results.keep")}</button>
        {:else if kept}
          <span class="pill">{t("results.kept")}</span>
        {/if}
      {/if}
    </div>
  {/if}
</div>

{#snippet lapList(laps: LapLine[])}
  {#if laps.length > 0}
    <ol class="laps">
      {#each laps as lap (lap.number)}
        <li class:cut={lap.cut} class:top={lap.best}>
          <span class="n mono">{lap.number}</span>
          <span class="mono">{fmtLap(lap.time_ms)}</span>
          {#if lap.cut}<span class="cutmark">{t("results.cut")}</span>{/if}
        </li>
      {/each}
    </ol>
  {/if}
{/snippet}

{#if lightboxIndex !== null}
  <Lightbox items={lightboxItems} startIndex={lightboxIndex} onclose={() => (lightboxIndex = null)} />
{/if}
<SteamPrompt {sequence} />

<style>
  .fell {
    margin-top: 8px;
    max-width: 640px;
  }
  .return {
    display: flex;
    flex-direction: column;
    gap: 18px;
    max-width: 760px;
  }
  /* As wide as the season's own screen (CHAMP§14.2). */
  .return.wide {
    max-width: var(--champ-width);
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 12px;
  }
  .combo {
    color: var(--muted);
    margin: 4px 0 0;
  }
  .when {
    color: var(--faint);
    font-size: 12px;
    margin: 2px 0 0;
  }
  .board {
    border-collapse: collapse;
    width: 100%;
  }
  .board td {
    padding: 6px 10px;
    border-bottom: 1px solid var(--line);
  }
  .board tr.me td {
    color: var(--rosso);
    font-weight: 600;
  }
  .board tr.out td {
    color: var(--faint);
  }
  .board .pos {
    width: 2.5em;
    text-align: right;
  }
  .board .gap {
    text-align: right;
    color: var(--muted);
  }
  .best {
    display: flex;
    align-items: baseline;
    gap: 14px;
  }
  .best .time {
    font-size: 28px;
    font-weight: 600;
  }
  .best .vs {
    color: var(--muted);
  }
  .pill.pb {
    border-color: var(--rosso);
    color: var(--rosso);
  }
  .laps {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 4px 18px;
  }
  .laps li {
    display: flex;
    gap: 10px;
    align-items: baseline;
  }
  .laps .n {
    color: var(--faint);
    width: 2em;
    text-align: right;
  }
  .laps li.cut {
    color: var(--faint);
  }
  .laps li.top {
    color: var(--rosso);
    font-weight: 600;
  }
  .cutmark {
    font-size: 11px;
    color: var(--yellow);
  }
  .quiet {
    color: var(--muted);
  }
  .shots {
    display: flex;
    gap: 8px;
    overflow-x: auto;
  }
  .shot {
    flex: none;
    width: 160px;
    aspect-ratio: 16 / 9;
    padding: 0;
    border: 1px solid var(--line);
    background: var(--panel);
    cursor: pointer;
  }
  .shot img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: center;
  }
</style>
