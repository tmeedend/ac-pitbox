<script lang="ts">
  // A launch's weather as the session screen draws it (CHAMP§5.1): a simple
  // weather's picture, a plan's band of slots — or its intent, for a plan
  // drawn at the launch (METEO§5.6) — with its name.
  import type { WeatherChoice } from "$lib/championship/championship";
  import { intentOf, weatherName, weathers } from "$lib/championship/weatherNames.svelte";
  import PlanBand from "$lib/components/weather/PlanBand.svelte";
  import WeatherIcon from "$lib/components/weather/WeatherIcon.svelte";

  let {
    weather,
    size = 22,
    band = true,
  }: {
    weather: WeatherChoice;
    size?: number;
    /** A plan as its band; `false` where the band is drawn beside (a round's
     * timeline): its name then. */
    band?: boolean;
  } = $props();

  const plan = $derived(weather.type === "plan" ? weathers.plans.find((p) => p.id === weather.id) : undefined);
  const slots = $derived(plan && "fixed" in plan.content ? plan.content.fixed : null);
  const intent = $derived(intentOf(weather));
</script>

{#if weather.type === "plan" && band}
  <span class="plan" title={weatherName(weather)}>
    <PlanBand {slots} intentLabel={slots ? null : weatherName(weather)} timeline={[]} />
  </span>
{:else}
  <span class="simple" title={weatherName(weather)}>
    {#if intent}<WeatherIcon id={intent} {size} />{/if}
    <span class="name">{weatherName(weather)}</span>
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
  .plan {
    display: block;
    min-width: 0;
    flex: 1;
  }
</style>
