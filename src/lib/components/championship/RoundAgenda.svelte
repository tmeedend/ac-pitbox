<script lang="ts">
  // A round's weekend as a strip (CHAMP§6, CHAMP§14.3): the days from left to
  // right, each over its own sky, its sessions side by side. The starts are
  // the backend's (`RoundView.launches`, deduced once in the crate); this lays
  // them out, marks each session with where it stands (`roundRun`), and edits
  // the sessions still to run. A session run no longer changes: a click shows
  // its result. Starting is the action bar's, under the strip.
  //
  // Only one gesture splits a day: giving a chained session its own time,
  // which says what it costs at that moment (CHAMP§2). Between two starts,
  // a mark says the game restarts there.
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import type {
    ChampionshipView,
    LaunchView,
    Round,
    RoundView,
    SessionKind,
    StoredResult,
    WeatherChoice,
  } from "$lib/championship/championship";
  import {
    addSession,
    gridOf,
    isRace,
    movableDays,
    moveDay,
    ownWeekend,
    removeSession,
    sessionDayChoices,
    sessionDays,
    setSessionStart,
  } from "$lib/championship/edit";
  import { GRID_KEYS, SESSION_KEYS, sessionLabel, weekdayLabel } from "$lib/championship/labels";
  import { agendaDays, clock, daysLater, hoursOf, sessionClocks, splitCost } from "$lib/championship/weekend";
  import { sessionMark, type Bar, type SessionMark } from "$lib/championship/roundRun";
  import { edit } from "$lib/championship/open.svelte";
  import { intentOf, weatherName, weathers } from "$lib/championship/weatherNames.svelte";
  import { trackSun, type TrackSun } from "$lib/launch/launch";
  import { realSky, scenesFor, type AmbienceScene, type AmbienceWeather } from "$lib/weather/ambience";
  import { conditionLabelKey, tileOfPlan } from "$lib/weather/plans";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import Tooltip from "$lib/components/ui/Tooltip.svelte";
  import WeatherAmbience from "$lib/components/weather/WeatherAmbience.svelte";
  import WeatherBadge from "./WeatherBadge.svelte";
  import GridRulePicker from "./GridRulePicker.svelte";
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
  /** A round with a result keeps its sessions (CHAMP§3.2): none added, none
   * removed; « Format de la manche… » is the way to another shape. */
  const started = $derived(view.locks.started_rounds.includes(round.id));
  const launches = $derived(status?.launches ?? []);
  const days = $derived(agendaDays(launches));
  const dayOf = $derived(sessionDays(launches));
  const several = $derived(days.length > 1);
  const results = $derived(view.results.filter((r) => r.line.round_id === round.id));
  const player = $derived(c.entries.find((e) => e.is_player)?.id ?? null);

  const KINDS: SessionKind[] = ["practice", "qualifying", "qualifying_by_exit", "one_lap_qualifying", "race", "sprint_race"];

  function markOf(rank: number): SessionMark {
    return status ? sessionMark(rank, status, results, bar) : "upcoming";
  }

  /** The player's place in session `rank`, penalties applied. */
  function placeOf(rank: number): number | null {
    const s = view.standings.sessions.find((x) => x.round_id === round.id && x.session === rank);
    const car = s?.cars.find((x) => x.entry_id === player);
    return car && !car.dnf && !car.disqualified ? car.position : null;
  }

  /** Changes this round's own weekend: a round that followed the season's
   * takes it first, its days and times included (CHAMP§6.3). */
  function change(f: (r: Round) => void) {
    return edit((x) => {
      const r = x.rounds.find((y) => y.id === round.id);
      if (!r) return;
      ownWeekend(x, r);
      f(r);
    });
  }

  function inherited(kind: SessionKind): number {
    if (kind === "practice") return round.overrides.practice_min ?? season.practice_min;
    if (kind === "qualifying" || kind === "qualifying_by_exit" || kind === "one_lap_qualifying") return round.overrides.qualifying_min ?? season.qualifying_min;
    return round.overrides.race_laps ?? season.race_laps;
  }

  function dayName(day: number, long = false): string {
    return weekdayLabel(round, day, long) ?? t("championship.agenda.dayOffset", { n: day });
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

  /** The earlier sessions a race's grid may be the result of: the
   * qualifying sessions and the races before it. */
  function earlier(rank: number) {
    return round.sessions
      .map((s, r) => ({ s, r }))
      .filter(({ s, r }) => r < rank && s.kind !== "practice")
      .map(({ s, r }) => ({
        rank: r,
        label: sessionLabel(view, round, r, s.kind),
        race: s.kind === "race" || s.kind === "sprint_race",
      }));
  }

  /** Gives a chained session a start of its own, at the hour it would have
   * run — nothing moves on the clock — once its cost is accepted. */
  async function detach(l: LaunchView, at: number, hour: number | null) {
    if (await splitAccepted(l, at)) await place(l.sessions[at], l.day, hour ?? l.start_hours);
  }

  const splitAccepted = (l: LaunchView, at: number) =>
    confirm(costHint(l, at), { title: t("championship.agenda.ownTime"), kind: "info" });

  /** Session `rank` started by hand, between its neighbours (CHAMP§6.3). */
  const place = (rank: number, day: number, hour: number) =>
    change((r) => setSessionStart(r, launches, rank, day, hour, c.settings.spread));

  /** A session to another day, at the hour it had: out of a chain, it costs
   * what splitting it costs. */
  async function toDay(l: LaunchView, at: number, hour: number | null, select: HTMLSelectElement) {
    const day = Number(select.value);
    if (at === 0 || (await splitAccepted(l, at))) await place(l.sessions[at], day, hour ?? l.start_hours);
    // Refused, the list goes back to the day the session has.
    select.value = String(dayOf.get(l.sessions[at]) ?? 0);
  }

  function costHint(l: LaunchView, at: number): string {
    return t(
      splitCost(l, at) === "restart_grid"
        ? "championship.agenda.ownTimeGridCost"
        : "championship.agenda.ownTimeCost",
    );
  }

  function setStart(rank: number, l: LaunchView, input: HTMLInputElement) {
    const h = hoursOf(input.value);
    if (h !== null) void place(rank, l.day, h);
    // Held between its neighbours, it may not be the hour typed: said at once,
    // the round is changed before it is saved.
    input.value = clock(h === null ? l.start_hours : (round.sessions[rank].start_hours ?? l.start_hours));
  }

  /** Where a start nobody typed comes from. */
  const hourHint = (l: LaunchView) =>
    l.placed ? t(l.placed === "sourced" ? "championship.agenda.realHour" : "championship.agenda.typicalHour") : undefined;

  /** The start's hour is its first session's own, or the day's time. */
  function ownStart(rank: number): boolean {
    const { spread, format } = c.settings;
    const s = round.sessions[rank];
    if (s?.start_hours != null) return !s.placed || spread;
    return !round.format_overridden && spread && format[rank]?.start_hours != null;
  }

  /** The day's weather by name; a real weather, by the sky it starts under. */
  function skyLabel(w: WeatherChoice, first: LaunchView | undefined): string {
    const slot = w.type === "real" ? first?.weather_slots?.[0] : undefined;
    return slot ? t("weatherPlan.atStart", { condition: t(conditionLabelKey(slot.condition)) }) : weatherName(w);
  }

  const lengthUnit = (kind: SessionKind) => (isRace(kind) ? t("championship.format.laps") : t("championship.format.minutes"));
  /** Cars per group of a qualifying classified in groups (DISC§14.3). */
  const groupSize = (groups: number) => Math.ceil(c.entries.length / groups);
</script>

<div class="agenda" class:several>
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
            {dayName(d.day, true)}
          </button>
        {:else}
          <span class="pick">{dayName(d.day, true)}</span>
        {/if}
        <span class="sky mono">
          <WeatherBadge weather={w} size={16} band={false} />
          <span class="wn">{skyLabel(w, first)}</span>
        </span>
        {#if (several || d.day !== 0) && d.launches.every((l) => !l.run)}
          <select
            class="input move"
            aria-label={t("championship.agenda.moveDay")}
            value={String(d.day)}
            onchange={(e) => {
              const to = Number(e.currentTarget.value);
              void change((r) => moveDay(r, dayOf, d.day, to, c.settings.spread));
            }}
          >
            {#each movableDays(days.map((x) => x.day), d.day) as m (m)}
              <option value={String(m)}>{dayName(m)}</option>
            {/each}
          </select>
        {/if}
      </div>

      <div class="row">
        {#each d.launches as l, li (l.sessions[0])}
          {@const clocks = sessionClocks(l)}
          <div class="start">
            <div class="chain-row">
              {#if li > 0}
                <Tooltip text={t("championship.agenda.restart")} align="left">
                  <button class="restart" type="button" aria-label={t("championship.agenda.restart")}>↻</button>
                </Tooltip>
              {/if}
              {#each l.sessions as rank, at (rank)}
                {@const s = round.sessions[rank]}
                {@const ck = clocks[at]}
                {@const mark = markOf(rank)}
                {#if s}
                  {#if at > 0}<span class="chain" aria-hidden="true"></span>{/if}
                  {#if mark === "run" || mark === "simulated"}
                    {@const place = placeOf(rank)}
                    <button class="sess {mark}" class:lit={lit.includes(rank)} type="button" title={t("championship.agenda.seeResult")} onclick={() => onresult(rank)}>
                      <span class="line">
                        <span class="kind">{t(SESSION_KEYS[s.kind])}</span>
                        <span class="state mono">✓{#if place !== null} P{place}{/if}</span>
                      </span>
                      <span class="line calc mono">
                        {s.duration ?? inherited(s.kind)} {lengthUnit(s.kind)} · {at === 0 ? clock(l.start_hours) : `≈ ${ck.start === null ? "—" : clock(ck.start)}`}
                      </span>
                      {#if mark === "simulated"}<span class="pill">{t("championship.left.simulated")}</span>{/if}
                    </button>
                  {:else}
                    <div class="sess {mark}" class:lit={lit.includes(rank)}>
                      <div class="line">
                        <span class="kind">{t(SESSION_KEYS[s.kind])}</span>
                        {#if mark === "live"}<LiveDot />{/if}
                        {#if mark === "passed"}<span class="state mono">{t("championship.agenda.passed")}</span>{/if}
                        {#if !started}
                          <button
                            class="x"
                            type="button"
                            title={t("championship.format.removeSession")}
                            disabled={round.sessions.length < 2}
                            onclick={() => void change((r) => removeSession(r, dayOf, rank))}>✕</button
                          >
                        {/if}
                      </div>
                      <div class="line">
                        <NumberStepper
                          value={s.duration ?? inherited(s.kind)}
                          min={1}
                          max={isRace(s.kind) ? 999 : 600}
                          variant="compact"
                          width={64}
                          disabled={mark === "live"}
                          onchange={(n: number) => void change((r) => (r.sessions[rank].duration = n))}
                        />
                        <span class="unit mono">{lengthUnit(s.kind)}</span>
                        {#if at === 0}
                          <input
                            class="input time"
                            type="time"
                            step="300"
                            aria-label={t("championship.agenda.time")}
                            title={hourHint(l)}
                            value={clock(l.start_hours)}
                            disabled={mark === "live"}
                            onchange={(e) => setStart(rank, l, e.currentTarget)}
                          />
                        {:else}
                          <span class="calc mono" title={t("championship.agenda.computed")}>
                            ≈ {ck.start === null ? "—" : clock(ck.start)}
                          </span>
                        {/if}
                      </div>
                      {#if mark !== "live"}
                        {@const choices = sessionDayChoices(dayOf, rank)}
                        {#if choices.length > 1}
                          <div class="line">
                            <select
                              class="input move"
                              aria-label={t("championship.agenda.sessionDay")}
                              value={String(d.day)}
                              onchange={(e) => void toDay(l, at, ck.start, e.currentTarget)}
                            >
                              {#each choices as m (m)}<option value={String(m)}>{dayName(m)}</option>{/each}
                            </select>
                          </div>
                        {/if}
                      {/if}
                      {#if (s.groups ?? 1) > 1}
                        <!-- DISC§14.3: one session, classified in groups; the format sets them. -->
                        <span class="calc">{t("championship.agenda.inGroups", { n: s.groups ?? 1, size: groupSize(s.groups ?? 1) })}</span>
                      {/if}
                      {#if mark !== "live"}
                        <div class="line acts">
                          {#if at > 0}
                            <Tooltip text={costHint(l, at)} align="left">
                              <button class="link" type="button" onclick={() => void detach(l, at, ck.start)}>
                                {t("championship.agenda.ownTime")}
                              </button>
                            </Tooltip>
                          {:else if li > 0 && ownStart(rank)}
                            <button class="link" type="button" onclick={() => void change((r) => (r.sessions[rank].start_hours = null))}>
                              {t("championship.agenda.chain")}
                            </button>
                          {/if}
                          {#if isRace(s.kind)}
                            <span class="calc mono">
                              {#if ck.end !== null && daysLater(ck.end) > 0}
                                {t("championship.agenda.finishLater", { time: clock(ck.end), days: daysLater(ck.end) })}
                              {:else}
                                {t("championship.agenda.finish", { time: ck.end === null ? "—" : clock(ck.end) })}
                              {/if}
                            </span>
                          {/if}
                        </div>
                        {#if isRace(s.kind)}
                          {@const g = gridOf(c, s.grid)}
                          <div class="line">
                            <GridRulePicker
                              rule={s.grid}
                              sessions={earlier(rank)}
                              inheritLabel={t("championship.format.gridInherited", { rule: t(GRID_KEYS[c.settings.grid.type]) })}
                              onchange={(rule) => void change((r) => (r.sessions[rank].grid = rule))}
                            />
                            {#if g.inherited}<span class="origin mono">{t("championship.origin.season")}</span>{/if}
                            {#each status?.drawn_reversals.filter(([r]) => r === rank) ?? [] as [, n] (n)}
                              <span class="calc mono">{t("championship.agenda.drawnReversed", { n })}</span>
                            {/each}
                          </div>
                        {/if}
                        <SessionRules rules={status?.session_rules[rank]} />
                      {/if}
                    </div>
                  {/if}
                {/if}
              {/each}
            </div>
            {#if !l.weather_found}<p class="warnbox">{t("championship.round.planMissing")}</p>{/if}
            <!-- DISC§9.2: the game ends every Weekend on a race; after a lone
                 qualifying the player leaves it unrun. -->
            {#if !l.run && l.sessions.every((r) => !isRace(round.sessions[r]?.kind ?? "race")) && l.sessions.some((r) => round.sessions[r]?.kind !== "practice")}
              <p class="quit">{t("championship.round.quitAfterQualifying")}</p>
            {/if}
          </div>
        {/each}
        {#if !started}
          <select
            class="input add"
            value=""
            aria-label={t("championship.agenda.addSession")}
            onchange={(e) => {
              const kind = e.currentTarget.value as SessionKind;
              e.currentTarget.value = "";
              void change((r) => addSession(r, dayOf, d.day, kind));
            }}
          >
            <option value="" disabled>+ {t("championship.agenda.addSession")}</option>
            {#each KINDS as k (k)}<option value={k}>{t(SESSION_KEYS[k])}</option>{/each}
          </select>
        {/if}
      </div>
      {#if d === days[days.length - 1] && d.day < 0}
        <!-- Race day is the round's date: a weekend that does not end on it
             says so rather than moving the date behind the driver's back. -->
        <p class="quit">{t("championship.agenda.notRaceDay")}</p>
      {/if}
    </div>
  {:else}
    <p class="quit">{t("championship.agenda.reading")}</p>
  {/each}
</div>

<style>
  .agenda {
    display: flex;
    gap: 10px;
    overflow-x: auto;
  }
  /* A day over its own sky. Its own stacking context, so the ambience's
     `z-index: -1` stays above the block and below its controls. Over the
     sky, the same glass as the session's Conditions block: the app's ground
     and line tokens made translucent, the loose text shadowed. */
  .day {
    flex: 1 1 auto;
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
  .move {
    width: auto;
    margin-left: auto;
    padding: 2px 4px;
    font-size: 11px;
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
  /* The sessions of a day, side by side: chained ones by a line, two starts
     by the restart mark. */
  .row {
    display: flex;
    align-items: flex-start;
    flex-wrap: wrap;
    gap: 8px 0;
  }
  /* One start of the game: its chained sessions in a row, its notes under. */
  .start {
    display: flex;
    flex-direction: column;
    gap: 4px;
    max-width: 100%;
  }
  .chain-row {
    display: flex;
    align-items: flex-start;
  }
  .chain {
    align-self: center;
    flex-shrink: 0;
    width: 10px;
    border-top: 1px solid var(--line);
  }
  .restart {
    align-self: center;
    margin: 0 6px;
    background: var(--panel2);
    border: 1px dashed var(--line);
    color: var(--muted);
    font-size: 11px;
    line-height: 14px;
    padding: 2px 6px;
    cursor: help;
  }
  .sess {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 150px;
    max-width: 300px;
    padding: 6px 8px;
    background: var(--panel2);
    border: 1px solid var(--line);
    font: inherit;
    color: inherit;
    text-align: left;
  }
  /* Where each session stands (CHAMP§14.3). */
  .sess.next {
    border-color: var(--rosso);
  }
  .sess.live {
    background: var(--rosso-dim);
    border-color: var(--rosso);
  }
  .sess.interrupted {
    border-color: var(--yellow);
  }
  .sess.passed {
    opacity: 0.6;
  }
  .sess.lit {
    background: var(--rosso-dim);
  }
  button.sess {
    cursor: pointer;
  }
  button.sess:hover {
    border-color: var(--muted);
  }
  .sess.run .state,
  .sess.simulated .state {
    color: var(--green);
  }
  .sess .pill {
    align-self: flex-start;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .kind {
    flex: 1;
    font-size: 12px;
    color: var(--txt2);
  }
  .state {
    font-size: 10px;
    color: var(--muted);
  }
  .unit,
  .calc {
    font-size: 10px;
    color: var(--muted);
  }
  .time {
    width: auto;
    padding: 2px 4px;
    font-size: 12px;
  }
  .acts:empty {
    display: none;
  }
  .origin {
    font-size: 9px;
    letter-spacing: 0.8px;
    text-transform: uppercase;
    color: var(--muted);
  }
  .x,
  .link {
    background: none;
    border: none;
    padding: 0;
    font-size: 11px;
    color: var(--muted);
    cursor: pointer;
  }
  .link {
    text-decoration: underline;
  }
  .x:disabled {
    visibility: hidden;
  }
  .add {
    width: auto;
    align-self: center;
    margin-left: 10px;
  }
  .start .quit {
    max-width: 320px;
  }
  .quit {
    margin: 0;
    font-size: 11px;
    color: var(--muted);
  }
  .warnbox {
    margin: 0;
  }
</style>
