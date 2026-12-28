<script lang="ts">
  // The best times of a sheet (RESULTAT§10): the car on each layout it was
  // driven on, or the cars driven on the track, grouped by layout. A line
  // opens the history on its combo.
  //
  // The page reads the rows, its tab counts them; this reads what they are
  // drawn with, once per car or track: a picture and the layouts' names.
  import { untrack } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { getModDetail, previewSrc, type ModDetail } from "$lib/library/library";
  import type { ComboTimes } from "$lib/results/results";
  import { fmtLap } from "$lib/results/returnView";
  import { timeGroups, timeLabel, type LayoutNames } from "$lib/results/myTimes";
  import { openHistory } from "$lib/results/historyState.svelte";

  interface Props {
    rows: ComboTimes[];
    isCar: boolean;
    /** The sheet's own mod: a track's layouts are named from it. */
    detail: ModDetail;
  }
  let { rows, isCar, detail }: Props = $props();

  /** Past this many lines, finding one asks for a search field. */
  const SEARCH_FROM = 10;
  let query = $state("");

  /** The other half of each line — the tracks of a car, the cars of a track. */
  let others = $state<Record<string, ModDetail | null>>({});
  const otherId = (r: ComboTimes) => (isCar ? r.track_id : r.car_id);
  $effect(() => {
    const ids = [...new Set(rows.map(otherId))];
    untrack(() => {
      for (const id of ids) {
        if (id in others) continue;
        others[id] = null;
        getModDetail(id)
          .then((d) => (others[id] = d))
          .catch((e) => console.warn("best times: mod not read", id, e));
      }
    });
  });

  const names = $derived.by(() => {
    const out: LayoutNames = {};
    for (const d of [detail, ...Object.values(others)]) {
      if (d?.track) out[d.id_interne] = Object.fromEntries(d.track.layouts.map((l) => [l.id, l.name]));
    }
    return out;
  });
  const groups = $derived(timeGroups(rows, isCar, names, rows.length > SEARCH_FROM ? query : ""));

  /** The picture of a line, and the outline over it when it is a track's. */
  function pictures(r: ComboTimes): { photo: string | null; outline: string | null } {
    const d = others[otherId(r)];
    const layout = isCar ? d?.track?.layouts.find((l) => l.id === (r.track_layout ?? "")) : undefined;
    return {
      photo: previewSrc(layout?.preview ?? d?.preview ?? null),
      outline: isCar ? previewSrc(layout?.outline ?? d?.outline ?? null) : null,
    };
  }
  const day = (ms: number) => new Date(ms).toLocaleDateString(undefined, { dateStyle: "medium" });
</script>

<section>
  <header>
    <span class="blk-t">{t("results.bestTimes")}</span>
    {#if rows.length > SEARCH_FROM}
      {@const label = isCar ? t("results.searchTrack") : t("results.searchCar")}
      <input class="input" type="search" autocomplete="off" placeholder={label} aria-label={label} bind:value={query} />
    {/if}
  </header>
  {#each groups as g (g.layout)}
    {#if g.layout}<h3 class="lbl">{g.layout}</h3>{/if}
    <ul>
      {#each g.rows as r (`${r.car_id}/${r.track_id}/${r.track_layout ?? ""}`)}
        {@const what = timeLabel(r, isCar, names)}
        {@const pic = pictures(r)}
        <li>
          <button
            type="button"
            onclick={() => void openHistory({ car_id: r.car_id, track_id: r.track_id, track_layout: r.track_layout })}
          >
            <span class="pic">
              {#if pic.photo}<img src={pic.photo} alt="" loading="lazy" />{/if}
              {#if pic.outline}<img class="outline" src={pic.outline} alt="" loading="lazy" />{/if}
            </span>
            <span class="what">{what.name}{#if what.layout}<small>, {what.layout}</small>{/if}</span>
            <span class="mono best">{fmtLap(r.best_lap_ms)}</span>
            <span class="when">{day(r.best_at)}</span>
            <span class="n">{t("results.sessionsCount", { count: r.sessions })}</span>
          </button>
        </li>
      {/each}
    </ul>
  {:else}
    <p class="none">{t("results.noTimeFound")}</p>
  {/each}
</section>

<style>
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 32px;
    margin-bottom: 6px;
  }
  header .input {
    width: 220px;
    min-width: 0;
  }
  ul {
    list-style: none;
  }
  .lbl {
    margin: 14px 0 2px;
    font-weight: 400;
  }
  button {
    width: 100%;
    display: grid;
    grid-template-columns: 80px minmax(0, 1fr) 9ch 12ch 13ch;
    align-items: center;
    gap: 18px;
    background: none;
    border-bottom: 1px solid var(--line);
    padding: 8px 0;
    color: var(--txt);
    font-size: 13px;
    text-align: left;
    cursor: pointer;
  }
  button:hover {
    background: var(--raised);
  }
  .pic {
    position: relative;
    height: 45px;
    background: var(--panel);
    overflow: hidden;
  }
  .pic img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .pic img.outline {
    object-fit: contain;
    padding: 4px;
  }
  .what {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .what small {
    font-size: inherit;
    color: var(--muted);
  }
  .best {
    font-size: 16px;
    text-align: right;
  }
  .when,
  .n,
  .none {
    color: var(--muted);
    font-size: 12px;
  }
  /* Too narrow for five columns: the date and the sessions go under the name. */
  @container detail (max-width: 700px) {
    button {
      grid-template-columns: 80px minmax(0, 1fr) auto;
      gap: 2px 14px;
    }
    .pic {
      grid-row: span 2;
    }
    .when {
      grid-column: 2;
      grid-row: 2;
    }
    .n {
      grid-row: 2;
      grid-column: 3;
      text-align: right;
    }
  }
</style>
