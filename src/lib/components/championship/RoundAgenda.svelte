<script lang="ts">
  // A round's weekend as a strip (CHAMP§6, CHAMP§14.3): one column per day, all
  // the same size, each over its own sky, its sessions in lines — hour, name,
  // length. It only reads: « Régler le week-end… » (`WeekendDialog`) changes
  // it, and starting is the action bar's, under it. The starts are the
  // backend's (`RoundView.launches`, deduced once in the crate); this lays
  // them out and marks each session with where it stands (`roundRun`). A
  // session run opens its result. Sessions the game chains are linked.
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView, LaunchView, Round, RoundView, SessionKind, WeatherChoice } from "$lib/championship/championship";
  import { gridOf, isRace, sessionLength } from "$lib/championship/edit";
  import { GRID_KEYS, SESSION_KEYS, dayLabel, sessionLabel, sessionName } from "$lib/championship/labels";
  import { sessionMark, type Bar, type SessionMark } from "$lib/championship/roundRun";
  import { agendaDays, clock, dayBlocks, daysLater, type SessionClock, type SessionRow } from "$lib/championship/weekend";
  import { intentOf, weatherName, weathers } from "$lib/championship/weatherNames.svelte";
  import { trackSun, type TrackSun } from "$lib/launch/launch";
  import { realSky, scenesFor, type AmbienceScene, type AmbienceWeather } from "$lib/weather/ambience";
  import { conditionLabelKey, tileOfPlan } from "$lib/weather/plans";
  import WeatherAmbience from "$lib/components/weather/WeatherAmbience.svelte";
  import WeatherIcon from "$lib/components/weather/WeatherIcon.svelte";
  import SessionRules from "./SessionRules.svelte";
  import LiveDot from "./LiveDot.svelte";

  let {
    view,
    round,
    status,
    bar,
    selected = null,
    onselect,
    onresult,
    lit = [],
  }: {
    view: ChampionshipView;
    round: Round;
    status: RoundView | undefined;
    /** Where the round stands: marks the next start and the one in the game. */
    bar: Bar;
    /** The day the weather and conditions blocks edit; `null` for the whole weekend. */
    selected?: number | null;
    /** Picks a day; absent where no block edits one (the return screen). */
    onselect?: (day: number | null) => void;
    /** Shows the result of session `rank`. */
    onresult: (rank: number) => void;
    /** Sessions put forward: the start just back from the game (CHAMP§14.4). */
    lit?: readonly number[];
  } = $props();

  const c = $derived(view.championship);
  const season = $derived(c.settings.conditions);
  const launches = $derived(status?.launches ?? []);
  const days = $derived(agendaDays(launches));
  const several = $derived(days.length > 1);
  const results = $derived(view.results.filter((r) => r.line.round_id === round.id));
  const player = $derived(c.entries.find((e) => e.is_player)?.id ?? null);

  function markOf(rank: number): SessionMark {
    return status ? sessionMark(rank, status, results, bar) : "upcoming";
  }

  /** The player's place in session `rank`, penalties applied. */
  function placeOf(rank: number): number | null {
    const s = view.standings.sessions.find((x) => x.round_id === round.id && x.session === rank);
    const car = s?.cars.find((x) => x.entry_id === player);
    return car && !car.dnf && !car.disqualified ? car.position : null;
  }

  function weatherOf(day: number): WeatherChoice {
    return round.days[String(day)]?.weather ?? round.overrides.weather ?? season.weather;
  }

  // Each day over its own sky, as on the session screen (SESSION§3.3): its
  // weather at its first start's hour, on this track's day.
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

  /** The plan a weather makes is read in the day's banner (CHAMP§5.5). */
  function ambienceWeather(w: WeatherChoice, l: LaunchView | undefined): AmbienceWeather {
    if (w.type === "simple") return { condition: intentOf(w) ?? "few_clouds" };
    if (w.type === "real") return realSky(l?.weather_slots ?? null, true) ?? { condition: "few_clouds" };
    const plan = weathers.plans.find((p) => p.id === w.id);
    if (!plan) return { condition: "few_clouds" };
    return "fixed" in plan.content ? { slots: plan.content.fixed } : { condition: tileOfPlan(plan) };
  }

  function scenesOf(day: number, first: LaunchView | undefined): AmbienceScene[] {
    const o = round.days[String(day)] ?? {};
    return scenesFor(ambienceWeather(weatherOf(day), first), first?.start_hours ?? season.time_hours, {
      sun,
      windKmh: null,
      windDeg: null,
      season: null,
      airC: o.ambient_c ?? round.overrides.ambient_c ?? season.ambient_c,
      date: sun?.date ?? round.date,
    });
  }

  /** Where a start nobody typed comes from. */
  const hourHint = (l: LaunchView) =>
    l.placed ? t(l.placed === "sourced" ? "championship.agenda.realHour" : "championship.agenda.typicalHour") : undefined;

  /** The day's weather by name; a real weather, by the sky it starts under. */
  function skyLabel(w: WeatherChoice, first: LaunchView | undefined): string {
    const slot = w.type === "real" ? first?.weather_slots?.[0] : undefined;
    return slot ? t("weatherPlan.atStart", { condition: t(conditionLabelKey(slot.condition)) }) : weatherName(w);
  }

  const skyIcon = (w: WeatherChoice, first: LaunchView | undefined) =>
    (w.type === "real" ? first?.weather_slots?.[0]?.condition : intentOf(w)) ?? null;

  const lengthUnit = (kind: SessionKind) => (isRace(kind) ? t("championship.format.laps") : t("championship.format.minutes"));
  const kindOf = (rank: number) => round.sessions[rank].kind;
  const lengthOf = (rank: number) => sessionLength(round.sessions[rank], round, season);

  /** A race's grid in words, the session it reads by its name. */
  function gridText(rank: number): string {
    const { rule } = gridOf(c, round.sessions[rank].grid);
    const drawn = status?.drawn_reversals.find(([r]) => r === rank);
    const from = "session" in rule && round.sessions[rule.session] ? sessionLabel(view, round, rule.session, kindOf(rule.session)) : null;
    // The rules' names say « N » for their number, set beside them where they
    // are picked: read, the number takes its place.
    const n = "n" in rule ? rule.n : "last" in rule ? rule.last : "top" in rule ? rule.top : null;
    const name = n === null ? t(GRID_KEYS[rule.type]) : t(GRID_KEYS[rule.type]).replace(/\bN\b/, String(n));
    const text = rule.type === "session_result" && from ? from : [name, from].filter(Boolean).join(" · ");
    return drawn ? `${text} · ${t("championship.agenda.drawnReversed", { n: drawn[1] })}` : text;
  }

  function finishText({ end }: SessionClock): string {
    return end !== null && daysLater(end) > 0
      ? t("championship.agenda.finishLater", { time: clock(end), days: daysLater(end) })
      : t("championship.agenda.finish", { time: end === null ? "—" : clock(end) });
  }

  const hourOf = ({ at, launch, clock: ck }: SessionRow) =>
    at === 0 ? clock(launch.start_hours) : `≈ ${ck.start === null ? "—" : clock(ck.start)}`;
  const hourTitle = ({ at, launch }: SessionRow) => (at === 0 ? hourHint(launch) : t("championship.agenda.computed"));

  /** Cars per group of a qualifying classified in groups (DISC§14.3). */
  const groupSize = (groups: number) => Math.ceil(c.entries.length / groups);
