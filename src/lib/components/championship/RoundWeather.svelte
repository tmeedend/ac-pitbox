<script lang="ts">
  // The weather a round's sessions run under (CHAMP§5.5, CHAMP§14.3): of the
  // day picked, or of the whole weekend. The value inherited reads as itself,
  // with the way to change it here; the round's own says so, with the way back.
  import { untrack } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView, Round, RoundView, WeatherChoice } from "$lib/championship/championship";
  import { readCondition } from "$lib/championship/edit";
  import type { RoundScope } from "$lib/championship/roundScope.svelte";
  import { dayReading, readingNeeded } from "$lib/championship/realWeather";
  import { realReader, retryRealWeathers } from "$lib/championship/realWeatherReader.svelte";
  import { weatherName, weathers } from "$lib/championship/weatherNames.svelte";
  import { placeTrack } from "$lib/detail/positionRequest.svelte";
  import { archiveHourAt } from "$lib/weather/pastDay";
  import { weatherTrackPlace } from "$lib/weather/weather";
  import LoadingState from "$lib/components/ui/LoadingState.svelte";
  import WeatherLengthField from "$lib/components/weather/WeatherLengthField.svelte";
  import RoundBlock from "./RoundBlock.svelte";
  import WeatherChoiceEditor from "./WeatherChoiceEditor.svelte";

  let {
    view,
    round,
    status,
    scope,
    realRuns,
  }: {
    view: ChampionshipView;
    round: Round;
    status: RoundView | undefined;
    scope: RoundScope;
    /** A day of the round runs under the real weather. */
    realRuns: boolean;
  } = $props();

  const c = $derived(view.championship);
  const track = $derived(view.tracks[round.track_id]);
  const dayLevel = $derived(scope.day);
  const dayEdited = $derived(scope.dayEdited);
  const level = $derived(scope.level);
  const runDays = $derived(scope.runDays);
  const firstDay = $derived(Math.min(0, ...runDays));

  // The round's real weather (CHAMP§5.5), read in the background with the
  // season's, this round first; opening the round tries again what failed.
  const realNeeded = $derived(readingNeeded(c.settings.conditions.weather, round, runDays));
  const failure = $derived(realNeeded ? realReader.failed[realNeeded] : undefined);
  // The id alone: `round` is a new object after every save and every reading.
  const roundId = $derived(round.id);
  $effect(() => {
    if (roundId) untrack(() => realNeeded && retryRealWeathers(realNeeded));
  });

  /** The starts the detail concerns: the day's, or all of them. */
  const scoped = $derived((status?.launches ?? []).filter((l) => dayLevel === null || l.day === dayLevel));
  /** The kept reading, seen from the edited day — race day's for the whole
   * weekend (CHAMP§6.3). */
  const realKept = $derived(dayReading(round, firstDay, dayLevel ?? 0));

  const weather = $derived(readCondition(c.settings.conditions, round, dayEdited, "weather"));
  /** The weather in a line: its sky, and under a fixed one its air and start. */
  const weatherSummary = $derived.by(() => {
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
      (readCondition(c.settings.conditions, round, dayEdited, "time_hours").value as number | null) ??
      12,
  );
  /** The hour the edited launch starts in, from the kept reading. */
  const startHour = $derived(realKept ? archiveHourAt(realKept, startHours) : null);

  // The town the track names, under the real weather's reading (CHAMP§5.5).
  let place = $state<string | null>(null);
  $effect(() => {
    const id = round.track_id;
    const layout = round.track_layout ?? null;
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
    const w = weather.value as WeatherChoice;
    const drawn =
      w.type === "real" ||
      (w.type === "plan" && !!weathers.plans.find((p) => p.id === w.id && "generated" in p.content));
    return drawn && scoped.some((l) => l.open_length);
  });
  const weatherMinutes = $derived(
    readCondition(c.settings.conditions, round, dayEdited, "weather_minutes").value as number | null,
  );

  const real = $derived((weather.value as WeatherChoice).type === "real");
  const SET_BY = {
    season: "championship.round.setBySeason",
    round: "championship.round.setByRound",
    day: "championship.round.setByDay",
  } as const;
  const rows = $derived.by((): [string, string][] => {
    const air = readCondition(c.settings.conditions, round, dayEdited, "ambient_c").value as number | null;
    return [
      [t("championship.round.sky"), weatherName(weather.value as WeatherChoice)],
      real
        ? [t("championship.round.place"), place ?? track?.name ?? round.track_id]
        : [t("championship.round.air"), air === null ? t("championship.cond.implied") : `${air} °C`],
      [t("championship.round.setBy"), t(SET_BY[weather.from])],
    ];
  });
</script>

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
  {:else if failure}
    <p class="warnbox">
      {failure.error}
      {#if failure.nowhere}
        <!-- No position, no point retrying: the track is placed
             first (§6.5), and coming back reads again. -->
        <button class="link" type="button" onclick={() => void placeTrack(round.track_id)}>
          {t("weatherPlan.placeTrack")}
        </button>
      {:else}
        <button class="link" type="button" onclick={() => realNeeded && retryRealWeathers(realNeeded)}>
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

<RoundBlock title={t("championship.cond.weather")} note={scope.label} {rows} readOnly={scope.fixed}>
  {#snippet alert()}
    <!-- A reading under way or failed is said without opening the block. -->
    {#if real && !realKept}{@render realInfo()}{/if}
  {/snippet}
  <fieldset class="blk-b" class:fixed={real || weather.from === level} disabled={scope.fixed}>
    <!-- The value inherited reads as itself, with the way to change it here;
         a value of this round or day says so, with the way back (CHAMP§14.3). -->
    {#if weather.from !== level}
      <p class="inherit">
        {t(weather.from === "season" ? "championship.round.fromSeason" : "championship.round.fromRound", { value: weatherSummary })}
        <button class="link" type="button" onclick={() => scope.set("weather", $state.snapshot(weather.value) as WeatherChoice)}>
          {t(level === "day" ? "championship.round.changeForDay" : "championship.round.changeForRound")}
        </button>
      </p>
      {#if (weather.value as WeatherChoice).type === "real"}{@render realInfo()}{/if}
    {:else}
      <WeatherChoiceEditor value={weather.value as WeatherChoice} onchange={(w) => scope.set("weather", w)} real={realInfo} />
      <p class="inherit">
        {t(level === "day" ? "championship.round.thisDay" : "championship.round.thisRound", { value: weatherSummary })}
        <button class="link" type="button" onclick={() => scope.set("weather", undefined)}>
          {t(level === "day" ? "championship.round.backToRound" : "championship.round.backToSeason")}
        </button>
      </p>
    {/if}
    {#if askLength}
      <div class="length">
        <WeatherLengthField value={weatherMinutes} onchange={(m) => scope.set("weather_minutes", m)} />
      </div>
    {/if}
  </fieldset>
  {#if scope.started && !scope.fixed}<p class="foot">{t("championship.round.toComeOnly")}</p>{/if}
</RoundBlock>

<style>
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
  .length {
    margin-top: 10px;
  }
  .now {
    margin: 0;
    font-size: 12px;
    color: var(--txt2);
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
  .warnbox {
    margin: 8px 0 0;
  }
</style>
