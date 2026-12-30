<script lang="ts">
  // The return from the game of a championship launch (CHAMP§14.4), in the
  // place of the game's own: a banner with the player's result and what comes
  // next — the round's own action bar —, the weekend's sessions as tabs, the
  // one just run open, with the grid its qualifying gives; beside them the
  // incidents the Pit Box app noted, to judge first (DISC§7.3), the penalties
  // given, and the standings after the session.
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { openInSection } from "$lib/shell/nav.svelte";
  import {
    championshipReturn,
    deletePenalty,
    type Incident,
    type ReturnView,
  } from "$lib/championship/championship";
  import { PENALTY_KEYS, SESSION_KEYS, sessionLabel, sessionName, penaltyReason, counted } from "$lib/championship/labels";
  import { penaltyValue } from "$lib/championship/standingsView";
  import { fmtDuration } from "$lib/format";
  import ContextMenu from "$lib/components/ui/ContextMenu.svelte";
  import PenaltyDialog from "./PenaltyDialog.svelte";
  import { incidentRows, type IncidentRow } from "$lib/championship/incidents";
  import { roundTag } from "$lib/championship/edit";
  import { tableLines } from "$lib/championship/sessionTable";
  import { driverName, moves, playerTable, tableOf } from "$lib/championship/standingsView";
  import { classTitle } from "$lib/championship/labels";
  import { afterShell, sourcesOf } from "$lib/championship/music";
  import { followReturn, without } from "$lib/championship/returnFeed";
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
  /** The launch's result may still come in: nothing is run again meanwhile. */
  let waiting = $state(false);
  /** Why the return could not be read; `null` when it was. */
  let failed = $state<string | null>(null);

  // The season is opened as on its own screen: the tables and the action bar
  // read and change it there (CHAMP§14.3).
  $effect(() => {
    const id = launchId;
    tab = null;
    othersShown = false;
    waiting = true;
    failed = null;
    return followReturn({
      read: () => championshipReturn(id),
      season: async (championshipId) => {
        await openChampionship(championshipId);
        if (opened.error) throw new Error(opened.error);
      },
      show: (v, more, error) => {
        view = v;
        waiting = more;
        failed = error === null ? null : errorText(error);
      },
    });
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

  const incidents = $derived(incidentRows(view?.incidents ?? [], view?.player_id ?? null));
  /** The contacts between AI drivers, folded behind their number. */
  let othersShown = $state(false);
  let menu = $state<{ x: number; y: number; items: { label: string; onclick: () => void }[] } | null>(null);
  let penalizing = $state<{ incident: Incident; entry: string } | null>(null);

  function openMenu(e: MouseEvent, row: IncidentRow) {
    // Left to bubble, this very click would close the menu it opens.
    e.stopPropagation();
    const at = (e.currentTarget as HTMLElement).getBoundingClientRect();
    // The menu closes before it acts: what it does cannot be read from `menu`.
    const items = row.entries.map((entry) => ({
      label: penaltyFor(entry),
      onclick: () => (penalizing = { incident: row.incident, entry }),
    }));
    menu = { x: at.left, y: at.bottom + 4, items };
  }

  const penaltyFor = (entry: string) =>
    entry === view?.player_id
      ? t("championship.incidents.penalizeYou")
      : t("championship.incidents.penalize", { driver: name(entry) });

  async function reload() {
    const id = launchId;
    try {
      const v = await championshipReturn(id);
      if (id !== launchId) return;
      view = v;
      if (!waiting) failed = null;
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

{#snippet contact(row: IncidentRow)}
  {@const text = t("championship.incidents.contact", { a: name(row.entries[0]), b: name(row.entries[1]) })}
  {@const count = row.count > 1 ? [counted("contacts", row.count)] : []}
  {@const session = view && view.sessions.length > 1 ? [label(row.incident.session)] : []}
  <div class="row" title={[text, ...count, moment(row.incident)].join(" · ")}>
    <span class="what">{text}</span>
    <span class="when">
      {[...count, ...session, t("championship.incidents.lap", { lap: row.incident.lap + 1 })].join(" · ")}
    </span>
    <button
      class="more"
      type="button"
      aria-haspopup="menu"
      title={t("championship.round.more")}
      aria-label={t("championship.round.more")}
      onclick={(e) => openMenu(e, row)}>···</button
    >
  </div>
{/snippet}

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
        disabled={play.busy || blocked || waiting}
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
        {@const none = without(v, waiting)}
        {#if waiting}
          <p class="none">{t("championship.return.reading")}</p>
        {:else if failed}
          <p class="errbox">{failed}</p>
        {:else if none}
          <p class="none">{t("championship.return.noResult", { sessions: none.map(label).join(" · ") })}</p>
        {/if}
      {/if}
    </section>

    <div class="side">
      <section class="blk">
        <div class="blk-h">
          <span class="blk-t"
            >{t("championship.standings.drivers")}{#if shown >= 0}{" · "}{classTitle(v.ruleset, v.after.classes[shown].key)}{/if}</span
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

      {#if v.incidents.length > 0 || v.penalties.length > 0}
        <section class="blk">
          <div class="blk-h">
            <span class="blk-t">{t("championship.incidents.title")}</span>
            <span class="blk-n">
              {counted("contacts", v.incidents.length)} · {counted("penalties", v.penalties.length)}
            </span>
          </div>
          <div class="blk-b">
            {#each incidents.mine as row (row.incident)}{@render contact(row)}{/each}
            {#if incidents.others.length > 0}
              <button class="fold" type="button" aria-expanded={othersShown} onclick={() => (othersShown = !othersShown)}>
                {othersShown ? "▾" : "▸"}
                {t("championship.incidents.others", {
                  contacts: counted("contacts", incidents.others.reduce((n, r) => n + r.count, 0)),
                })}
              </button>
              {#if othersShown}
                {#each incidents.others as row (row.incident)}{@render contact(row)}{/each}
              {/if}
            {/if}
            {#each v.penalties as p (p.id)}
              <div class="row">
                <span class="what">
                  {name(p.entry_id)} · {t(PENALTY_KEYS[p.kind.type])}{penaltyValue(p.kind)}
                </span>
                {#if p.reason}<span class="when">{penaltyReason(p)}</span>{/if}
                <button class="btn" type="button" onclick={() => void cancel(p.id)}>{t("championship.penalty.remove")}</button>
              </div>
            {/each}
          </div>
        </section>
      {/if}
    </div>
  </div>
{:else if waiting}
  <p class="none">{t("championship.return.reading")}</p>
{:else if failed}
  <p class="errbox">{failed}</p>
{/if}

{#if menu}
  <ContextMenu x={menu.x} y={menu.y} items={menu.items} onclose={() => (menu = null)} />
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
    align-items: baseline;
    gap: 8px;
    padding: 4px 0;
    border-bottom: 1px solid var(--line);
    font-size: 12px;
    white-space: nowrap;
  }
  /* Should they run out of room the names give way, whole in the tooltip. */
  .what {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    color: var(--txt2);
  }
  .when {
    font-size: 11px;
    color: var(--muted);
  }
  .more,
  .fold {
    background: none;
    border: none;
    color: var(--muted);
    cursor: pointer;
  }
  .more {
    padding: 2px 6px;
  }
  .fold {
    padding: 8px 0;
    font-size: 12px;
  }
  .more:hover,
  .fold:hover {
    color: var(--txt);
  }
</style>
