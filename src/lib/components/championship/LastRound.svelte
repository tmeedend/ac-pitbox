<script lang="ts">
  // The last round run, in a box of the season's home (CHAMP§14.2): what the
  // player did in each of its races, their place in the season before and
  // after it, and the way to its results.
  import { t } from "$lib/i18n/index.svelte";
  import { nav } from "$lib/shell/nav.svelte";
  import type { ChampionshipView, Round } from "$lib/championship/championship";
  import { isRace } from "$lib/championship/edit";
  import { sessionLabel } from "$lib/championship/labels";
  import { tableLines, type TableLine } from "$lib/championship/sessionTable";
  import { isMulticlass } from "$lib/championship/classes";

  let {
    view,
    round,
    place,
    moved,
  }: {
    view: ChampionshipView;
    round: Round;
    /** The player's place in the season now, and what the round moved it by. */
    place: number | undefined;
    moved: number | undefined;
  } = $props();

  const player = $derived(view.championship.entries.find((e) => e.is_player)?.id);
  const races = $derived(
    view.standings.sessions
      .filter((s) => s.round_id === round.id && isRace(s.kind))
      .sort((a, b) => a.session - b.session)
      .map((s) => ({ s, line: tableLines(view, s).find((l) => l.car.entry_id === player) })),
  );

  function result(l: TableLine | undefined): string {
    if (!l) return "–";
    if (l.car.disqualified) return t("championship.results.dsq");
    if (l.behind?.kind === "absent") return t("championship.results.absent");
    if (l.behind?.kind === "dnf") return t("championship.results.dnfLap", { n: l.behind.lap });
    return `P${l.position}`;
  }
  const points = (l: TableLine | undefined) => (l ? (isMulticlass(view.ruleset) ? l.car.class_points : l.car.points) : 0);
</script>

<section class="blk">
  <div class="blk-h">
    <span class="blk-t">{t("championship.home.last")}</span>
    <span class="blk-n">{round.name ?? view.tracks[round.track_id]?.name ?? round.track_id}</span>
  </div>
  <dl>
    {#each races as r (r.s.session)}
      <dt>{sessionLabel(view, round, r.s.session, r.s.kind)}</dt>
      <dd>{result(r.line)}{#if points(r.line)}&nbsp;· {t("championship.home.points", { n: points(r.line) })}{/if}</dd>
    {/each}
    {#if place !== undefined}
      <dt>{t("championship.home.inSeason")}</dt>
      <dd>{moved ? `P${place + moved} → P${place}` : `P${place}`}</dd>
    {/if}
  </dl>
  <button class="btn" type="button" onclick={() => (nav.openPack = round.id)}>{t("championship.home.seeResults")}</button>
</section>

<style>
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 8px 16px;
    margin: 0;
    padding: 12px 14px;
    font-size: 13px;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    text-align: right;
    color: var(--txt);
  }
  .btn {
    margin: 0 14px 14px;
  }
</style>
