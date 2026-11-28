<script lang="ts">
  // The Live side of the Conditions block (METEO§3.2, METEO§9.1): the real weather
  // at the track, fetched by CSP's base-live, on the track's real clock. Its
  // three "real" switches, and the issues the launch would act on.
  import { t } from "$lib/i18n/index.svelte";
  import type { RaceSetup } from "$lib/launch/launch";
  import Switch from "$lib/components/ui/Switch.svelte";
  import IssueList from "./IssueList.svelte";
  import { trackPreview } from "$lib/weather/preview.svelte";
  import { untrack } from "svelte";
  import { conditionLabelKey } from "$lib/weather/plans";
  import { LIVE_DEFAULTS, weatherNow, type LiveWeather, type WeatherNow } from "$lib/weather/weather";

  let { setup }: { setup: RaceSetup } = $props();

  const live = $derived<LiveWeather>(setup.weather_live ?? LIVE_DEFAULTS);
  function set(patch: Partial<LiveWeather>) {
    setup.weather_live = { ...live, ...patch };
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
  $effect(() => {
    const track = setup.track_id;
    const layout = setup.track_layout ?? null;
    if (!track) return;
    let stale = false;
    const ask = () =>
      void weatherNow(track, layout)
        .catch(() => null)
        .then((n) => {
          if (stale) return;
          now = n;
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
    if (!n) return;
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
  const issues = $derived(preview.value?.issues ?? []);

  const SWITCHES: { key: "real_temperature" | "real_wind" | "real_rain"; label: string }[] = [
    { key: "real_temperature", label: "weatherPlan.realTemperature" },
    { key: "real_wind", label: "weatherPlan.realWind" },
    { key: "real_rain", label: "weatherPlan.realRain" },
  ];
</script>

<div class="live">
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
    <!-- Open-Meteo's data is CC BY 4.0: the source is named. -->
    <p class="source">{t("weatherPlan.liveSource")}</p>
  {:else if asked}
    <p class="source">{t("weatherPlan.liveUnavailable")}</p>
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
  .txt {
    font-size: 11px;
    color: var(--txt2);
  }
</style>
