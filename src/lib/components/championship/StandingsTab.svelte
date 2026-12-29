<script lang="ts">
  // The standings (CHAMP§9.3): drivers and teams, computed from the results
  // and the penalties, never stored. A penalty keeps its reason, read under
  // the driver's line (CHAMP§10.2); a dropped round is shown struck out. The
  // driver and their points stay in sight while the rounds run scroll, opened
  // on the latest. A
  // multiclass season has a table per class, and the overall one only when
  // its ruleset keeps it. In a final phase, a driver's line says whether they
  // are still in it, out of it, or in the final (DISC§4.9). When the title is
  // the makes', theirs is the official table and the drivers' is marked
  // unofficial (DISC§17.2).
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView } from "$lib/championship/championship";
  import { roundTag } from "$lib/championship/edit";
  import { PENALTY_KEYS, classTitle, penaltyReason, counted } from "$lib/championship/labels";
  import Seg from "$lib/components/ui/Seg.svelte";
  import DriverCell from "./DriverCell.svelte";
  import MovedPlaces from "./MovedPlaces.svelte";
  import { evolution, gapToLeader, honour, penaltyValue, roundsRun } from "$lib/championship/standingsView";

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

  const moved = $derived(evolution(view, shown === "overall" ? -1 : Number(shown)));

  const run = $derived(roundsRun(c.rounds, all));
  /** What a round's cell says: the best place or the points. */
  let cells = $state<"places" | "points">("places");
  let wrap = $state<HTMLElement | null>(null);
  // Opened on the latest round, and again once another one is run.
  $effect(() => {
    void run.length;
    if (wrap) wrap.scrollLeft = wrap.scrollWidth;
  });

  const teamOf = (entryId: string) => view.teams.find((tm) => tm.id === c.entries.find((e) => e.id === entryId)?.team_id);
  const roundIndex = (id: string) => c.rounds.findIndex((r) => r.id === id);
  const makesTitle = $derived(view.ruleset.team.makes_title ?? false);
</script>

{#if s.rounds_run === 0}
  <p class="quiet">{t("championship.standings.none")}</p>
{/if}
<div class="picks">
  {#if tables.length > 1}
    <Seg items={tables} value={shown} onselect={(v) => (picked = v)} tone="neutral" />
  {/if}
  {#if run.length > 0}
    <Seg
      items={[
        { value: "places", label: t("championship.standings.places") },
        { value: "points", label: t("championship.standings.points") },
      ]}
      value={cells}
      onselect={(v) => (cells = v === "points" ? "points" : "places")}
      tone="neutral"
    />
  {/if}
</div>

<div class="cols">
  <section class="blk">
    <div class="blk-h">
      <span class="blk-t">{t("championship.standings.drivers")}</span>
      {#if makesTitle && s.teams.length > 0}<span class="blk-n">{t("championship.standings.unofficial")}</span>{/if}
      <span class="blk-n">{counted("roundsRun", s.rounds_run)}</span>
    </div>
    <div class="wrap" bind:this={wrap}>
      <table>
        <thead>
          <tr>
            <th class="num fix p">{t("championship.results.pos")}</th>
            <th class="num fix m" title={t("championship.standings.movedFull")}>{t("championship.results.moved")}</th>
            <th class="fix d">{t("championship.results.driver")}</th>
            <th class="num fix pt">{t("championship.results.points")}</th>
            <th class="num" title={t("championship.standings.gapFull")}>{t("championship.results.gap")}</th>
            <th class="num">{t("championship.standings.wins")}</th>
            {#if view.ruleset.success_ballast}<th class="num">{t("championship.standings.ballast")}</th>{/if}
            {#each run as r (r.id)}<th class="num rd" title={r.name ?? view.tracks[r.track_id]?.name}>{roundTag(roundIndex(r.id))}</th>{/each}
          </tr>
        </thead>
        <tbody>
          {#each s.drivers as d (d.entry_id)}
            {@const entry = c.entries.find((e) => e.id === d.entry_id)}
            {@const me = entry?.is_player}
            {@const team = teamOf(d.entry_id)}
            <tr class:me>
              <td class="num mono fix p">{entry?.guest ? "–" : d.position}</td>
              <td class="num mono fix m">{#if moved[d.entry_id] && !entry?.guest}<MovedPlaces moved={moved[d.entry_id]} />{/if}</td>
              <td class="fix d">
                <DriverCell {view} id={d.entry_id} />
                {#if team}<span class="sub"> {team.name}</span>{/if}{#if d.playoff}<span class="sub"
                    >{" · "}{d.playoff.kind === "eliminated"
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
              <td class="num mono pts fix pt">{d.points}</td>
              <td class="num mono">{gapToLeader(s, d) ?? ""}</td>
              <td class="num mono">{d.wins || ""}</td>
              {#if view.ruleset.success_ballast}<td class="num mono">{view.success_ballast[d.entry_id] ?? ""}</td>{/if}
              {#each run as round (round.id)}
                {@const r = d.rounds.find((x) => x.round_id === round.id)}
                {@const mark = r ? honour(r) : null}
                <td class="num mono rd" class:dropped={r?.dropped}>
                  {#if r}
                    <span
                      class={mark}
                      title={mark && t(mark === "win" ? "championship.standings.win" : "championship.standings.podium")}
                      >{cells === "places" ? (r.main_position ?? "–") : r.points || (r.best_position ? "0" : "–")}</span
                    >
                  {/if}
                </td>
              {/each}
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
  .picks {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
  }
  .wrap {
    overflow-x: auto;
    /* The columns that stay add up: each starts where the last one ends. */
    --p: 40px;
    --m: 44px;
    --d: 250px;
    --pt: 58px;
  }
  @container (max-width: 700px) {
    .wrap {
      --d: 170px;
    }
  }
  .fix {
    position: sticky;
    z-index: 1;
    background: var(--panel);
  }
  .fix.p {
    left: 0;
    min-width: var(--p);
    width: var(--p);
  }
  .fix.m {
    left: var(--p);
    min-width: var(--m);
    width: var(--m);
  }
  .fix.d {
    left: calc(var(--p) + var(--m));
    min-width: var(--d);
    max-width: var(--d);
  }
  .fix.pt {
    left: calc(var(--p) + var(--m) + var(--d));
    min-width: var(--pt);
    width: var(--pt);
    border-right: 1px solid var(--line);
  }
  table {
    width: 100%;
    /* Collapsed borders do not follow the sticky columns. */
    border-collapse: separate;
    border-spacing: 0;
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
  /* Told apart by their shape first: a filled box, an outlined one. */
  .win,
  .podium {
    display: inline-block;
    min-width: 20px;
    padding: 0 4px;
    text-align: center;
    border: 1px solid var(--txt2);
    color: var(--txt);
  }
  .win {
    background: var(--txt);
    border-color: var(--txt);
    color: var(--bg);
    font-weight: 700;
  }
  .dropped {
    text-decoration: line-through;
    color: var(--faint);
  }
  .pts {
    color: var(--txt);
  }
  tr.me td {
    background: linear-gradient(var(--rosso-dim), var(--rosso-dim)), var(--panel);
  }
  .sub {
    color: var(--muted);
    font-size: 10px;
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
