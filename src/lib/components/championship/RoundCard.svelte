<script lang="ts">
  // One card of the calendar (CHAMP§5.1): rank and the country's flag, the
  // date, the name, track and layout with the laps, the weather, the state —
  // run with position and points, next, upcoming, or the anomaly that keeps
  // it from running —, its weekend format when it is not the season's, and
  // the days its weekend spans when it runs on more than one. The country is
  // a flag, its name on hover: the header is narrow, and
  // a name ("UNITED KINGDOM") took two lines and cut the weather's label.
  // No flag, no empty box.
  import { i18n, t } from "$lib/i18n/index.svelte";
  import { countryLabel, flagFor, loadFlags } from "$lib/flags.svelte";
  import type { ChampionshipView, Round, RoundView } from "$lib/championship/championship";
  import { roundLaps, roundTag, sameWeekend, templateNamed } from "$lib/championship/edit";
  import { ROUND_STATE_KEYS, TEMPLATE_KEYS, weekdayLabel, counted } from "$lib/championship/labels";
  import { weekendTemplates } from "$lib/championship/templates.svelte";
  import { cardProblem, issuesOfRound, WEATHER_READING } from "$lib/championship/missing";
  import { readingFailed } from "$lib/championship/realWeather";
  import { realReader } from "$lib/championship/realWeatherReader.svelte";
  import { isSprintWeekend } from "$lib/championship/weekend";
  import WeatherBadge from "./WeatherBadge.svelte";

  let {
    view,
    round,
    index,
    status,
    onopen,
    onpress,
  }: {
    view: ChampionshipView;
    round: Round;
    index: number;
    status: RoundView | undefined;
    onopen: () => void;
    /** A press that may become a drag to another slot (CHAMP§5.7). */
    onpress?: (e: MouseEvent) => void;
  } = $props();

  const track = $derived(view.tracks[round.track_id]);
  const layoutName = $derived(
    round.track_layout ? (track?.layouts.find((l) => l.id === round.track_layout)?.name ?? round.track_layout) : null,
  );
  const cond = $derived(view.championship.settings.conditions);
  const laps = $derived(roundLaps(round, cond));
  /** Race day's weather (CHAMP§6.3): the round's date is the race's. */
  const weather = $derived(round.days["0"]?.weather ?? round.overrides.weather ?? cond.weather);
  /** What keeps the round from running — the season's own blockers count:
   * a car missing blocks every round (CHAMP§5.2). */
  const reading = $derived(!readingFailed(cond.weather, round, status, realReader.failed));
  const problem = $derived(status?.state === "blocked" ? cardProblem(view.issues, round.id, reading) : null);
  /** Only waiting for its weather: nothing to fix. */
  const waits = $derived(problem === WEATHER_READING);
  const warned = $derived(issuesOfRound(view.issues, round.id).some((i) => i.severity === "warning"));

  // The weekend format, when the round has one of its own that differs from
  // the season's (CHAMP§5.1): « Sprint », its template's name, else « Own format ».
  const formatChip = $derived.by(() => {
    if (!round.format_overridden || sameWeekend(round.sessions, view.championship.settings.format)) return null;
    const mine = templateNamed(round.sessions, weekendTemplates(), view.ruleset.recommended?.format);
    const sprint = isSprintWeekend(round.sessions) && !isSprintWeekend(view.championship.settings.format);
    if (sprint && (!mine || mine === "modern_sprint")) return t("championship.card.sprint");
    return mine ? t(TEMPLATE_KEYS[mine]) : t("championship.card.ownFormat");
  });
  /** The days the weekend spans, `Fri–Sun`, once it runs on more than one. */
  const span = $derived.by(() => {
    const first = Math.min(0, ...(status?.launches ?? []).map((l) => l.day));
    if (first === 0) return null;
    const from = weekdayLabel(round, first);
    const to = weekdayLabel(round, 0);
    return from && to ? `${from}–${to}` : counted("days", 1 - first);
  });

  // Idempotent: every component showing a flag asks for the table.
  $effect(() => {
    void loadFlags();
  });
  const flag = $derived(track?.country ? flagFor(track.country) : null);
  /** Day and month; the year too when the season spans two (CHAMP§5.1). */
  const spansYears = $derived(new Set(view.championship.rounds.map((r) => r.date?.slice(0, 4))).size > 1);
  const dateText = $derived(
    round.date
      ? new Date(`${round.date}T00:00:00Z`).toLocaleDateString(i18n.locale, {
          day: "numeric",
          month: "short",
          ...(spansYears ? { year: "numeric" } : {}),
          timeZone: "UTC",
        })
      : null,
  );
