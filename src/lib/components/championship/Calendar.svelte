<script lang="ts">
  // The calendar (CHAMP§5): the season's settings folded on top, a card per
  // round, and the first anomaly said in full under them (CHAMP§5.2) — one
  // does not discover at the start line that a round cannot run.
  import { onMount } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { nav } from "$lib/shell/nav.svelte";
  import { listLibrary, type ModCard } from "$lib/library/library";
  import type { ChampionshipView } from "$lib/championship/championship";
  import { addRound, roundTag } from "$lib/championship/edit";
  import { edit } from "$lib/championship/open.svelte";
  import { issueKey } from "$lib/championship/labels";
  import { isMissingContent } from "$lib/championship/missing";
  import { loadWeathers } from "$lib/championship/weatherNames.svelte";
  import Modal from "$lib/components/ui/Modal.svelte";
  import SeasonSettings from "./SeasonSettings.svelte";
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
        tracks = (await listLibrary())
          .filter((m) => m.kind === "Track")
          .sort((a, b) => (a.display_name ?? a.id_interne).localeCompare(b.display_name ?? b.id_interne));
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

  /** The first blocking anomaly of the season, said in full (CHAMP§5.2) —
   * missing content aside, listed once above the tabs. */
  const first = $derived(view.issues.find((i) => i.severity === "blocking" && !isMissingContent(i)));
  const firstRound = $derived(first?.round_id ? c.rounds.findIndex((r) => r.id === first.round_id) : -1);
</script>

<SeasonSettings {view} />

{#if first}
  <p class="warnbox">
    {#if firstRound >= 0}<span class="mono">{roundTag(firstRound)}</span> · {/if}{t(issueKey(first), {
      subject: first.subject ?? "",
    })}
  </p>
{/if}

<div class="cal">
  {#each c.rounds as r, i (r.id)}
    <RoundCard
      {view}
      round={r}
      index={i}
      status={view.rounds.find((x) => x.round_id === r.id)}
      onopen={() => (nav.openPack = r.id)}
    />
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
  .cal {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: 8px;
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
