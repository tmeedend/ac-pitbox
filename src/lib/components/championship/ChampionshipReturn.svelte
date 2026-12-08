<script lang="ts">
  // What the result screen adds after a championship launch (CHAMP§14.4):
  // the points it gave, the standings before and after, and the way to the
  // round — where penalties are added, line by line. Then the incidents the
  // Pit Box app noted and the penalties it gave (DISC§7.3).
  import { t } from "$lib/i18n/index.svelte";
  import { openInSection } from "$lib/shell/nav.svelte";
  import { championshipReturn, deletePenalty, type Incident, type ReturnView } from "$lib/championship/championship";
  import { PENALTY_KEYS, SESSION_KEYS, penaltyReason } from "$lib/championship/labels";
  import { penaltyValue } from "$lib/championship/standingsView";
  import { fmtDuration } from "$lib/format";
  import PenaltyDialog from "./PenaltyDialog.svelte";
  import { roundTag } from "$lib/championship/edit";
  import { moves, playerTable, tableOf } from "$lib/championship/standingsView";
  import { classTitle } from "$lib/championship/labels";
  import CategoryBadge from "./CategoryBadge.svelte";
  import { afterShell, sourcesOf } from "$lib/championship/music";
  import { reachView } from "$lib/music/context.svelte";
  import LeftRaces from "./LeftRaces.svelte";

  let { launchId }: { launchId: number } = $props();

  let view = $state<ReturnView | null>(null);
  /** No result is still on its way: the left races can be asked about. */
  let settled = $state(false);
  /** Races drawn from this screen, said as such (CHAMP§14.4ter). */
  let simulated = $state(false);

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
          else settled = true;
        })
        .catch((e) => console.warn("championship return not read", e));
    };
    read();
    return () => clearTimeout(timer);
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

  let penalizing = $state<{ incident: Incident; entry: string } | null>(null);

  async function reload() {
    view = await championshipReturn(launchId);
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
      session: t(SESSION_KEYS[i.kind]),
      lap: i.lap + 1,
      time: fmtDuration(i.time_ms / 1000),
    });
  }

  function openRound() {
    if (view) void openInSection("championships", view.championship_id, view.round_id);
  }

  // The race left: run again from the round (CHAMP§14.4), or simulated here.
  const left = $derived(
    view && settled
      ? view.left_races.map((rank) => {
          const ran = view!.after.sessions.find((s) => s.round_id === view!.round_id && s.session === rank);
          // shortcut: a race with no line has no kind here, so a sprint reads "Race".
          return { rank, label: t(SESSION_KEYS[ran?.kind ?? "race"]), interrupted: ran !== undefined };
        })
      : [],
  );
</script>

{#if view}
  <LeftRaces
    championshipId={view.championship_id}
    roundId={view.round_id}
    races={left}
    onrerun={openRound}
    ondone={() => {
      simulated = true;
      void reload();
    }}
  />
  <section class="blk">
    <div class="blk-h">
      <span class="blk-t"
        >{view.name} · {roundTag(view.round_index)}{#if shown >= 0} · {classTitle(view.ruleset, view.after.classes[shown].key)}{/if}</span
      >
      {#if simulated}<span class="pill">{t("championship.left.simulated")}</span>{/if}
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
              <td>{name(m.entry_id)} <CategoryBadge category={categoryOf(m.entry_id)} /></td>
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
