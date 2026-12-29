<script lang="ts">
  // The home of a launched season (CHAMP§14.2): the next round in front — its
  // circuit's outline, its date, its weather, its races, « Prepare the
  // round » —, the calendar in one row, the first five and the player. A
  // finished season shows the title's podium in place of the next round.
  import { t, i18n } from "$lib/i18n/index.svelte";
  import { nav } from "$lib/shell/nav.svelte";
  import { getModDetail, previewSrc } from "$lib/library/library";
  import type { ChampionshipView } from "$lib/championship/championship";
  import { isRace } from "$lib/championship/edit";
  import { SESSION_KEYS } from "$lib/championship/labels";
  import RoundCard from "./RoundCard.svelte";
  import WeatherBadge from "./WeatherBadge.svelte";

  let { view, ontab }: { view: ChampionshipView; ontab: (tab: "standings") => void } = $props();
  const c = $derived(view.championship);

  const nextIndex = $derived(view.rounds.findIndex((r) => r.state !== "run"));
  const next = $derived(nextIndex >= 0 && c.state !== "finished" ? c.rounds.find((r) => r.id === view.rounds[nextIndex].round_id) : undefined);
  const nextTrack = $derived(next ? view.tracks[next.track_id] : undefined);
  const layoutName = $derived(next?.track_layout ? (nextTrack?.layouts.find((l) => l.id === next.track_layout)?.name ?? next.track_layout) : null);
  const weather = $derived(next ? (next.days["0"]?.weather ?? next.overrides.weather ?? c.settings.conditions.weather) : null);
  const races = $derived(next ? next.sessions.filter((s) => isRace(s.kind)).map((s) => t(SESSION_KEYS[s.kind])) : []);
  const dateText = $derived(
    next?.date
      ? new Date(`${next.date}T00:00:00Z`).toLocaleDateString(i18n.locale, {
          weekday: "long",
          day: "numeric",
          month: "long",
          year: "numeric",
          timeZone: "UTC",
        })
      : null,
  );

  // The outline of the round's layout, as the sheets show it.
  let outline = $state<string | null>(null);
  const trackId = $derived(next?.track_id ?? null);
  const layout = $derived(next?.track_layout ?? "");
  $effect(() => {
    const id = trackId;
    const lay = layout;
    outline = null;
    if (!id) return;
    getModDetail(id)
      .then((d) => {
        const l = d?.track?.layouts.find((x) => x.id === lay);
        outline = previewSrc(l?.outline ?? d?.outline ?? null);
      })
      .catch((e) => console.warn("round outline not read", e));
  });

  const nameOf = (entryId: string) => c.entries.find((e) => e.id === entryId)?.driver_name ?? entryId;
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
          <span class="who">{nameOf(d.entry_id)}</span>
          <span class="mono">{t("championship.home.points", { n: d.points })}</span>
        </li>
      {/each}
    </ol>
  </section>
{:else if next}
  <section class="lead">
    {#if outline}<img class="outline" src={outline} alt="" />{/if}
    <div class="what">
      <div class="lbl">{t("championship.home.next", { n: nextIndex + 1, count: c.rounds.length })}</div>
      <div class="name">{next.name ?? nextTrack?.name ?? next.track_id}</div>
      <div class="meta">
        {#if next.name && nextTrack}{nextTrack.name} · {/if}{#if layoutName}{layoutName}{/if}
      </div>
      {#if dateText}<div class="meta">{dateText}</div>{/if}
      {#if races.length}<div class="meta">{races.join(" · ")}</div>{/if}
    </div>
    {#if weather}<span class="weather"><WeatherBadge {weather} round={next} status={view.rounds[nextIndex]} size={28} /></span>{/if}
    <button class="btn btn-primary" type="button" onclick={() => (nav.openPack = next.id)}>{t("championship.home.prepare")}</button>
  </section>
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
        <span class="who">{nameOf(d.entry_id)}</span>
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
  .outline {
    width: 140px;
    height: 96px;
    object-fit: contain;
  }
  .what {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .name {
    font-size: 18px;
    font-weight: 600;
  }
  .meta {
    color: var(--txt2);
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
