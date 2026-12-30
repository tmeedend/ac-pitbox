<script lang="ts">
  // The home of a launched season (CHAMP§14.2): the next round's banner — its
  // circuit, the player's car, its days, « Prepare the round » —, the calendar
  // in one row opened on that round, the first five and the player, the last
  // round run. A finished season keeps the banner, on its last circuit, for
  // what the player did of it, then the title's podium.
  import { untrack } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { classTitle, counted } from "$lib/championship/labels";
  import { nav } from "$lib/shell/nav.svelte";
  import type { ChampionshipView } from "$lib/championship/championship";
  import { dayScenes } from "$lib/championship/weatherNames.svelte";
  import { evolution, homeTable, playerTable, podiums, roundsRun, tableOf } from "$lib/championship/standingsView";
  import DriverCell from "./DriverCell.svelte";
  import LastRound from "./LastRound.svelte";
  import MovedPlaces from "./MovedPlaces.svelte";
  import RoundBrief from "./RoundBrief.svelte";
  import RoundCard from "./RoundCard.svelte";
  import SeasonBanner from "./SeasonBanner.svelte";
  import SkipRound from "./SkipRound.svelte";

  let {
    view,
    picture,
    ontab,
  }: {
    view: ChampionshipView;
    /** The season's own picture (CHAMP§14.1). */
    picture: string | null;
    ontab: (tab: "standings") => void;
  } = $props();
  const c = $derived(view.championship);

  const nextIndex = $derived(c.state === "finished" ? -1 : view.rounds.findIndex((r) => r.state !== "run"));
  const next = $derived(nextIndex < 0 ? undefined : c.rounds[nextIndex]);
  const player = $derived(c.entries.find((e) => e.is_player));

  const isPlayer = (entryId: string) => entryId === player?.id;
  const table = $derived(homeTable(view.standings, view.ruleset.overall_classification, player?.id ?? null));
  const drivers = $derived(tableOf(view.standings, table).drivers);
  /** The class the table is of; nothing for the overall one. */
  const ofClass = $derived(table < 0 ? null : classTitle(view.ruleset, view.standings.classes[table].key));
  const top = $derived(drivers.slice(0, 5));
  const me = $derived(drivers.find((d) => isPlayer(d.entry_id) && d.position > 5));
  const moved = $derived(evolution(view, table));

  // The table the player follows: their class's in a multiclass season.
  const own = $derived(playerTable(view.standings, player?.id ?? null));
  const mine = $derived(tableOf(view.standings, own).drivers.find((d) => isPlayer(d.entry_id)));
  const last = $derived(roundsRun(c.rounds, view.standings).at(-1));

  /** The banner's round: the next one, else the season's last. */
  const shown = $derived(next ?? c.rounds.at(-1));
  const brief = $derived(view.rounds.find((r) => r.round_id === shown?.id)?.brief);

  // The row opens on the round to run, not on March.
  let slots = $state<Record<string, HTMLElement>>({});
  const nextId = $derived(next?.id);
  $effect(() => {
    const el = nextId ? slots[nextId] : undefined;
    if (el) untrack(() => scrollRow(el));
  });
  /** Along the row alone: the page stays at its top. */
  function scrollRow(el: HTMLElement) {
    const row = el.parentElement;
    if (row) row.scrollLeft = el.offsetLeft - row.offsetLeft;
  }
</script>

