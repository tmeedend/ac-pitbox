<script lang="ts">
  // A championship (CHAMP§14.2): its header — name, the season's figures, the
  // ruleset's chips, the progress — and four tabs: Season, Calendar, Entries,
  // Standings (not on a draft). A round opens on top (`nav.openPack`, CHAMP§14.3).
  import { untrack } from "svelte";
  import { confirm, open, save } from "@tauri-apps/plugin-dialog";
  import { exportChampionship, pitboxFileName } from "$lib/share/share";
  import Modal from "$lib/components/ui/Modal.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { nav } from "$lib/shell/nav.svelte";
  import { RULESETS_SCREEN, opened, openChampionship, reload, reloadAfterSaves } from "$lib/championship/open.svelte";
  import { onLibraryChange } from "$lib/library/libraryVersion.svelte";
  import { refreshChampionships } from "$lib/championship/state.svelte";
  import {
    championshipImage,
    deleteChampionship,
    duplicateChampionship,
    setChampionshipImage,
    setChampionshipState,
  } from "$lib/championship/championship";
  import { GRID_KEYS, STATE_KEYS, rulesetName } from "$lib/championship/labels";
  import { scaleLabel } from "$lib/championship/edit";
  import { afterShell, sourcesOf } from "$lib/championship/music";
  import { reachView } from "$lib/music/context.svelte";
  import Tabs from "$lib/components/ui/Tabs.svelte";
  import LoadingState from "$lib/components/ui/LoadingState.svelte";
  import SeasonTab from "./SeasonTab.svelte";
  import Calendar from "./Calendar.svelte";
  import Entries from "./Entries.svelte";
  import StandingsTab from "./StandingsTab.svelte";
  import RoundScreen from "./RoundScreen.svelte";
  import RulesetsScreen from "./RulesetsScreen.svelte";
  import MissingContent from "./MissingContent.svelte";

  let { id }: { id: string } = $props();

  let tab = $state<"season" | "calendar" | "entries" | "standings">("calendar");
  let picture = $state<string | null>(null);
  let error = $state<string | null>(null);

  $effect(() => {
    const wanted = id;
    untrack(() => void openChampionship(wanted));
  });
  // A mod imported, activated or removed may be what a round lacked (CHAMP§5.2).
  onLibraryChange(reloadAfterSaves);

  const view = $derived(opened.id === id ? opened.view : null);
  const c = $derived(view?.championship ?? null);

  // The season's music, on arrival and when its own changes (CHAMP§14.6); the
  // round's screen says its own.
  $effect(() => {
    const music = c ? sourcesOf(c.settings.music) : null;
    if (!c || nav.openPack) return;
    return afterShell(() => reachView({ kind: "championship", music }));
  });

  $effect(() => {
    const has = view?.has_image;
    if (!has) {
      picture = null;
      return;
    }
    championshipImage(id)
      .then((src) => (picture = src))
      .catch((e) => console.warn("championship picture not read", e));
  });

  const rulesetLabel = $derived(view ? rulesetName(view.ruleset) : "");
  const player = $derived(
    view && c ? view.standings.drivers.find((d) => c.entries.find((e) => e.id === d.entry_id)?.is_player) : undefined,
  );
  const runCount = $derived(view?.standings.rounds_run ?? 0);

  // A draft has run nothing — it turns active at its first launch — so its
  // standings would only list everyone on zero points.
  const tabs = $derived(
    c
      ? [
          { id: "season", label: t("championship.tab.season") },
          { id: "calendar", label: t("championship.tab.calendar"), count: c.rounds.length },
          { id: "entries", label: t("championship.tab.entries"), count: c.entries.length },
          ...(c.state === "draft" ? [] : [{ id: "standings", label: t("championship.tab.standings") }]),
        ]
      : [],
  );
  // Duplicating from the standings opens a draft in this same screen, where
  // that tab no longer exists: fall back on the calendar.
  const shown = $derived(tabs.some((x) => x.id === tab) ? tab : "calendar");

  async function setState(state: "draft" | "active" | "finished") {
    try {
      await setChampionshipState(id, state);
      await reload();
      void refreshChampionships();
    } catch (e) {
      error = errorText(e);
    }
  }

  async function pickImage() {
    const picked = await open({
      multiple: false,
      title: t("championship.season.pickImage"),
      filters: [{ name: "Image", extensions: ["jpg", "jpeg", "png", "webp"] }],
    });
    if (!picked || typeof picked !== "string") return;
    try {
      await setChampionshipImage(id, picked);
      await reload();
    } catch (e) {
      error = errorText(e);
    }
  }

  /** A new draft from this season, opened in its place (CHAMP§3.1). */
  async function duplicate() {
    if (!c) return;
    try {
      const copy = await duplicateChampionship(id, t("championship.season.copyName", { name: c.name }));
      await refreshChampionships();
      nav.openPack = null;
      nav.openFull = copy.id;
    } catch (e) {
      error = errorText(e);
    }
  }

  // Export as a `.pitbox` (PITBOX§5.1): a draft has no results to take, so
  // only a season under way asks whether they go too.
  let exporting = $state(false);
  let withResults = $state(false);

  function startExport() {
    if (c?.state === "draft") void exportTo(false);
    else exporting = true;
  }

  async function exportTo(results: boolean) {
    if (!c) return;
    const path = await save({
      title: t("share.exportTitle"),
      defaultPath: pitboxFileName(c.name),
      filters: [{ name: "Pit Box", extensions: ["pitbox"] }],
    });
    if (!path) return;
    exporting = false;
    try {
      await exportChampionship(id, results, path);
    } catch (e) {
      error = errorText(e);
    }
  }

  async function remove() {
    if (!c) return;
    const ok = await confirm(t("championship.season.deleteConfirm", { name: c.name }), {
      title: t("championship.season.delete"),
      kind: "warning",
    });
    if (!ok) return;
    try {
      await deleteChampionship(id);
      await refreshChampionships();
      nav.openPack = null;
      nav.openFull = null;
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

{#if nav.openPack === RULESETS_SCREEN && view}
  <RulesetsScreen />
{:else if nav.openPack && view}
  <RoundScreen roundId={nav.openPack} />
{:else}
  <div class="screen">
    <header class="head">
      <h1 class="lbl-screen">
        <button class="crumb" type="button" onclick={() => ((nav.openPack = null), (nav.openFull = null))}>{t("championship.list.title")}</button>
        <span class="sep">·</span>{c?.name ?? ""}
      </h1>
      {#if c}
        <div class="actions">
          {#if c.state === "draft"}
            <button class="btn btn-primary" type="button" onclick={() => void setState("active")}>
              {t("championship.season.activate")}
            </button>
          {:else if c.state === "finished"}
            <button class="btn" type="button" onclick={() => void setState("active")}>
              {t("championship.season.reopen")}
            </button>
          {/if}
          <button class="btn" type="button" onclick={() => void pickImage()}>{t("championship.season.image")}</button>
          <button class="btn" type="button" onclick={() => void duplicate()}>
            {t("championship.season.duplicate")}
          </button>
          <button class="btn" type="button" onclick={startExport}>{t("share.export")}</button>
          <button class="btn btn-ghost" type="button" onclick={() => void remove()}>
            {t("championship.season.delete")}
          </button>
        </div>
      {/if}
    </header>

    {#if error || opened.error}<p class="errbox">{error ?? opened.error}</p>{/if}

    {#if !view || !c}
      <LoadingState />
    {:else}
      <section class="season">
        {#if picture}<span class="pic" style:background-image="url('{picture}')"></span>{/if}
        <div class="info">
          <div class="meta mono">
            {t("championship.season.figures", {
              rounds: c.rounds.length,
              entries: c.entries.length,
              teams: c.team_ids.length,
            })}
            · {t(STATE_KEYS[c.state])}{#if c.source}
              · {t("championship.season.fromCm")}{/if}{#if c.author}
              · {c.author}{/if}
          </div>
          {#if c.description}<p class="desc">{c.description}</p>{/if}
          <div class="chips">
            <button class="pill pick" type="button" onclick={() => (nav.openPack = RULESETS_SCREEN)}>{rulesetLabel}</button>
            {#if scaleLabel(view.ruleset)}<span class="pill mono">{scaleLabel(view.ruleset)}</span>{/if}
            {#if view.ruleset.pole_points}<span class="pill">{t("championship.chip.pole", { n: view.ruleset.pole_points })}</span
              >{/if}
            {#if view.ruleset.fastest_lap_points}<span class="pill"
                >{t("championship.chip.fastestLap", { n: view.ruleset.fastest_lap_points })}</span
              >{/if}
            {#if view.ruleset.dropped_results}<span class="pill"
                >{t("championship.chip.dropped", { n: view.ruleset.dropped_results })}</span
              >{/if}
            <span class="pill">{t(GRID_KEYS[c.settings.grid.type])}</span>
          </div>
        </div>
        <div class="progress">
          <span class="lbl">{t("championship.season.progress")}</span>
          <span class="mono">
            {t("championship.list.progress", { run: runCount, count: c.rounds.length })}{#if player && runCount > 0}
              · {t("championship.list.position", { n: player.position, points: player.points })}{/if}
          </span>
          {#if c.rounds.length > 0}
            <span class="bar"><i style:width="{(runCount / c.rounds.length) * 100}%"></i></span>
          {/if}
        </div>
      </section>

      <MissingContent issues={view.issues} id={view.championship.id} name={view.championship.name} />

      <Tabs {tabs} active={shown} onselect={(v) => (tab = v as typeof tab)} />

      {#if shown === "season"}
        <SeasonTab {view} />
      {:else if shown === "calendar"}
        <Calendar {view} />
      {:else if shown === "entries"}
        <Entries {view} />
      {:else}
        <StandingsTab {view} />
      {/if}
    {/if}
  </div>
{/if}

{#if exporting}
  <Modal title={t("share.exportTitle")} onclose={() => (exporting = false)} width="420px">
    <label class="with-results">
      <Switch on={withResults} labelledby="share-with-results" onclick={() => (withResults = !withResults)} />
      <span id="share-with-results">{t("share.withResults")}</span>
    </label>
    {#snippet footer()}
      <button class="btn" type="button" onclick={() => (exporting = false)}>{t("common.cancel")}</button>
      <button class="btn btn-primary" type="button" onclick={() => void exportTo(withResults)}>
        {t("share.export")}
      </button>
    {/snippet}
  </Modal>
{/if}

<style>
  .with-results {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .screen {
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-width: 1180px;
    /* The tabs lay their columns out on the room really there (CLAUDE.md:
       a layout threshold is a container query, never a media query). */
    container-type: inline-size;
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
  .crumb {
    background: none;
    border: none;
    padding: 0;
    font: inherit;
    color: var(--muted);
    cursor: pointer;
  }
  .crumb:hover {
    color: var(--txt);
  }
  .sep {
    color: var(--faint);
    margin: 0 8px;
  }
  .season {
    display: flex;
    gap: 16px;
    align-items: flex-start;
  }
  .pic {
    flex: none;
    width: 96px;
    height: 96px;
    background: var(--card) center / cover no-repeat;
  }
  .info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .meta {
    font-size: 10px;
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.8px;
  }
  .desc {
    margin: 0;
    font-size: 12px;
    color: var(--txt2);
    line-height: 1.5;
    max-width: 640px;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .progress {
    flex: none;
    width: 220px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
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
  /* The ruleset's chip opens the rulesets (DISC§7.1). */
  .pick {
    background: none;
    font-family: inherit;
    cursor: pointer;
  }
  .pick:hover {
    color: var(--txt);
  }
</style>
