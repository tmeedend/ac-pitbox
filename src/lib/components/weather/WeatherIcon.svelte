<script lang="ts">
  // The picture of a weather: a simple tile by its intent (`weatherIntents.ts`)
  // or one of CSP's conditions by its name (`WeatherCondition`), wherever a
  // weather is named — the session screen, the championship badge. An id
  // without a picture draws nothing.
  //
  // Lucide's line icons, each imported on its own path so the bundle only
  // carries these. The colour stays the app's: a token per family (sun
  // yellow, water blue, cloud grey), never Lucide's default `currentColor`.
  import type { Component } from "svelte";
  import Sun from "@lucide/svelte/icons/sun";
  import CloudSun from "@lucide/svelte/icons/cloud-sun";
  import Cloud from "@lucide/svelte/icons/cloud";
  import Cloudy from "@lucide/svelte/icons/cloudy";
  import Wind from "@lucide/svelte/icons/wind";
  import CloudFog from "@lucide/svelte/icons/cloud-fog";
  import Haze from "@lucide/svelte/icons/haze";
  import Flame from "@lucide/svelte/icons/flame";
  import CloudDrizzle from "@lucide/svelte/icons/cloud-drizzle";
  import CloudRain from "@lucide/svelte/icons/cloud-rain";
  import CloudRainWind from "@lucide/svelte/icons/cloud-rain-wind";
  import CloudLightning from "@lucide/svelte/icons/cloud-lightning";
  import CloudHail from "@lucide/svelte/icons/cloud-hail";
  import CloudSnow from "@lucide/svelte/icons/cloud-snow";
  import Snowflake from "@lucide/svelte/icons/snowflake";
  import Tornado from "@lucide/svelte/icons/tornado";
  import ThermometerSnowflake from "@lucide/svelte/icons/thermometer-snowflake";
  import ThermometerSun from "@lucide/svelte/icons/thermometer-sun";

  let { id, size = 34 }: { id: string; size?: number } = $props();

  type Icon = Component<{ size?: number; color?: string; strokeWidth?: number }>;
  const SUN = "var(--yellow)";
  const CLOUD = "var(--muted)";
  const WATER = "var(--blue)";
  const pic = (icon: Icon, color: string) => ({ icon, color });

  const ICONS: Record<string, { icon: Icon; color: string }> = {
    // The simple tiles.
    clear: pic(Sun, SUN),
    few_clouds: pic(CloudSun, "var(--txt2)"),
    overcast: pic(Cloudy, CLOUD),
    fog: pic(CloudFog, CLOUD),
    light_rain: pic(CloudDrizzle, WATER),
    rain: pic(CloudRain, WATER),
    storm: pic(CloudLightning, SUN),
    snow: pic(CloudSnow, WATER),
    // CSP's conditions that are not also a tile id.
    scattered_clouds: pic(CloudSun, CLOUD),
    broken_clouds: pic(Cloud, CLOUD),
    overcast_clouds: pic(Cloudy, CLOUD),
    windy: pic(Wind, "var(--txt2)"),
    mist: pic(Haze, CLOUD),
    haze: pic(Haze, SUN),
    smoke: pic(Flame, CLOUD),
    dust: pic(Wind, SUN),
    sand: pic(Wind, SUN),
    light_drizzle: pic(CloudDrizzle, WATER),
    drizzle: pic(CloudDrizzle, WATER),
    heavy_drizzle: pic(CloudDrizzle, WATER),
    heavy_rain: pic(CloudRainWind, WATER),
    light_thunderstorm: pic(CloudLightning, SUN),
    thunderstorm: pic(CloudLightning, SUN),
    heavy_thunderstorm: pic(CloudLightning, SUN),
    squalls: pic(CloudRainWind, WATER),
    hail: pic(CloudHail, WATER),
    tornado: pic(Tornado, CLOUD),
    hurricane: pic(Tornado, WATER),
    light_snow: pic(Snowflake, WATER),
    heavy_snow: pic(CloudSnow, WATER),
    light_sleet: pic(CloudHail, WATER),
    sleet: pic(CloudHail, WATER),
    heavy_sleet: pic(CloudHail, WATER),
    cold: pic(ThermometerSnowflake, WATER),
    hot: pic(ThermometerSun, SUN),
  };
  const entry = $derived(ICONS[id]);
</script>

{#if entry}
  <span class="wi" style:width="{size}px" style:height="{size}px" aria-hidden="true">
    <entry.icon size={Math.round(size * 0.82)} color={entry.color} strokeWidth={size < 24 ? 1.9 : 1.6} />
  </span>
{/if}

<style>
  /* Lucide draws on a 24-unit grid with no margin: the icon is a touch smaller
     than its box so it weighs the same as a picture with air around it. */
  .wi {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }
</style>
