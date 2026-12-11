<script lang="ts">
  // The list of championships (CHAMP§14.1): a card per season — picture,
  // name, author, rounds, progress, position — drafts grouped apart. A new
  // season starts empty; a Content Manager `.champ` comes in as a draft with
  // its report (CHAMP§11.8); a `.pitbox` goes to the shell's dialog
  // (PITBOX§7).
  import { onMount } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { nav } from "$lib/shell/nav.svelte";
  import { championships, refreshChampionships } from "$lib/championship/state.svelte";
  import { liveLaunch } from "$lib/championship/live.svelte";
  import {
    championshipImage,
    createChampionship,
    importChampionship,
    type Imported,
    type ListItem,
  } from "$lib/championship/championship";
  import { STATE_KEYS } from "$lib/championship/labels";
  import Modal from "$lib/components/ui/Modal.svelte";
  import { reachView } from "$lib/music/context.svelte";
  import { afterShell } from "$lib/championship/music";
  import LoadingState from "$lib/components/ui/LoadingState.svelte";
  import ImportReport from "./ImportReport.svelte";
  import LiveDot from "./LiveDot.svelte";
  import { importPitboxFile } from "$lib/share/pending.svelte";

  let error = $state<string | null>(null);
  let creating = $state(false);
  let newName = $state("");
  let imported = $state<Imported | null>(null);
  let importing = $state(false);
  /** Pictures by championship id, read once each. */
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
          .then((src) => (pictures[c.id] = src))
          .catch((e) => console.warn("championship picture not read", e));
      }
    }
  });

  const running = $derived(championships.list.filter((c) => c.state !== "draft"));
  const drafts = $derived(championships.list.filter((c) => c.state === "draft"));

  function openOne(id: string) {
    nav.openPack = null;
    nav.openFull = id;
  }

  async function create() {
    const name = newName.trim();
    if (!name) return;
    try {
      const c = await createChampionship(name);
      creating = false;
      newName = "";
      await refreshChampionships();
      openOne(c.id);
    } catch (e) {
      error = errorText(e);
    }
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

  function progress(c: ListItem): string {
    return t("championship.list.progress", { run: c.rounds_run, count: c.rounds });
  }
</script>

<div class="champs">
  <header class="head">
    <div>
      <h1 class="lbl-screen">{t("championship.list.title")}</h1>
    </div>
    <div class="actions">
      <button class="btn" type="button" disabled={importing} onclick={() => void importFile()}>
        {importing ? t("championship.list.importing") : t("championship.list.import")}
      </button>
      <button class="btn btn-primary" type="button" onclick={() => (creating = true)}>
        {t("championship.list.new")}
      </button>
    </div>
  </header>

  {#if error}<p class="errbox">{error}</p>{/if}

  {#if !championships.loaded}
    <LoadingState />
  {:else if championships.list.length === 0}
    <p class="quiet">{t("championship.list.empty")}</p>
  {:else}
    {#each [{ key: "running", items: running }, { key: "drafts", items: drafts }] as group (group.key)}
      {#if group.items.length > 0}
        <div class="lbl section">
          {group.key === "drafts" ? t("championship.list.drafts") : t("championship.list.seasons")}
        </div>
        <ul class="cards">
          {#each group.items as c (c.id)}
            <li>
              <button class="card" type="button" onclick={() => openOne(c.id)}>
                <span class="pic" style:background-image={pictures[c.id] ? `url('${pictures[c.id]}')` : undefined}
                ></span>
                <span class="body">
                  <span class="name">{c.name}</span>
                  <span class="meta mono">
                    {#if c.proposed_by}{t("championship.list.proposedBy", { client: c.proposed_by })} ·
                    {:else if c.author}{c.author} · {/if}{t("championship.list.rounds", { count: c.rounds })}
                  </span>
                  <span class="foot mono">
                    {#if liveLaunch()?.championship_id === c.id}
                      <span class="live"><LiveDot /> {t("championship.live.card")}</span>
                    {:else}
                      <span class:warn={c.blocked}>{c.blocked ? t("championship.list.blocked") : t(STATE_KEYS[c.state])}</span>
                    {/if}
                    <span>
                      {progress(c)}{#if c.player_position != null}
                        · {t("championship.list.position", { n: c.player_position, points: c.player_points })}{/if}
                    </span>
                  </span>
                  {#if c.rounds > 0}
                    <span class="bar"><i style:width="{(c.rounds_run / c.rounds) * 100}%"></i></span>
                  {/if}
                </span>
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    {/each}
  {/if}
</div>

{#if creating}
  <Modal title={t("championship.list.new")} onclose={() => (creating = false)} width="420px">
    <label class="field">
      <span class="lbl">{t("championship.season.name")}</span>
      <!-- svelte-ignore a11y_autofocus -->
      <input
        class="input"
        bind:value={newName}
        autofocus
        onkeydown={(e) => e.key === "Enter" && void create()}
      />
    </label>
    {#snippet footer()}
      <button class="btn" type="button" onclick={() => (creating = false)}>{t("common.cancel")}</button>
      <button class="btn btn-primary" type="button" disabled={!newName.trim()} onclick={() => void create()}>
        {t("championship.list.create")}
      </button>
    {/snippet}
  </Modal>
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

<style>
  .champs {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: 1100px;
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
    width: 100%;
    display: flex;
    gap: 12px;
    padding: 10px;
    text-align: left;
    background: var(--panel2);
    border: 1px solid var(--line);
    color: inherit;
    cursor: pointer;
  }
  .card:hover {
    border-color: var(--faint);
  }
  .pic {
    flex: none;
    width: 72px;
    height: 72px;
    background: var(--card) center / cover no-repeat;
  }
  .body {
    min-width: 0;
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .name {
    font-size: 13px;
    font-weight: 600;
    color: var(--txt);
    overflow-wrap: anywhere;
  }
  .meta,
  .foot {
    font-size: 10px;
    color: var(--muted);
  }
  .foot {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    margin-top: auto;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }
  .warn {
    color: var(--yellow);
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
  .field {
    display: flex;
    flex-direction: column;
  }
</style>
