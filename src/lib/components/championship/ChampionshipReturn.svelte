<script lang="ts">
  // The result screen of a championship launch (CHAMP§14.4), in the place of
  // the game's own: the round's weekend strip on top, the sessions just run
  // put forward — it shows what is left to run —; the sessions run as the
  // championship classifies them, the grid its qualifying gives, the points
  // and the standings before and after, and the way to the round — where
  // penalties are added, line by line —; the incidents the Pit Box app noted
  // and the penalties it gave (DISC§7.3); then the round's action bar, as on
  // the round's screen: run on, run again, or simulate (CHAMP§14.4ter).
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { fmtGap, fmtLap } from "$lib/results/returnView";
  import { isMulticlass } from "$lib/championship/classes";
  import { openInSection } from "$lib/shell/nav.svelte";
  import {
    championshipReturn,
    deletePenalty,
    type Incident,
    type ReturnView,
    type ScoredSession,
  } from "$lib/championship/championship";
  import { PENALTY_KEYS, SESSION_KEYS, sessionName, penaltyReason } from "$lib/championship/labels";
  import { penaltyValue } from "$lib/championship/standingsView";
  import { fmtDuration } from "$lib/format";
  import PenaltyDialog from "./PenaltyDialog.svelte";
  import { roundTag } from "$lib/championship/edit";
  import { moves, playerTable, tableOf } from "$lib/championship/standingsView";
  import { classTitle } from "$lib/championship/labels";
  import CategoryBadge from "./CategoryBadge.svelte";
  import { afterShell, sourcesOf } from "$lib/championship/music";
  import { reachView } from "$lib/music/context.svelte";
  import { untrack } from "svelte";
  import { openChampionship, opened } from "$lib/championship/open.svelte";
  import { RoundPlay } from "$lib/championship/roundPlay.svelte";
  import { issuesOfRound } from "$lib/championship/missing";
  import { scrollIntoContainer } from "$lib/shell/shellScroll";
  import SteamPrompt from "$lib/components/launch/SteamPrompt.svelte";
  import RoundAgenda from "./RoundAgenda.svelte";
  import RoundActionBar from "./RoundActionBar.svelte";

  let {
    launchId,
    fallback,
    details,
  }: {
    launchId: number;
    /** The title while the championship is not read, or when it is gone. */
    fallback: string;
    /** What the game says of the session: car, track, date, conditions. */
    details?: Snippet;
  } = $props();

  let view = $state<ReturnView | null>(null);

  $effect(() => {
    const id = launchId;
    // The result reaches the round a moment after the screen opens: the
    // game's file is read when the game closes, CM's copy a little later.
    let tries = 0;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const read = () => {
      championshipReturn(id)
        .then((v) => {
          view = v;
          const empty = v && v.after.sessions.every((s) => !(s.round_id === v.round_id && v.sessions.includes(s.session)));
          if (v && empty && tries++ < 5) timer = setTimeout(read, 2000);
        })
        .catch((e) => console.warn("championship return not read", e));
    };
    read();
    return () => clearTimeout(timer);
  });

  // The season, opened as on its own screen: the strip and the action bar
  // read and change it there (CHAMP§14.3).
  // A value, not the view: reading the view again must not open it again.
  const championshipId = $derived(view?.championship_id ?? null);
  $effect(() => {
    const id = championshipId;
    if (id) untrack(() => void openChampionship(id));
  });
  const season = $derived(view && opened.id === view.championship_id ? opened.view : null);
  const round = $derived(season?.championship.rounds.find((r) => r.id === view?.round_id) ?? null);
  const roundIndex = $derived(season && round ? season.championship.rounds.indexOf(round) : -1);
  const status = $derived(season?.rounds.find((r) => r.round_id === view?.round_id));
  const blocked = $derived(
    season && view ? issuesOfRound(season.issues, view.round_id).some((i) => i.severity === "blocking") : false,
  );
  const play = new RoundPlay(() =>
    season && view
      ? { championship: view.championship_id, round: view.round_id, status, results: season.results }
      : null,
  );
  // A race simulated or a start cleared from the bar: this screen's view follows.
  $effect(() => {
    if (season?.results) untrack(() => void reload());
  });

  // The result's music, or the title's once the season is over (CHAMP§14.6).
  $effect(() => {
    const v = view;
    if (!v) return;
    return afterShell(() => reachView({ kind: "championship_result", music: sourcesOf(v.music), final: v.finished }));
  });

  // A multiclass season follows the player's class (CHAMP§14.4).
  const shown = $derived(view ? playerTable(view.after, view.player_id) : -1);
  const all = $derived(view ? moves(tableOf(view.before, shown), tableOf(view.after, shown)) : []);
  const lines = $derived(all.slice(0, 10));
  const me = $derived(all.find((m) => m.entry_id === view?.player_id));
  const categoryOf = (entryId: string) => view?.ruleset.categories.find((k) => k.id === view?.categories[entryId]);

  function name(entryId: string): string {
    if (!view) return entryId;
    if (entryId === view.player_id) return t("championship.entries.you");
    return view.drivers[entryId] || entryId;
  }

  // The car beside the driver, unless the driver is shown by the car's name.
  function carOf(entryId: string): string {
    const c = view?.cars[entryId] ?? "";
    return c === name(entryId) ? "" : c;
  }

  let penalizing = $state<{ incident: Incident; entry: string } | null>(null);

  async function reload() {
    try {
      view = await championshipReturn(launchId);
    } catch (e) {
      console.warn("championship return not read", e);
    }
  }

  /** A session of the strip: its block here, or the round's screen for one
   * this launch did not run. */
  function showResult(rank: number) {
    const block = document.querySelector<HTMLElement>(`[data-return-session="${rank}"]`);
    if (block) scrollIntoContainer(block);
    else openRound();
  }

  function openNext() {
    const next = season?.championship.rounds[roundIndex + 1];
    if (view && next) void openInSection("championships", view.championship_id, next.id);
  }

  async function cancel(id: string) {
    try {
      await deletePenalty(id);
      await reload();
    } catch (e) {
      console.warn("penalty not removed", e);
    }
  }

  function moment(i: Incident): string {
    return t("championship.incidents.moment", {
      session: label(i.session) || t(SESSION_KEYS[i.kind]),
      lap: i.lap + 1,
      time: fmtDuration(i.time_ms / 1000),
    });
  }

  function openRound() {
    if (view) void openInSection("championships", view.championship_id, view.round_id);
  }

  const label = (rank: number) => {
    const kind = view?.round_sessions[rank];
    if (!kind) return "";
    return season && round ? sessionName(season, round, rank, kind) : t(SESSION_KEYS[kind]);
  };
  const roundSession = (rank: number) =>
    view?.after.sessions.find((s) => s.round_id === view?.round_id && s.session === rank);

  /** The launch's sessions that gave a result, as the championship classifies them. */
  const ran = $derived(
    view ? view.sessions.map(roundSession).filter((s): s is ScoredSession => s !== undefined) : [],
  );
  const multiclass = $derived(view ? isMulticlass(view.ruleset) : false);

  /** The `i`-th car's best lap behind the first's, in a qualifying's order. */
  function gap(s: ScoredSession, i: number): string {
    const pole = s.cars[0]?.best_lap_ms;
    const best = s.cars[i].best_lap_ms;
    return i > 0 && best != null && pole != null ? fmtGap(best - pole) : "";
  }
