<script lang="ts">
  // « Régler le week-end… » (CHAMP§6, CHAMP§14.3): the format of a round's
  // weekend, then its days and the sessions still to run — day, hour, length,
  // grid —, one added or taken out. Each change saves as it is made. A session
  // run shows without changing; the strip behind only reads.
  //
  // Only one gesture splits a day: giving a chained session its own time,
  // which says what it costs at that moment (CHAMP§2).
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView, LaunchView, Round, RoundView, SessionKind } from "$lib/championship/championship";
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
    sessionLength,
    setSessionStart,
  } from "$lib/championship/edit";
  import { GRID_KEYS, SESSION_KEYS, dayLabel, sessionLabel, sessionName } from "$lib/championship/labels";
  import { edit } from "$lib/championship/open.svelte";
  import { sessionMark, type Bar } from "$lib/championship/roundRun";
  import { agendaDays, clock, hoursOf, sessionClocks, splitCost } from "$lib/championship/weekend";
  import Modal from "$lib/components/ui/Modal.svelte";
  import NumberStepper from "$lib/components/ui/NumberStepper.svelte";
  import Tooltip from "$lib/components/ui/Tooltip.svelte";
  import GridRulePicker from "./GridRulePicker.svelte";
  import RoundFormatChoice from "./RoundFormatChoice.svelte";

  let {
    view,
    round,
    status,
    bar,
    waiting,
    onclose,
  }: {
    view: ChampionshipView;
    round: Round;
    status: RoundView | undefined;
    bar: Bar;
    /** Sessions just changed, or moved to another day: their starts are not
     * read back yet. */
    waiting: boolean;
    onclose: () => void;
  } = $props();

  const c = $derived(view.championship);
  /** A round with a result keeps its sessions (CHAMP§3.2): none added, none
   * removed; another format is the way to another shape. */
  const started = $derived(view.locks.started_rounds.includes(round.id));
  const launches = $derived(status?.launches ?? []);
  const days = $derived(agendaDays(launches));
  const dayOf = $derived(sessionDays(launches));
  const results = $derived(view.results.filter((r) => r.line.round_id === round.id));

  const KINDS: SessionKind[] = ["practice", "qualifying", "qualifying_by_exit", "one_lap_qualifying", "race", "sprint_race"];

  /** Run, or in the game: it no longer changes. */
  function settled(rank: number): boolean {
    const mark = status ? sessionMark(rank, status, results, bar) : "upcoming";
    return mark === "run" || mark === "simulated" || mark === "live";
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

  /** The start's hour is its first session's own, or the day's time. */
  function ownStart(rank: number): boolean {
    const { spread, format } = c.settings;
    const s = round.sessions[rank];
    if (s?.start_hours != null) return !s.placed || spread;
    return !round.format_overridden && spread && format[rank]?.start_hours != null;
  }
</script>

<!-- Held at the top: a session removed, the next one's ✕ comes under the
     pointer; centred, the whole window moved. -->
<Modal title={t("championship.roundFormat.title")} width="820px" top {onclose}>
  <RoundFormatChoice championship={c} {round} {started} />
  <fieldset disabled={waiting}>
    {#each days as d (d.day)}
      <section class="day">
        <div class="dh">
          <span class="dn">{dayLabel(round, d.day, true)}</span>
          {#if (days.length > 1 || d.day !== 0) && d.launches.every((l) => !l.run)}
            <select
              class="input auto"
              aria-label={t("championship.agenda.moveDay")}
              title={t("championship.agenda.moveDay")}
              value={String(d.day)}
              onchange={(e) => {
                const to = Number(e.currentTarget.value);
                void change((r) => moveDay(r, dayOf, d.day, to, c.settings.spread));
              }}
            >
              {#each movableDays(days.map((x) => x.day), d.day) as m (m)}
                <option value={String(m)}>{dayLabel(round, m)}</option>
              {/each}
            </select>
          {/if}
        </div>
        {#each d.launches as l, li (l.sessions[0])}
          {@const clocks = sessionClocks(l)}
          {#if li > 0}
            <Tooltip text={t("championship.agenda.restart")} align="left">
              <button class="restart" type="button" aria-label={t("championship.agenda.restart")}>↻</button>
            </Tooltip>
          {/if}
          {#each l.sessions as rank, at (rank)}
            {@const s = round.sessions[rank]}
            {@const start = clocks[at].start}
            {#if s}
              {@const fixed = settled(rank)}
              {@const choices = sessionDayChoices(dayOf, rank)}
              <div class="sess" class:fixed>
                <span class="kind">{sessionName(view, round, rank)}</span>
                {#if at === 0}
                  <input
                    class="input time"
                    type="time"
                    step="300"
                    aria-label={t("championship.agenda.time")}
                    value={clock(l.start_hours)}
                    disabled={fixed}
                    onchange={(e) => setStart(rank, l, e.currentTarget)}
                  />
                {:else}
                  <span class="calc mono" title={t("championship.agenda.computed")}>≈ {start === null ? "—" : clock(start)}</span>
                {/if}
                <span class="len">
                  <NumberStepper
                    value={sessionLength(s, round, c.settings.conditions)}
                    min={1}
                    max={isRace(s.kind) ? 999 : 600}
                    variant="compact"
                    width={64}
                    disabled={fixed}
                    onchange={(n: number) => void change((r) => (r.sessions[rank].duration = n))}
                  />
                  <span class="calc mono">{t(isRace(s.kind) ? "championship.format.laps" : "championship.format.minutes")}</span>
                </span>
                <select
                  class="input auto"
                  aria-label={t("championship.agenda.sessionDay")}
                  value={String(d.day)}
                  disabled={fixed || choices.length < 2}
                  onchange={(e) => void toDay(l, at, start, e.currentTarget)}
                >
                  {#each choices as m (m)}<option value={String(m)}>{dayLabel(round, m)}</option>{/each}
                </select>
                <span class="acts">
                  {#if !fixed && at > 0}
                    <Tooltip text={costHint(l, at)} align="left">
                      <button class="link" type="button" onclick={() => void detach(l, at, start)}>
                        {t("championship.agenda.ownTime")}
                      </button>
                    </Tooltip>
                  {:else if !fixed && li > 0 && ownStart(rank)}
                    <button class="link" type="button" onclick={() => void change((r) => (r.sessions[rank].start_hours = null))}>
                      {t("championship.agenda.chain")}
                    </button>
                  {/if}
                </span>
                {#if !started}
                  <button
                    class="x"
                    type="button"
                    title={t("championship.format.removeSession")}
                    aria-label={t("championship.format.removeSession")}
                    disabled={round.sessions.length < 2}
                    onclick={() => void change((r) => removeSession(r, dayOf, rank))}>✕</button
                  >
                {/if}
                {#if isRace(s.kind) && !fixed}
                  {@const { picked } = gridOf(c, s.grid, status?.grids[rank])}
                  <div class="grid">
                    <GridRulePicker
                      rule={picked}
                      sessions={earlier(rank)}
                      inheritLabel={t("championship.format.gridInherited", { rule: t(GRID_KEYS[c.settings.grid.type]) })}
                      onchange={(rule) => void change((r) => (r.sessions[rank].grid = rule))}
                    />
                    {#if picked === null}<span class="origin mono">{t("championship.origin.season")}</span>{/if}
                  </div>
                {/if}
              </div>
            {/if}
          {/each}
        {/each}
        {#if !started}
          <select
            class="input auto"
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
      </section>
    {/each}
  </fieldset>
  {#snippet footer()}
    <button class="btn" type="button" onclick={onclose}>{t("common.close")}</button>
  {/snippet}
</Modal>

<style>
  fieldset {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
    margin: 0;
    padding: 0;
    border: none;
  }
  fieldset:disabled {
    opacity: 0.6;
  }
  .day {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    padding-top: 10px;
    border-top: 1px solid var(--line);
  }
  .dh {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .dn {
    font-weight: 600;
    color: var(--txt);
    text-transform: capitalize;
  }
  /* One line per session, the same columns from day to day. */
  .sess {
    align-self: stretch;
    display: grid;
    grid-template-columns: minmax(0, 1fr) 96px 120px 84px 170px 16px;
    align-items: center;
    gap: 4px 10px;
    padding: 6px 8px;
    background: var(--panel2);
    border: 1px solid var(--line);
  }
  .sess.fixed {
    opacity: 0.6;
  }
  .grid {
    grid-column: 1 / -1;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
  }
  .kind {
    font-size: 12px;
    color: var(--txt2);
  }
  .len {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .calc {
    font-size: 10px;
    color: var(--muted);
  }
  .auto {
    width: auto;
    padding: 2px 4px;
    font-size: 11px;
  }
  .time {
    width: auto;
    padding: 2px 4px;
    font-size: 12px;
  }
  .restart {
    background: var(--panel2);
    border: 1px dashed var(--line);
    color: var(--muted);
    font-size: 11px;
    line-height: 14px;
    padding: 2px 6px;
    cursor: help;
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
</style>
