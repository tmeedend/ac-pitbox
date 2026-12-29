<script lang="ts">
  // A launch's weather as the session screen draws it (CHAMP§5.1): a simple
  // weather's picture, a plan's band of slots — or its intent, for a plan
  // drawn at the launch (METEO§5.6) — with its name. A real weather shows the
  // sky and the air its race starts under, once read.
  import { t } from "$lib/i18n/index.svelte";
  import type { Round, RoundView, WeatherChoice } from "$lib/championship/championship";
  import { raceSky } from "$lib/championship/realWeather";
  import { skyIcon, skyName, weatherName, weathers } from "$lib/championship/weatherNames.svelte";
  import PlanBand from "$lib/components/weather/PlanBand.svelte";
  import WeatherIcon from "$lib/components/weather/WeatherIcon.svelte";

  let {
    weather,
    round,
    status,
    size = 22,
  }: {
    weather: WeatherChoice;
    round: Round;
    status: RoundView | undefined;
    size?: number;
  } = $props();

  const plan = $derived(weather.type === "plan" ? weathers.plans.find((p) => p.id === weather.id) : undefined);
  const slots = $derived(plan && "fixed" in plan.content ? plan.content.fixed : null);
  const sky = $derived(weather.type === "real" ? raceSky(round, status) : null);
  const icon = $derived(skyIcon(weather, sky?.condition));
  const name = $derived(weather.type === "real" && !sky ? t("championship.card.weatherToRead") : skyName(weather, sky?.condition));
  const air = $derived(sky?.temperature_c == null ? null : `${Math.round(sky.temperature_c)} °C`);
</script>

{#if weather.type === "plan"}
  <span class="plan" title={weatherName(weather)}>
    <PlanBand {slots} intentLabel={slots ? null : weatherName(weather)} timeline={[]} />
  </span>
{:else}
  <span class="simple" title={weather.type === "real" ? `${weatherName(weather)} · ${name}` : name}>
    {#if icon}<WeatherIcon id={icon} {size} />{/if}
    <span class="name">{name}</span>
    {#if air}<span class="air">{air}</span>{/if}
  </span>
{/if}

<style>
  .simple {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .air {
    flex: none;
    white-space: nowrap;
  }
  .plan {
    display: block;
    min-width: 0;
    flex: 1;
  }
</style>
