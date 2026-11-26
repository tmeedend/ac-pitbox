<script lang="ts">
  // What the result screen adds after a championship launch (CHAMP§14.4):
  // the points it gave, the standings before and after, and the way to the
  // round — where penalties are added, line by line.
  import { t } from "$lib/i18n/index.svelte";
  import { openInSection } from "$lib/shell/nav.svelte";
  import { championshipReturn, type ReturnView } from "$lib/championship/championship";
  import { roundTag } from "$lib/championship/edit";
  import { moves } from "$lib/championship/standingsView";
  import { afterShell, sourcesOf } from "$lib/championship/music";
  import { reachView } from "$lib/music/context.svelte";

  let { launchId }: { launchId: number } = $props();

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
          const empty = v && v.after.sessions.every((s) => !(s.round_id === v.round_id && s.launch === v.launch));
          if (v && empty && tries++ < 5) timer = setTimeout(read, 2000);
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

  const lines = $derived(view ? moves(view.before, view.after).slice(0, 10) : []);
  const me = $derived(view ? moves(view.before, view.after).find((m) => m.entry_id === view?.player_id) : undefined);

  function name(entryId: string): string {
    if (!view) return entryId;
    if (entryId === view.player_id) return t("championship.entries.you");
    return view.drivers[entryId] || entryId;
  }

  function openRound() {
    if (view) void openInSection("championships", view.championship_id, view.round_id);
  }
</script>

{#if view}
  <section class="blk">
    <div class="blk-h">
      <span class="blk-t">{view.name} · {roundTag(view.round_index)}</span>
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
              <td>{name(m.entry_id)}</td>
              <td class="num mono gained">{m.gained > 0 ? `+${m.gained}` : ""}</td>
              <td class="num mono">{m.points}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      <button class="btn" type="button" onclick={openRound}>{t("championship.return.openRound")}</button>
    </div>
  </section>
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
  tr.me td {
    background: var(--rosso-dim);
  }
</style>
