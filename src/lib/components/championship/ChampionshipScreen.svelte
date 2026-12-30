<script lang="ts">
  // A championship (CHAMP§14.2): its header — name, the pill of its time
  // (CHAMP§3.2), the season's figures, the ruleset's chips, the progress — and
  // the tabs of its time, opened on the first: a draft's Preparation, Calendar,
  // Field, Settings; a launched season's Season, Calendar, Field, Standings,
  // Settings.
  // A round opens on top (`nav.openPack`, CHAMP§14.3).
  import { disciplineCar } from "$lib/championship/disciplineCars";
  import { untrack } from "svelte";
  import { confirm } from "@tauri-apps/plugin-dialog";
  import ContextMenu from "$lib/components/ui/ContextMenu.svelte";
  import { pickChampionshipImage } from "$lib/championship/picture";
  import ExportDialog from "$lib/components/share/ExportDialog.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import { nav } from "$lib/shell/nav.svelte";
  import { RULESETS_SCREEN, opened, openChampionship, reload, reloadAfterSaves } from "$lib/championship/open.svelte";
  import { readRealWeathers, realReader } from "$lib/championship/realWeatherReader.svelte";
  import { onLibraryChange } from "$lib/library/libraryVersion.svelte";
  import { refreshChampionships } from "$lib/championship/state.svelte";
  import {
    championshipImage,
    deleteChampionship,
    duplicateChampionship,
    setChampionshipState,
  } from "$lib/championship/championship";
  import { GRID_KEYS, STATE_KEYS, bonusOf, rulesetName, counted } from "$lib/championship/labels";
  import { scaleLabel } from "$lib/championship/edit";
  import { afterShell, sourcesOf } from "$lib/championship/music";
  import { reachView } from "$lib/music/context.svelte";
  import Tabs from "$lib/components/ui/Tabs.svelte";
  import LoadingState from "$lib/components/ui/LoadingState.svelte";
  import SettingsTab from "./SettingsTab.svelte";
  import PreparationTab from "./PreparationTab.svelte";
  import SeasonTab from "./SeasonTab.svelte";
  import Calendar from "./Calendar.svelte";
  import Entries from "./Entries.svelte";
  import StandingsTab from "./StandingsTab.svelte";
  import RoundScreen from "./RoundScreen.svelte";
  import RulesetsScreen from "./RulesetsScreen.svelte";
  import MissingContent from "./MissingContent.svelte";
  import { playerStanding } from "$lib/championship/standingsView";

  let { id }: { id: string } = $props();

  type TabId = "preparation" | "season" | "calendar" | "entries" | "standings" | "settings";
  /** The tab chosen; `null`, the first of the season's time. */
  let tab = $state<TabId | null>(null);
  let picture = $state<string | null>(null);
  let error = $state<string | null>(null);

  $effect(() => {
    const wanted = id;
    untrack(() => {
      tab = null;
      // What failed last time is tried again on opening (CHAMP§5.5).
      realReader.failed = {};
      void openChampionship(wanted);
    });
  });
  // The real weathers left to read, at every change of the season and every
  // round opened (CHAMP§5.5).
  $effect(() => {
    void [view, nav.openPack];
    untrack(() => void readRealWeathers());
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

  // Its own picture, else its discipline's car (CHAMP§14.1).
  const pic = $derived(picture ?? disciplineCar(view?.ruleset.discipline));
  const rulesetLabel = $derived(view ? rulesetName(view.ruleset) : "");
  const player = $derived(
    view && c ? playerStanding(view.standings, c.entries.find((e) => e.is_player)?.id ?? null) : undefined,
  );
  const runCount = $derived(view?.standings.rounds_run ?? 0);

  // The tabs follow the season's time (CHAMP§14.2). A draft has run nothing,
  // so its standings would only list everyone on zero points; it prepares.
  // The settings come last: one goes there to change something, not to know
  // where the season stands.
  const tabs = $derived(
    c
      ? [
          c.state === "draft"
            ? { id: "preparation", label: t("championship.tab.preparation") }
            : { id: "season", label: t("championship.tab.season") },
          { id: "calendar", label: t("championship.tab.calendar"), count: c.rounds.length },
          { id: "entries", label: t("championship.tab.entries"), count: c.entries.length },
          ...(c.state === "draft" ? [] : [{ id: "standings", label: t("championship.tab.standings") }]),
          { id: "settings", label: t("championship.tab.settings") },
        ]
      : [],
  );
  // A tab of another time (the standings of a season back to a draft) falls
  // back on the first.
  const shown = $derived((tabs.some((x) => x.id === tab) ? tab : tabs[0]?.id) as TabId);

  /** The pill of the season's time: a draft, the round to run, finished. */
  const timeLabel = $derived.by(() => {
    if (!c || !view) return "";
    if (c.state !== "active") return t(STATE_KEYS[c.state]);
    const next = view.rounds.findIndex((r) => r.state !== "run");
    return t("championship.season.roundOf", { n: next < 0 ? c.rounds.length : next + 1, count: c.rounds.length });
  });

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
    try {
      await pickChampionshipImage(id);
    } catch (e) {
      error = errorText(e);
    }
  }

  // The season's own gestures, out of the way of the ones its time asks for.
  let menu = $state<{ x: number; y: number } | null>(null);
  function openMenu(e: MouseEvent) {
    // Left to bubble, this very click would close the menu it opens.
    e.stopPropagation();
    const at = (e.currentTarget as HTMLElement).getBoundingClientRect();
    menu = { x: at.left, y: at.bottom + 4 };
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

  async function remove() {
    if (!c) return;
    const ok = await confirm(t("championship.season.deleteConfirm", { name: c.name }), {
      title: t("championship.season.delete"),
      kind: "warning",
    });
    if (!ok) return;
    try {
      await deleteChampionship(id);
      // Nothing left to read the real weather of.
      opened.id = null;
      opened.view = null;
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
        {#if c}<span class="pill time" class:pill-info={c.state === "active"} class:pill-ok={c.state === "finished"}>{timeLabel}</span>{/if}
      </h1>
      {#if c}
        <div class="actions">
          <!-- « Start the season » is the Preparation tab's; it is undone while
               no session has a result (CHAMP§3.2). -->
          {#if view?.locks.back_to_draft}
            <button class="btn" type="button" onclick={() => void setState("draft")}>
              {t("championship.season.backToDraft")}
            </button>
          {:else if c.state === "finished"}
            <button class="btn" type="button" onclick={() => void setState("active")}>
              {t("championship.season.reopen")}
            </button>
          {/if}
          <button
            class="btn"
            type="button"
            aria-haspopup="menu"
            title={t("championship.season.more")}
            aria-label={t("championship.season.more")}
            onclick={openMenu}>···</button
          >
        </div>
      {/if}
    </header>

    {#if error || opened.error}<p class="errbox">{error ?? opened.error}</p>{/if}

    {#if !view || !c}
      <LoadingState />
    {:else}
      <section class="season">
        {#if pic}<span class="pic" class:car={!picture} style:background-image="url('{pic}')"></span>{/if}
        <div class="info">
          <div class="meta mono">
            {[counted("rounds", c.rounds.length), counted("entries", c.entries.length), counted("teams", c.team_ids.length)].join(" · ")}{#if c.source}
              {" · "}{t("championship.season.fromCm")}{/if}{#if c.author}
              {" · "}{c.author}{/if}
          </div>
          {#if c.description}<p class="desc">{c.description}</p>{/if}
          <div class="chips">
            <button class="pill pick" type="button" onclick={() => (nav.openPack = RULESETS_SCREEN)}>{rulesetLabel}</button>
            {#if scaleLabel(view.ruleset)}<span class="pill mono">{scaleLabel(view.ruleset)}</span>{/if}
            {#if bonusOf(view.ruleset, "pole")}<span class="pill"
                >{t("championship.chip.pole", { n: bonusOf(view.ruleset, "pole") })}</span
              >{/if}
            {#if bonusOf(view.ruleset, "fastest_lap")}<span class="pill"
                >{t("championship.chip.fastestLap", { n: bonusOf(view.ruleset, "fastest_lap") })}</span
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
              {" · "}{t("championship.list.position", { n: player.position, points: player.points })}{/if}
          </span>
          {#if c.rounds.length > 0}
            <span class="bar"><i style:width="{(runCount / c.rounds.length) * 100}%"></i></span>
          {/if}
        </div>
      </section>

      <MissingContent issues={view.issues} id={view.championship.id} name={view.championship.name} />

      <Tabs {tabs} active={shown} onselect={(v) => (tab = v as typeof tab)} />

      {#if shown === "preparation"}
        <PreparationTab {view} ontab={(x) => (tab = x)} />
      {:else if shown === "season"}
        <SeasonTab {view} {picture} ontab={(x) => (tab = x)} />
      {:else if shown === "calendar"}
        <Calendar {view} />
      {:else if shown === "entries"}
        <Entries {view} />
      {:else if shown === "standings"}
        <StandingsTab {view} />
      {:else}
        <SettingsTab {view} />
      {/if}
    {/if}
  </div>
{/if}

{#if menu}
  <ContextMenu
    x={menu.x}
    y={menu.y}
    onclose={() => (menu = null)}
    items={[
      { label: t("championship.season.image"), onclick: () => void pickImage() },
      { label: t("championship.season.duplicate"), onclick: () => void duplicate() },
      { label: t("share.export"), onclick: () => (exporting = true) },
      { label: t("championship.season.delete"), danger: true, onclick: () => void remove() },
    ]}
  />
{/if}

{#snippet resultsOption()}
  <label class="with-results">
    <Switch on={withResults} labelledby="share-with-results" onclick={() => (withResults = !withResults)} />
    <span id="share-with-results">{t("share.withResults")}</span>
  </label>
{/snippet}

{#if exporting && c}
  <ExportDialog
    request={{ kind: "championship", id, with_results: withResults }}
    name={c.name}
    options={c.state === "draft" ? undefined : resultsOption}
    onclose={() => (exporting = false)}
  />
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
    max-width: var(--champ-width);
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
  .time {
    margin-left: 10px;
    vertical-align: middle;
    font-weight: 400;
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
  .pic.car {
    background-size: 88% auto;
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
  /* A long points scale (karting) wraps in its chip instead of running under
     the season's progress. */
  .chips > * {
    max-width: 100%;
    overflow-wrap: anywhere;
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
