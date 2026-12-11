<script lang="ts">
  // A round's weekend as an agenda (CHAMP§6, CHAMP§14.3): one column per day,
  // each over its own sky, with its sessions in order — their kind, length and
  // hour — and a start button for each start of the game. The starts are the
  // backend's (`RoundView.launches`, deduced once in the crate); this only lays
  // them out and edits the sessions they come from.
  //
  // Only one gesture splits a day: giving a chained session its own time,
  // which says what it costs at that moment (CHAMP§2). Between two starts of
  // the same day, a discreet mark says the game restarts there.
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import type {
    ChampionshipView,
    LaunchView,
    Round,
    RoundView,
    SessionKind,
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
    sessionDays,
  } from "$lib/championship/edit";
  import { GRID_KEYS, SESSION_KEYS, sessionLabel, weekdayLabel } from "$lib/championship/labels";
  import { agendaDays, clock, hoursOf, sessionClocks, splitCost } from "$lib/championship/weekend";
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
  import Frozen from "./Frozen.svelte";

  let {
    view,
    round,
    status,
    launching,
    blocked,
    selected,
    onselect,
    onstart,
    planShown,
  }: {
    view: ChampionshipView;
    round: Round;
    status: RoundView | undefined;
    launching: boolean;
    blocked: boolean;
    /** The day the detail below edits; `null` for the whole weekend. */
    selected: number | null;
    onselect: (day: number | null) => void;
    /** Starts the launch whose first session is `first`. */
    onstart: (first: number) => void;
    /** Whether the plan made from the real weather is drawn (CHAMP§5.5). */
    planShown: boolean;
  } = $props();

  const c = $derived(view.championship);
  const season = $derived(c.settings.conditions);
  /** A round with a result keeps its sessions (CHAMP§3.2): none added, none
   * removed; their lengths and times still change. */
  const shapeFrozen = $derived(view.locks.started_rounds.includes(round.id) ? t("championship.frozen.round") : null);
  const launches = $derived(status?.launches ?? []);
  const days = $derived(agendaDays(launches));
  const dayOf = $derived(sessionDays(launches));
  const several = $derived(days.length > 1);

  const KINDS: SessionKind[] = ["practice", "qualifying", "qualifying_by_exit", "one_lap_qualifying", "race", "sprint_race"];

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

  function ambienceWeather(w: WeatherChoice, l: LaunchView | undefined): AmbienceWeather {
    if (w.type === "simple") return { condition: intentOf(w) ?? "few_clouds" };
    if (w.type === "real") return realSky(l?.weather_slots ?? null, planShown) ?? { condition: "few_clouds" };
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
    const rank = l.sessions[at];
    const ok = await confirm(costHint(l, at), { title: t("championship.agenda.ownTime"), kind: "info" });
    if (!ok) return;
    const start = Math.round((hour ?? l.start_hours) * 12) / 12;
    // A start stays on its day: past midnight, the last five minutes of it.
    await change((r) => (r.sessions[rank].start_hours = Math.min(start, 23 + 55 / 60)));
  }

  function costHint(l: LaunchView, at: number): string {
    return t(
      splitCost(l, at) === "restart_grid"
        ? "championship.agenda.ownTimeGridCost"
        : "championship.agenda.ownTimeCost",
    );
  }

  function setStart(rank: number, text: string) {
    const h = hoursOf(text);
    if (h !== null) void change((r) => (r.sessions[rank].start_hours = h));
  }

  /** The start's hour is its first session's own, or the day's time. */
  function ownStart(rank: number): boolean {
    return round.sessions[rank]?.start_hours != null || (!round.format_overridden && c.settings.spread && c.settings.format[rank]?.start_hours != null);
  }

  /** The day's weather by name; a real weather, by the sky it starts under. */
  function skyLabel(w: WeatherChoice, first: LaunchView | undefined): string {
    const slot = w.type === "real" ? first?.weather_slots?.[0] : undefined;
    return slot ? t("weatherPlan.atStart", { condition: t(conditionLabelKey(slot.condition)) }) : weatherName(w);
  }

  const startLabel = (l: LaunchView, dayStarts: number) =>
    l.run
      ? t("championship.round.runAgain")
      : dayStarts > 1
        ? t("championship.agenda.startSession", { session: t(SESSION_KEYS[round.sessions[l.sessions[0]].kind]) })
        : t("championship.round.start");
</script>

