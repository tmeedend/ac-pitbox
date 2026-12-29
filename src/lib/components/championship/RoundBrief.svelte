<script lang="ts">
  // A round in a few words, over its banner (CHAMP§14.1, CHAMP§14.2): which
  // one and when, its name, its circuit and its races, the sky of each day.
  import { i18n, t } from "$lib/i18n/index.svelte";
  import type { Round, RoundBrief, TrackLabel } from "$lib/championship/championship";
  import { SESSION_KEYS, dayLabel } from "$lib/championship/labels";
  import { skyIcon, skyName } from "$lib/championship/weatherNames.svelte";
  import { clock } from "$lib/championship/weekend";
  import { weekendDay } from "$lib/championship/edit";
  import WeatherIcon from "$lib/components/weather/WeatherIcon.svelte";

  let {
    index,
    count,
    round,
    track,
    brief,
    season,
  }: {
    index: number;
    count: number;
    round: Round;
    /** Absent when the circuit is not installed. */
    track: TrackLabel | null | undefined;
    brief: RoundBrief;
    /** The season's name, where the screen does not say it. */
    season?: string;
  } = $props();

  const layout = $derived(track?.layouts.find((l) => l.id === round.track_layout)?.name ?? round.track_layout);
  const trackName = $derived(track?.name ?? round.track_id);
  /** « From Saturday 28 to Sunday 29 March », as the language says it. */
  const dates = $derived.by(() => {
    const days = brief.days.map((d) => weekendDay(round, d.day));
    const [from, to] = [days[0], days.at(-1)];
    if (!from || !to) return null;
    const say = new Intl.DateTimeFormat(i18n.locale, { weekday: "long", day: "numeric", month: "long", timeZone: "UTC" });
    return say.formatRange(new Date(`${from}T00:00:00Z`), new Date(`${to}T00:00:00Z`));
  });
  /** The races in order; those of one kind in a row — a karting's heats — as
   * a number. */
  const races = $derived.by(() => {
    const kind = (r: RoundBrief["races"][number]) => t(SESSION_KEYS[round.sessions[r.session].kind]);
    const runs: RoundBrief["races"][] = [];
    for (const r of brief.races) {
      const last = runs.at(-1);
      if (last && kind(last[0]) === kind(r)) last.push(r);
      else runs.push([r]);
    }
    return runs.flatMap((run) =>
      run.length > 2
        ? [`${run.length} × ${kind(run[0])}`]
        : run.map((r) => t("championship.home.raceAt", { session: kind(r), time: clock(r.hour), laps: r.laps })),
    );
  });
</script>

<div class="kick">
  {#if season}<b>{season}</b>{" · "}{/if}{t("championship.home.next", { n: index + 1, count })}{#if dates}&nbsp;· {dates}{/if}
</div>
<h2>{round.name ?? trackName}</h2>
<div class="line">
  {[round.name ? trackName : null, layout === trackName ? null : layout].filter(Boolean).join(" · ")}
</div>
<div class="line">{races.join(" · ")}</div>
<ul>
  {#each brief.days as d (d.day)}
    {@const icon = skyIcon(d.weather, d.condition)}
    <li>
      {#if brief.days.length > 1}<b>{dayLabel(round, d.day)}</b>{/if}
      {#if icon}<WeatherIcon id={icon} size={18} />{/if}
      {skyName(d.weather, d.condition)}{#if d.air_c !== null}, {Math.round(d.air_c)} °C{/if}
    </li>
  {/each}
</ul>

<style>
  .kick,
  .line {
    font-size: 13px;
    line-height: 1.45;
  }
  h2 {
    margin: 0;
    font-size: 28px;
    font-weight: 700;
    line-height: 1.12;
    max-width: 22em;
  }
  ul {
    list-style: none;
    margin: 4px 0 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 6px 20px;
    font-size: 13px;
  }
  li {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
</style>
