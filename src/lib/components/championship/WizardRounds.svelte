<script lang="ts">
  // The wizard's rounds (CHAMP§14.1bis): how many, then the list, each round
  // on its installed track or in place of the real one, its race length and
  // its date. A round changes track, goes, or is added here, before anything
  // is created; it keeps its date and the real round it stands for.
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { webSearchUrl } from "$lib/online/outside";
  import type { Snippet } from "svelte";
  import { i18n, t } from "$lib/i18n/index.svelte";
  import type { ModCard } from "$lib/library/library";
  import {
    addPlannedRound,
    outOfEra,
    realName,
    replaceRound,
    roundDate,
    roundSuggestions,
    type PlannedRound,
  } from "$lib/championship/wizard";
  import Seg from "$lib/components/ui/Seg.svelte";

  type Length = "short" | "half" | "full";
  let {
    rounds,
    edited,
    onchange,
    lengths,
    length,
    onlength,
    realCalendar,
    gridSize,
    tooFewPlaces,
    candidates,
    season,
    cadence,
    layoutFor,
    layoutName,
    raceLength,
    isSprint,
    onreduce,
    weather,
  }: {
    /** To the field's numbers, to make the grid smaller. */
    onreduce: () => void;
    /** The season's weather, set before the list. */
    weather: Snippet;
    rounds: PlannedRound[];
    /** A round was changed by hand: another length starts again from the
     * proposed list. */
    edited: boolean;
    onchange: (rounds: PlannedRound[]) => void;
    lengths: Record<Length, number>;
    length: Length;
    onlength: (l: Length) => void;
    /** The season ships its real calendar. */
    realCalendar: boolean;
    gridSize: number;
    /** A round's places, when fewer than the grid. */
    tooFewPlaces: (r: PlannedRound) => number | null;
    /** The tracks the calendar may take, in the proposed list's order. */
    candidates: ModCard[];
    season: number | null;
    /** Days between two rounds, for a round added. */
    cadence: number;
    /** The layout a track runs when put on a round. */
    layoutFor: (m: ModCard) => string | null;
    /** A round's layout's display name; `null` for the main one, or unread. */
    layoutName: (r: PlannedRound) => string | null;
    /** A round's race length (« 6 h », « 1 812 km »). */
    raceLength: (r: PlannedRound) => string | null;
    /** A sprint weekend in a season that is not made of them. */
    isSprint: (r: PlannedRound) => boolean;
  } = $props();

  const placed = $derived(rounds.filter((r) => r.track).length);
  // The round whose track is being changed, and the search typed.
  let picking = $state<number | null>(null);
  let query = $state("");
  const suggestions = $derived(picking === null ? [] : roundSuggestions(candidates, rounds, picking, season, query));

  function open(i: number) {
    picking = picking === i ? null : i;
    query = "";
  }
  function pick(i: number, m: ModCard) {
    onchange(replaceRound(rounds, i, m, layoutFor(m)));
    picking = null;
  }
  function remove(i: number) {
    onchange(rounds.filter((_, k) => k !== i));
    picking = null;
  }
  function add() {
    onchange(addPlannedRound(rounds, cadence));
    picking = rounds.length;
    query = "";
  }
  const day = (iso: string | null) =>
    iso
      ? new Date(`${iso}T00:00:00Z`).toLocaleDateString(i18n.locale, { dateStyle: "medium", timeZone: "UTC" })
      : "";
  // The rounds with fewer starting places than the grid.
  const short = $derived(rounds.flatMap((r, i) => (tooFewPlaces(r) === null ? [] : [i])));
  const shortList = $derived(
    short.map((i) => `R${i + 1} ${rounds[i].track?.display_name ?? ""} (${tooFewPlaces(rounds[i])})`).join(", "),
  );
  const search = (name: string) => void openUrl(webSearchUrl(name)).catch((e) => console.error("openUrl", e));
</script>

