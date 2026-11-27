<script lang="ts">
  // The picture of a simple weather, by its intent (`weatherIntents.ts`): the
  // tiles of the session screen, and every other place that names a simple
  // weather. An intent without a picture draws nothing.
  //
  // Lucide's line icons, one per intent, each imported on its own path so the
  // bundle only carries these eight. The colour stays the app's: a token per
  // family (sun yellow, water blue, cloud grey), never Lucide's default
  // `currentColor` black.
  import type { Component } from "svelte";
  import Sun from "@lucide/svelte/icons/sun";
  import CloudSun from "@lucide/svelte/icons/cloud-sun";
  import Cloudy from "@lucide/svelte/icons/cloudy";
  import CloudFog from "@lucide/svelte/icons/cloud-fog";
  import CloudDrizzle from "@lucide/svelte/icons/cloud-drizzle";
  import CloudRain from "@lucide/svelte/icons/cloud-rain";
  import CloudLightning from "@lucide/svelte/icons/cloud-lightning";
  import CloudSnow from "@lucide/svelte/icons/cloud-snow";

  let { id, size = 34 }: { id: string; size?: number } = $props();

  const ICONS: Record<string, { icon: Component<{ size?: number; color?: string; strokeWidth?: number }>; color: string }> = {
    clear: { icon: Sun, color: "var(--yellow)" },
    few_clouds: { icon: CloudSun, color: "var(--txt2)" },
    overcast: { icon: Cloudy, color: "var(--muted)" },
    fog: { icon: CloudFog, color: "var(--muted)" },
    light_rain: { icon: CloudDrizzle, color: "var(--blue)" },
    rain: { icon: CloudRain, color: "var(--blue)" },
    storm: { icon: CloudLightning, color: "var(--yellow)" },
    snow: { icon: CloudSnow, color: "var(--blue)" },
  };
  const entry = $derived(ICONS[id]);
</script>

{#if entry}
  <span class="wi" style:width="{size}px" style:height="{size}px" aria-hidden="true">
    <entry.icon size={Math.round(size * 0.82)} color={entry.color} strokeWidth={1.6} />
  </span>
{/if}

<style>
  /* Lucide draws on a 24-unit grid with no margin, where the old pictures had
     a 38-unit box with air around them: the icon is a touch smaller than its
     box so it weighs the same next to the season cards. */
  .wi {
    flex: none;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }
</style>
