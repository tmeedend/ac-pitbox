<script lang="ts">
  // The timeline of a round (CHAMP§2, CHAMP§14.3): its launches side by side, each
  // with its weather over its sessions at one scale (METEO§2.2), the break
  // where the game starts again marked between them. A race with no lap
  // history has no estimated length — the first state one sees after an
  // import, drawn as such, not as a fault.
  //
  // The banners also pick what the blocks below edit (CHAMP§14.3): one launch,
  // the others dimmed, or the whole round, all of them marked.
  import { i18n, t } from "$lib/i18n/index.svelte";
  import { launchDay } from "$lib/championship/edit";
  import type { ChampionshipView, Round, RoundView, WeatherChoice } from "$lib/championship/championship";
  import { intentOf, weatherName, weathers } from "$lib/championship/weatherNames.svelte";
  import PlanBand from "$lib/components/weather/PlanBand.svelte";
  import WeatherAmbience from "$lib/components/weather/WeatherAmbience.svelte";
  import { trackSun, type TrackSun } from "$lib/launch/launch";
  import { realSky, scenesFor, type AmbienceScene, type AmbienceWeather } from "$lib/weather/ambience";
  import { conditionLabelKey, tileOfPlan } from "$lib/weather/plans";
  import WeatherBadge from "./WeatherBadge.svelte";
  import type { WeatherSlot } from "$lib/weather/weather";

  let {
    view,
    round,
    status,
    launching,
    blocked,
    onstart,
    selected,
    onselect,
    planShown,
  }: {
    view: ChampionshipView;
    round: Round;
    status: RoundView | undefined;
    launching: boolean;
    blocked: boolean;
    onstart: (launch: number) => void;
    /** The launch the blocks below edit; `null` for the whole round. */
    selected: number | null;
    onselect: (launch: number) => void;
    /** Whether the plan made from the round's real weather is drawn: folded
     * by default, the round keeps its surprise (CHAMP§5.5). */
    planShown: boolean;
  } = $props();

  const season = $derived(view.championship.settings.conditions);

  function weatherOf(li: number): WeatherChoice {
    return round.launches[li].overrides.weather ?? round.overrides.weather ?? season.weather;
  }

  /** A fixed plan's slots, or those the round's real weather makes for this
   * launch (CHAMP§5.5); a generated plan or a simple weather has none to draw
   * before the launch (METEO§5.6). */
  function slotsOf(w: WeatherChoice, li: number): WeatherSlot[] | null {
    if (w.type === "real") return realSlots(li);
    if (w.type !== "plan") return null;
    const plan = weathers.plans.find((p) => p.id === w.id);
    return plan && "fixed" in plan.content ? plan.content.fixed : null;
  }

  function realSlots(li: number): WeatherSlot[] | null {
    return status?.launches[li]?.weather_slots ?? null;
  }

  /** What the band draws: a real weather's slots only once asked for. */
  function shownSlots(w: WeatherChoice, li: number): WeatherSlot[] | null {
    return w.type === "real" && !planShown ? null : slotsOf(w, li);
  }

  /** What the band says without slots: the weather's name, or for a real
   * weather still folded, the sky of the start. */
  function intentLabel(w: WeatherChoice, li: number): string {
    const first = w.type === "real" ? realSlots(li)?.[0] : undefined;
    return first ? t("weatherPlan.atStart", { condition: t(conditionLabelKey(first.condition)) }) : weatherName(w);
  }

  // Each launch over its own sky, as on the session screen (CHAMP§14.3,
  // SESSION§3.3): its weather, at its hour, on this track's day. The sun's
  // course comes from the track and the round's date; without it, a generic
  // day.
  let sun = $state<TrackSun | null>(null);
  $effect(() => {
    const id = round.track_id;
    const layout = round.track_layout;
    const date = round.date;
    let stale = false;
    trackSun(id, layout, date)
      .then((s) => {
        if (!stale) sun = s;
      })
      .catch((e) => {
        console.warn("track sun not read", e);
        if (!stale) sun = null;
      });
    return () => {
      stale = true;
    };
  });

  /** What a launch's weather gives the banner: a simple weather by its intent,
   * a fixed plan by its slots, a generated one by its typical condition. */
  function ambienceWeather(w: WeatherChoice, li: number): AmbienceWeather {
    if (w.type === "simple") return { condition: intentOf(w) ?? "few_clouds" };
    if (w.type === "real") return realSky(realSlots(li), planShown) ?? { condition: "few_clouds" };
    const plan = weathers.plans.find((p) => p.id === w.id);
    if (!plan) return { condition: "few_clouds" };
    return "fixed" in plan.content ? { slots: plan.content.fixed } : { condition: tileOfPlan(plan) };
  }

  function scenesOf(li: number): AmbienceScene[] {
    const o = round.launches[li].overrides;
    const hour = o.time_hours ?? round.overrides.time_hours ?? season.time_hours;
    const airC = o.ambient_c ?? round.overrides.ambient_c ?? season.ambient_c;
    return scenesFor(ambienceWeather(weatherOf(li), li), hour, {
      sun,
      windKmh: null,
      windDeg: null,
      season: null,
      airC,
      date: sun?.date ?? round.date,
    });
  }

  /** The weekday a launch runs (CHAMP§6.3), when the weekend has several. */
  function dayLabel(li: number): string | null {
    const day = round.launches.length > 1 ? launchDay(round, li) : null;
    if (!day) return null;
    return new Date(`${day}T00:00:00Z`).toLocaleDateString(i18n.locale, {
      weekday: "short",
      day: "numeric",
      timeZone: "UTC",
    });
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
    <div
      class="group"
      class:sel={round.launches.length > 1 && (selected === null || selected === li)}
      class:dim={selected !== null && selected !== li}
      style:flex={weight(li)}
    >
      <WeatherAmbience scenes={scenesOf(li)} />
      <div class="tag mono">
        <button class="pick" type="button" aria-pressed={selected === li} onclick={() => onselect(li)}
          >{t("championship.round.launchN", { n: li + 1 })}{#if dayLabel(li)} · {dayLabel(li)}{/if}{#if lv?.run} · {t("championship.round.run")}{/if}</button
        >
        <span class="wx"><WeatherBadge weather={w} size={16} band={false} /></span>
      </div>
      <PlanBand
        slots={shownSlots(w, li)}
        intentLabel={shownSlots(w, li) ? null : intentLabel(w, li)}
        timeline={lv?.timeline ?? []}
      />
      {#if lv && !lv.weather_found}<p class="warnbox">{t("championship.round.planMissing")}</p>{/if}
      <!-- DISC§9.2: the game ends every Weekend on a race; after a lone
           qualifying the player leaves it unrun. -->
      {#if l.sessions.some((s) => s.kind === "qualifying" || s.kind === "qualifying_by_exit") && !l.sessions.some((s) => s.kind === "race" || s.kind === "sprint_race")}
        <p class="quit">{t("championship.round.quitAfterQualifying")}</p>
      {/if}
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
  .quit {
    margin: 0;
    font-size: 11px;
    color: var(--muted);
  }
  .row {
    display: flex;
    gap: 0;
    align-items: stretch;
  }
  /* A launch over its own sky. Its own stacking context, so the ambience's
     `z-index: -1` stays above the block and below the band and the button.
     Over the sky, the same glass as the session's Conditions block
     (ConditionsBlock.svelte, `.glass`): the app's ground and line tokens
     made translucent, the greys lifted, the loose text shadowed. */
  .group {
    min-width: 160px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    position: relative;
    isolation: isolate;
    padding: 10px 12px;
    border: 1px solid var(--line);
    --muted: #b3b7c2;
    --panel2: rgb(10 10 15 / 0.5);
    --bg: rgb(8 8 12 / 0.55);
    --raised: rgb(30 30 38 / 0.55);
    --line: rgb(255 255 255 / 0.12);
    text-shadow:
      0 1px 2px rgb(0 0 0 / 0.85),
      0 0 6px rgb(0 0 0 / 0.5);
  }
  /* The launch the blocks below edit: the rosso line of a selection (§7.2ter),
     the others dimmed. With several launches and none picked, all are marked:
     the whole round is edited. A lone launch is the round: nothing to mark. */
  .group.sel {
    outline: 2px solid var(--rosso);
    outline-offset: -2px;
  }
  .group.dim {
    opacity: 0.55;
  }
  .pick {
    background: none;
    border: none;
    padding: 0;
    font: inherit;
    letter-spacing: inherit;
    text-transform: inherit;
    color: inherit;
    cursor: pointer;
  }
  .pick:hover {
    color: var(--txt);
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
