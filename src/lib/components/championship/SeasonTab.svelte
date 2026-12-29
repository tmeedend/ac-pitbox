<script lang="ts">
  // The home of a launched season (CHAMP§14.2): the next round's banner —
  // its circuit, the player's car, its days, « Prepare the round » —, the calendar in one row, the first five and the player. A
  // finished season shows the title's podium in place of the next round.
  import { t } from "$lib/i18n/index.svelte";
  import { nav } from "$lib/shell/nav.svelte";
  import type { ChampionshipView } from "$lib/championship/championship";
  import { dayScenes } from "$lib/championship/weatherNames.svelte";
  import DriverCell from "./DriverCell.svelte";
  import RoundCard from "./RoundCard.svelte";
  import RoundBrief from "./RoundBrief.svelte";
  import SeasonBanner from "./SeasonBanner.svelte";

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

  const nextIndex = $derived(view.rounds.findIndex((r) => r.state !== "run"));
  const next = $derived(nextIndex >= 0 && c.state !== "finished" ? c.rounds.find((r) => r.id === view.rounds[nextIndex].round_id) : undefined);
  const player = $derived(c.entries.find((e) => e.is_player));

  const isPlayer = (entryId: string) => c.entries.find((e) => e.id === entryId)?.is_player ?? false;
  const drivers = $derived(view.standings.drivers);
  const top = $derived(drivers.slice(0, 5));
  const me = $derived(drivers.find((d) => isPlayer(d.entry_id) && d.position > 5));
</script>

{#if c.state === "finished"}
  <section class="lead podium">
    <div class="lbl">{t("championship.home.podium")}</div>
    <ol>
      {#each drivers.slice(0, 3) as d (d.entry_id)}
        <li class:me={isPlayer(d.entry_id)}>
          <span class="pos mono">P{d.position}</span>
          <DriverCell {view} id={d.entry_id} />
          <span class="mono">{t("championship.home.points", { n: d.points })}</span>
        </li>
      {/each}
    </ol>
  </section>
{:else if next}
  {@const status = view.rounds[nextIndex]}
  <SeasonBanner
    {picture}
    track={{ id: next.track_id, layout: next.track_layout }}
    scenes={dayScenes(status.brief.days.at(-1), next.date)}
    car={player ? { id: player.car_id, skin: player.skin } : null}
    discipline={view.ruleset.discipline}
  >
    <RoundBrief index={nextIndex} count={c.rounds.length} round={next} track={view.tracks[next.track_id]} brief={status.brief} />
    <span class="fill"></span>
    <div class="gestures">
      <button class="btn btn-primary" type="button" onclick={() => (nav.openPack = next.id)}>{t("championship.home.prepare")}</button>
    </div>
  </SeasonBanner>
{/if}

<section class="row">
  {#each c.rounds as r, i (r.id)}
    <div class="slot">
      <RoundCard {view} round={r} index={i} status={view.rounds.find((x) => x.round_id === r.id)} onopen={() => (nav.openPack = r.id)} />
    </div>
  {/each}
</section>

<section class="standings">
  <div class="blk-h">
    <span class="lbl">{t("championship.tab.standings")}</span>
    <button class="link" type="button" onclick={() => ontab("standings")}>{t("championship.home.allStandings")}</button>
  </div>
  <ol>
    {#each me ? [...top, me] : top as d (d.entry_id)}
      <li class:me={isPlayer(d.entry_id)} class:gap={d === me}>
        <span class="pos mono">P{d.position}</span>
        <DriverCell {view} id={d.entry_id} />
        <span class="mono">{t("championship.home.points", { n: d.points })}</span>
      </li>
    {/each}
  </ol>
</section>

<style>
  .lead {
    display: flex;
    align-items: center;
    gap: 18px;
    padding: 14px 16px;
    border: 1px solid var(--line);
    background: var(--panel);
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
  .standings,
  .podium {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .podium {
    align-items: stretch;
  }
  .blk-h {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }
  ol {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-width: 520px;
  }
  li {
    display: grid;
    grid-template-columns: 44px minmax(0, 1fr) auto;
    gap: 10px;
    padding: 4px 8px;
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
  .link {
    background: none;
    border: none;
    padding: 0;
    color: var(--blue);
    cursor: pointer;
  }
</style>