</script>

<!-- Where a session stands, beside its name. -->
{#snippet state(rank: number, mark: SessionMark)}
  {#if mark === "live"}<LiveDot />{/if}
  {#if mark === "passed"}<span class="state mono">{t("championship.agenda.passed")}</span>{/if}
  {#if mark === "run" || mark === "simulated"}
    {@const place = placeOf(rank)}
    <span class="state ok mono">✓{#if place !== null} P{place}{/if}</span>
  {/if}
  {#if mark === "simulated"}<span class="pill">{t("championship.left.simulated")}</span>{/if}
{/snippet}

<!-- A session's line: a button to its result once it has one. -->
{#snippet line(row: SessionRow, mark: SessionMark, name: string, cars: number | null)}
  {#snippet cells()}
    <span class="hour mono" title={hourTitle(row)}>{hourOf(row)}</span>
    <span class="name">{name}{#if cars !== null}<span class="cars">{t("championship.agenda.cars", { count: cars })}</span>{/if}{@render state(row.rank, mark)}</span>
    <span class="len mono">{lengthOf(row.rank)} {lengthUnit(kindOf(row.rank))}</span>
  {/snippet}
  {#if mark === "run" || mark === "simulated"}
    <button class="line" type="button" title={t("championship.agenda.seeResult")} onclick={() => onresult(row.rank)}>{@render cells()}</button>
  {:else}
    <div class="line">{@render cells()}</div>
  {/if}
{/snippet}

<div class="agenda" class:several style:--days={days.length}>
  {#each days as d (d.day)}
    {@const first = d.launches[0]}
    {@const w = weatherOf(d.day)}
    <div class="day" class:sel={selected === d.day} class:dim={selected !== null && selected !== d.day}>
      <WeatherAmbience scenes={scenesOf(d.day, first)} />
      <div class="dh">
        {#if onselect}
          <button
            class="pick"
            type="button"
            aria-pressed={selected === d.day}
            title={t("championship.agenda.pickDay")}
            onclick={() => onselect(selected === d.day ? null : d.day)}
          >
            {dayLabel(round, d.day, true)}
          </button>
        {:else}
          <span class="pick">{dayLabel(round, d.day, true)}</span>
        {/if}
        <span class="sky mono">
          {#if skyIcon(w, first)}<WeatherIcon id={skyIcon(w, first) ?? ""} size={16} />{/if}
          <span class="wn">{skyLabel(w, first)}</span>
        </span>
      </div>

      <div class="sessions">
        {#each dayBlocks(d, status?.knockouts ?? []) as b (b.rows[0].rank)}
          {#if b.knockout}
            <!-- DISC§9.4: each stage is a start, all of them one qualifying. -->
            <div class="sess">
              <div class="line">
                <span class="hour mono"></span>
                <span class="name">{t(SESSION_KEYS[kindOf(b.rows[0].rank)])}</span>
                <span class="len mono">{b.rows.reduce((sum, r) => sum + lengthOf(r.rank), 0)} {t("championship.format.minutes")}</span>
              </div>
              {#each b.rows as row (row.rank)}
                {@const mark = markOf(row.rank)}
                <div class="part {mark}" class:lit={lit.includes(row.rank)}>
                  {@render line(row, mark, sessionName(view, round, row.rank), b.knockout.find((s) => s.session === row.rank)?.cars ?? null)}
                </div>
              {/each}
              <div class="sub"><SessionRules rules={status?.session_rules[b.rows[0].rank]} /></div>
            </div>
          {:else}
            {@const row = b.rows[0]}
            {@const s = round.sessions[row.rank]}
            {#if s}
              {@const mark = markOf(row.rank)}
              <div class="sess {mark}" class:lit={lit.includes(row.rank)} class:chained={row.at > 0}>
                {@render line(row, mark, sessionName(view, round, row.rank), null)}
                {#if mark !== "run" && mark !== "simulated" && mark !== "live"}
                  <div class="sub">
                    {#if (s.groups ?? 1) > 1}
                      <!-- DISC§14.3: one session, classified in groups; the format sets them. -->
                      <span>{t("championship.agenda.inGroups", { n: s.groups ?? 1, size: groupSize(s.groups ?? 1) })}</span>
                    {/if}
                    {#if isRace(s.kind)}
                      <span>{t("championship.agenda.gridRule", { rule: gridText(row.rank) })} · {finishText(row.clock)}</span>
                    {/if}
                    <SessionRules rules={status?.session_rules[row.rank]} fold={isRace(s.kind)} />
                  </div>
                {/if}
              </div>
            {/if}
          {/if}
        {/each}
      </div>
      {#if d.launches.some((l) => !l.weather_found)}<p class="warnbox">{t("championship.round.planMissing")}</p>{/if}
      {#if d === days[days.length - 1] && d.day < 0}
        <!-- Race day is the round's date: a weekend that does not end on it
             says so rather than moving the date behind the driver's back. -->
        <p class="note">{t("championship.agenda.notRaceDay")}</p>
      {/if}
    </div>
  {:else}
    <p class="note">{t("championship.agenda.reading")}</p>
  {/each}
</div>

<style>
  /* One column per day, all as wide and as tall as each other. */
  .agenda {
    display: grid;
    grid-template-columns: repeat(var(--days), minmax(0, 1fr));
    gap: 10px;
  }
  /* A day over its own sky. Its own stacking context, so the ambience's
     `z-index: -1` stays above the block and below its controls. Over the
     sky, the same glass as the session's Conditions block: the app's ground
     and line tokens made translucent, the loose text shadowed. */
  .day {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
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
  /* The day the blocks below edit: the rosso line of a selection (§7.2ter). */
  .day.sel {
    outline: 2px solid var(--rosso);
    outline-offset: -2px;
  }
  .day.dim {
    opacity: 0.6;
  }
  .dh {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .pick {
    background: none;
    border: none;
    padding: 0;
    font: inherit;
    font-weight: 600;
    color: var(--txt);
    cursor: pointer;
    text-align: left;
    text-transform: capitalize;
  }
  span.pick {
    cursor: default;
  }
  .sky {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    font-size: 10px;
    color: var(--muted);
  }
  .wn {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sessions {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  /* A round on one day has the whole width: its sessions side by side. */
  .agenda:not(.several) .sessions {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(230px, 1fr));
  }
  .sess {
    position: relative;
    display: flex;
    flex-direction: column;
    background: var(--panel2);
    border: 1px solid var(--line);
  }
  /* The game runs it straight after the one before: a link across the gap. */
  .sess.chained::before {
    content: "";
    position: absolute;
    top: -9px;
    left: 24px;
    height: 8px;
    border-left: 1px solid var(--muted);
  }
  .agenda:not(.several) .sess.chained::before {
    top: 16px;
    left: -9px;
    width: 8px;
    height: 0;
    border-left: none;
    border-top: 1px solid var(--muted);
  }
  .line {
    display: grid;
    grid-template-columns: 52px minmax(0, 1fr) auto;
    align-items: baseline;
    gap: 6px;
    width: 100%;
    padding: 7px 9px;
    background: none;
    border: none;
    font: inherit;
    color: inherit;
    text-align: left;
    text-shadow: inherit;
  }
  button.line {
    cursor: pointer;
  }
  button.line:hover {
    background: var(--raised);
  }
  .part {
    border-top: 1px solid var(--line);
  }
  .part .line {
    padding-block: 4px;
  }
  .hour,
  .len {
    font-size: 11px;
    color: var(--muted);
    white-space: nowrap;
  }
  .name {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 2px 8px;
    font-size: 12px;
    color: var(--txt);
  }
  .cars {
    font-size: 11px;
    color: var(--muted);
  }
  /* Under the name, in its column. */
  .sub {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 0 9px 8px 67px;
    font-size: 11px;
    line-height: 1.35;
    color: var(--muted);
  }
  .sub > span::first-letter {
    text-transform: uppercase;
  }
  .sub:not(:has(*)) {
    display: none;
  }
  /* Where each session stands (CHAMP§14.3). */
  .sess.next,
  .sess.live {
    border-color: var(--rosso);
  }
  .part.next,
  .part.live {
    box-shadow: inset 2px 0 var(--rosso);
  }
  .sess.live,
  .part.live,
  .sess.lit,
  .part.lit {
    background: var(--rosso-dim);
  }
  .sess.interrupted {
    border-color: var(--yellow);
  }
  .part.interrupted {
    box-shadow: inset 2px 0 var(--yellow);
  }
  .sess.passed,
  .part.passed {
    opacity: 0.6;
  }
  .state {
    font-size: 10px;
    color: var(--muted);
  }
  .state.ok {
    color: var(--green);
  }
  .note {
    margin: 0;
    font-size: 11px;
    color: var(--muted);
  }
  .warnbox {
    margin: 0;
  }
</style>