{#if !realCalendar}<p class="quiet">{t("championship.wizard.noRealCalendar")}</p>{/if}
<Seg
  items={(["short", "half", "full"] as const).map((k) => ({ value: k, label: t(`championship.wizard.length.${k}`, { count: lengths[k] }) }))}
  value={length}
  onselect={(v) => onlength(v as Length)}
/>
{#if edited}<p class="quiet small">{t("championship.wizard.lengthResets")}</p>{/if}
{#if !edited && placed < lengths[length]}
  <p class="warnbox">{t("championship.wizard.tracksShort", { found: placed, rounds: lengths[length] })}</p>
{/if}
{#if short.length}
  <div class="warnbox tight">
    <span>{t("championship.wizard.gridTooBig", { cars: gridSize, rounds: shortList })}</span>
    <button class="btn" type="button" onclick={() => ((picking = short[0]), (query = ""))}>{t("championship.wizard.changeTrack")}</button>
    <button class="btn" type="button" onclick={onreduce}>{t("championship.wizard.reduceField")}</button>
  </div>
{/if}
{@render weather()}
<ol class="rounds">
  {#each rounds as r, i (i)}
    {@const layout = layoutName(r)}
    {@const len = raceLength(r)}
    <li>
      <div class="row">
        <span class="mono n">R{i + 1}</span>
        <span class="rt">
          {r.track?.display_name ?? r.track?.id_interne ?? "—"}
          {#if layout}<span class="quiet"> · {layout}</span>{/if}
          {#if r.status === "replacement" && r.real}<span class="quiet small"> · {t("championship.wizard.inPlaceOf", { track: realName(r.real) })}</span>{/if}
        </span>
        {#if isSprint(r)}<span class="pill">{t("championship.card.sprint")}</span>{/if}
        {#if len}<span class="pill mono">{len}</span>{/if}
        {#if r.track && r.status !== "replacement"}<span class="pill ok">{t("championship.wizard.installed")}</span>{/if}
        {#if outOfEra(r.track, season) !== null}
          {@const year = outOfEra(r.track, season)}
          <span class="pill warn" title={t("championship.issue.trackOutOfEra", { subject: year ?? "" })}>{t("championship.wizard.outOfEra", { year: year ?? "" })}</span>
        {/if}
        {#if tooFewPlaces(r) !== null}
          <span class="pill warn">{t("championship.wizard.roundPlaces", { places: tooFewPlaces(r) ?? 0 })}</span>
        {/if}
        <span class="mono date">{day(roundDate(r))}</span>
        <button class="btn" type="button" onclick={() => open(i)}>{t("championship.wizard.change")}</button>
        <button class="btn" type="button" aria-label={t("championship.wizard.removeRound")} title={t("championship.wizard.removeRound")} onclick={() => remove(i)}>×</button>
      </div>
      {#if !r.track}
        <div class="band">
          <span>{r.real ? t("championship.wizard.noTrackFor", { track: r.real.track }) : t("championship.wizard.noTrackYet")}</span>
          {#if picking !== i}<button class="btn" type="button" onclick={() => open(i)}>{t("championship.wizard.otherTrack")}</button>{/if}
          <!-- No hand-kept link: a web search, as for missing content (CHAMP§5.2). -->
          {#if r.real}<button class="btn" type="button" onclick={() => search(r.real!.track)}>{t("championship.missing.search")}</button>{/if}
        </div>
      {:else if r.status === "replacement" && r.real}
        <div class="aside">
          <button class="link" type="button" onclick={() => search(r.real!.track)}>{t("championship.wizard.searchReal", { track: r.real.track })}</button>
        </div>
      {/if}
      {#if picking === i}
        <div class="picker">
          <input class="input" placeholder={t("championship.wizard.searchTracks")} bind:value={query} />
          {#each suggestions as s (s.track.id_interne)}
            <button class="opt" type="button" onclick={() => pick(i, s.track)}>
              <span>{s.track.display_name ?? s.track.id_interne}</span>
              <span class="quiet small">{t(`championship.wizard.why.${s.why}`)}</span>
            </button>
          {:else}
            <p class="quiet small">{t("championship.wizard.noSuggestion")}</p>
          {/each}
        </div>
      {/if}
    </li>
  {/each}
</ol>
<button class="btn add" type="button" onclick={add}>{t("championship.wizard.addRound")}</button>

<style>
  .quiet {
    color: var(--muted);
    margin: 0;
  }
  .small {
    font-size: 12px;
  }
  .rounds {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 10px;
  }
  .n {
    width: 28px;
    color: var(--muted);
  }
  /* A narrow column wraps the badges and buttons under the name, never over it. */
  .rt {
    flex: 1 1 180px;
    min-width: 0;
  }
  .pill.warn {
    color: var(--yellow);
  }
  .pill.ok {
    color: var(--green);
  }
  .date {
    color: var(--muted);
    min-width: 84px;
  }
  .band {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 4px 0 0 38px;
    padding: 6px 10px;
    border: 1px solid var(--yellow);
    border-radius: 6px;
    color: var(--yellow);
  }
  .band span {
    flex: 1;
  }
  .aside {
    margin-left: 38px;
  }
  .link {
    background: none;
    border: none;
    padding: 0;
    color: var(--blue);
    cursor: pointer;
    font-size: 12px;
  }
  .picker {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin: 6px 0 4px 38px;
    padding: 8px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--panel);
  }
  .opt {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    padding: 5px 8px;
    border: 1px solid var(--line);
    border-radius: 4px;
    background: var(--card);
    color: var(--txt);
    cursor: pointer;
    text-align: left;
  }
  .opt:hover {
    border-color: var(--rosso-border);
  }
  .tight {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .tight span {
    flex: 1;
    min-width: 260px;
  }
  .add {
    align-self: flex-start;
  }
</style>
