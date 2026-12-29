<script lang="ts">
  // The calendar (CHAMP§5): a card per round, in the order of their dates
  // (CHAMP§5.6), and the first anomaly said in full above them (CHAMP§5.2) —
  // one does not discover at the start line that a round cannot run.
  //
  // A card is dragged to its slot (CHAMP§5.7): the dates stay with the slots,
  // the rounds take them in their new order. Only between rounds not run yet:
  // a round with a result keeps its date and its place (CHAMP§3.2). Mouse listeners, not native
  // HTML5 drag, which WebView2 refuses (the "no entry" cursor of the table's
  // headers, `DataTable.svelte`); a few pixels tell a drag from a click.
  import { onMount } from "svelte";
  import { flip } from "svelte/animate";
  import { t } from "$lib/i18n/index.svelte";
  import { nav } from "$lib/shell/nav.svelte";
  import type { ModCard } from "$lib/library/library";
  import { installedTracks, type ChampionshipIssue, type ChampionshipView } from "$lib/championship/championship";
  import { addRound, moveToSlot, roundTag } from "$lib/championship/edit";
  import { edit } from "$lib/championship/open.svelte";
  import { issueKey } from "$lib/championship/labels";
  import { isMissingContent } from "$lib/championship/missing";
  import { readingFailed } from "$lib/championship/realWeather";
  import { realReader } from "$lib/championship/realWeatherReader.svelte";
  import { loadWeathers } from "$lib/championship/weatherNames.svelte";
  import Modal from "$lib/components/ui/Modal.svelte";
  import RoundCard from "./RoundCard.svelte";

  let { view }: { view: ChampionshipView } = $props();
  const c = $derived(view.championship);

  let adding = $state(false);
  let tracks = $state<ModCard[]>([]);
  let pickTrack = $state("");
  let pickLayout = $state("");

  onMount(() => void loadWeathers());

  async function startAdding() {
    adding = true;
    if (tracks.length === 0) {
      try {
        tracks = await installedTracks();
      } catch (e) {
        console.warn("tracks not listed", e);
      }
    }
  }

  const chosen = $derived(tracks.find((m) => m.id_interne === pickTrack));

  function add() {
    if (!pickTrack) return;
    const layout = pickLayout || null;
    void edit((x) => void addRound(x, pickTrack, layout));
    adding = false;
    pickTrack = "";
    pickLayout = "";
  }

  const DRAG_THRESHOLD = 4;
  let dragFrom = $state<number | null>(null);
  let dragOver = $state<number | null>(null);
  /** What the last move did, said once above the cards (CHAMP§5.7). */
  let moved = $state<string | null>(null);
  /** The click that ends a drag must not open the round under the pointer. */
  let suppressOpen = false;

  function startDrag(e: MouseEvent, from: number) {
    if (e.button !== 0) return;
    const startX = e.clientX;
    const startY = e.clientY;
    let dragging = false;
    function onMove(ev: MouseEvent) {
      if (!dragging) {
        if (Math.abs(ev.clientX - startX) < DRAG_THRESHOLD && Math.abs(ev.clientY - startY) < DRAG_THRESHOLD) return;
        dragging = true;
        dragFrom = from;
      }
      const slot = (document.elementFromPoint(ev.clientX, ev.clientY) as HTMLElement | null)?.closest<HTMLElement>(
        "[data-slot]",
      );
      dragOver = slot ? Number(slot.dataset.slot) : null;
    }
    function onUp() {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
      if (dragging) {
        suppressOpen = true;
        setTimeout(() => (suppressOpen = false), 0);
        const to = dragOver;
        if (to !== null && to !== from && movable(from, to)) drop(from, to);
      }
      dragFrom = null;
      dragOver = null;
    }
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  }

  /** Every slot a move would shift is free of results (CHAMP§3.2). */
  function movable(from: number, to: number): boolean {
    if (c.state === "finished") return false;
    const [a, b] = from < to ? [from, to] : [to, from];
    return c.rounds.slice(a, b + 1).every((r) => !view.locks.started_rounds.includes(r.id));
  }

  function drop(from: number, to: number) {
    const r = c.rounds[from];
    const track = view.tracks[r.track_id];
    const name = r.name ?? track?.name ?? r.track_id;
    void edit((x) => moveToSlot(x, from, to));
    moved = t("championship.calendar.moved", { name, from: roundTag(from), to: roundTag(to) });
  }

  /** The first blocking anomaly of the season, said in full (CHAMP§5.2) —
   * missing content aside, listed once above the tabs, and a weather still
   * being read, which its card says (CHAMP§5.2). */
  const first = $derived(view.issues.find((i) => i.severity === "blocking" && !isMissingContent(i) && !onItsWay(i)));
  function onItsWay(i: ChampionshipIssue): boolean {
    const round = i.code === "real_weather_missing" && c.rounds.find((r) => r.id === i.round_id);
    const status = view.rounds.find((r) => r.round_id === i.round_id);
    return !!round && !readingFailed(c.settings.conditions.weather, round, status, realReader.failed);
  }
  const firstRound = $derived(first?.round_id ? c.rounds.findIndex((r) => r.id === first.round_id) : -1);
