<script lang="ts">
  // The one table of a session's result (CHAMP§14.3), on the round's screen
  // and on the return from the game: a race with its places gained and its
  // gaps, a qualifying with the stage each car reached. The final order,
  // penalties applied, each written under its line; a line's menu adds one.
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { fmtGap, fmtLap } from "$lib/results/returnView";
  import { deletePenalty, type ChampionshipView, type Round, type ScoredSession } from "$lib/championship/championship";
  import { isRace } from "$lib/championship/edit";
  import { isMulticlass } from "$lib/championship/classes";
  import { outText, PENALTY_KEYS, penaltyReason, sessionLabel } from "$lib/championship/labels";
  import { tableLines, type Behind, type TableLine } from "$lib/championship/sessionTable";
  import { driverName, penaltyValue } from "$lib/championship/standingsView";
  import ContextMenu from "$lib/components/ui/ContextMenu.svelte";
  import DriverCell from "./DriverCell.svelte";
  import MovedPlaces from "./MovedPlaces.svelte";
  import PenaltyDialog from "./PenaltyDialog.svelte";

  let {
    view,
    round,
    s,
    drivers = view.drivers,
    onchange,
  }: {
    view: ChampionshipView;
    round: Round;
    s: ScoredSession;
    /** The names of the launch shown, over the season's. */
    drivers?: Record<string, string>;
    /** A penalty was added or taken off. */
    onchange: () => void;
  } = $props();

  const c = $derived(view.championship);
  const race = $derived(isRace(s.kind));
  const multiclass = $derived(isMulticlass(view.ruleset));
  const lines = $derived(tableLines(view, s));
  const knockout = $derived(lines.some((l) => l.stage !== null));
  const player = $derived(c.entries.find((e) => e.is_player)?.id);

  let error = $state<string | null>(null);
  let menu = $state<{ x: number; y: number; items: { label: string; onclick: () => void }[] } | null>(null);
  let penalizing = $state<TableLine | null>(null);

  function openMenu(e: MouseEvent, line: TableLine) {
    // Left to bubble, this very click would close the menu it opens.
    e.stopPropagation();
    const at = (e.currentTarget as HTMLElement).getBoundingClientRect();
    // The menu closes before it acts: what it does cannot be read from `menu`.
    menu = {
      x: at.left,
      y: at.bottom + 4,
      items: [{ label: t("championship.penalty.add"), onclick: () => (penalizing = line) }],
    };
  }

  function behindText(b: Behind, car: TableLine["car"]): string {
    switch (b?.kind) {
      case "ran":
        return t("championship.wizard.laps", { n: b.laps });
      case "time":
        return fmtGap(b.ms);
      case "laps":
        return t("championship.results.lapsBehind", { n: b.laps });
      case "absent":
        return t("championship.results.absent");
      case "dnf":
        return t("championship.results.dnfLap", { n: b.lap });
      case "dsq":
        return outText(car);
      case "no_time":
        return t("championship.results.noTime");
      default:
        return "";
    }
  }

  const penaltiesOf = (l: TableLine) =>
    view.penalties.filter((p) => p.round_id === s.round_id && p.session === l.session && p.entry_id === l.car.entry_id);

  async function removePenalty(id: string) {
    try {
      await deletePenalty(id);
      error = null;
      onchange();
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

{#if error}<p class="errbox">{error}</p>{/if}
<div class="wrap">
  <table>
    <thead>
      <tr>
        <th class="num">{t("championship.results.pos")}</th>
        {#if race}
          <th class="num" title={t("championship.results.movedFull")}>{t("championship.results.moved")}</th>
        {:else if knockout}
          <th>{t("championship.results.stage")}</th>
        {/if}
        <th class="who">{t("championship.results.driver")}</th>
        <th class="num">{t("championship.results.gap")}</th>
        {#if !race}<th class="num laps">{t("championship.results.laps")}</th>{/if}
        <th class="num">{t("championship.results.best")}</th>
        {#if race}<th class="num">{t("championship.results.points")}</th>{/if}
        <th></th>
      </tr>
    </thead>
    <tbody>
      {#each lines as l (l.car.entry_id)}
        <tr class:me={l.car.entry_id === player} class:out={l.position === null}>
          <td class="num mono">
            {l.position ?? "–"}
            {#if l.car.class_position !== null && l.position !== null}
              <span class="sub" title={t("championship.results.classPosition")}>{l.car.class_position}</span>
            {/if}
          </td>
          {#if race}
            <td class="num mono"><MovedPlaces moved={l.moved} /></td>
          {:else if knockout}
            <td class="mono">{l.stage ? t("championship.agenda.stage", { n: l.stage }) : ""}</td>
          {/if}
          <td class="who">
            <DriverCell {view} id={l.car.entry_id} {drivers} />
            {#each penaltiesOf(l) as p (p.id)}
              <div class="pen mono">
                {t(PENALTY_KEYS[p.kind.type])}{penaltyValue(p.kind)}{#if p.reason} · {penaltyReason(p)}{/if}
                <button class="x" type="button" title={t("championship.penalty.remove")} onclick={() => void removePenalty(p.id)}
                  >✕</button
                >
              </div>
            {/each}
          </td>
          <td class="num mono">{behindText(l.behind, l.car)}</td>
          {#if !race}<td class="num mono laps">{l.car.laps}</td>{/if}
          <td class="num mono">
            {#if l.fastest}
              <span class="fastest" title={t("championship.results.sessionBest")}>★ {fmtLap(l.car.best_lap_ms)}</span>
            {:else}
              {fmtLap(l.car.best_lap_ms)}
            {/if}
          </td>
          {#if race}
            <td class="num mono pts">
              {#if multiclass}
                {l.car.class_points || ""}
                {#if view.ruleset.overall_classification && l.car.points}<span class="sub" title={t("championship.standings.overall")}
                    >{l.car.points}</span
                  >{/if}
              {:else}
                {l.car.points || ""}
              {/if}
            </td>
          {/if}
          <td class="act">
            <button
              class="more"
              type="button"
              aria-haspopup="menu"
              title={t("championship.round.more")}
              aria-label={t("championship.round.more")}
              onclick={(e) => openMenu(e, l)}>···</button
            >
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>

{#if menu}
  <ContextMenu x={menu.x} y={menu.y} items={menu.items} onclose={() => (menu = null)} />
{/if}

{#if penalizing}
  {@const p = penalizing}
  <PenaltyDialog
    championshipId={c.id}
    entryId={p.car.entry_id}
    driver={driverName(drivers, p.car.entry_id, player, t("championship.entries.you"))}
    roundId={s.round_id}
    session={p.session}
    sessionLabel={sessionLabel(view, round, p.session, s.kind)}
    onclose={() => (penalizing = null)}
    ondone={() => {
      penalizing = null;
      onchange();
    }}
  />
{/if}

<style>
  .wrap {
    overflow-x: auto;
  }
  table {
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
  /* Takes what the figures leave, and cuts its text rather than widen the table. */
  .who {
    width: 100%;
    max-width: 0;
    min-width: 160px;
  }
  tr.me td {
    background: var(--rosso-dim);
  }
  tr.out td {
    color: var(--muted);
  }
  .sub {
    display: block;
    font-size: 9px;
    color: var(--muted);
  }
  .fastest {
    color: var(--txt);
    font-weight: 600;
  }
  .pts {
    color: var(--txt);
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
    width: 1%;
    padding: 2px 8px;
  }
  .more {
    background: none;
    border: none;
    padding: 4px 6px;
    color: var(--muted);
    cursor: pointer;
  }
  .more:hover {
    color: var(--txt);
  }
</style>
