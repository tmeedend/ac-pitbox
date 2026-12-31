<script lang="ts">
  // The Live side of the Conditions block (METEO§3.2, METEO§9.1): the real
  // weather at the track — now, fetched by CSP's base-live on the track's real
  // clock, with its three "real" switches; or on a past day, read from
  // Open-Meteo's archive and replayed as a plan (METEO§14). One intention, two
  // moments.
  import { t } from "$lib/i18n/index.svelte";
  import type { RaceSetup } from "$lib/launch/launch";
  import Switch from "$lib/components/ui/Switch.svelte";
  import Seg from "$lib/components/ui/Seg.svelte";
  import IssueList from "./IssueList.svelte";
  import PlanBand from "./PlanBand.svelte";
  import PlanReveal from "./PlanReveal.svelte";
  import WeatherLengthField from "./WeatherLengthField.svelte";
  import { trackPreview } from "$lib/weather/preview.svelte";
  import { untrack } from "svelte";
  import { errorText } from "$lib/errors";
  import { conditionLabelKey } from "$lib/weather/plans";
  import { archiveHourAt, lastPastDay } from "$lib/weather/pastDay";
  import { realSky, type AmbienceWeather } from "$lib/weather/ambience";
  import { isNoPosition } from "$lib/detail/trackPosition";
  import { placeTrack } from "$lib/detail/positionRequest.svelte";
  import {
    LIVE_DEFAULTS,
    weatherNow,
    weatherPastDay,
    weatherTrackPlace,
    type LiveWeather,
    type WeatherArchive,
    type WeatherNow,
  } from "$lib/weather/weather";

  let {
    setup,
    onsky,
    onwhen,
  }: {
    setup: RaceSetup;
    /** The sky the banner can show (SESSION§3.3): the real weather now, or
     * the start of a past day's plan — all of it once shown. `null` while
     * nothing is known. */
    onsky?: (sky: AmbienceWeather | null) => void;
    /** Now and a past day do not cover the same part of the session's clock:
     * its owner gives the rest back (METEO§9.1). */
    onwhen?: (from: "now" | "past", to: "now" | "past") => void;
  } = $props();

  // Now is base-live's setting; a past day is the archive the session carries.
  // In Live without base-live's setting, the session is on a past day — read
  // or not yet.
  const past = $derived(!setup.weather_live);
  const live = $derived<LiveWeather>(setup.weather_live ?? LIVE_DEFAULTS);
  function set(patch: Partial<LiveWeather>) {
    setup.weather_live = { ...live, ...patch };
  }

  /** What the other moment left behind: a round trip gives it back. */
  let nowAside = $state<LiveWeather | null>(null);
  let pastAside = $state<WeatherArchive | null>(null);
  function selectWhen(value: string) {
    if (value === "past" && !past) {
      nowAside = setup.weather_live ?? null;
      setup.weather_live = null;
      setup.weather_archive = pastAside;
      onwhen?.("now", "past");
      // The session's date field picks the day: today's, left by Now, is not
      // a past one.
      setup.season_date = pastAside?.date ?? null;
    } else if (value === "now" && past) {
      pastAside = setup.weather_archive ?? null;
      setup.weather_archive = null;
      setup.weather_live = nowAside ?? { ...LIVE_DEFAULTS };
      onwhen?.("past", "now");
    }
  }

  const preview = trackPreview(() => setup);

  // The real weather at the track now (METEO§9.1), from Open-Meteo: asked when
  // the panel opens or the track changes, then every 15 minutes — how often
  // Open-Meteo refreshes its current values. Close to what base-live will play,
  // not identical: two services. What the switches hand to the real weather is
  // written into the session, so the greyed fields show it.
  const REFRESH_MS = 15 * 60 * 1000;
  let now = $state<WeatherNow | null>(null);
  let asked = $state(false);
  /** Why the reading failed, when the reason is known (no track position). */
  let nowError = $state("");
  /** The reading failed for want of the track's position (§6.5), now or on
   * a past day: the panel offers to place it. */
  let noPosition = $state(false);
  $effect(() => {
    const track = setup.track_id;
    const layout = setup.track_layout ?? null;
    if (past || !track) return;
    let stale = false;
    const ask = () =>
      void weatherNow(track, layout)
        .then(
          (n) => ({ n, error: "", nowhere: false }),
          (e: unknown) => ({ n: null, error: errorText(e), nowhere: isNoPosition(e) }),
        )
        .then(({ n, error, nowhere }) => {
          if (stale) return;
          now = n;
          nowError = error;
          noPosition = nowhere;
          asked = true;
        });
    ask();
    const timer = setInterval(ask, REFRESH_MS);
    return () => {
      stale = true;
      clearInterval(timer);
    };
  });
  $effect(() => {
    const n = now;
    const temperature = live.real_temperature;
    const wind = live.real_wind;
    if (past || !n) return;
    untrack(() => {
      if (temperature) {
        // base-live sets the track to the air's temperature when it takes the real one.
        setup.ambient_c = Math.round(n.temperature_c);
        setup.road_c = Math.round(n.temperature_c);
      }
      if (wind) {
        setup.wind_speed_kmh = Math.round(n.wind_kmh);
        setup.wind_direction_deg = Math.round(n.wind_direction_deg);
      }
    });
  });

  // A past day (METEO§14): the day is the session's date, picked in its date
  // field; read once per track and date, kept in the session. A reading that
  // fails launches the simple weather, and says why.
  let pastError = $state("");
  /** The track, layout and date last asked for: asked once, even when it fails
   * — a failure is shown, never retried in a loop. */
  let asking = $state<string | null>(null);
  let pending = $state(0);
  const reading = $derived(pending > 0);
  async function readDay(date: string, track: string, layout: string | null) {
    pastError = "";
    noPosition = false;
    asking = `${track}|${layout ?? ""}|${date}`;
    if (!date || !track) {
      setup.weather_archive = null;
      return;
    }
    const key = asking;
    pending += 1;
    try {
      const archive = await weatherPastDay(track, layout, date);
      // A later choice won the race: its answer is the one that counts.
      if (key === asking) setup.weather_archive = archive;
    } catch (e) {
      if (key === asking) {
        setup.weather_archive = null;
        pastError = errorText(e);
        noPosition = isNoPosition(e);
      }
    } finally {
      pending -= 1;
    }
  }
  // Another day or another track reads again; a day past the archive's last
  // is not asked for.
  $effect(() => {
    const track = setup.track_id;
    const layout = setup.track_layout ?? null;
    const archive = setup.weather_archive;
    const date = setup.season_date?.slice(0, 10) ?? "";
    const asked = asking;
    if (!past || !track) return;
    const same =
      archive && archive.date === date && archive.track_id === track && (archive.track_layout || null) === layout;
    const key = `${track}|${layout ?? ""}|${date}`;
    if (same || asked === key) return;
    untrack(() => {
      if (!date || date > lastPastDay(new Date())) {
        asking = key;
        setup.weather_archive = null;
        pastError = "";
        return;
      }
      void readDay(date, track, layout);
    });
  });
  // The session is the day (METEO§14): its date, and the air and wind of the
  // hour it starts in, follow the reading.
  const startHour = $derived(setup.weather_archive ? archiveHourAt(setup.weather_archive, setup.time_hours) : null);
  $effect(() => {
    const archive = setup.weather_archive;
    const hour = startHour;
    if (!past || !archive || !hour) return;
    untrack(() => {
      setup.season_date = archive.date;
      setup.ambient_c = Math.round(hour.temperature_c);
      setup.wind_speed_kmh = Math.max(0, Math.round(hour.wind_kmh));
      setup.wind_direction_deg = ((Math.round(hour.wind_direction_deg) % 360) + 360) % 360;
    });
  });

  const issues = $derived(preview.value?.issues ?? []);

  // Where a past day was read (METEO§14): the town the track names, as under
  // a reading now. Read per track, nothing shown when it names none.
  let place = $state<string | null>(null);
  $effect(() => {
    const track = setup.track_id;
    const layout = setup.track_layout ?? null;
    if (!past || !track) return;
    let stale = false;
    weatherTrackPlace(track, layout)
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

  /** The plan made from the day stays folded by default: the session keeps
   * its surprise, and the driver can still look (METEO§14). */
  let planShown = $state(false);

  $effect(() => {
    const sky = past
      ? realSky(preview.value?.slots ?? null, planShown)
      : now?.condition
        ? { condition: now.condition }
        : null;
    untrack(() => onsky?.(sky));
  });

  const SWITCHES: { key: "real_temperature" | "real_wind" | "real_rain"; label: string }[] = [
    { key: "real_temperature", label: "weatherPlan.realTemperature" },
    { key: "real_wind", label: "weatherPlan.realWind" },
    { key: "real_rain", label: "weatherPlan.realRain" },
  ];
</script>

{#snippet placeButton()}
  <button class="btn place" type="button" onclick={() => void placeTrack(setup.track_id)}>
    {t("weatherPlan.placeTrack")}
  </button>
{/snippet}

<div class="live">
  <Seg
    items={[
      { value: "now", label: t("weatherPlan.liveWhenNow") },
      { value: "past", label: t("weatherPlan.liveWhenPast") },
    ]}
    value={past ? "past" : "now"}
    onselect={selectWhen}
  />
  {#if past}
    <!-- The day is not picked here but in the session's date field, a column
         away: said, so it is found (METEO§14). -->
    <p class="txt">{t("weatherPlan.pastDateWhere", { section: t("launch.seasonLabel") })}</p>
    {#if reading}
      <p class="source">{t("weatherPlan.pastReading")}</p>
    {:else if pastError}
      <p class="source">{pastError}</p>
      {#if noPosition}{@render placeButton()}{/if}
    {:else if setup.weather_archive && startHour}
      <p class="now">
        {t("weatherPlan.pastAtStart", {
          temp: Math.round(startHour.temperature_c),
          speed: Math.round(startHour.wind_kmh),
        })}
      </p>
      {#if place}<p class="source">{t("weatherPlan.liveWhere", { place })}</p>{/if}
      <!-- Open-Meteo's data is CC BY 4.0: the source is named. -->
      <p class="source">{t("weatherPlan.liveSource")}</p>
      {#if preview.value?.open_length}
        <WeatherLengthField value={setup.weather_minutes} onchange={(m) => (setup.weather_minutes = m)} />
      {/if}
      {#if preview.value?.slots}
        <PlanReveal bind:shown={planShown} />
        {#if planShown}<PlanBand slots={preview.value.slots} timeline={preview.value.timeline} />{/if}
      {/if}
    {/if}
  {:else}
    <!-- No source to choose: in base-live's code the "Open-Meteo" setting calls
         Weatherbit, so the only real choice was OpenWeather or Weatherbit,
         nothing a driver needs. OpenWeather, base-live's default, is kept. -->
    {#each SWITCHES as s (s.key)}
      <div class="row">
        <Switch on={live[s.key]} label={t(s.label)} onclick={() => set({ [s.key]: !live[s.key] })} />
        <span class="txt">{t(s.label)}</span>
      </div>
    {/each}
    {#if now}
      <p class="now">
        {t("weatherPlan.liveNow", {
          condition: now.condition ? t(conditionLabelKey(now.condition)) : "—",
          temp: Math.round(now.temperature_c),
          speed: Math.round(now.wind_kmh),
        })}
      </p>
      <p class="source">
        {t("weatherPlan.liveWhere", {
          place: now.place ?? `${now.latitude.toFixed(3)}, ${now.longitude.toFixed(3)}`,
        })}
      </p>
      <p class="source">{t("weatherPlan.liveSource")}</p>
    {:else if nowError}
      <p class="source">{nowError}</p>
      {#if noPosition}{@render placeButton()}{/if}
    {:else if asked}
      <p class="source">{t("weatherPlan.liveUnavailable")}</p>
    {/if}
  {/if}
  <IssueList {issues} />
</div>

<style>
  .live {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .now {
    font-size: 12px;
    color: var(--txt2);
  }
  .source {
    font-size: 10px;
    color: var(--muted);
  }
  .place {
    align-self: flex-start;
  }
  .txt {
    font-size: 11px;
    color: var(--txt2);
  }
</style>
