<script lang="ts">
  // The Live side of the Conditions block (METEO§3.2, §9): the real weather at
  // the track, fetched by CSP's base-live. Its four settings, all exposed — they
  // all mean something to the player — and the issues the launch would act on.
  import { t } from "$lib/i18n/index.svelte";
  import type { RaceSetup } from "$lib/launch/launch";
  import Switch from "$lib/components/ui/Switch.svelte";
  import IssueList from "./IssueList.svelte";
  import { trackPreview } from "$lib/weather/preview.svelte";
  import { LIVE_DEFAULTS, type LiveWeather } from "$lib/weather/weather";

  let { setup }: { setup: RaceSetup } = $props();

  // Brand names: not translated, the same in every language.
  const PROVIDERS: { value: LiveWeather["provider"]; name: string }[] = [
    { value: "open_weather", name: "OpenWeather" },
    { value: "weatherbit", name: "Weatherbit" },
    { value: "open_meteo", name: "Open-Meteo" },
  ];

  const live = $derived<LiveWeather>(setup.weather_live ?? LIVE_DEFAULTS);
  function set(patch: Partial<LiveWeather>) {
    setup.weather_live = { ...live, ...patch };
  }

  const preview = trackPreview(() => setup);
  const issues = $derived(preview.value?.issues ?? []);

  const SWITCHES: { key: "real_temperature" | "real_wind" | "real_rain"; label: string }[] = [
    { key: "real_temperature", label: "weatherPlan.realTemperature" },
    { key: "real_wind", label: "weatherPlan.realWind" },
    { key: "real_rain", label: "weatherPlan.realRain" },
  ];
</script>

<div class="live">
  <label class="field">
    <span class="lbl-key">{t("weatherPlan.liveProvider")}</span>
    <select
      class="input"
      value={live.provider}
      onchange={(e) => set({ provider: e.currentTarget.value as LiveWeather["provider"] })}
    >
      {#each PROVIDERS as p (p.value)}<option value={p.value}>{p.name}</option>{/each}
    </select>
  </label>
  {#each SWITCHES as s (s.key)}
    <div class="row">
      <Switch on={live[s.key]} label={t(s.label)} onclick={() => set({ [s.key]: !live[s.key] })} />
      <span class="txt">{t(s.label)}</span>
    </div>
  {/each}
  <IssueList {issues} />
</div>

<style>
  .live {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .txt {
    font-size: 11px;
    color: var(--txt2);
  }
</style>