</script>

{#if first}
  <p class="warnbox">
    {#if firstRound >= 0}<span class="mono">{roundTag(firstRound)}</span>{" · "}{/if}{t(issueKey(first), {
      subject: first.subject ?? "",
    })}
  </p>
{/if}

{#if moved}<p class="moved">{moved}</p>{/if}

<div class="cal" class:dragging={dragFrom !== null}>
  {#each c.rounds as r, i (r.id)}
    <div
      class="slot"
      class:lifted={dragFrom === i}
      class:over={dragOver === i && dragFrom !== null && dragFrom !== i && movable(dragFrom, i)}
      data-slot={i}
      animate:flip={{ duration: 200 }}
    >
      <RoundCard
        {view}
        round={r}
        index={i}
        status={view.rounds.find((x) => x.round_id === r.id)}
        onopen={() => {
          if (!suppressOpen) nav.openPack = r.id;
        }}
        onpress={movable(i, i) ? (e) => startDrag(e, i) : undefined}
      />
    </div>
  {/each}
  <button class="add" type="button" onclick={() => void startAdding()}>+ {t("championship.calendar.addRound")}</button>
</div>

{#if adding}
  <Modal title={t("championship.calendar.addRound")} onclose={() => (adding = false)} width="460px">
    <label class="field">
      <span class="lbl">{t("championship.calendar.track")}</span>
      <select class="input" bind:value={pickTrack} onchange={() => (pickLayout = "")}>
        <option value="" disabled>{t("championship.calendar.pickTrack")}</option>
        {#each tracks as m (m.id_interne)}
          <option value={m.id_interne}>{m.display_name ?? m.id_interne}</option>
        {/each}
      </select>
    </label>
    {#if chosen && chosen.layouts.filter((l) => l).length > 0}
      <label class="field">
        <span class="lbl">{t("championship.calendar.layout")}</span>
        <select class="input" bind:value={pickLayout}>
          {#each chosen.layouts as l (l)}
            <option value={l}>{l || t("championship.calendar.mainLayout")}</option>
          {/each}
        </select>
      </label>
    {/if}
    {#snippet footer()}
      <button class="btn" type="button" onclick={() => (adding = false)}>{t("common.cancel")}</button>
      <button class="btn btn-primary" type="button" disabled={!pickTrack} onclick={add}>
        {t("championship.calendar.add")}
      </button>
    {/snippet}
  </Modal>
{/if}

<style>
  /* The cards fill the width, however few (CHAMP§5.1). */
  .cal {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: 8px;
  }
  .slot {
    display: flex;
  }
  .cal.dragging {
    cursor: grabbing;
    user-select: none;
  }
  .slot.lifted {
    opacity: 0.5;
  }
  /* Where the card lands: the slot's date is the one it takes. */
  .slot.over {
    outline: 1px solid var(--rosso);
    outline-offset: 2px;
  }
  .moved {
    margin: 0 0 8px;
    font-size: 11px;
    color: var(--txt2);
  }
  .add {
    min-height: 104px;
    background: none;
    border: 1px dashed var(--line);
    color: var(--muted);
    cursor: pointer;
    font-size: 12px;
  }
  .add:hover {
    border-color: var(--faint);
    color: var(--txt2);
  }
  .field {
    display: flex;
    flex-direction: column;
    margin-bottom: 12px;
  }
  .warnbox {
    margin: 0;
  }
</style>
