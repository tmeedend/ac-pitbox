<script lang="ts">
  // The timeline of a round (CHAMP§2, CHAMP§14.3): its launches side by side, each
  // with its weather over its sessions at one scale (METEO§2.2), the break
  // where the game starts again marked between them. A race with no lap
  // history has no estimated length — the first state one sees after an
  // import, drawn as such, not as a fault.
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView, Round, RoundView, WeatherChoice } from "$lib/championship/championship";
  import { weatherName, weathers } from "$lib/championship/weatherNames.svelte";
  import PlanBand from "$lib/components/weather/PlanBand.svelte";
  import WeatherBadge from "./WeatherBadge.svelte";
  import type { WeatherSlot } from "$lib/weather/weather";

  let {
    view,
    round,
    status,
    launching,
    blocked,
    onstart,
  }: {
    view: ChampionshipView;
    round: Round;
    status: RoundView | undefined;
    launching: boolean;
    blocked: boolean;
    onstart: (launch: number) => void;
  } = $props();

  const season = $derived(view.championship.settings.conditions);

  function weatherOf(li: number): WeatherChoice {
    return round.launches[li].overrides.weather ?? round.overrides.weather ?? season.weather;
  }

  /** A fixed plan's slots; a generated plan or a simple weather has none to
   * draw before the launch (METEO§5.6). */
  function slotsOf(w: WeatherChoice): WeatherSlot[] | null {
    if (w.type !== "plan") return null;
    const plan = weathers.plans.find((p) => p.id === w.id);
    return plan && "fixed" in plan.content ? plan.content.fixed : null;
  }

  /** Each launch takes room after its length, an unknown race an hour. */
  function weight(li: number): number {
    const tl = status?.launches[li]?.timeline ?? [];
    const end = tl.reduce((m, s) => Math.max(m, s.start_min + (s.duration_min > 0 ? s.duration_min : 60)), 0);
    return Math.max(end, 20);
  }
</script>

<div class="row">
  {#each round.launches as l, li (li)}
    {#if li > 0}<div class="cut" title={t("championship.round.restart")}><span>↯</span></div>{/if}
    {@const w = weatherOf(li)}
    {@const lv = status?.launches[li]}
    <div class="group" style:flex={weight(li)}>
      <div class="tag mono">
        <span>{t("championship.round.launchN", { n: li + 1 })}{#if lv?.run} · {t("championship.round.run")}{/if}</span>
        <span class="wx"><WeatherBadge weather={w} size={16} band={false} /></span>
      </div>
      <PlanBand
        slots={slotsOf(w)}
        intentLabel={slotsOf(w) ? null : weatherName(w)}
        timeline={lv?.timeline ?? []}
      />
      {#if lv && !lv.weather_found}<p class="warnbox">{t("championship.round.planMissing")}</p>{/if}
      <button
        class="btn"
        class:btn-primary={!lv?.run}
        type="button"
        disabled={launching || blocked}
        onclick={() => onstart(li)}
      >
        {lv?.run ? t("championship.round.runAgain") : t("championship.round.start")}
      </button>
    </div>
  {/each}
</div>

<style>
  .row {
    display: flex;
    gap: 0;
    align-items: stretch;
  }
  .group {
    min-width: 160px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .group .btn {
    align-self: flex-start;
    margin-top: 4px;
  }
  .tag {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    font-size: 9px;
    letter-spacing: 1px;
    color: var(--muted);
    text-transform: uppercase;
  }
  .wx {
    display: flex;
    min-width: 0;
    max-width: 60%;
  }
  .cut {
    flex: none;
    width: 18px;
    position: relative;
    display: flex;
    justify-content: center;
  }
  .cut::before {
    content: "";
    position: absolute;
    top: 0;
    bottom: 0;
    left: 50%;
    width: 2px;
    background: var(--rosso);
  }
  .cut span {
    position: relative;
    top: 26px;
    background: var(--panel2);
    color: var(--rosso-bright);
    font-size: 10px;
    height: 14px;
    line-height: 14px;
  }
  .warnbox {
    margin: 0;
  }
</style>