</script>

<header class="head">
  <h1 class="lbl-screen">{view ? `${view.name} · ${roundTag(view.round_index)}` : fallback}</h1>
  {#if view}
    <p class="ran">{view.sessions.map(label).join(" · ")}</p>
  {/if}
  {@render details?.()}
</header>

{#if view}
  {#if season && round}
    <RoundAgenda view={season} {round} {status} bar={play.bar} lit={view.sessions} onresult={showResult} />
  {/if}

  {#each ran as s (s.session)}
    {@const qualifying = s.kind !== "race" && s.kind !== "sprint_race"}
    <section class="blk" data-return-session={s.session}>
      <div class="blk-h">
        <span class="blk-t">{label(s.session)}</span>
        <span class="blk-n">{t("championship.results.cars", { count: s.cars.length })}</span>
      </div>
      <div class="blk-b">
        <table>
          <tbody>
            {#each s.cars as car, i (car.entry_id)}
              <tr class:me={car.entry_id === view.player_id} class:out={car.dnf || car.disqualified}>
                <td class="num mono">
                  {car.disqualified ? t("championship.results.dsq") : car.dnf ? t("championship.results.dnf") : car.position}
                </td>
                <td>
                  {name(car.entry_id)}{#if carOf(car.entry_id)}<span class="car">{carOf(car.entry_id)}</span>{/if}
                  <CategoryBadge category={categoryOf(car.entry_id)} />
                </td>
                <td class="num mono">{fmtLap(car.best_lap_ms)}</td>
                {#if qualifying}
                  <td class="num mono faint">{gap(s, i)}</td>
                {:else}
                  <td class="num mono">{car.laps}</td>
                  <td class="num mono gained">{(multiclass ? car.class_points : car.points) || ""}</td>
                {/if}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </section>
  {/each}

  {#if view.next_grid}
    {@const grid = view.next_grid}
    <section class="blk">
      <div class="blk-h">
        <span class="blk-t">{t("championship.return.grid", { session: label(grid.race) })}</span>
        <span class="blk-n">{t("championship.results.cars", { count: grid.order.length })}</span>
      </div>
      <div class="blk-b">
        <table>
          <tbody>
            {#each grid.order as id, i (id)}
              <tr class:me={id === view.player_id}>
                <td class="num mono">{i + 1}</td>
                <td>{name(id)}{#if carOf(id)}<span class="car">{carOf(id)}</span>{/if}</td>
              </tr>
            {/each}
            {#each grid.not_qualified as id (id)}
              <tr class="out">
                <td class="num mono"></td>
                <td>{name(id)} <span class="pill">{t("championship.return.notQualified")}</span></td>
              </tr>
            {/each}
            {#each grid.sits_out as id (id)}
              <tr class="out">
                <td class="num mono"></td>
                <td>{name(id)} <span class="pill">{t("championship.return.sitsOut")}</span></td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </section>
  {/if}

  <section class="blk">
    <div class="blk-h">
      <span class="blk-t"
        >{t("championship.standings.drivers")}{#if shown >= 0} · {classTitle(view.ruleset, view.after.classes[shown].key)}{/if}</span
      >
      {#if me}
        <span class="blk-n">
          {t("championship.return.you", { n: me.position, points: me.points, gained: me.gained })}
        </span>
      {/if}
    </div>
    <div class="blk-b">
      <table>
        <tbody>
          {#each lines as m (m.entry_id)}
            <tr class:me={m.entry_id === view.player_id}>
              <td class="num mono">{m.position}</td>
              <td class="mv mono" class:up={m.moved > 0} class:down={m.moved < 0}>
                {m.moved > 0 ? `▲${m.moved}` : m.moved < 0 ? `▼${-m.moved}` : ""}
              </td>
              <td>
                {name(m.entry_id)}{#if carOf(m.entry_id)}<span class="car">{carOf(m.entry_id)}</span>{/if}
                <CategoryBadge category={categoryOf(m.entry_id)} />
              </td>
              <td class="num mono gained">{m.gained > 0 ? `+${m.gained}` : ""}</td>
              <td class="num mono">{m.points}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      <button class="btn" type="button" onclick={openRound}>{t("championship.return.openRound")}</button>
    </div>
  </section>

  {#if view.incidents.length > 0 || view.penalties.length > 0}
    <section class="blk">
      <div class="blk-h">
        <span class="blk-t">{t("championship.incidents.title")}</span>
        <span class="blk-n">{view.incidents.length + view.penalties.length}</span>
      </div>
      <div class="blk-b">
        {#each view.penalties as p (p.id)}
          <div class="row">
            <span class="what">
              {name(p.entry_id)} · {t(PENALTY_KEYS[p.kind.type])}{penaltyValue(p.kind)}{#if p.reason} · {penaltyReason(p)}{/if}
            </span>
            <button class="btn" type="button" onclick={() => void cancel(p.id)}>{t("championship.penalty.remove")}</button>
          </div>
        {/each}
        {#each view.incidents as i, k (k)}
          <div class="row">
            <span class="what">
              <span class="mono when">{moment(i)}</span>
              {t("championship.incidents.contact", { a: name(i.entries[0]), b: name(i.entries[1]) })}
            </span>
            {#each i.entries as entry (entry)}
              <button class="btn" type="button" onclick={() => (penalizing = { incident: i, entry })}>
                {t("championship.incidents.penalize", { driver: name(entry) })}
              </button>
            {/each}
          </div>
        {/each}
      </div>
    </section>
  {/if}
{/if}

{#if view && season && round}
  {#if play.error}<p class="errbox">{play.error}</p>{/if}
  <RoundActionBar
    view={season}
    {round}
    {status}
    bar={play.bar}
    disabled={play.busy || blocked}
    onstart={(from) => play.start(from)}
    onskip={(first) => play.skip(first)}
    onnext={roundIndex < season.championship.rounds.length - 1 ? openNext : undefined}
  />
  <SteamPrompt sequence={play.sequence} />
{/if}

{#if view && penalizing}
  {@const p = penalizing}
  <PenaltyDialog
    championshipId={view.championship_id}
    entryId={p.entry}
    driver={name(p.entry)}
    roundId={view.round_id}
    session={p.incident.session}
    sessionLabel={moment(p.incident)}
    onclose={() => (penalizing = null)}
    ondone={() => {
      penalizing = null;
      void reload();
    }}
  />
{/if}

<style>
  .ran {
    color: var(--muted);
    margin: 4px 0 0;
  }
  .car {
    color: var(--muted);
    margin-left: 8px;
  }
  tr.out td,
  .faint {
    color: var(--faint);
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
    margin-bottom: 12px;
  }
  td {
    padding: 4px 8px;
    border-bottom: 1px solid var(--line);
    color: var(--txt2);
  }
  .num {
    text-align: right;
    width: 1%;
    white-space: nowrap;
  }
  .mv {
    width: 1%;
    font-size: 10px;
    color: var(--muted);
  }
  .up {
    color: var(--green);
  }
  .down {
    color: var(--rosso-bright);
  }
  .gained {
    color: var(--green);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 0;
    border-bottom: 1px solid var(--line);
    font-size: 12px;
  }
  .what {
    flex: 1;
    color: var(--txt2);
  }
  .when {
    color: var(--muted);
    margin-right: 6px;
  }
  tr.me td {
    background: var(--rosso-dim);
  }
</style>
