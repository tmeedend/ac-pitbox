<script lang="ts">
  // What a round's sessions gave (CHAMP§9.3, CHAMP§10.2, CHAMP§14.3): one tab per
  // session run, the latest first and open, in its final order — penalties
  // applied — with its points, and the way to add a penalty to a line. A
  // multiclass line adds its place and points in its class. « Recourir cette
  // séance… » clears its start, once told what goes; the action bar then
  // offers it again.
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { fmtLap } from "$lib/results/returnView";
  import {
    clearLaunch,
    deletePenalty,
    type ChampionshipView,
    type Round,
    type ScoredSession,
  } from "$lib/championship/championship";
  import { reload } from "$lib/championship/open.svelte";
  import { PENALTY_KEYS, SESSION_KEYS, penaltyReason, sessionLabel } from "$lib/championship/labels";
  import { driverCar, driverName, penaltyValue } from "$lib/championship/standingsView";
  import { categoryOf, isMulticlass } from "$lib/championship/classes";
  import Tabs from "$lib/components/ui/Tabs.svelte";
  import PenaltyDialog from "./PenaltyDialog.svelte";
  import CategoryBadge from "./CategoryBadge.svelte";

  let {
    view,
    round,
    shown = $bindable(null),
    disabled,
  }: {
    view: ChampionshipView;
    round: Round;
    /** The session whose tab is open; `null`: the latest run. */
    shown?: number | null;
    /** No start may be cleared now: one is in the game or leaving. */
    disabled: boolean;
  } = $props();

  const sessions = $derived(
    view.standings.sessions.filter((s) => s.round_id === round.id).sort((a, b) => b.session - a.session),
  );
  const c = $derived(view.championship);
  const multiclass = $derived(isMulticlass(view.ruleset));
  const status = $derived(view.rounds.find((r) => r.round_id === round.id));
  const lines = $derived(view.results.filter((r) => r.line.round_id === round.id));
  /** A session drawn on the player's choice (CHAMP§14.4ter). */
  const simulated = (session: number) => lines.some((r) => r.line.session === session && r.simulated);
  const open = $derived(sessions.find((s) => s.session === shown) ?? sessions[0] ?? null);

  /** Clears the start session `rank` ran in, once told what goes. */
  async function runAgain(rank: number) {
    const launch = status?.launches.find((l) => l.sessions.includes(rank));
    if (!launch) return;
    const names = launch.sessions.map((r) => t(SESSION_KEYS[round.sessions[r].kind])).join(" + ");
    const ok = await confirm(t("championship.results.runAgainConfirm", { sessions: names }), {
      title: t("championship.results.runAgain"),
      kind: "warning",
    });
    if (!ok) return;
    try {
      await clearLaunch(c.id, round.id, launch.sessions[0]);
      shown = null;
      await reload();
    } catch (e) {
      error = errorText(e);
    }
  }

  let penalizing = $state<{ s: ScoredSession; entry: string } | null>(null);
  let error = $state<string | null>(null);

  const carName = (car: string) => view.cars[car]?.name ?? car;
  const driverOf = (entryId: string) => driverName(c, entryId, t("championship.entries.you"), carName);

  function label(s: ScoredSession): string {
    return sessionLabel(view, round, s.session, s.kind);
  }

  function penaltiesOf(s: ScoredSession, entry: string) {
    return view.penalties.filter(
      (p) => p.round_id === s.round_id && p.session === s.session && p.entry_id === entry,
    );
  }

  async function removePenalty(id: string) {
    try {
      await deletePenalty(id);
      await reload();
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

{#if error}<p class="errbox">{error}</p>{/if}
<section class="blk">
  <div class="blk-h">
    <span class="blk-t">{t("championship.results.title")}</span>
    {#if open}
      <span class="blk-n">
        {#if simulated(open.session)}<span class="pill">{t("championship.left.simulated")}</span>{/if}
        {t("championship.results.cars", { count: open.cars.length })}
      </span>
    {/if}
  </div>
  {#if open}
    {@const s = open}
    <Tabs
      tabs={sessions.map((x) => ({ id: String(x.session), label: label(x) }))}
      active={String(s.session)}
      onselect={(id) => (shown = Number(id))}
    >
      {#snippet trailing()}
        <!-- A finished season keeps its results (CHAMP§3.2). -->
        {#if c.state !== "finished"}
          <button class="link" type="button" {disabled} onclick={() => void runAgain(s.session)}>
            {t("championship.results.runAgain")}
          </button>
        {/if}
      {/snippet}
    </Tabs>
    <table class="board">
      <thead>
        <tr>
          <th class="num">{t("championship.results.pos")}</th>
          <th>{t("championship.results.driver")}</th>
          <th class="num">{t("championship.results.laps")}</th>
          <th class="num">{t("championship.results.best")}</th>
          <th class="num">{t("championship.results.points")}</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        {#each s.cars as car (car.entry_id)}
          {@const entry = c.entries.find((e) => e.id === car.entry_id)}
          {@const me = entry?.is_player}
          <tr class:me>
            <td class="num mono">
              {car.disqualified ? t("championship.results.dsq") : car.dnf ? t("championship.results.dnf") : car.position}
              {#if car.class_position !== null && !car.dnf && !car.disqualified}
                <span class="sub" title={t("championship.results.classPosition")}>{car.class_position}</span>
              {/if}
            </td>
            <td>
              {driverOf(car.entry_id)}{#if driverCar(c, car.entry_id, carName)}<span class="car"
                  >{driverCar(c, car.entry_id, carName)}</span
                >{/if}
              {#if entry}<CategoryBadge category={categoryOf(view.ruleset, entry)} />{/if}
              {#each penaltiesOf(s, car.entry_id) as p (p.id)}
                <div class="pen mono">
                  {t(PENALTY_KEYS[p.kind.type])}{penaltyValue(p.kind)}{#if p.reason} · {penaltyReason(p)}{/if}
                  <button class="x" type="button" title={t("championship.penalty.remove")} onclick={() => void removePenalty(p.id)}
                    >✕</button
                  >
                </div>
              {/each}
            </td>
            <td class="num mono">{car.laps}</td>
            <td class="num mono">{fmtLap(car.best_lap_ms)}</td>
            <td class="num mono">
              {#if multiclass}
                {car.class_points || ""}
                {#if view.ruleset.overall_classification && car.points}<span class="sub" title={t("championship.standings.overall")}>{car.points}</span>{/if}
              {:else}
                {car.points || ""}
              {/if}
            </td>
            <td class="act">
              <button class="link" type="button" onclick={() => (penalizing = { s, entry: car.entry_id })}>
                {t("championship.penalty.add")}
              </button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  {:else}
    <p class="none">{t("championship.results.none")}</p>
  {/if}
</section>

{#if penalizing}
  {@const p = penalizing}
  <PenaltyDialog
    championshipId={c.id}
    entryId={p.entry}
    driver={driverOf(p.entry)}
    roundId={p.s.round_id}
    session={p.s.session}
    sessionLabel={label(p.s)}
    onclose={() => (penalizing = null)}
    ondone={() => {
      penalizing = null;
      void reload();
    }}
  />
{/if}

<style>
  .car {
    color: var(--muted);
    margin-left: 8px;
  }
  .board {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
  }
  th {
    font-family: var(--mono);
    font-size: 9px;
    letter-spacing: 1px;
    text-transform: uppercase;
    color: var(--muted);
    font-weight: 400;
    text-align: left;
    padding: 8px 12px;
    border-bottom: 1px solid var(--line);
  }
  td {
    padding: 6px 12px;
    border-bottom: 1px solid var(--line);
    color: var(--txt2);
    vertical-align: top;
  }
  .num {
    text-align: right;
    width: 1%;
    white-space: nowrap;
  }
  tr.me td {
    background: var(--rosso-dim);
  }
  .sub {
    display: block;
    font-size: 9px;
    color: var(--muted);
  }
  .pen {
    font-size: 9.5px;
    color: var(--yellow);
    margin-top: 3px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }
  .x {
    background: none;
    border: none;
    color: var(--muted);
    cursor: pointer;
    font-size: 10px;
  }
  .act {
    text-align: right;
    width: 1%;
    white-space: nowrap;
  }
  .none {
    margin: 0;
    padding: 12px 14px;
    font-size: 12px;
    color: var(--muted);
  }
  .link:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .link {
    background: none;
    border: none;
    padding: 0;
    font-size: 11px;
    color: var(--muted);
    cursor: pointer;
    text-decoration: underline;
  }
</style>
