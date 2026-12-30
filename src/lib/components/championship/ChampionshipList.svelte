<script lang="ts">
  // The list of championships (CHAMP§14.1): the season in progress in a
  // banner — its next round, the player's place, their last result —, then a
  // card per season with its circuit and the player's car: the other active
  // ones, the drafts, the finished ones. With none at all, a discipline's car
  // opens the creation wizard on it. A Content Manager `.champ` comes in as a
  // draft with its report (CHAMP§11.8); a `.pitbox` goes to the shell's
  // dialog (PITBOX§7).
  import { onMount } from "svelte";
  import { arrange, seasonProblem } from "$lib/championship/list";
  import { dayScenes } from "$lib/championship/weatherNames.svelte";
  import { DISCIPLINES } from "$lib/championship/wizard";
  import { open } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { nav } from "$lib/shell/nav.svelte";
  import { championships, refreshChampionships } from "$lib/championship/state.svelte";
  import { liveLaunch } from "$lib/championship/live.svelte";
  import {
    championshipImage,
    importChampionship,
    type Imported,
    type ListItem,
  } from "$lib/championship/championship";
  import { counted, disciplineName, STATE_KEYS } from "$lib/championship/labels";
  import CreateWizard from "./CreateWizard.svelte";
  import { reachView } from "$lib/music/context.svelte";
  import { afterShell } from "$lib/championship/music";
  import LoadingState from "$lib/components/ui/LoadingState.svelte";
  import ImportReport from "./ImportReport.svelte";
  import LiveDot from "./LiveDot.svelte";
  import DisciplineCar from "./DisciplineCar.svelte";
  import RoundBrief from "./RoundBrief.svelte";
  import SeasonBanner from "./SeasonBanner.svelte";
  import { importPitboxFile } from "$lib/share/pending.svelte";

  let error = $state<string | null>(null);
  /** The wizard, open: on a discipline of its own, or `null` for none. */
  let creating = $state<{ start?: string } | null>(null);
  let imported = $state<Imported | null>(null);
  let importing = $state(false);
  /** Pictures by championship id, read once each: `null` while read, empty
   * when it could not be. */
  let pictures = $state<Record<string, string | null>>({});

  onMount(() => {
    void refreshChampionships();
    // Back from a championship, the section did not change: the list says
    // its own arrival (CHAMP§14.6).
    return afterShell(() => reachView({ kind: "screen", key: "championships" }));
  });

  $effect(() => {
    for (const c of championships.list) {
      if (c.has_image && !(c.id in pictures)) {
        pictures[c.id] = null;
        championshipImage(c.id)
          .then((src) => (pictures[c.id] = src ?? ""))
          .catch((e) => {
            pictures[c.id] = "";
            console.warn("championship picture not read", e);
          });
      }
    }
  });

  const arranged = $derived(arrange(championships.list));
  const current = $derived(arranged.current);
  const groups = $derived(
    [
      { title: t("championship.list.others"), items: arranged.others },
      { title: t("championship.list.drafts"), items: arranged.drafts },
      { title: t("championship.list.finished"), items: arranged.finished },
    ].filter((g) => g.items.length > 0),
  );

  /** What a season's banner shows of it: its own picture, else its round's
   * circuit — not before the picture has answered, it would show twice. */
  function pictured(c: ListItem) {
    const own = pictures[c.id];
    const waits = c.has_image && own == null;
    return {
      picture: own || null,
      track: c.round && !waits ? { id: c.round.round.track_id, layout: c.round.round.track_layout } : null,
      scenes: c.round && !waits ? dayScenes(c.round.brief.days.at(-1), c.round.round.date) : [],
      car: c.player && { id: c.player.car_id, skin: c.player.skin },
      discipline: c.discipline,
    };
  }

  function result(r: NonNullable<ListItem["last_result"]>): string {
    const place = r.disqualified ? t("championship.results.dsq") : r.dnf ? t("championship.list.dnf") : `P${r.position}`;
    return r.points ? `${place} · ${t("championship.home.points", { n: r.points })}` : place;
  }

  function prepare(c: ListItem) {
    nav.openFull = c.id;
    nav.openPack = c.round?.round.id ?? null;
  }

  function openOne(id: string) {
    nav.openPack = null;
    nav.openFull = id;
  }

  async function created(id: string) {
    creating = null;
    await refreshChampionships();
    openOne(id);
  }

  async function importFile() {
    const picked = await open({
      multiple: false,
      title: t("championship.list.importTitle"),
      filters: [
        { name: t("championship.list.importFilter"), extensions: ["pitbox", "champ"] },
        { name: "Pit Box", extensions: ["pitbox"] },
        { name: "Content Manager", extensions: ["champ"] },
      ],
    });
    if (!picked || typeof picked !== "string") return;
    if (picked.toLowerCase().endsWith(".pitbox")) {
      importPitboxFile(picked);
      return;
    }
    importing = true;
    error = null;
    try {
      imported = await importChampionship(picked);
      await refreshChampionships();
    } catch (e) {
      error = errorText(e);
    } finally {
      importing = false;
    }
  }
