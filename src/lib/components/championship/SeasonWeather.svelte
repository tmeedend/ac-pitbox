<script lang="ts">
  // The season's weather in the wizard (CHAMP§14.1bis): three cards, each
  // with a small sky, and the chosen one's panel — fixed (sky, air, start:
  // the season's default conditions, CHAMP§5.3), drawn by round (an example
  // draw), or real for a dated season. Then what this installation allows,
  // from the weather's own detection (METEO§3).
  import { onMount } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import type { WeatherKind } from "$lib/championship/wizardCreate";
  import { loadWeathers, optionName, weathers } from "$lib/championship/weatherNames.svelte";
  import { optionOf } from "$lib/championship/weatherIntent";
  import { scenesFor, type AmbienceInput } from "$lib/weather/ambience";
  import { conditionLabelKey } from "$lib/weather/plans";
  import {
    weatherContext,
    weatherSampleSkies,
    type WeatherCondition,
    type WeatherContext,
    type WeatherIntent,
  } from "$lib/weather/weather";
  import Seg from "$lib/components/ui/Seg.svelte";
  import Slider from "$lib/components/ui/Slider.svelte";
  import WeatherAmbience from "$lib/components/weather/WeatherAmbience.svelte";

  let {
    kind = $bindable(),
    intent = $bindable(),
    sky = $bindable(),
    airC = $bindable(),
    hour = $bindable(),
    dated,
    rounds,
    trackId,
  }: {
    kind: WeatherKind;
    intent: WeatherIntent;
    /** The fixed sky: a simple weather's folder; `null` until one is known. */
    sky: string | null;
    airC: number;
    hour: number;
    /** The season has a year: its real weather can be read. */
    dated: boolean;
    /** How many rounds the example draws. */
    rounds: number;
    /** A track of the calendar, which the detection reads RainFX on. */
    trackId: string | null;
  } = $props();

  onMount(() => {
    if (!weathers.loaded) void loadWeathers();
  });

  const around: Omit<AmbienceInput, "condition" | "hour"> = { sun: null, windKmh: null, windDeg: null, season: null, airC: null };
  // The advised sky names the game's folder; its chip is this installation's.
  const fixedOption = $derived(sky ? optionOf(weathers.options, sky) : null);
  const fixedCondition = $derived(fixedOption?.id ?? "few_clouds");
  const cards = $derived([
    { kind: "fixed" as const, scenes: scenesFor({ condition: fixedCondition }, hour, around) },
    {
      kind: "drawn" as const,
      scenes: scenesFor(
        { slots: (["clear", "few_clouds", "light_rain"] as const).map((condition) => ({ condition, duration_min: 20 })) },
        hour,
        around,
      ),
    },
    { kind: "real" as const, scenes: scenesFor({ condition: "scattered_clouds" }, hour, around) },
  ]);

  // The example draw, one sky per round, from the generator itself.
  let sample = $state<WeatherCondition[]>([]);
  $effect(() => {
    const i = intent;
    const n = rounds;
    if (kind !== "drawn" || n === 0) return;
    let current = true;
    weatherSampleSkies(i, n)
      .then((s) => current && (sample = s))
      .catch((e) => console.warn("weather sample not drawn", e));
    return () => (current = false);
  });

  let context = $state<WeatherContext | null>(null);
  $effect(() => {
    const id = trackId;
    context = null;
    if (!id) return;
    let current = true;
    weatherContext(id)
      .then((c) => current && (context = c))
      .catch((e) => console.warn("weather context not read", e));
    return () => (current = false);
  });
  const pure = $derived(!!context?.controllers.some((c) => c.known === "pure_ctrl" || c.known === "pure_ctrl_static"));
  const clock = (h: number) => `${String(Math.floor(h)).padStart(2, "0")}:${String(Math.round((h % 1) * 60)).padStart(2, "0")}`;
</script>

<div class="lbl">{t("championship.wizard.weather")}</div>
<p class="quiet">{t("championship.wizard.weatherAbout")}</p>
<div class="cards">
  {#each cards as c (c.kind)}
    <button
      class="card"
      class:on={kind === c.kind}
      type="button"
      disabled={c.kind === "real" && !dated}
      onclick={() => (kind = c.kind)}
    >
      <span class="sky"><WeatherAmbience scenes={c.scenes} /></span>
      <span class="name">{t(`championship.wizard.weatherKind.${c.kind}`)}</span>
      <span class="quiet small">{t(`championship.wizard.weatherCard.${c.kind}`)}</span>
    </button>
  {/each}
</div>

<div class="panel">
  {#if kind === "fixed"}
    <div class="fixed">
      <div class="skies">
        <div class="lbl-key">{t("championship.wizard.fixedSky")}</div>
        <Seg items={weathers.options.map((o) => ({ value: o.weather ?? o.id, label: optionName(o) }))} value={fixedOption?.weather ?? ""} onselect={(v) => (sky = v)} />
      </div>
      <div>
        <Slider label={t("championship.cond.air")} value={airC} min={5} max={40} display="{airC} °C" oninput={(v) => (airC = v)} />
        <Slider label={t("championship.cond.hour")} value={hour} min={8} max={20} step={0.5} display={clock(hour)} oninput={(v) => (hour = v)} />
      </div>
    </div>
  {:else if kind === "drawn"}
    <Seg
      items={(["dry", "overcast", "wet"] as const).map((k) => ({ value: k, label: t(`championship.wizard.intent.${k}`) }))}
      value={intent}
      onselect={(v) => (intent = v as WeatherIntent)}
    />
    <p class="quiet small">{t("championship.wizard.drawnExample")}</p>
    <div class="draw">
      {#each sample.slice(0, rounds) as c, i (i)}
        <div class="cell"><span class="mono quiet">R{i + 1}</span><span>{t(conditionLabelKey(c))}</span></div>
      {/each}
    </div>
  {:else}
    <p class="quiet">{t("championship.wizard.realExplained")}</p>
  {/if}
  {#if context}
    <p class="quiet small">
      {#if context.csp_version === null}{t("championship.wizard.installNoCsp")}{:else}{t("championship.wizard.installCsp", { version: context.csp_version })}{#if pure}
          {" "}{t("championship.wizard.installPure")}{/if}{/if}
    </p>
  {/if}
</div>

<style>
  .quiet {
    color: var(--muted);
    margin: 0;
  }
  .small {
    font-size: 12px;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 10px;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 0 0 10px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--card);
    color: var(--txt);
    text-align: left;
    cursor: pointer;
    overflow: hidden;
  }
  .card > span:not(.sky) {
    padding: 0 10px;
  }
  .card.on {
    border-color: var(--rosso-border);
  }
  .card:disabled {
    opacity: 0.5;
    cursor: default;
  }
  /* The sky sits behind its own box only (`WeatherAmbience` is z-index -1). */
  .sky {
    position: relative;
    isolation: isolate;
    height: 44px;
  }
  .name {
    font-weight: 600;
  }
  .panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 10px 12px;
    background: var(--panel);
  }
  .fixed {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px;
  }
  /* Every sky in sight: they wrap rather than run over the sliders. */
  .skies {
    min-width: 0;
  }
  .skies :global(.seg) {
    flex-wrap: wrap;
  }
  .draw {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(110px, 1fr));
    gap: 6px;
  }
  .cell {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 6px 8px;
    border: 1px solid var(--line);
    border-radius: 6px;
    font-size: 12px;
  }
</style>