</script>

<button
  class="card"
  class:next={status?.state === "next"}
  class:blocked={status?.state === "blocked" && !waits}
  class:run={status?.state === "run"}
  type="button"
  onclick={onopen}
  onmousedown={onpress}
>
  <span class="top">
    <span class="n mono">
      {roundTag(index)}
      {#if flag && track?.country}<img class="flag" src={flag} alt={countryLabel(track.country)} title={countryLabel(track.country)} />{/if}
      {#if dateText}<span class="date">{dateText}</span>{/if}
    </span>
    <span class="w mono"><WeatherBadge {weather} {round} {status} size={18} /></span>
  </span>
  <span class="trk">{round.name ?? track?.name ?? round.track_id}</span>
  <span class="lay mono">
    {#if round.name && track}{t("championship.card.at", { track: track.name })}{" · "}{/if}{#if layoutName && layoutName !== track?.name}{layoutName}{" · "}{/if}{counted("laps", laps)}
  </span>
  {#if formatChip || span}
    <span class="chips mono">
      {#if formatChip}<span class="chip">{formatChip}</span>{/if}
      {#if span}<span class="chip">{span}</span>{/if}
    </span>
  {/if}
  <span class="ft mono">
    {#if status?.state === "blocked"}
      <span class:warn={!waits}>{t(problem ?? "championship.round.blocked")}</span>
    {:else if status}
      <span class:done={status.state === "run"} class:nx={status.state === "next"}>{t(ROUND_STATE_KEYS[status.state])}</span>
    {/if}
    <span class="pos">
      {#if status?.state === "run" && status.player_position != null}
        {t("championship.card.result", { n: status.player_position, points: status.player_points })}
      {:else if warned}
        <span class="warn">{t("championship.card.warning")}</span>
      {/if}
    </span>
  </span>
</button>

<style>
  .card {
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 10px 12px;
    text-align: left;
    background: var(--panel2);
    border: 1px solid var(--line);
    color: inherit;
    cursor: pointer;
    min-height: 104px;
  }
  .card:hover {
    border-color: var(--faint);
  }
  .card.next {
    border-color: var(--rosso-border);
  }
  .card.blocked {
    border-color: #4a4426;
  }
  .top {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }
  .n {
    flex: none;
    white-space: nowrap;
    display: flex;
    align-items: center;
    gap: 6px;
  }
  /* The app's one flag size (TrackInfoBlock, the tech sheet, the filters). */
  .flag {
    width: 16px;
    height: 12px;
    object-fit: cover;
    border: 1px solid var(--line);
  }
  .date {
    color: var(--txt2);
    letter-spacing: 0;
    text-transform: none;
  }
  .n,
  .w {
    font-size: 9px;
    letter-spacing: 1px;
    color: var(--muted);
    text-transform: uppercase;
  }
  .w {
    display: flex;
    justify-content: flex-end;
    min-width: 0;
    max-width: 60%;
  }
  .trk {
    font-size: 13px;
    color: var(--txt);
    margin-top: 4px;
    overflow-wrap: anywhere;
  }
  .lay {
    font-size: 9.5px;
    color: var(--muted);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-top: 2px;
  }
  .chip {
    font-size: 9px;
    padding: 1px 5px;
    border: 1px solid var(--line);
    color: var(--txt2);
  }
  .ft {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    margin-top: auto;
    padding-top: 7px;
    border-top: 1px solid var(--line);
    font-size: 9px;
    letter-spacing: 0.8px;
    text-transform: uppercase;
    color: var(--muted);
  }
  .done {
    color: var(--txt2);
  }
  .nx {
    color: var(--rosso-bright);
  }
  .warn {
    color: var(--yellow);
  }
  .pos {
    color: var(--txt2);
  }
</style>