</script>

{#if creating}
  <!-- The creation wizard takes the list's place (CHAMP§14.1bis). -->
  <CreateWizard
    start={creating.start}
    onclose={() => (creating = null)}
    oncreated={(id) => void created(id)}
    onimport={() => {
      creating = null;
      void importFile();
    }}
  />
{:else}
<div class="champs">
  <header class="head">
    <div>
      <h1 class="lbl-screen">{t("championship.list.title")}</h1>
    </div>
    <div class="actions">
      <button class="btn" type="button" disabled={importing} onclick={() => void importFile()}>
        {importing ? t("championship.list.importing") : t("championship.list.import")}
      </button>
      <!-- One filled button per screen: the banner's, when there is one. -->
      <button class="btn" class:btn-primary={!current} type="button" onclick={() => (creating = {})}>
        {t("championship.list.new")}
      </button>
    </div>
  </header>

  {#if error}<p class="errbox">{error}</p>{/if}

  {#if !championships.loaded}
    <LoadingState />
  {:else if championships.list.length === 0}
    <p class="quiet">{t("championship.list.empty")}</p>
    <ul class="disciplines">
      {#each DISCIPLINES as d (d)}
        <li>
          <button class="discipline" type="button" onclick={() => (creating = { start: d })}>
            <DisciplineCar discipline={d} />
            <span>{disciplineName(d)}</span>
          </button>
        </li>
      {/each}
    </ul>
  {:else}
    {#if current}
      {@const c = current}
      <SeasonBanner {...pictured(c)} progress={c.rounds ? c.rounds_run / c.rounds : undefined} {aside}>
        {#if c.round}
          <RoundBrief index={c.round.index} count={c.rounds} round={c.round.round} track={c.round.track} brief={c.round.brief} season={c.name} />
        {:else}
          <h2>{c.name}</h2>
        {/if}
        {@render status(c)}
        <span class="fill"></span>
        <div class="gestures">
          {#if c.round}
            <button class="btn btn-primary" type="button" onclick={() => prepare(c)}>{t("championship.home.prepare")}</button>
          {/if}
          <button class="btn" type="button" onclick={() => openOne(c.id)}>{t("championship.list.openSeason")}</button>
        </div>
      </SeasonBanner>
      {#snippet aside()}
        {#if c.player_position != null}
          <div>
            <span class="lbl">{t("championship.list.you")}</span>
            <span class="big mono">P{c.player_position}</span>
            <span class="small">
              {t("championship.home.points", { n: c.player_points })}{#if c.player_gap != null}
                {" · "}{t("championship.list.behind", { points: c.player_gap })}{/if}
            </span>
          </div>
        {/if}
        {#if c.last_result}
          <div>
            <span class="lbl">{t("championship.list.lastResult")}</span>
            <span>{result(c.last_result)}</span>
            <span class="small">{c.last_result.name}</span>
          </div>
        {/if}
        <span class="small">{t("championship.list.progress", { run: c.rounds_run, count: c.rounds })}</span>
      {/snippet}
    {/if}
    {#each groups as group (group.title)}
      <div class="lbl section">{group.title}</div>
      <ul class="cards">
        {#each group.items as c (c.id)}
          <li class="card">
            <SeasonBanner {...pictured(c)} card />
            <div class="body">
              <button class="name" type="button" onclick={() => openOne(c.id)}>{c.name}</button>
              <span class="meta mono">
                {[c.proposed_by ? t("championship.list.proposedBy", { client: c.proposed_by }) : c.author, counted("rounds", c.rounds)]
                  .filter(Boolean)
                  .join(" · ")}
              </span>
              <span class="foot">
                {@render status(c)}
                {#if c.state === "active"}
                  <span class="mono">
                    {t("championship.list.progress", { run: c.rounds_run, count: c.rounds })}{#if c.player_position != null}
                      {" · "}{t("championship.list.position", { n: c.player_position, points: c.player_points })}{/if}
                  </span>
                {/if}
              </span>
            </div>
            {#if c.state === "active" && c.rounds > 0}
              <span class="bar"><i style:width="{(c.rounds_run / c.rounds) * 100}%"></i></span>
            {/if}
          </li>
        {/each}
      </ul>
    {/each}
  {/if}
</div>
{/if}

{#if imported}
  {@const done = imported}
  <ImportReport
    imported={done}
    onclose={() => (imported = null)}
    onopen={() => {
      imported = null;
      openOne(done.championship_id);
    }}
  />
{/if}

{#snippet status(c: ListItem)}
  {@const problem = seasonProblem(c)}
  {#if liveLaunch()?.championship_id === c.id}
    <span class="live"><LiveDot /> {t("championship.live.card")}</span>
  {:else if problem}
    <span class="warn">{t(problem)}</span>
  {:else if c.state === "draft"}
    <span class="ok">{t("championship.list.ready")}</span>
  {:else if c.state === "finished"}
    <span>{c.player_position != null ? t("championship.list.final", { n: c.player_position }) : t(STATE_KEYS[c.state])}</span>
  {/if}
{/snippet}

<style>
  .champs {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: var(--champ-width);
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
  }
  .actions {
    display: flex;
    gap: 8px;
  }
  .quiet {
    color: var(--muted);
  }
  .cards {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
    gap: 10px;
  }
  .card {
    position: relative;
    display: flex;
    flex-direction: column;
    background: var(--panel2);
    border: 1px solid var(--line);
  }
  .card:hover {
    border-color: var(--faint);
  }
  .body {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px 12px 12px;
  }
  .name {
    padding: 0;
    text-align: left;
    background: none;
    border: none;
    font-size: 14px;
    font-weight: 600;
    color: var(--txt);
    overflow-wrap: anywhere;
    cursor: pointer;
  }
  /* The whole card opens the season. */
  .name::after {
    content: "";
    position: absolute;
    inset: 0;
  }
  .meta {
    font-size: 11px;
    color: var(--muted);
  }
  .foot {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 4px 10px;
    margin-top: auto;
    padding-top: 4px;
    font-size: 12px;
    color: var(--txt2);
  }
  .warn {
    color: var(--yellow);
  }
  .ok {
    color: var(--green);
  }
  .live {
    color: var(--txt);
  }
  .bar {
    display: block;
    height: 3px;
    background: var(--line);
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--rosso);
  }
  h2 {
    margin: 0;
    font-size: 28px;
  }
  .fill {
    flex: 1;
    min-height: 16px;
  }
  .gestures {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
  }
  .champs :global(.aside > div) {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .big {
    font-size: 34px;
    font-weight: 700;
    line-height: 1.1;
    color: var(--txt);
  }
  .small {
    font-size: 12px;
    color: var(--muted);
  }
  .disciplines {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 10px;
  }
  .discipline {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px;
    text-align: left;
    background: var(--panel2);
    border: 1px solid var(--line);
    color: var(--txt);
    cursor: pointer;
  }
  .discipline:hover {
    border-color: var(--faint);
  }
</style>
