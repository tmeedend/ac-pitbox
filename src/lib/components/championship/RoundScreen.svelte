<script lang="ts">
  // A round (CHAMP§14.3): what it is — rank, date, track, weekend format — in
  // its header; its weekend as a strip, each session marked with where it
  // stands; the one action bar under it (CHAMP§14.4bis); then what its
  // sessions gave on the left, and on the right what the round is and the
  // weather and conditions of the day picked — or of the sessions to come —,
  // each value saying where it comes from.
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { nav } from "$lib/shell/nav.svelte";
  import { goBackOr } from "$lib/shell/navHistory";
  import { onMount, untrack } from "svelte";
  import {
    installedTracks,
    readRealWeather,
    type Round,
  } from "$lib/championship/championship";
  import type { ModCard } from "$lib/library/library";
  import { dayReading, readingNeeded, runsRealWeather } from "$lib/championship/realWeather";
  import {
    readCondition,
    roundTag,
    setOverride,
    setRoundDate,
    setRoundTrack,
    templateOf,
  } from "$lib/championship/edit";
  import type { ConditionKey } from "$lib/championship/edit";
  import type { ConditionOverrides, TeammateQualifying, WeatherChoice } from "$lib/championship/championship";
  import { archiveHourAt } from "$lib/weather/pastDay";
  import { weatherTrackPlace } from "$lib/weather/weather";
  import { isNoPosition } from "$lib/detail/trackPosition";
  import { placeTrack } from "$lib/detail/positionRequest.svelte";
  import DateInput from "$lib/components/ui/DateInput.svelte";
  import SuggestInput from "$lib/components/ui/SuggestInput.svelte";
  import { trackChoices } from "$lib/championship/trackChoice";
  import WeatherChoiceEditor from "./WeatherChoiceEditor.svelte";

  import WeatherLengthField from "$lib/components/weather/WeatherLengthField.svelte";
  import { isMissingContent, issuesOfRound, missingContent } from "$lib/championship/missing";
  import { edit, opened } from "$lib/championship/open.svelte";
  import { TEMPLATE_KEYS, eventName, issueKey, sessionLabel, weekdayLabel } from "$lib/championship/labels";
  import { afterShell, musicOf, sourcesOf } from "$lib/championship/music";
  import { reachRound } from "$lib/music/context.svelte";
  import { libraryVersion, onLibraryChange } from "$lib/library/libraryVersion.svelte";
  import { loadWeathers, weatherName, weathers } from "$lib/championship/weatherNames.svelte";
  import SteamPrompt from "$lib/components/launch/SteamPrompt.svelte";
  import ConditionsEditor from "./ConditionsEditor.svelte";
  import { weekendTemplates } from "$lib/championship/templates.svelte";
  import RoundAgenda from "./RoundAgenda.svelte";
  import RoundResults from "./RoundResults.svelte";
  import RoundActionBar from "./RoundActionBar.svelte";
  import RoundFormatDialog from "./RoundFormatDialog.svelte";
  import Frozen from "./Frozen.svelte";
  import LoadingState from "$lib/components/ui/LoadingState.svelte";
  import { RoundPlay } from "$lib/championship/roundPlay.svelte";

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
  const FACTORS = [0.5, 1, 1.3, 1.6, 2, 3];
  /** DISC§4.2: the usual factors, and the round's own when the AI connector set another. */
  const factorChoices = (own: number | null | undefined) =>
    own == null || FACTORS.includes(own) ? FACTORS : [...FACTORS, own].sort((x, y) => x - y);
  const status = $derived(view?.rounds.find((r) => r.round_id === roundId));
  /** A round with a result keeps its sessions and its place (CHAMP§3.2). */
  const started = $derived(view?.locks.started_rounds.includes(roundId) ?? false);
  const shapeFrozen = $derived(started ? t("championship.frozen.round") : null);
  const issues = $derived(view ? issuesOfRound(view.issues, roundId) : []);
  const blocked = $derived(issues.some((i) => i.severity === "blocking"));
  /** Missing content is listed once, on the championship (CHAMP§5.2): the
   * round only says how much of it concerns it. */
  const missing = $derived(missingContent(issues));
  const missingCount = $derived(missing.tracks.length + missing.layouts.length + missing.cars.length);

  // The track field: the round's track, or what is being typed to find another.
  const trackOptions = $derived(trackChoices(tracks));
  let trackQuery = $state<string | null>(null);
  const roundTrackLabel = $derived.by(() => {
    if (!round) return "";
    const known = trackOptions.find((o) => o.id === round.track_id);
    if (known) return known.label;
    // The track the season named, while it is not installed: shown for what
    // it is until another one is picked.
    return tracksRead ? `${round.track_id} — ${t("championship.card.trackMissing")}` : round.track_id;
  });
  function typeTrack(text: string) {
    const picked = trackOptions.find((o) => o.label === text);
    if (!picked) {
      trackQuery = text;
      return;
    }
    trackQuery = null;
    if (picked.id === round?.track_id) return;
    const layouts = tracks.find((m) => m.id_interne === picked.id)?.layouts ?? [];
    void change((r) => setRoundTrack(r, picked.id, layouts));
  }
  /** Leaving the field without picking puts the round's track back. */
  function leaveTrack(e: FocusEvent) {
    const into = e.relatedTarget;
    if (into instanceof Node && (e.currentTarget as HTMLElement).contains(into)) return;
    trackQuery = null;
  }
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

  /** The days the round runs on, as the backend deduced its starts
   * (CHAMP§6); race day alone until it has answered. */
  const runDays = $derived.by(() => {
    const days = [...new Set((status?.launches ?? []).map((l) => l.day))];
    return days.length ? days : [0];
  });
  const firstDay = $derived(Math.min(0, ...runDays));

  // The round's real weather (CHAMP§5.5), read as soon as a day runs it and
  // the round has no reading of its track and date — then kept with the
  // round, never read again. `reading` is the attempt for one track and date.
  const realNeeded = $derived(c && round ? readingNeeded(c.settings.conditions.weather, round, runDays) : null);
  const realRuns = $derived(c && round ? runsRealWeather(c.settings.conditions.weather, round, runDays) : false);
  let reading = $state<{ key: string; error: string | null; nowhere?: boolean } | null>(null);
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
      const archive = await readRealWeather(track_id, track_layout, date ?? "", -firstDay);
      if (reading?.key !== key) return;
      await change((r) => (r.real_weather = archive));
    } catch (e) {
      if (reading?.key === key) reading = { key, error: errorText(e), nowhere: isNoPosition(e) };
    }
  }

  /** The day the weather and conditions blocks edit; `null` for the whole
   * weekend. Forgotten on another round, or when the day no longer runs. */
  let picked = $state<{ round: string; day: number } | null>(null);
  const dayLevel = $derived(picked && picked.round === roundId && runDays.includes(picked.day) ? picked.day : null);
  function pick(day: number | null) {
    picked = day === null ? null : { round: roundId, day };
  }
  /** The starts the detail concerns: the day's, or all of them. */
  const scoped = $derived((status?.launches ?? []).filter((l) => dayLevel === null || l.day === dayLevel));
  /** The kept reading, seen from the edited day — race day's for the whole
   * weekend (CHAMP§6.3). */
  const realKept = $derived(round ? dayReading(round, firstDay, dayLevel ?? 0) : null);
  const dayEdited = $derived(round && dayLevel !== null ? (round.days[String(dayLevel)] ?? {}) : null);
  const level = $derived(dayLevel === null ? "round" : "day");
  /** What the weather and conditions blocks reach: the day picked, the
   * sessions to come once the round is under way, or the whole weekend. */
  const scopeLabel = $derived(
    round && dayLevel !== null
      ? (weekdayLabel(round, dayLevel, true) ?? t("championship.agenda.dayOffset", { n: dayLevel }))
      : t(started ? "championship.round.sessionsToCome" : "championship.round.wholeWeekend"),
  );

  /** The days whose every start ran or was passed: their conditions stay
   * those they ran with (CHAMP§3.2). */
  const daysRun = $derived(
    runDays.filter((d) => (status?.launches ?? []).filter((l) => l.day === d).every((l) => l.run || l.passed)),
  );
  /** Everything ran, or the day picked did: the blocks are read-only. */
  const conditionsFixed = $derived(status?.state === "run" || (dayLevel !== null && daysRun.includes(dayLevel)));

  function setCondition<K extends ConditionKey>(key: K, value: ConditionOverrides[K] | undefined) {
    const day = dayLevel;
    const season = c?.settings.conditions;
    const ran = daysRun;
    void change((r) => {
      if (day !== null) {
        const own = (r.days[String(day)] ??= {});
        setOverride(own, key, value);
        if (Object.keys(own).length === 0) delete r.days[String(day)];
        return;
      }
      // A change for the round reaches only the sessions to come: each day
      // already run keeps, as its own, the value it ran with.
      if (season) {
        for (const d of ran) {
          const own = (r.days[String(d)] ??= {});
          if (own[key] === undefined) setOverride(own, key, readCondition(season, r, own, key).value as ConditionOverrides[K]);
        }
      }
      setOverride(r.overrides, key, value);
    });
  }

  const weather = $derived(c && round ? readCondition(c.settings.conditions, round, dayEdited, "weather") : null);
  /** The weather in a line: its sky, and under a fixed one its air and start. */
  const weatherSummary = $derived.by(() => {
    if (!c || !round || !weather) return "";
    const w = weather.value as WeatherChoice;
    if (w.type === "real") return weatherName(w);
    const air = readCondition(c.settings.conditions, round, dayEdited, "ambient_c").value as number | null;
    const hours = readCondition(c.settings.conditions, round, dayEdited, "time_hours").value as number;
    const start = `${String(Math.floor(hours)).padStart(2, "0")}:${String(Math.round((hours % 1) * 60)).padStart(2, "0")}`;
    return [weatherName(w), air !== null ? `${air} °C` : null, t("championship.round.startAt", { time: start })].filter(Boolean).join(", ");
  });
  /** The edited day's first start — race day's for the whole weekend. */
  const startHours = $derived(
    (status?.launches ?? []).find((l) => l.day === (dayLevel ?? 0))?.start_hours ??
      (c && round ? ((readCondition(c.settings.conditions, round, dayEdited, "time_hours").value as number | null) ?? 12) : 12),
  );
  /** The hour the edited launch starts in, from the kept reading. */
  const startHour = $derived(realKept ? archiveHourAt(realKept, startHours) : null);

  // The town the track names, under the real weather's reading (CHAMP§5.5).
  let place = $state<string | null>(null);
  $effect(() => {
    const id = round?.track_id;
    const layout = round?.track_layout ?? null;
    const runs = realRuns;
    if (!id || !runs) return;
    let stale = false;
    weatherTrackPlace(id, layout)
      .then((p) => {
        if (!stale) place = p;
      })
      .catch((e) => {
        console.warn("track place not read", e);
        if (!stale) place = null;
      });
    return () => {
      stale = true;
    };
  });

  /** A weather that changes over time — the real one, a plan drawn at the
   * launch — needs a length when a race edited here has none (METEO§2.2). */
  const askLength = $derived.by(() => {
    const w = weather?.value as WeatherChoice | undefined;
    if (!w) return false;
    const drawn =
      w.type === "real" ||
      (w.type === "plan" && !!weathers.plans.find((p) => p.id === w.id && "generated" in p.content));
    return drawn && scoped.some((l) => l.open_length);
  });
  const weatherMinutes = $derived(
    c && round ? (readCondition(c.settings.conditions, round, dayEdited, "weather_minutes").value as number | null) : null,
  );


  /** Every round has a date (CHAMP§5.6); one written as free text before is
   * kept and shown beside it, never cleared behind the driver's back. */
  const isoDate = $derived(round?.date ?? "");
  const rawDate = $derived(round?.date_note ?? null);
  /** What the last change of date did: the round moved, or the day was taken
   * (CHAMP§5.7). Said once, under the field. */
  let dateNotice = $state<string | null>(null);
  function changeDate(d: string | null) {
    // A date is never emptied: every round has one.
    if (!d || !c || d === isoDate) return;
    if (c.rounds.some((r) => r.id !== roundId && r.date === d)) {
      dateNotice = t("championship.round.dateTaken");
      return;
    }
    let moved: { from: number; to: number } | null = null;
    void edit((x) => {
      const outcome = setRoundDate(x, roundId, d);
      if (!outcome.taken && outcome.from !== outcome.to) moved = { from: outcome.from, to: outcome.to };
    });
    const m = moved as { from: number; to: number } | null;
    dateNotice = m ? t("championship.round.dateMoved", { from: roundTag(m.from), to: roundTag(m.to) }) : null;
  }
  const yesterday = new Date(Date.now() - 86_400_000).toISOString().slice(0, 10);
  // Where the round stands and how a start leaves (CHAMP§14.4bis).
  const play = new RoundPlay(() =>
    view && c ? { championship: c.id, round: roundId, status, results: view.results } : null,
  );
  const bar = $derived(play.bar);
  const busy = $derived(play.busy);
  /** The session whose result is open below; `null`: the latest. */
  let shownResult = $state<number | null>(null);
  let formatOpen = $state(false);

  // The weekend format (CHAMP§6.1), named in the header.
  const currentTemplate = $derived(round ? templateOf(round.sessions, weekendTemplates()) : null);

  /** The date with its weekday: the race's (CHAMP§6.3). */
  const raceDay = $derived(round ? weekdayLabel(round, 0, true) : null);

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
        <button class="btn btn-ghost" type="button" disabled={busy} onclick={() => (formatOpen = true)}>
          {t("championship.roundFormat.open")}
        </button>
        <!-- A round with a result keeps its place (CHAMP§3.2). -->
        <Frozen reason={shapeFrozen}>
          <button class="btn btn-ghost" type="button" disabled={!!shapeFrozen} onclick={() => void remove()}
            >{t("championship.round.delete")}</button
          >
        </Frozen>
        <button class="btn" type="button" onclick={close}>{t("common.back")}</button>
      </div>
    </header>

    {#if play.error || opened.error}<p class="errbox">{play.error ?? opened.error}</p>{/if}

    <RoundAgenda {view} {round} {status} {bar} selected={dayLevel} onselect={pick} onresult={(r) => (shownResult = r)} />

    <RoundActionBar
      {view}
      {round}
      {status}
      {bar}
      disabled={busy || blocked}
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
      <p class={i.severity === "info" ? "note" : "warnbox"}>
        {#if at && i.session != null}{sessionLabel(view, round, i.session, at.kind)} · {/if}{t(issueKey(i), {
          subject: i.subject ?? "",
        })}
      </p>
    {/each}

    <div class="cols">
      <div class="col">
        <RoundResults {view} {round} bind:shown={shownResult} disabled={busy} />
      </div>

      <div class="col">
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
              <Frozen reason={shapeFrozen}>
                <DateInput
                  value={isoDate}
                  min={realRuns ? "1940-01-01" : undefined}
                  max={realRuns ? yesterday : undefined}
                  disabled={!!shapeFrozen}
                  onchange={changeDate}
                />
              </Frozen>
              {#if dateNotice}<span class="raw">{dateNotice}</span>{/if}
              {#if rawDate}<span class="raw">{t("championship.round.importedDate", { date: rawDate })}</span>{/if}
            </label>
            <div class="cell" onfocusout={leaveTrack}>
              <span class="lbl">{t("championship.calendar.track")}</span>
              <!-- A round with a result keeps the track its results were set on. -->
              <Frozen reason={shapeFrozen}>
                <SuggestInput
                  bind:value={() => trackQuery ?? roundTrackLabel, typeTrack}
                  suggestions={trackOptions.map((o) => o.label)}
                  ariaLabel={t("championship.calendar.track")}
                  disabled={!!shapeFrozen}
                />
              </Frozen>
            </div>
            {#if track && track.layouts.filter((l) => l.id).length > 1}
              <label class="cell">
                <span class="lbl">{t("championship.calendar.layout")}</span>
                <Frozen reason={shapeFrozen}>
                  <select
                    class="input"
                    value={round.track_layout ?? ""}
                    disabled={!!shapeFrozen}
                    onchange={(e) => void change((r) => (r.track_layout = e.currentTarget.value || null))}
                  >
                    {#each track.layouts as l (l.id)}<option value={l.id}>{l.name || l.id}</option>{/each}
                  </select>
                </Frozen>
              </label>
            {/if}
            {#if view.ruleset.events.length}
              <label class="cell">
                <span class="lbl">{t("championship.event.title")}</span>
                <select
                  class="input"
                  value={round.event ?? ""}
                  onchange={(e) => void change((r) => (r.event = e.currentTarget.value || null))}
                >
                  <option value="">{t("championship.event.usual")}</option>
                  {#each view.ruleset.events as ev (ev.id)}<option value={ev.id}>{eventName(ev)}</option>{/each}
                </select>
              </label>
            {/if}
            <!-- DISC§14.2, DISC§4.2: a round may count its points several times, or half. -->
            <label class="cell">
              <span class="lbl">{t("championship.round.pointsFactor")}</span>
              <select
                class="input"
                value={String(round.points_factor ?? "")}
                onchange={(e) => void change((r) => (r.points_factor = e.currentTarget.value ? Number(e.currentTarget.value) : null))}
              >
                <option value="">{t("championship.round.pointsUsual")}</option>
                {#each factorChoices(round.points_factor) as n (n)}<option value={String(n)}>{t("championship.round.pointsTimes", { n })}</option>{/each}
              </select>
            </label>
            {#if view.ruleset.qualifying_by_driver}
              <label class="cell">
                <span class="lbl">{t("championship.crew.teammateQualifying")}</span>
                <select
                  class="input"
                  value={round.teammate_qualifying ?? ""}
                  onchange={(e) =>
                    void change((r) => (r.teammate_qualifying = (e.currentTarget.value || null) as TeammateQualifying | null))}
                >
                  <option value="">{t("championship.crew.seasons")}</option>
                  <option value="simulated">{t("championship.crew.simulated")}</option>
                  <option value="driven">{t("championship.crew.driven")}</option>
                </select>
              </label>
            {/if}
          </div>
        </section>

        {#if weather}
          <section class="blk">
            <div class="blk-h">
              <span class="blk-t">{t("championship.cond.weather")}</span>
              <span class="blk-n">{scopeLabel}</span>
            </div>
            <fieldset class="blk-b fixed" disabled={conditionsFixed}>
                {#snippet realInfo()}
                  {#if realKept}
                    <p class="note">{t("championship.round.realWeatherRead", { date: realKept.date })}</p>
                    {#if startHour}
                      <p class="now">
                        {t("weatherPlan.pastAtStart", {
                          temp: Math.round(startHour.temperature_c),
                          speed: Math.round(startHour.wind_kmh),
                        })}
                      </p>
                    {/if}
                    {#if place}<p class="note">{t("weatherPlan.liveWhere", { place })}</p>{/if}
                  {:else if reading?.error}
                    <p class="warnbox">
                      {reading.error}
                      {#if reading.nowhere}
                        <!-- No position, no point retrying: the track is placed
                             first (§6.5), and coming back reads again. -->
                        <button class="link" type="button" onclick={() => void placeTrack(round.track_id)}>
                          {t("weatherPlan.placeTrack")}
                        </button>
                      {:else}
                        <button class="link" type="button" onclick={() => realNeeded && void readReal(realNeeded)}>
                          {t("championship.round.realWeatherRetry")}
                        </button>
                      {/if}
                    </p>
                  {:else}
                    <!-- CHAMP§5.5: the reading takes a moment; it shows, at
                         the height its result will take. -->
                    <LoadingState
                      label={t("championship.round.realWeatherReadingAt", {
                        place: place ?? track?.name ?? round.track_id,
                        date: round.date ?? "",
                      })}
                    />
                  {/if}
                {/snippet}
              <!-- The value inherited reads as itself, with the way to change it here;
                   a value of this round or day says so, with the way back (CHAMP§14.3). -->
              {#if weather.from !== level}
                <p class="inherit">
                  {t(weather.from === "season" ? "championship.round.fromSeason" : "championship.round.fromRound", { value: weatherSummary })}
                  <button class="link" type="button" onclick={() => setCondition("weather", $state.snapshot(weather.value) as WeatherChoice)}>
                    {t(level === "day" ? "championship.round.changeForDay" : "championship.round.changeForRound")}
                  </button>
                </p>
                {#if (weather.value as WeatherChoice).type === "real"}{@render realInfo()}{/if}
              {:else}
                <WeatherChoiceEditor value={weather.value as WeatherChoice} onchange={(w) => setCondition("weather", w)} real={realInfo} />
                <p class="inherit">
                  {t(level === "day" ? "championship.round.thisDay" : "championship.round.thisRound", { value: weatherSummary })}
                  <button class="link" type="button" onclick={() => setCondition("weather", undefined)}>
                    {t(level === "day" ? "championship.round.backToRound" : "championship.round.backToSeason")}
                  </button>
                </p>
              {/if}
              {#if askLength}
                <div class="length">
                  <WeatherLengthField value={weatherMinutes} onchange={(m) => setCondition("weather_minutes", m)} />
                </div>
              {/if}
            </fieldset>
            {#if started && !conditionsFixed}<p class="foot">{t("championship.round.toComeOnly")}</p>{/if}
          </section>
        {/if}

        <section class="blk">
          <div class="blk-h">
            <span class="blk-t">{t("championship.round.conditions")}</span>
            <span class="blk-n">{scopeLabel}</span>
          </div>
          <fieldset class="blk-b" disabled={conditionsFixed}>
            <ConditionsEditor season={c.settings.conditions} {round} day={dayEdited} onchange={setCondition} />
          </fieldset>
          {#if started && !conditionsFixed}<p class="foot">{t("championship.round.toComeOnly")}</p>{/if}
        </section>
      </div>
    </div>
  </div>
  <SteamPrompt sequence={play.sequence} />
  {#if formatOpen}
    <RoundFormatDialog championship={c} {round} {started} onclose={() => (formatOpen = false)} />
  {/if}
{/if}

<style>
  .screen {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: 1320px;
  }
  .title {
    min-width: 0;
  }
  .facts {
    margin: 4px 0 0;
    font-size: 11px;
    color: var(--muted);
  }
  /* Results on the left, what the round is and its conditions on the right. */
  .cols {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(320px, 2fr);
    gap: 14px;
    align-items: start;
  }
  .col {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-width: 0;
  }
  fieldset.blk-b {
    margin: 0;
    min-width: 0;
    border: none;
  }
  fieldset:disabled {
    opacity: 0.6;
  }
  /* The weather's room stays the same from Simple to Plan to Real, and while
     the real weather is read: nothing below jumps (CHAMP§5.5). */
  .fixed {
    min-height: 260px;
  }
  .foot {
    margin: 0;
    padding: 0 14px 10px;
    font-size: 11px;
    color: var(--muted);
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
  .length {
    margin-top: 10px;
  }
  .now {
    margin: 0;
    font-size: 12px;
    color: var(--txt2);
  }
  .raw {
    margin-top: 4px;
    font-size: 11px;
    color: var(--muted);
  }
  .inherit {
    margin: 0;
    color: var(--txt2);
  }
  .inherit .link {
    margin-left: 8px;
  }
  .note {
    font-size: 10px;
    color: var(--muted);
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
