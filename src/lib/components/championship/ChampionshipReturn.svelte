<script lang="ts">
  // The return from the game of a championship launch (CHAMP§14.4), in the
  // place of the game's own: a banner with the player's result and what comes
  // next — the round's own action bar —, the weekend's sessions as tabs, the
  // one just run open, with the grid its qualifying gives; beside them the
  // incidents the Pit Box app noted, to judge first (DISC§7.3), the penalties
  // given, and the standings after the session.
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { openInSection } from "$lib/shell/nav.svelte";
  import {
    championshipReturn,
    deletePenalty,
    type Incident,
    type ReturnView,
  } from "$lib/championship/championship";
  import { PENALTY_KEYS, SESSION_KEYS, sessionLabel, sessionName, penaltyReason } from "$lib/championship/labels";
  import { penaltyValue } from "$lib/championship/standingsView";
  import { fmtDuration } from "$lib/format";
  import PenaltyDialog from "./PenaltyDialog.svelte";
  import { roundTag } from "$lib/championship/edit";
  import { tableLines } from "$lib/championship/sessionTable";
  import { driverName, moves, playerTable, tableOf } from "$lib/championship/standingsView";
  import { classTitle } from "$lib/championship/labels";
  import { afterShell, sourcesOf } from "$lib/championship/music";
  import { reachView } from "$lib/music/context.svelte";
  import { untrack } from "svelte";
  import { openChampionship, opened, reload as reloadSeason } from "$lib/championship/open.svelte";
  import { RoundPlay } from "$lib/championship/roundPlay.svelte";
  import { issuesOfRound } from "$lib/championship/missing";
  import SteamPrompt from "$lib/components/launch/SteamPrompt.svelte";
  import Tabs, { type TabItem } from "$lib/components/ui/Tabs.svelte";
  import DriverCell from "./DriverCell.svelte";
  import MovedPlaces from "./MovedPlaces.svelte";
  import ReturnHead from "./ReturnHead.svelte";
  import RoundActionBar from "./RoundActionBar.svelte";
  import SessionTable from "./SessionTable.svelte";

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
  /** The tab the user opened; `null`: the session just run. */
  let tab = $state<string | null>(null);

  $effect(() => {
    const id = launchId;
    tab = null;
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
          // The season was opened before its result came in.
          else if (tries > 0) void reloadSeason();
        })
        .catch((e) => console.warn("championship return not read", e));
    };
    read();
    return () => clearTimeout(timer);
  });

  // The season, opened as on its own screen: the tables and the action bar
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
  const lines = $derived(all.filter((m, i) => i < 10 || m.entry_id === view?.player_id));
  const me = $derived(all.find((m) => m.entry_id === view?.player_id));

  const name = (entryId: string) =>
    view ? driverName(view.drivers, entryId, view.player_id, t("championship.entries.you")) : entryId;

  let penalizing = $state<{ incident: Incident; entry: string } | null>(null);

  async function reload() {
    try {
      view = await championshipReturn(launchId);
    } catch (e) {
      console.warn("championship return not read", e);
    }
  }

  function openNext() {
    const next = season?.championship.rounds[roundIndex + 1];
    if (view && next) void openInSection("championships", view.championship_id, next.id);
  }

  async function cancel(id: string) {
    try {
      await deletePenalty(id);
      await reloadSeason();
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

  const scored = (rank: number) =>
    season?.standings.sessions.find((s) => s.round_id === view?.round_id && s.session === rank) ?? null;
  /** The launch's last session with a result: what the banner tells. */
  const last = $derived(view?.sessions.map(scored).findLast((s) => s !== null) ?? null);

  const GRID = "grid";
  /** The weekend's sessions, one to come shown but shut, then the grid. */
  const tabs = $derived.by((): TabItem[] => {
    if (!view || !season || !round) return [];
    const [v, sn, r] = [view, season, round];
    const out = v.round_sessions.map((kind, rank): TabItem => {
      const s = scored(rank);
      const at = s ? tableLines(sn, s).find((l) => l.car.entry_id === v.player_id)?.position : null;
      const text = sessionLabel(sn, r, rank, kind);
      return { id: String(rank), label: at ? `${text} · P${at}` : text, disabled: s === null };
    });
    if (v.next_grid) out.push({ id: GRID, label: t("championship.return.grid", { session: label(v.next_grid.race) }) });
    return out;
  });
  const active = $derived(tabs.find((x) => x.id === tab && !x.disabled)?.id ?? (last ? String(last.session) : ""));
  const open = $derived(active && active !== GRID ? scored(Number(active)) : null);
  const drawn = $derived(
    open !== null &&
      !!season?.results.some((r) => r.simulated && r.line.round_id === open.round_id && r.line.session === open.session),
  );
  const over = $derived(play.bar.kind === "done" && roundIndex === (season?.championship.rounds.length ?? 0) - 1);
</script>

<header class="head">
  <span class="lbl-screen">{view ? `${view.name} · ${roundTag(view.round_index)}` : fallback}</span>
  {#if view}
    <button class="btn" type="button" onclick={openRound}>{t("championship.return.openRound")}</button>
  {/if}
</header>

{#if view && season && round}
  {@const [v, sn, r] = [view, season, round]}
  {#if play.error}<p class="errbox">{play.error}</p>{/if}
  <ReturnHead view={sn} result={v} round={r} s={last} {me} {details}>
    {#snippet next()}
      <RoundActionBar
        view={sn}
        round={r}
        {status}
        bar={play.bar}
        disabled={play.busy || blocked}
        onstart={(from) => play.start(from)}
        onskip={(first) => play.skip(first)}
        onnext={over ? undefined : openNext}
      />
      <button class="btn" class:btn-primary={over} type="button" onclick={() => void openInSection("championships", v.championship_id)}>
        {t("championship.return.season")}
      </button>
    {/snippet}
  </ReturnHead>
  <SteamPrompt sequence={play.sequence} />

  <div class="cols">
    <section class="blk">
      <Tabs {tabs} {active} onselect={(id) => (tab = id)}>
        {#snippet trailing()}
          {#if drawn}<span class="pill">{t("championship.left.simulated")}</span>{/if}
        {/snippet}
      </Tabs>
      {#if open}
        <SessionTable view={sn} round={r} s={open} drivers={v.drivers} onchange={() => void reloadSeason()} />
      {:else if active === GRID && v.next_grid}
        {@const grid = v.next_grid}
        <table>
          <tbody>
            {#each grid.order as id, i (id)}
              <tr class:me={id === v.player_id}>
                <td class="num mono">{i + 1}</td>
                <td><DriverCell view={sn} {id} drivers={v.drivers} /></td>
                <td></td>
              </tr>
            {/each}
            {#each [...grid.not_qualified, ...grid.sits_out] as id (id)}
              <tr class="out">
                <td class="num mono"></td>
                <td><DriverCell view={sn} {id} drivers={v.drivers} /></td>
                <td class="num">
                  <span class="pill">
                    {grid.not_qualified.includes(id) ? t("championship.return.notQualified") : t("championship.return.sitsOut")}
                  </span>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <p class="none">{t("championship.results.none")}</p>
      {/if}
    </section>

    <div class="side">
      {#if v.incidents.length > 0 || v.penalties.length > 0}
        <section class="blk">
          <div class="blk-h">
            <span class="blk-t">{t("championship.incidents.title")}</span>
            <span class="blk-n">
              {t("championship.incidents.counts", { incidents: v.incidents.length, penalties: v.penalties.length })}
            </span>
          </div>
          <div class="blk-b">
            {#each v.incidents as i, k (k)}
              <div class="row">
                <span class="what">
                  {t("championship.incidents.contact", { a: name(i.entries[0]), b: name(i.entries[1]) })}
                  <span class="mono when">{moment(i)}</span>
                </span>
                {#each i.entries as entry (entry)}
                  <button class="btn" type="button" onclick={() => (penalizing = { incident: i, entry })}>
                    {t("championship.incidents.penalize", { driver: name(entry) })}
                  </button>
                {/each}
              </div>
            {/each}
            {#each v.penalties as p (p.id)}
              <div class="row">
                <span class="what">
                  {name(p.entry_id)} · {t(PENALTY_KEYS[p.kind.type])}{penaltyValue(p.kind)}
                  {#if p.reason}<span class="when">{penaltyReason(p)}</span>{/if}
                </span>
                <button class="btn" type="button" onclick={() => void cancel(p.id)}>{t("championship.penalty.remove")}</button>
              </div>
            {/each}
          </div>
        </section>
      {/if}

      <section class="blk">
        <div class="blk-h">
          <span class="blk-t"
            >{t("championship.standings.drivers")}{#if shown >= 0} · {classTitle(v.ruleset, v.after.classes[shown].key)}{/if}</span
          >
          {#if me}
            <span class="blk-n">
              {t("championship.return.you", { n: me.position, points: me.points, gained: me.gained })}
            </span>
          {/if}
        </div>
        <table>
          <tbody>
            {#each lines as m (m.entry_id)}
              <tr class:me={m.entry_id === v.player_id}>
                <td class="num mono">{m.position}</td>
                <td class="num mono mv">{#if m.moved}<MovedPlaces moved={m.moved} />{/if}</td>
                <td class="who"><DriverCell view={sn} id={m.entry_id} drivers={v.drivers} /></td>
                <td class="num mono gained">{m.gained > 0 ? `+${m.gained}` : ""}</td>
                <td class="num mono">{m.points}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </section>
    </div>
  </div>
{:else if opened.error}
  <p class="errbox">{opened.error}</p>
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
      void reloadSeason();
    }}
  />
{/if}

<style>
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
  }
  .cols {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: 18px;
  }
  .cols > .blk {
    flex: 2 1 560px;
    min-width: 0;
  }
  .side {
    flex: 1 1 320px;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 12px;
  }
  td {
    padding: 6px 10px;
    border-bottom: 1px solid var(--line);
    color: var(--txt2);
  }
  tr.out td {
    color: var(--faint);
  }
  tr.me td {
    background: var(--rosso-dim);
  }
  .num {
    text-align: right;
    width: 1%;
    white-space: nowrap;
  }
  .who {
    width: 100%;
    max-width: 0;
  }
  .mv {
    font-size: 10px;
  }
  .gained {
    color: var(--green);
  }
  .none {
    margin: 0;
    padding: 12px 14px;
    font-size: 12px;
    color: var(--muted);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 8px 0;
    border-bottom: 1px solid var(--line);
    font-size: 12px;
  }
  .what {
    flex: 1 0 100%;
    color: var(--txt2);
  }
  .when {
    display: block;
    color: var(--muted);
  }
</style>
