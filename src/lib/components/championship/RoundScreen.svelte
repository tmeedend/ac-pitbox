<script lang="ts">
  // A round (CHAMP§14.3): what it is — rank, date, track, weekend format — in
  // its header; its weekend as a strip, each session marked with where it
  // stands; the one action bar under it (CHAMP§14.4bis); what its sessions
  // gave, once one has run; then, side by side and in a few lines, what the
  // round is and the weather and conditions of the day picked — or of the
  // sessions to come.
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { onMount, untrack } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { nav } from "$lib/shell/nav.svelte";
  import { goBackOr } from "$lib/shell/navHistory";
  import { installedTracks, type Round } from "$lib/championship/championship";
  import { sessionDays, templateNamed } from "$lib/championship/edit";
  import { TEMPLATE_KEYS, issueKey, sessionLabel, weekdayLabel } from "$lib/championship/labels";
  import { isMissingContent, issuesOfRound, missingContent } from "$lib/championship/missing";
  import { afterShell, musicOf, sourcesOf } from "$lib/championship/music";
  import { edit, opened } from "$lib/championship/open.svelte";
  import { runsRealWeather } from "$lib/championship/realWeather";
  import { RoundPlay } from "$lib/championship/roundPlay.svelte";
  import { RoundScope } from "$lib/championship/roundScope.svelte";
  import { weekendTemplates } from "$lib/championship/templates.svelte";
  import { trackChoices } from "$lib/championship/trackChoice";
  import { loadWeathers } from "$lib/championship/weatherNames.svelte";
  import { daysUnread, sameSessions } from "$lib/championship/weekend";
  import type { ModCard } from "$lib/library/library";
  import { libraryVersion, onLibraryChange } from "$lib/library/libraryVersion.svelte";
  import { reachRound } from "$lib/music/context.svelte";
  import ContextMenu from "$lib/components/ui/ContextMenu.svelte";
  import SteamPrompt from "$lib/components/launch/SteamPrompt.svelte";
  import RoundActionBar from "./RoundActionBar.svelte";
  import RoundAgenda from "./RoundAgenda.svelte";
  import RoundConditions from "./RoundConditions.svelte";
  import RoundEvent from "./RoundEvent.svelte";
  import RoundResults from "./RoundResults.svelte";
  import RoundWeather from "./RoundWeather.svelte";
  import SkipRound from "./SkipRound.svelte";
  import WeekendDialog from "./WeekendDialog.svelte";

  let { roundId }: { roundId: string } = $props();

  $effect(() => void loadWeathers());

  /** What the round's track can be swapped for (CHAMP§5.2). */
  let tracks = $state<ModCard[]>([]);
  /** Until the list is read, the current track is not called missing. */
  let tracksRead = $state(false);
  function readTracks() {
    installedTracks()
      .then((list) => {
        tracks = list;
        tracksRead = true;
      })
      .catch((e) => console.warn("tracks not listed", e));
  }
  onMount(readTracks);
  // The track just imported joins the list without leaving the round.
  onLibraryChange(readTracks);

  const view = $derived(opened.view);
  const c = $derived(view?.championship ?? null);
  const index = $derived(c ? c.rounds.findIndex((r) => r.id === roundId) : -1);
  const round = $derived<Round | null>(c && index >= 0 ? c.rounds[index] : null);
  const status = $derived(view?.rounds.find((r) => r.round_id === roundId));
  // A session added, removed or another format shows at once in `round`, its
  // starts only once saved and read back, seconds later: until then a rank
  // would name another session. The weekend waits for its starts.
  const readWith = $derived.by(() => {
    void status;
    return untrack(() => round);
  });
  const waiting = $derived(!!round && !!readWith && !sameSessions(round.sessions, readWith.sessions));
  const weekend = $derived(waiting ? readWith : round);
  // Its settings wait for a session moved too: the next change is worked out
  // from the days the starts were read on, and would put it back.
  const moved = $derived(
    !!round && !!readWith && daysUnread(round.sessions, readWith.sessions, sessionDays(status?.launches ?? [])),
  );
  /** A round with a result keeps its sessions and its place (CHAMP§3.2). */
  const started = $derived(view?.locks.started_rounds.includes(roundId) ?? false);
  const shapeFrozen = $derived(started ? t("championship.frozen.round") : null);
  const issues = $derived(view ? issuesOfRound(view.issues, roundId) : []);
  const blocked = $derived(issues.some((i) => i.severity === "blocking"));
  /** Missing content is listed once, on the championship (CHAMP§5.2): the
   * round only says how much of it concerns it. */
  const missing = $derived(missingContent(issues));
  const missingCount = $derived(missing.tracks.length + missing.layouts.length + missing.cars.length);

  const trackOptions = $derived(trackChoices(tracks));
  const roundTrackLabel = $derived.by(() => {
    if (!round) return "";
    const known = trackOptions.find((o) => o.id === round.track_id);
    if (known) return known.label;
    // The track the season named, while it is not installed: shown for what
    // it is until another one is picked.
    return tracksRead ? `${round.track_id} — ${t("championship.card.trackMissing")}` : round.track_id;
  });
  // The missing real weather says why on its own line, below.
  // A note (`info`) asks for nothing: it stays off the screen (CHAMP§14.3).
  const shown = $derived(
    issues.filter((i) => i.severity !== "info" && !isMissingContent(i) && i.code !== "real_weather_missing"),
  );
  const track = $derived(round && view ? view.tracks[round.track_id] : undefined);

  // Race day's music (CHAMP§14.6), read again when the round or its
  // championship's music changes.
  $effect(() => {
    const music = c ? sourcesOf(c.settings.music) : null;
    const trackMusic = c ? (musicOf(c.settings.music).track_music ?? null) : null;
    const trackId = round?.track_id ?? null;
    const version = libraryVersion();
    if (!trackId) return;
    return afterShell(() => void reachRound(music, trackMusic, trackId, version));
  });

  /** What the weather and conditions blocks reach. */
  const scope = new RoundScope(() => (view && round ? { view, round, status } : null));
  const realRuns = $derived(c && round ? runsRealWeather(c.settings.conditions.weather, round, scope.runDays) : false);

  // Where the round stands and how a start leaves (CHAMP§14.4bis).
  const play = new RoundPlay(() =>
    view && c ? { championship: c.id, round: roundId, status, results: view.results } : null,
  );
  const bar = $derived(play.bar);
  const busy = $derived(play.busy);
  /** The session whose result is open below; `null`: the latest. */
  let shownResult = $state<number | null>(null);
  const hasResults = $derived(view?.standings.sessions.some((s) => s.round_id === roundId) ?? false);
  let weekendOpen = $state(false);

  let menu = $state<{ x: number; y: number } | null>(null);
  function openMenu(e: MouseEvent) {
    // Left to bubble, this very click would close the menu it opens.
    e.stopPropagation();
    const at = (e.currentTarget as HTMLElement).getBoundingClientRect();
    menu = { x: at.left, y: at.bottom + 4 };
  }

  // The weekend format (CHAMP§6.1), named in the header.
  const currentTemplate = $derived(round ? templateNamed(round.sessions, weekendTemplates(), view?.ruleset.recommended?.format) : null);

  /** The date with its weekday: the race's (CHAMP§6.3). */
  const raceDay = $derived(round ? weekdayLabel(round, 0, true) : null);

  function close() {
    void goBackOr(() => (nav.openPack = null));
  }

  async function remove() {
    if (!round) return;
    const ok = await confirm(t("championship.round.deleteConfirm"), {
      title: t("championship.round.delete"),
      kind: "warning",
    });
    if (!ok) return;
    await edit((x) => (x.rounds = x.rounds.filter((r) => r.id !== roundId)));
    nav.openPack = null;
  }
