<script lang="ts">
  // The season's weather in the wizard (CHAMP§14.1bis): fixed, drawn by
  // round, or real for a dated season.
  import { t } from "$lib/i18n/index.svelte";
  import type { WeatherKind } from "$lib/championship/wizardCreate";
  import type { WeatherIntent } from "$lib/weather/weather";
  import Seg from "$lib/components/ui/Seg.svelte";

  let {
    kind = $bindable(),
    intent = $bindable(),
    dated,
  }: {
    kind: WeatherKind;
    intent: WeatherIntent;
    /** The season has a year: its real weather can be read. */
    dated: boolean;
  } = $props();
</script>

<div class="lbl">{t("championship.wizard.weather")}</div>
<Seg
  items={[
    { value: "fixed", label: t("championship.wizard.weatherKind.fixed") },
    { value: "drawn", label: t("championship.wizard.weatherKind.drawn") },
    { value: "real", label: t("championship.wizard.weatherKind.real"), disabled: !dated },
  ]}
  value={kind}
  onselect={(v) => (kind = v as WeatherKind)}
/>
{#if kind === "drawn"}
  <Seg
    items={(["dry", "overcast", "wet"] as const).map((k) => ({ value: k, label: t(`championship.wizard.intent.${k}`) }))}
    value={intent}
    onselect={(v) => (intent = v as WeatherIntent)}
  />
{/if}
