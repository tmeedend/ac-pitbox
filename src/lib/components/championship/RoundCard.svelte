<script lang="ts">
  // One card of the calendar (CHAMP§5.1): rank and country, track and layout
  // with the laps, the weather, the state — run with position and points,
  // next, upcoming, or the anomaly that keeps it from running — and the number
  // of launches when there is more than one. No country, no empty box.
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView, Round, RoundView } from "$lib/championship/championship";
  import { roundTag } from "$lib/championship/edit";
  import { ROUND_STATE_KEYS } from "$lib/championship/labels";
  import { cardProblem, issuesOfRound } from "$lib/championship/missing";
  import WeatherBadge from "./WeatherBadge.svelte";

  let {
    view,
    round,
    index,
    status,
    onopen,
  }: { view: ChampionshipView; round: Round; index: number; status: RoundView | undefined; onopen: () => void } = $props();

  const track = $derived(view.tracks[round.track_id]);
  const layoutName = $derived(
    round.track_layout ? (track?.layouts.find((l) => l.id === round.track_layout)?.name ?? round.track_layout) : null,
  );
  const cond = $derived(view.championship.settings.conditions);
  const laps = $derived(round.overrides.race_laps ?? cond.race_laps);
  const weather = $derived(round.launches[0]?.overrides.weather ?? round.overrides.weather ?? cond.weather);
  /** What keeps the round from running — the season's own blockers count:
   * a car missing blocks every round (CHAMP§5.2). */
  const problem = $derived(status?.state === "blocked" ? cardProblem(view.issues, round.id) : null);
  const warned = $derived(issuesOfRound(view.issues, round.id).some((i) => i.severity === "warning"));
</script>

<button
  class="card"
  class:next={status?.state === "next"}
  class:blocked={status?.state === "blocked"}
  class:run={status?.state === "run"}
  type="button"
  onclick={onopen}
>
  <span class="top">
    <span class="n mono">{roundTag(index)}{#if track?.country} · {track.country}{/if}</span>
    <span class="w mono"><WeatherBadge {weather} size={18} /></span>
  </span>
  <span class="trk">{round.name ?? track?.name ?? round.track_id}</span>
  <span class="lay mono">
    {#if round.name && track}{track.name} · {/if}{#if layoutName}{layoutName} · {/if}{t("championship.card.laps", { count: laps })}
  </span>
  <span class="ft mono">
    {#if status?.state === "blocked"}
      <span class="warn">{t(problem ?? "championship.round.blocked")}</span>
    {:else if status}
      <span class:done={status.state === "run"} class:nx={status.state === "next"}>{t(ROUND_STATE_KEYS[status.state])}</span>
    {/if}
    <span class="pos">
      {#if status?.state === "run" && status.player_position != null}
        {t("championship.card.result", { n: status.player_position, points: status.player_points })}
      {:else if round.launches.length > 1}
        {t("championship.card.launches", { count: round.launches.length })}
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