<div class="agenda" class:several>
  {#each days as d, di (d.day)}
    {@const first = d.launches[0]}
    {@const w = weatherOf(d.day)}
    <div class="day" class:sel={selected === d.day} class:dim={selected !== null && selected !== d.day}>
      <WeatherAmbience scenes={scenesOf(d.day, first)} />
      <div class="dh">
        <button
          class="pick"
          type="button"
          aria-pressed={selected === d.day}
          title={t("championship.agenda.pickDay")}
          onclick={() => onselect(selected === d.day ? null : d.day)}
        >
          {dayName(d.day, true)}
        </button>
        {#if several || d.day !== 0}
          <select
            class="input move"
            aria-label={t("championship.agenda.moveDay")}
            value={String(d.day)}
            onchange={(e) => {
              const to = Number(e.currentTarget.value);
              void change((r) => moveDay(r, dayOf, d.day, to));
            }}
          >
            {#each movableDays(days.map((x) => x.day), d.day) as m (m)}
              <option value={String(m)}>{dayName(m)}</option>
            {/each}
          </select>
        {/if}
      </div>
      <div class="sky mono">
        <WeatherBadge weather={w} size={16} band={false} />
        <span class="wn">{skyLabel(w, first)}</span>
      </div>

      {#each d.launches as l, li (l.sessions[0])}
        {#if li > 0}
          <div class="restart">
            <Tooltip text={t("championship.agenda.restart")} align="left">
              <button class="mark" type="button" aria-label={t("championship.agenda.restart")}>↻</button>
            </Tooltip>
          </div>
        {/if}
        {@const clocks = sessionClocks(l)}
        {#each l.sessions as rank, at (rank)}
          {@const s = round.sessions[rank]}
          {@const ck = clocks[at]}
          {#if s}
            <div class="sess">
              <div class="line">
                <span class="kind">{t(SESSION_KEYS[s.kind])}</span>
                <Frozen reason={shapeFrozen}>
                  <button
                    class="x"
                    type="button"
                    title={shapeFrozen ? undefined : t("championship.format.removeSession")}
                    disabled={round.sessions.length < 2 || !!shapeFrozen}
                    onclick={() => void change((r) => removeSession(r, dayOf, rank))}>✕</button
                  >
                </Frozen>
              </div>
              <div class="line">
                <NumberStepper
                  value={s.duration ?? inherited(s.kind)}
                  min={1}
                  max={isRace(s.kind) ? 999 : 600}
                  variant="compact"
                  width={64}
                  onchange={(n: number) => void change((r) => (r.sessions[rank].duration = n))}
                />
                <span class="unit mono">{isRace(s.kind) ? t("championship.format.laps") : t("championship.format.minutes")}</span>
                {#if s.kind === "qualifying"}
                  <!-- DISC§14.3: one session, classified in groups. -->
                  <select
                    class="input"
                    aria-label={t("championship.agenda.groupsLabel")}
                    value={String(s.groups ?? 1)}
                    onchange={(e) => {
                      const n = Number(e.currentTarget.value);
                      void change((r) => (r.sessions[rank].groups = n > 1 ? n : null));
                    }}
                  >
                    {#each [1, 2, 3] as n (n)}<option value={String(n)}>{t("championship.agenda.groups", { n })}</option>{/each}
                  </select>
                {/if}
                {#if at === 0}
                  <input
                    class="input time"
                    type="time"
                    step="300"
                    aria-label={t("championship.agenda.time")}
                    value={clock(l.start_hours)}
                    onchange={(e) => setStart(rank, e.currentTarget.value)}
                  />
                {:else}
                  <span class="calc mono" title={t("championship.agenda.computed")}>
                    ≈ {ck.start === null ? "—" : clock(ck.start)}
                  </span>
                {/if}
              </div>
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
                    {t("championship.agenda.finish", { time: ck.end === null ? "—" : clock(ck.end) })}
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
            </div>
          {/if}
        {/each}
        {#if !l.weather_found}<p class="warnbox">{t("championship.round.planMissing")}</p>{/if}
        <!-- DISC§9.2: the game ends every Weekend on a race; after a lone
             qualifying the player leaves it unrun. -->
        {#if l.sessions.every((r) => !isRace(round.sessions[r]?.kind ?? "race")) && l.sessions.some((r) => round.sessions[r]?.kind !== "practice")}
          <p class="quit">{t("championship.round.quitAfterQualifying")}</p>
        {/if}
        <button
          class="btn start"
          class:btn-primary={!l.run}
          type="button"
          disabled={launching || blocked}
          onclick={() => onstart(l.sessions[0])}
        >
          {startLabel(l, d.launches.length)}
        </button>
      {/each}

      <Frozen reason={shapeFrozen}>
        <select
          class="input add"
          value=""
          aria-label={t("championship.agenda.addSession")}
          disabled={!!shapeFrozen}
          onchange={(e) => {
            const kind = e.currentTarget.value as SessionKind;
            e.currentTarget.value = "";
            void change((r) => addSession(r, dayOf, d.day, kind));
          }}
        >
          <option value="" disabled>+ {t("championship.agenda.addSession")}</option>
          {#each KINDS as k (k)}<option value={k}>{t(SESSION_KEYS[k])}</option>{/each}
        </select>
      </Frozen>
      {#if di === days.length - 1 && d.day < 0}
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
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(200px, 1fr);
    gap: 10px;
    overflow-x: auto;
  }
  /* A day over its own sky. Its own stacking context, so the ambience's
     `z-index: -1` stays above the block and below its controls. Over the
     sky, the same glass as the session's Conditions block: the app's ground
     and line tokens made translucent, the loose text shadowed. */
  .day {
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
  /* The day the detail edits: the rosso line of a selection (§7.2ter). */
  .day.sel {
    outline: 2px solid var(--rosso);
    outline-offset: -2px;
  }
  .day.dim {
    opacity: 0.6;
  }
  .dh {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 6px;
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
  .move {
    width: auto;
    padding: 2px 4px;
    font-size: 11px;
  }
  .sky {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 10px;
    color: var(--muted);
  }
  .wn {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sess {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 6px 8px;
    background: var(--panel2);
    border: 1px solid var(--line);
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
  /* Between two starts of one day: where the game restarts, said on hover
     or focus only. */
  .restart {
    display: flex;
    justify-content: center;
    border-top: 1px dashed var(--line);
    margin-top: 4px;
  }
  .mark {
    background: var(--panel2);
    border: none;
    color: var(--muted);
    font-size: 11px;
    line-height: 14px;
    margin-top: -8px;
    padding: 0 6px;
    cursor: help;
  }
  .start {
    align-self: flex-start;
  }
  .add {
    width: auto;
    align-self: flex-start;
    margin-top: auto;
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
