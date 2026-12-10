<script lang="ts">
  // The standings (CHAMP§9.3): drivers and teams, computed from the results
  // and the penalties, never stored. A penalty keeps its reason, read under
  // the driver's line (CHAMP§10.2); a dropped round is shown struck out. A
  // multiclass season has a table per class, and the overall one only when
  // its ruleset keeps it. In a final phase, a driver's line says whether they
  // are still in it, out of it, or in the final (DISC§4.9). When the title is
  // the makes', theirs is the official table and the drivers' is marked
  // unofficial (DISC§17.2).
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView } from "$lib/championship/championship";
  import { roundTag } from "$lib/championship/edit";
  import { PENALTY_KEYS, classTitle, penaltyReason } from "$lib/championship/labels";
  import { categoryOf } from "$lib/championship/classes";
  import Seg from "$lib/components/ui/Seg.svelte";
  import CategoryBadge from "./CategoryBadge.svelte";
  import { driverCar, driverName, penaltyValue } from "$lib/championship/standingsView";

  let { view }: { view: ChampionshipView } = $props();
  const c = $derived(view.championship);
  const all = $derived(view.standings);
  const tables = $derived([
    ...(all.classes.length === 0 || view.ruleset.overall_classification
      ? [{ value: "overall", label: t("championship.standings.overall") }]
      : []),
    ...all.classes.map((k, i) => ({ value: String(i), label: classTitle(view.ruleset, k.key) })),
  ]);
  let picked = $state("overall");
  const shown = $derived(tables.some((x) => x.value === picked) ? picked : tables[0].value);
  const s = $derived(shown === "overall" ? all : { ...all, ...all.classes[Number(shown)] });

  const carName = (car: string) => view.cars[car]?.name ?? car;
  const name = (id: string) => driverName(c, id, t("championship.entries.you"), carName);
  const teamOf = (entryId: string) => view.teams.find((tm) => tm.id === c.entries.find((e) => e.id === entryId)?.team_id);
  const roundIndex = (id: string) => c.rounds.findIndex((r) => r.id === id);
  const makesTitle = $derived(view.ruleset.team.makes_title ?? false);
</script>

{#if s.rounds_run === 0}
  <p class="quiet">{t("championship.standings.none")}</p>
{/if}
{#if tables.length > 1}
  <Seg items={tables} value={shown} onselect={(v) => (picked = v)} tone="neutral" />
{/if}

<div class="cols">
  <section class="blk">
    <div class="blk-h">
      <span class="blk-t">{t("championship.standings.drivers")}</span>
      {#if makesTitle && s.teams.length > 0}<span class="blk-n">{t("championship.standings.unofficial")}</span>{/if}
      <span class="blk-n">{t("championship.standings.after", { count: s.rounds_run })}</span>
    </div>
    <div class="wrap">
      <table>
        <thead>
          <tr>
            <th class="num">{t("championship.results.pos")}</th>
            <th>{t("championship.results.driver")}</th>
            {#each c.rounds as r, i (r.id)}<th class="num rd">{roundTag(i)}</th>{/each}
            <th class="num">{t("championship.standings.wins")}</th>
            <th class="num">{t("championship.results.points")}</th>
            {#if view.ruleset.success_ballast}<th class="num">{t("championship.standings.ballast")}</th>{/if}
          </tr>
        </thead>
        <tbody>
          {#each s.drivers as d (d.entry_id)}
            {@const entry = c.entries.find((e) => e.id === d.entry_id)}
            {@const me = entry?.is_player}
            {@const team = teamOf(d.entry_id)}
            <tr class:me>
              <td class="num mono">{entry?.guest ? "–" : d.position}</td>
              <td>
                {name(d.entry_id)}{#if driverCar(c, d.entry_id, carName)}<span class="car"
                    >{driverCar(c, d.entry_id, carName)}</span
                  >{/if}
                {#if entry}<CategoryBadge category={categoryOf(view.ruleset, entry)} />{/if}{#if team}<span class="sub"> {team.name}</span>{/if}{#if d.playoff}<span class="sub">
                    · {d.playoff.kind === "eliminated"
                      ? t("championship.standings.playoffEliminated", { n: d.playoff.part })
                      : t(d.playoff.kind === "finalist" ? "championship.standings.playoffFinalist" : "championship.standings.playoffQualified")}</span
                  >{/if}
                {#each d.penalties as p (p.id)}
                  <div class="pen mono">
                    {t(PENALTY_KEYS[p.kind.type])}{penaltyValue(p.kind)}{#if p.reason} · {penaltyReason(p)}{/if} · {roundTag(
                      roundIndex(p.round_id),
                    )}
                  </div>
                {/each}
              </td>
              {#each d.rounds as r (r.round_id)}
                <td class="num mono rd" class:dropped={r.dropped}>{r.points || (r.best_position ? "0" : "")}</td>
              {/each}
              <td class="num mono">{d.wins || ""}</td>
              <td class="num mono pts">{d.points}</td>
              {#if view.ruleset.success_ballast}<td class="num mono">{view.success_ballast[d.entry_id] ?? ""}</td>{/if}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </section>

  {#if s.teams.length > 0}
    <section class="blk teams">
      <div class="blk-h">
        <span class="blk-t">{t(makesTitle ? "championship.standings.makes" : "championship.standings.teams")}</span>
      </div>
      <table>
        <thead>
          <tr>
            <th class="num">{t("championship.results.pos")}</th>
            <th>{t("championship.entries.team")}</th>
            <th class="num">{t("championship.standings.wins")}</th>
            <th class="num">{t("championship.results.points")}</th>
          </tr>
        </thead>
        <tbody>
          {#each s.teams as ts (ts.team_id)}
            {@const team = view.teams.find((tm) => tm.id === ts.team_id)}
            <tr>
              <td class="num mono">{ts.position}</td>
              <td>
                <span class="team">
                  {#if team}<span class="swatch" style:background={team.color}></span>{/if}{team?.name ?? ts.team_id}
                </span>
              </td>
              <td class="num mono">{ts.wins || ""}</td>
              <td class="num mono pts">{ts.points}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </section>
  {/if}
</div>

<style>
  .quiet {
    color: var(--muted);
    font-size: 12px;
    margin: 0;
  }
  .cols {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(0, 1fr);
    gap: 14px;
    align-items: start;
  }
  @container (max-width: 900px) {
    .cols {
      grid-template-columns: 1fr;
    }
  }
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
    padding: 8px 10px;
    border-bottom: 1px solid var(--line);
  }
  td {
    padding: 6px 10px;
    border-bottom: 1px solid var(--line);
    color: var(--txt2);
    vertical-align: top;
  }
  .num {
    text-align: right;
    white-space: nowrap;
    width: 1%;
  }
  .rd {
    color: var(--muted);
    font-size: 10px;
  }
  .dropped {
    text-decoration: line-through;
    color: var(--faint);
  }
  .pts {
    color: var(--txt);
  }
  tr.me td {
    background: var(--rosso-dim);
  }
  .sub {
    color: var(--muted);
    font-size: 10px;
  }
  .car {
    color: var(--muted);
    margin-left: 8px;
  }
  .pen {
    font-size: 9.5px;
    color: var(--yellow);
    margin-top: 3px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }
  .team {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .swatch {
    width: 10px;
    height: 10px;
  }
</style>