{#if shown && brief}
  <SeasonBanner
    {picture}
    track={{ id: shown.track_id, layout: shown.track_layout }}
    scenes={dayScenes(brief.days.at(-1), shown.date)}
    car={player ? { id: player.car_id, skin: player.skin } : null}
    discipline={view.ruleset.discipline}
  >
    {#if next}
      <RoundBrief index={nextIndex} count={c.rounds.length} round={next} track={view.tracks[next.track_id]} {brief} />
      <span class="fill"></span>
      <div class="gestures">
        <button class="btn btn-primary" type="button" onclick={() => (nav.openPack = next.id)}>{t("championship.home.prepare")}</button>
        <SkipRound {view} round={next} />
      </div>
    {:else}
      <span class="kick">{t("championship.home.over")}</span>
      {#if mine && player}
        <h2>{mine.position === 1 ? t("championship.home.champion") : t("championship.home.finalPlace", { n: mine.position })}</h2>
        <span>
          {t("championship.home.points", { n: mine.points })} · {counted("wins", mine.wins)} · {counted("podiums", podiums(view.standings, player.id, own >= 0))}
        </span>
      {/if}
    {/if}
  </SeasonBanner>
{/if}

{#if c.state === "finished"}
  <section class="podium">
    <div class="lbl">{t("championship.home.podium")}{#if ofClass}{" · "}{ofClass}{/if}</div>
    <ol class="steps">
      {#each drivers.slice(0, 3) as d, i (d.entry_id)}
        <li class="step s{i + 1}" class:me={isPlayer(d.entry_id)}>
          <DriverCell {view} id={d.entry_id} />
          <span class="mono">{t("championship.home.points", { n: d.points })}</span>
          <span class="block mono">{d.position}</span>
        </li>
      {/each}
    </ol>
  </section>
{/if}

<section class="row">
  {#each c.rounds as r, i (r.id)}
    <div class="slot" bind:this={slots[r.id]}>
      <RoundCard {view} round={r} index={i} status={view.rounds.find((x) => x.round_id === r.id)} onopen={() => (nav.openPack = r.id)} />
    </div>
  {/each}
</section>

<div class="cols">
  <section class="blk">
    <div class="blk-h">
      <span class="blk-t">{t("championship.tab.standings")}{#if ofClass}{" · "}{ofClass}{/if}</span>
      <button class="link" type="button" onclick={() => ontab("standings")}>{t("championship.home.allStandings")}</button>
    </div>
    <ol class="top">
      {#each me ? [...top, me] : top as d (d.entry_id)}
        <li class:me={isPlayer(d.entry_id)} class:gap={d === me}>
          <span class="pos mono">P{d.position}</span>
          <span class="mv mono">{#if moved[d.entry_id]}<MovedPlaces moved={moved[d.entry_id]} />{/if}</span>
          <DriverCell {view} id={d.entry_id} />
          <span class="mono">{t("championship.home.points", { n: d.points })}</span>
        </li>
      {/each}
    </ol>
  </section>
  {#if last}
    <LastRound {view} round={last} place={mine?.position} moved={player && evolution(view, own)[player.id]} />
  {/if}
</div>

<style>
  .kick {
    font-size: 13px;
  }
  h2 {
    margin: 0;
    font-size: 34px;
    font-weight: 700;
    line-height: 1.12;
  }
  .fill {
    flex: 1;
    min-height: 16px;
  }
  .gestures {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 14px;
  }
  .row {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(180px, 1fr);
    gap: 8px;
    overflow-x: auto;
    padding-bottom: 4px;
  }
  .slot {
    display: flex;
  }
  .cols {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(0, 1fr);
    gap: 14px;
    align-items: start;
  }
  @container (max-width: 760px) {
    .cols {
      grid-template-columns: 1fr;
    }
  }
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .top li {
    display: grid;
    grid-template-columns: 34px 34px minmax(0, 1fr) auto;
    gap: 10px;
    padding: 6px 14px;
    border-bottom: 1px solid var(--line);
  }
  li.me {
    background: var(--rosso-dim);
  }
  li.gap {
    margin-top: 8px;
  }
  .pos {
    color: var(--muted);
  }
  .mv {
    font-size: 10px;
  }
  .link {
    background: none;
    border: none;
    padding: 0;
    color: var(--blue);
    cursor: pointer;
  }
  /* The title's podium: the first in the middle and highest, read first. */
  .podium {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .steps {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    align-items: end;
    gap: 6px;
  }
  .step {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    min-width: 0;
    padding-top: 8px;
  }
  .s1 {
    order: 2;
  }
  .s2 {
    order: 1;
  }
  .s3 {
    order: 3;
  }
  .step :global(.driver .name) {
    min-width: 0;
  }
  .step :global(.driver) {
    width: 100%;
    justify-content: center;
    padding: 0 8px;
  }
  .block {
    width: 100%;
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding-top: 8px;
    font-size: 26px;
    color: var(--txt);
    background: var(--panel2);
    border-top: 3px solid var(--muted);
  }
  .s1 .block {
    height: 96px;
    border-top-color: var(--rosso);
  }
  .s2 .block {
    height: 72px;
  }
  .s3 .block {
    height: 54px;
  }
</style>
