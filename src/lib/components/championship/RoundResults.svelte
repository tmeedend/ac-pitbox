<script lang="ts">
  // What a round's sessions gave (CHAMP§9.3, CHAMP§10.2): each session run, in its
  // final order — penalties applied — with its points, and the way to add a
  // penalty to a line.
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { fmtLap } from "$lib/results/returnView";
  import { deletePenalty, type ChampionshipView, type Round, type ScoredSession } from "$lib/championship/championship";
  import { reload } from "$lib/championship/open.svelte";
  import { PENALTY_KEYS, SESSION_KEYS, penaltyReason } from "$lib/championship/labels";
  import { driverName, penaltyValue } from "$lib/championship/standingsView";
  import PenaltyDialog from "./PenaltyDialog.svelte";

  let { view, round }: { view: ChampionshipView; round: Round } = $props();

  const sessions = $derived(view.standings.sessions.filter((s) => s.round_id === round.id));
  const c = $derived(view.championship);

  let penalizing = $state<{ s: ScoredSession; entry: string } | null>(null);
  let error = $state<string | null>(null);

  const driverOf = (entryId: string) =>
    driverName(c, entryId, t("championship.entries.you"), (car) => view.cars[car]?.name ?? car);

  function label(s: ScoredSession): string {
    return `${t("championship.round.launchN", { n: s.launch + 1 })} · ${t(SESSION_KEYS[s.kind])}`;
  }

  function penaltiesOf(s: ScoredSession, entry: string) {
    return view.penalties.filter(
      (p) => p.round_id === s.round_id && p.launch === s.launch && p.session === s.session && p.entry_id === entry,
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
{#each sessions as s (`${s.launch}:${s.session}`)}
  <section class="blk">
    <div class="blk-h">
      <span class="blk-t">{label(s)}</span>
      <span class="blk-n">{t("championship.results.cars", { count: s.cars.length })}</span>
    </div>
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
          {@const me = c.entries.find((e) => e.id === car.entry_id)?.is_player}
          <tr class:me>
            <td class="num mono">
              {car.disqualified ? t("championship.results.dsq") : car.dnf ? t("championship.results.dnf") : car.position}
            </td>
            <td>
              {driverOf(car.entry_id)}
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
            <td class="num mono">{car.points || ""}</td>
            <td class="act">
              <button class="link" type="button" onclick={() => (penalizing = { s, entry: car.entry_id })}>
                {t("championship.penalty.add")}
              </button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
{/each}

{#if penalizing}
  {@const p = penalizing}
  <PenaltyDialog
    championshipId={c.id}
    entryId={p.entry}
    driver={driverOf(p.entry)}
    roundId={p.s.round_id}
    launch={p.s.launch}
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
