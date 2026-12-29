<script lang="ts">
  // What a round's sessions gave (CHAMP§9.3, CHAMP§10.2, CHAMP§14.3): one tab per
  // session run, the latest first and open, in the one result table. « Recourir cette
  // séance… » clears its start, once told what goes; the action bar then
  // offers it again.
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import {
    clearLaunch,
    type ChampionshipView,
    type Round,
    type ScoredSession,
  } from "$lib/championship/championship";
  import { reload } from "$lib/championship/open.svelte";
  import { sessionLabel, sessionName } from "$lib/championship/labels";
  import Tabs from "$lib/components/ui/Tabs.svelte";
  import SessionTable from "./SessionTable.svelte";

  let {
    view,
    round,
    shown = $bindable(null),
    disabled,
  }: {
    view: ChampionshipView;
    round: Round;
    /** The session whose tab is open; `null`: the latest run. */
    shown?: number | null;
    /** No start may be cleared now: one is in the game or leaving. */
    disabled: boolean;
  } = $props();

  const sessions = $derived(
    view.standings.sessions.filter((s) => s.round_id === round.id).sort((a, b) => b.session - a.session),
  );
  const c = $derived(view.championship);
  const status = $derived(view.rounds.find((r) => r.round_id === round.id));
  const lines = $derived(view.results.filter((r) => r.line.round_id === round.id));
  /** A session drawn on the player's choice (CHAMP§14.4ter). */
  const simulated = (session: number) => lines.some((r) => r.line.session === session && r.simulated);
  const open = $derived(sessions.find((s) => s.session === shown) ?? sessions[0] ?? null);

  /** Clears the start session `rank` ran in, once told what goes. */
  async function runAgain(rank: number) {
    const launch = status?.launches.find((l) => l.sessions.includes(rank));
    if (!launch) return;
    const names = launch.sessions.map((r) => sessionName(view, round, r)).join(" + ");
    const ok = await confirm(t("championship.results.runAgainConfirm", { sessions: names }), {
      title: t("championship.results.runAgain"),
      kind: "warning",
    });
    if (!ok) return;
    try {
      await clearLaunch(c.id, round.id, launch.sessions[0]);
      shown = null;
      await reload();
    } catch (e) {
      error = errorText(e);
    }
  }

  let error = $state<string | null>(null);

  function label(s: ScoredSession): string {
    return sessionLabel(view, round, s.session, s.kind);
  }

</script>

{#if error}<p class="errbox">{error}</p>{/if}
<section class="blk">
  <div class="blk-h">
    <span class="blk-t">{t("championship.results.title")}</span>
    {#if open}
      <span class="blk-n">
        {#if simulated(open.session)}<span class="pill">{t("championship.left.simulated")}</span>{/if}
        {t("championship.results.cars", { count: open.cars.length })}
      </span>
    {/if}
  </div>
  {#if open}
    {@const s = open}
    <Tabs
      tabs={sessions.map((x) => ({ id: String(x.session), label: label(x) }))}
      active={String(s.session)}
      onselect={(id) => (shown = Number(id))}
    >
      {#snippet trailing()}
        <!-- A finished season keeps its results (CHAMP§3.2). -->
        {#if c.state !== "finished"}
          <button class="link" type="button" {disabled} onclick={() => void runAgain(s.session)}>
            {t("championship.results.runAgain")}
          </button>
        {/if}
      {/snippet}
    </Tabs>
    <SessionTable {view} {round} {s} onchange={() => void reload()} />
  {:else}
    <p class="none">{t("championship.results.none")}</p>
  {/if}
</section>

<style>
  .none {
    margin: 0;
    padding: 12px 14px;
    font-size: 12px;
    color: var(--muted);
  }
  .link:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .link {
    background: none;
    border: none;
    padding: 0;
    font-size: 11px;
    color: var(--muted);
    cursor: pointer;
    text-decoration: underline;
  }
</style>
