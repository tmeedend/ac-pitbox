<script lang="ts">
  // The head of the return from the game (CHAMP§14.4): the circuit just run
  // and the player's car, their place, what it gave them, where it puts them
  // in the season — and, beside it, what comes next, the round's own bar.
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { fmtGap, fmtLap } from "$lib/results/returnView";
  import type { ChampionshipView, ReturnView, Round, ScoredSession } from "$lib/championship/championship";
  import { isMulticlass } from "$lib/championship/classes";
  import { isRace } from "$lib/championship/edit";
  import { classTitle, sessionLabel } from "$lib/championship/labels";
  import { tableLines } from "$lib/championship/sessionTable";
  import type { Move } from "$lib/championship/standingsView";
  import { dayScenes } from "$lib/championship/weatherNames.svelte";
  import MovedPlaces from "./MovedPlaces.svelte";
  import SeasonBanner from "./SeasonBanner.svelte";

  let {
    view,
    result,
    round,
    s,
    me,
    details,
    next,
  }: {
    view: ChampionshipView;
    result: ReturnView;
    round: Round;
    /** The launch's last session with a result; `null`: it gave none. */
    s: ScoredSession | null;
    /** The player's line in the standings they follow. */
    me: Move | undefined;
    details?: Snippet;
    next: Snippet;
  } = $props();

  const player = $derived(view.championship.entries.find((e) => e.is_player));
  const line = $derived(s ? tableLines(view, s).find((l) => l.car.entry_id === player?.id) : undefined);
  const race = $derived(s !== null && isRace(s.kind));
  const multiclass = $derived(isMulticlass(view.ruleset));
  const points = $derived(line ? (multiclass ? line.car.class_points : line.car.points) : 0);
  const brief = $derived(view.rounds.find((r) => r.round_id === round.id)?.brief);

  /** The place, or what took it away. */
  const place = $derived.by(() => {
    if (!line) return "";
    if (line.car.disqualified) return t("championship.results.dsq");
    if (line.behind?.kind === "absent") return t("championship.results.absent");
    if (line.behind?.kind === "dnf") return t("championship.results.dnfLap", { n: line.behind.lap });
    return `P${line.position}`;
  });

  const facts = $derived.by(() => {
    if (!line || !s) return [];
    const out: string[] = [];
    if (line.car.class_position !== null && line.position !== null) {
      const key = result.after.classes.find((c) => c.drivers.some((d) => d.entry_id === line.car.entry_id))?.key;
      if (key) out.push(`P${line.car.class_position} · ${classTitle(view.ruleset, key)}`);
    }
    if (race) {
      if (line.moved !== null && line.position !== null) {
        const from = line.position + line.moved;
        if (line.moved > 0) out.push(t("championship.return.gainedFrom", { n: line.moved, from }));
        else if (line.moved < 0) out.push(t("championship.return.lostFrom", { n: -line.moved, from }));
        else out.push(t("championship.return.kept"));
      }
      if (points) out.push(t("championship.return.points", { n: points }));
      return out;
    }
    if (line.stage !== null) {
      out.push(t("championship.return.reached", { stage: t("championship.agenda.stage", { n: line.stage }) }));
    }
    // A practice has no pole: its gap is to the session's best lap.
    if (line.behind?.kind === "time") {
      const gap = fmtGap(line.behind.ms);
      out.push(
        s.kind === "practice"
          ? t("championship.return.offBest", { gap })
          : t("championship.return.offPole", { gap }),
      );
    }
    if (line.behind?.kind === "no_time") out.push(t("championship.results.noTime"));
    if (line.car.best_lap_ms !== null) out.push(fmtLap(line.car.best_lap_ms));
    return out;
  });
</script>

<SeasonBanner
  track={{ id: round.track_id, layout: round.track_layout }}
  scenes={dayScenes(brief?.days.at(-1), round.date)}
  car={player ? { id: player.car_id, skin: player.skin } : null}
  discipline={view.ruleset.discipline}
  aside={next}
>
  <h1 class="event">{round.name ?? view.tracks[round.track_id]?.name ?? round.track_id}</h1>
  {@render details?.()}
  {#if s && line}
    <div class="result">
      <span class="place mono" class:words={line.position === null}>{place}</span>
      <div class="facts">
        <span class="session">{sessionLabel(view, round, s.session, s.kind)}</span>
        {#each facts as f (f)}<span>{f}</span>{/each}
      </div>
    </div>
  {/if}
  {#if me}
    <div class="season">
      {t("championship.return.standing", { n: me.position, points: me.points })}
      {#if me.moved}<span class="moved"><MovedPlaces moved={me.moved} /></span>{/if}
    </div>
  {/if}
</SeasonBanner>

<style>
  .event {
    margin: 0;
    font-size: 24px;
    font-weight: 700;
    line-height: 1.15;
  }
  .result {
    display: flex;
    align-items: center;
    gap: 18px;
    margin-top: 12px;
  }
  .place {
    font-size: 60px;
    font-weight: 700;
    line-height: 1;
  }
  .place.words {
    font-size: 26px;
  }
  .facts {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 13px;
  }
  .session {
    font-weight: 600;
  }
  .season {
    font-size: 14px;
  }
  /* Red and green do not read on a photo: a ground of their own. */
  .moved {
    padding: 1px 5px;
    background: rgb(0 0 0 / 0.8);
  }
</style>