</script>

{#if view && c && round && weekend}
  <div class="screen">
    <header class="head">
      <div class="title">
        <h1 class="lbl-screen">
          <button class="crumb" type="button" onclick={() => (nav.openPack = null)}>{c.name}</button>
          <span class="sep">·</span>{round.name ?? track?.name ?? round.track_id}
        </h1>
        <p class="facts mono">
          {t("championship.season.roundOf", { n: index + 1, count: c.rounds.length })}
          {#if raceDay} · {raceDay}{/if}
          · {track?.name ?? roundTrackLabel}{#if round.track_layout && track && track.layouts.filter((l) => l.id).length > 1} · {track.layouts.find((l) => l.id === round.track_layout)?.name || round.track_layout}{/if}
          {#if currentTemplate} · {t(TEMPLATE_KEYS[currentTemplate])}{/if}
        </p>
      </div>
      <div class="actions">
        <!-- To the round before or after: the screen follows, the calendar
             does not move. -->
        <button
          class="btn btn-ghost"
          type="button"
          title={t("championship.round.previous")}
          disabled={index === 0}
          onclick={() => (nav.openPack = c.rounds[index - 1].id)}>←</button
        >
        <button
          class="btn btn-ghost"
          type="button"
          title={t("championship.round.nextRound")}
          disabled={index === c.rounds.length - 1}
          onclick={() => (nav.openPack = c.rounds[index + 1].id)}>→</button
        >
        <SkipRound {view} {round} disabled={busy || waiting} />
        <button class="btn btn-ghost" type="button" disabled={busy} onclick={() => (weekendOpen = true)}>
          {t("championship.roundFormat.open")}
        </button>
        <button
          class="btn btn-ghost"
          type="button"
          aria-haspopup="menu"
          title={t("championship.round.more")}
          aria-label={t("championship.round.more")}
          onclick={openMenu}>···</button
        >
        <button class="btn" type="button" onclick={close}>{t("common.back")}</button>
      </div>
    </header>

    {#if play.error || opened.error}<p class="errbox">{play.error ?? opened.error}</p>{/if}

    <RoundAgenda {view} round={weekend} {status} {bar} selected={scope.day} onselect={(d) => scope.pick(d)} onresult={(r) => (shownResult = r)} />

    <RoundActionBar
      {view}
      round={weekend}
      {status}
      {bar}
      disabled={busy || blocked || waiting}
      onstart={(from) => play.start(from)}
      onskip={(first) => play.skip(first)}
      onnext={index < c.rounds.length - 1 ? () => (nav.openPack = c.rounds[index + 1].id) : undefined}
    />

    {#if missingCount > 0}
      <p class="warnbox">
        {t("championship.round.missingContent", { count: missingCount })}
        <button class="link" type="button" onclick={() => (nav.openPack = null)}>
          {t("championship.round.seeMissing")}
        </button>
      </p>
    {/if}
    {#each shown as i, k (k)}
      {@const at = i.session != null ? round.sessions[i.session] : undefined}
      <p class="warnbox">
        {#if at && i.session != null}{sessionLabel(view, round, i.session, at.kind)}{" · "}{/if}{t(issueKey(i), {
          subject: i.subject ?? "",
        })}
      </p>
    {/each}

    {#if hasResults}<RoundResults {view} {round} bind:shown={shownResult} disabled={busy} />{/if}

    {#key roundId}
      <div class="blocks">
        <RoundEvent {view} {round} {tracks} trackLabel={roundTrackLabel} {realRuns} frozen={shapeFrozen} />
        <RoundWeather {view} {round} {status} {scope} {realRuns} />
        <RoundConditions {view} {round} {scope} />
      </div>
    {/key}
  </div>
  <SteamPrompt sequence={play.sequence} />
  {#if weekendOpen}
    <WeekendDialog {view} round={weekend} {status} {bar} waiting={waiting || moved} onclose={() => (weekendOpen = false)} />
  {/if}
  {#if menu}
    <!-- A round with a result keeps its place (CHAMP§3.2). -->
    <ContextMenu
      x={menu.x}
      y={menu.y}
      onclose={() => (menu = null)}
      items={[
        {
          label: t("championship.round.delete"),
          danger: true,
          disabled: !!shapeFrozen,
          title: shapeFrozen ?? undefined,
          onclick: () => void remove(),
        },
      ]}
    />
  {/if}
{/if}

<style>
  .screen {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: var(--champ-width);
  }
  .title {
    min-width: 0;
  }
  .facts {
    margin: 4px 0 0;
    font-size: 11px;
    color: var(--muted);
  }
  .blocks {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
  }
  .actions {
    flex-shrink: 0;
    white-space: nowrap;
    display: flex;
    gap: 6px;
  }
  .crumb {
    background: none;
    border: none;
    padding: 0;
    font: inherit;
    color: var(--muted);
    cursor: pointer;
  }
  .crumb:hover {
    color: var(--txt);
  }
  .sep {
    color: var(--faint);
    margin: 0 8px;
  }
  .link {
    background: none;
    border: none;
    padding: 0 0 0 6px;
    font: inherit;
    color: inherit;
    text-decoration: underline;
    cursor: pointer;
  }
  .errbox,
  .warnbox {
    margin: 8px 0 0;
  }
</style>
