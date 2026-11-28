<script lang="ts">
  // A round (CHAMP§14.3): its timeline and the launch button of each launch,
  // what keeps it from running, its weekend, its overrides of the season —
  // each one saying so — and what its sessions gave.
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { nav } from "$lib/shell/nav.svelte";
  import { goBackOr } from "$lib/shell/navHistory";
  import { LaunchSequence } from "$lib/launch/launchSequence.svelte";
  import { canStartSession } from "$lib/launch/gameSession.svelte";
  import { untrack } from "svelte";
  import { readRealWeather, type Round } from "$lib/championship/championship";
  import { currentReading, readingNeeded, runsRealWeather } from "$lib/championship/realWeather";
  import { moveRound, roundTag, setOverride } from "$lib/championship/edit";
  import { isMissingContent, issuesOfRound, missingContent } from "$lib/championship/missing";
  import { edit, opened } from "$lib/championship/open.svelte";
  import { issueKey } from "$lib/championship/labels";
  import { startLaunch } from "$lib/championship/run";
  import { afterShell, musicOf, sourcesOf } from "$lib/championship/music";
  import { reachRound } from "$lib/music/context.svelte";
  import { libraryVersion } from "$lib/library/libraryVersion.svelte";
  import { loadWeathers } from "$lib/championship/weatherNames.svelte";
  import SteamPrompt from "$lib/components/launch/SteamPrompt.svelte";
  import ConditionsEditor from "./ConditionsEditor.svelte";
  import RoundTimeline from "./RoundTimeline.svelte";
  import RoundFormat from "./RoundFormat.svelte";
  import RoundResults from "./RoundResults.svelte";

  let { roundId }: { roundId: string } = $props();

  $effect(() => void loadWeathers());

  const view = $derived(opened.view);
  const c = $derived(view?.championship ?? null);
  const index = $derived(c ? c.rounds.findIndex((r) => r.id === roundId) : -1);
  const round = $derived<Round | null>(c && index >= 0 ? c.rounds[index] : null);
  const status = $derived(view?.rounds.find((r) => r.round_id === roundId));
  const issues = $derived(view ? issuesOfRound(view.issues, roundId) : []);
  const blocked = $derived(issues.some((i) => i.severity === "blocking"));
  /** Missing content is listed once, on the championship (CHAMP§5.2): the
   * round only says how much of it concerns it. */
  const missing = $derived(missingContent(issues));
  const missingCount = $derived(missing.tracks.length + missing.layouts.length + missing.cars.length);
  // The missing real weather says why on its own line, below.
  const shown = $derived(issues.filter((i) => !isMissingContent(i) && i.code !== "real_weather_missing"));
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

  // The round's real weather (CHAMP§5.5), read as soon as a launch runs it
  // and the round has no reading of its track and date — then kept with the
  // round, never read again. `reading` is the attempt for one track and date.
  const realNeeded = $derived(c && round ? readingNeeded(c.settings.conditions.weather, round) : null);
  const realRuns = $derived(c && round ? runsRealWeather(c.settings.conditions.weather, round) : false);
  const realKept = $derived(round ? currentReading(round) : null);
  let reading = $state<{ key: string; error: string | null } | null>(null);
  $effect(() => {
    const key = realNeeded;
    if (!key) return;
    untrack(() => {
      if (reading?.key !== key) void readReal(key);
    });
  });

  async function readReal(key: string) {
    if (!round) return;
    const { track_id, track_layout, date } = round;
    reading = { key, error: null };
    try {
      const archive = await readRealWeather(track_id, track_layout, date ?? "");
      if (reading?.key !== key) return;
      await change((r) => (r.real_weather = archive));
    } catch (e) {
      if (reading?.key === key) reading = { key, error: errorText(e) };
    }
  }

  let launchLevel = $state<number | null>(null);
  let error = $state<string | null>(null);
  let pending = $state<number | null>(null);

  const sequence = new LaunchSequence({
    canLaunch: () => pending !== null && canStartSession(),
    run: async () => {
      if (!c || pending === null) return;
      try {
        error = null;
        await startLaunch(c.id, roundId, pending);
      } catch (e) {
        error = errorText(e);
      }
    },
  });

  function start(launch: number) {
    pending = launch;
    void sequence.launch();
  }

  function close() {
    void goBackOr(() => (nav.openPack = null));
  }

  function change(f: (r: Round) => void) {
    return edit((x) => {
      const r = x.rounds.find((y) => y.id === roundId);
      if (r) f(r);
    });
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

{#if view && c && round}
  <div class="screen">
    <header class="head">
      <h1 class="lbl-screen">
        <button class="crumb" type="button" onclick={() => (nav.openPack = null)}>{c.name}</button>
        <span class="sep">·</span>{roundTag(index)} · {round.name ?? track?.name ?? round.track_id}
      </h1>
      <div class="actions">
        <!-- To the round before or after: the screen follows, the calendar
             does not move. Reordering is in the Event block. -->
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
        <button class="btn btn-ghost" type="button" onclick={() => void remove()}>{t("championship.round.delete")}</button>
        <button class="btn" type="button" onclick={close}>{t("common.back")}</button>
      </div>
    </header>

    {#if error || opened.error}<p class="errbox">{error ?? opened.error}</p>{/if}

    <section class="blk">
      <div class="blk-h">
        <span class="blk-t">{t("championship.round.timeline")}</span>
        <span class="blk-n">{t("championship.card.launches", { count: round.launches.length })}</span>
      </div>
      <div class="blk-b">
        <RoundTimeline {view} {round} status={status} launching={sequence.launching} {blocked} onstart={start} />
        {#if realRuns}
          {#if realKept}
            <p class="note">{t("championship.round.realWeatherRead", { date: realKept.date })}</p>
          {:else if reading?.error}
            <p class="warnbox">
              {reading.error}
              <button class="link" type="button" onclick={() => realNeeded && void readReal(realNeeded)}>
                {t("championship.round.realWeatherRetry")}
              </button>
            </p>
          {:else}
            <p class="note">{t("championship.round.realWeatherReading", { date: round.date ?? "" })}</p>
          {/if}
        {/if}
        {#if missingCount > 0}
          <p class="warnbox">
            {t("championship.round.missingContent", { count: missingCount })}
            <button class="link" type="button" onclick={() => (nav.openPack = null)}>
              {t("championship.round.seeMissing")}
            </button>
          </p>
        {/if}
        {#each shown as i, k (k)}
          <p class={i.severity === "info" ? "note" : "warnbox"}>
            {#if i.launch != null && round.launches.length > 1}{t("championship.round.launchN", { n: i.launch + 1 })} · {/if}{t(
              issueKey(i),
              { subject: i.subject ?? "" },
            )}
          </p>
        {/each}
      </div>
    </section>

    <section class="blk">
      <div class="blk-h">
        <span class="blk-t">{t("championship.round.event")}</span>
      </div>
      <div class="blk-b row">
        <label class="cell">
          <span class="lbl">{t("championship.round.name")}</span>
          <input
            class="input"
            value={round.name ?? ""}
            placeholder={track?.name ?? round.track_id}
            onchange={(e) => void change((r) => (r.name = e.currentTarget.value.trim() || null))}
          />
        </label>
        <label class="cell">
          <span class="lbl">{t("championship.round.date")}</span>
          <input
            class="input"
            value={round.date ?? ""}
            onchange={(e) => void change((r) => (r.date = e.currentTarget.value.trim() || null))}
          />
        </label>
        <div class="cell">
          <span class="lbl">{t("championship.round.order")}</span>
          <span class="order">
            <button class="btn" type="button" disabled={index === 0} onclick={() => void edit((x) => moveRound(x, index, index - 1))}>
              {t("championship.round.moveEarlier")}
            </button>
            <button
              class="btn"
              type="button"
              disabled={index === c.rounds.length - 1}
              onclick={() => void edit((x) => moveRound(x, index, index + 1))}
            >
              {t("championship.round.moveLater")}
            </button>
          </span>
        </div>
        <div class="cell">
          <span class="lbl">{t("championship.calendar.track")}</span>
          <span class="mono track">{round.track_id}{#if round.track_layout} / {round.track_layout}{/if}</span>
        </div>
        {#if track && track.layouts.filter((l) => l.id).length > 1}
          <label class="cell">
            <span class="lbl">{t("championship.calendar.layout")}</span>
            <select
              class="input"
              value={round.track_layout ?? ""}
              onchange={(e) => void change((r) => (r.track_layout = e.currentTarget.value || null))}
            >
              {#each track.layouts as l (l.id)}<option value={l.id}>{l.name || l.id}</option>{/each}
            </select>
          </label>
        {/if}
      </div>
    </section>

    <section class="blk">
      <div class="blk-h">
        <span class="blk-t">{t("championship.round.conditions")}</span>
        {#if round.launches.length > 1}
          <select
            class="input level"
            value={launchLevel === null ? "" : String(launchLevel)}
            onchange={(e) => (launchLevel = e.currentTarget.value === "" ? null : Number(e.currentTarget.value))}
          >
            <option value="">{t("championship.round.wholeRound")}</option>
            {#each round.launches as _, li (li)}
              <option value={String(li)}>{t("championship.round.launchN", { n: li + 1 })}</option>
            {/each}
          </select>
        {/if}
      </div>
      <div class="blk-b">
        <ConditionsEditor
          season={c.settings.conditions}
          {round}
          launch={launchLevel === null ? null : (round.launches[launchLevel] ?? null)}
          onchange={(key, value) =>
            void change((r) => {
              const target = launchLevel === null ? r.overrides : r.launches[launchLevel].overrides;
              setOverride(target, key, value);
            })}
        />
      </div>
    </section>

    <RoundFormat {view} {round} />
    <RoundResults {view} {round} />
  </div>
  <SteamPrompt {sequence} />
{/if}

<style>
  .screen {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: 1180px;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
  }
  .actions {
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
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 14px 18px;
  }
  .cell {
    display: flex;
    flex-direction: column;
    min-width: 160px;
  }
  .track {
    font-size: 11px;
    color: var(--txt2);
    padding-top: 6px;
  }
  .level {
    width: auto;
  }
  .note {
    font-size: 10px;
    color: var(--muted);
  }
  .order {
    display: flex;
    gap: 6px;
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
