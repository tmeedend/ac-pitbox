<script lang="ts">
  // The one action bar under a round's weekend (CHAMP§14.4bis): the session to
  // run next and the screen's only filled button; the start in the
  // game; a start back without its result, run again or its fallback; or the
  // round all run. Which one shows is `roundRun.barOf`'s, from the launch
  // journal — it survives a navigation.
  import { confirm } from "@tauri-apps/plugin-dialog";
  import { t } from "$lib/i18n/index.svelte";
  import { errorText } from "$lib/errors";
  import {
    focusGame,
    passQualifying,
    simulateRace,
    type ChampionshipView,
    type Round,
    type RoundView,
  } from "$lib/championship/championship";
  import { sessionLabel, sessionName } from "$lib/championship/labels";
  import { begun, endsOnQualifying, fallbackOf, passable, skipOf, type Bar, type Interruption } from "$lib/championship/roundRun";
  import { clock, sessionClocks } from "$lib/championship/weekend";
  import { reload } from "$lib/championship/open.svelte";
  import LiveDot from "./LiveDot.svelte";

  let {
    view,
    round,
    status,
    bar,
    disabled,
    onstart,
    onskip,
    onnext,
  }: {
    view: ChampionshipView;
    round: Round;
    status: RoundView | undefined;
    bar: Bar;
    /** A start can't leave now: one is leaving, or the round is blocked. */
    disabled: boolean;
    /** Starts the launch holding session `from`, from that session on. */
    onstart: (from: number) => void;
    /** Passes a lone practice start, on screen only. */
    onskip: (first: number) => void;
    /** To the next round; absent on the last. */
    onnext?: () => void;
  } = $props();

  const WHY_KEYS: Record<Interruption, string> = {
    not_recorded: "championship.bar.whyNotRecorded",
    no_result: "championship.bar.whyNoResult",
    stopped: "championship.bar.whyStopped",
  };

  const kinds = $derived(round.sessions.map((s) => s.kind));
  const names = (ranks: readonly number[]) => ranks.map((r) => sessionName(view, round, r)).join(" + ");
  const label = (rank: number) => sessionLabel(view, round, rank, kinds[rank]);

  const nextSessions = $derived(bar.kind === "next" ? bar.launch.sessions.filter((r) => r >= bar.from) : []);
  /** What is about to start ends on a qualifying: the player is told to leave
   * the game there, the one moment it helps (DISC§9.2). */
  const leaves = $derived(
    endsOnQualifying(bar.kind === "next" ? nextSessions : bar.kind === "interrupted" ? bar.sessions : [], kinds),
  );
  const skip = $derived(bar.kind === "next" && status ? skipOf(nextSessions, kinds, status.launches) : null);
  const passing = $derived(status ? passable(nextSessions, kinds, status.knockouts) : []);
  const fallback = $derived(bar.kind === "interrupted" ? fallbackOf(bar.sessions, kinds) : null);

  // In the game: how long it has run, ticking, and the game hour it should end.
  let now = $state(Date.now());
  $effect(() => {
    if (bar.kind !== "live") return;
    const tick = setInterval(() => (now = Date.now()), 15_000);
    return () => clearInterval(tick);
  });
  const liveMinutes = $derived(bar.kind === "live" ? Math.max(0, Math.round((now - bar.launch.started_at) / 60_000)) : 0);
  const liveEnd = $derived.by(() => {
    if (bar.kind !== "live") return null;
    const l = status?.launches.find((x) => x.sessions.includes(bar.sessions[0]));
    const clocks = l ? sessionClocks(l) : [];
    return clocks[clocks.length - 1]?.end ?? null;
  });

  let busy = $state(false);
  let error = $state<string | null>(null);
  let notShown = $state(false);

  /** A race left to the draw, on the player's word (CHAMP§14.4ter). */
  async function simulate(race: number) {
    const key = begun(view.results, round.id, race) ? "championship.bar.simulateConfirm" : "championship.bar.simulateAbsentConfirm";
    await draw(t("championship.bar.simulate"), t(key, { session: label(race) }), () =>
      simulateRace(view.championship.id, round.id, race),
    );
  }

  /** A qualifying left to the draw, the player last (CHAMP§14.4bis). */
  async function pass(ranks: number[]) {
    await draw(
      t("championship.bar.passQualifying"),
      t("championship.bar.passQualifyingConfirm", { sessions: ranks.map(label).join(" · ") }),
      () => passQualifying(view.championship.id, round.id, ranks[0]),
    );
  }

  async function draw(title: string, message: string, run: () => Promise<void>) {
    if (!(await confirm(message, { title, kind: "warning" }))) return;
    busy = true;
    error = null;
    try {
      await run();
      await reload();
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }

  async function backToGame() {
    notShown = !(await focusGame().catch(() => false));
  }
</script>

{#snippet leave()}
  {#if leaves}<span class="sub">{t("championship.round.quitAfterQualifying")}</span>{/if}
{/snippet}

<section class="bar" class:live={bar.kind === "live"} class:stop={bar.kind === "interrupted"}>
  {#if bar.kind === "next"}
    <div class="what">
      <span class="lbl">{t("championship.bar.next")}</span>
      <span class="name">{nextSessions.map(label).join(" · ")}</span>
      {@render leave()}
    </div>
    <div class="acts">
      {#if skip?.kind === "practice"}
        <button
          class="link"
          type="button"
          {disabled}
          onclick={() => (skip.from === null ? onskip(bar.from) : onstart(skip.from))}
        >
          {t("championship.bar.skipPractice")}
        </button>
      {:else if skip?.kind === "simulate"}
        <button class="link" type="button" disabled={disabled || busy} onclick={() => void simulate(skip.race)}>
          {t("championship.bar.simulate")}
        </button>
      {/if}
      {#if passing.length}
        <button class="link" type="button" disabled={disabled || busy} onclick={() => void pass(passing)}>
          {t("championship.bar.passQualifying")}
        </button>
      {/if}
      <button class="btn btn-primary" type="button" {disabled} onclick={() => onstart(bar.from)}>
        {t("championship.bar.run", { sessions: names(nextSessions) })}
      </button>
    </div>
  {:else if bar.kind === "live"}
    <div class="what">
      <span class="lbl"><LiveDot /> {t("championship.bar.live")}</span>
      <span class="name">{bar.sessions.map(label).join(" · ")}</span>
      <span class="sub">
        {t("championship.bar.liveFor", { minutes: liveMinutes })}{#if liveEnd !== null}{" · "}{t("championship.bar.liveEnd", { time: clock(liveEnd) })}{/if}
      </span>
      <span class="sub">{t("championship.bar.waiting")}</span>
    </div>
    <div class="acts">
      {#if notShown}<span class="sub">{t("championship.bar.noWindow")}</span>{/if}
      <button class="btn" type="button" onclick={() => void backToGame()}>{t("championship.bar.backToGame")}</button>
    </div>
  {:else if bar.kind === "interrupted"}
    <div class="what">
      <span class="lbl">{t("championship.bar.interrupted")}</span>
      <span class="name">{bar.sessions.map(label).join(" · ")}</span>
      <span class="sub">{t(WHY_KEYS[bar.why])}</span>
      {@render leave()}
    </div>
    <div class="acts">
      {#if fallback?.kind === "standings_grid"}
        <button class="link" type="button" {disabled} onclick={() => onstart(fallback.race)}>
          {t("championship.bar.standingsGrid")}
        </button>
      {:else if fallback?.kind === "simulate"}
        <button class="link" type="button" disabled={disabled || busy} onclick={() => void simulate(fallback.race)}>
          {t("championship.bar.simulate")}
        </button>
      {/if}
      <button class="btn btn-primary" type="button" {disabled} onclick={() => onstart(bar.sessions[0])}>
        {t("championship.bar.runAgain")}
      </button>
    </div>
  {:else if bar.kind === "done"}
    <div class="what">
      <span class="name">{t("championship.bar.done")}</span>
    </div>
    {#if onnext}
      <div class="acts">
        <button class="btn btn-primary" type="button" onclick={onnext}>{t("championship.bar.nextRound")}</button>
      </div>
    {/if}
  {/if}
</section>
{#if error}<p class="errbox">{error}</p>{/if}

<style>
  .bar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    /* Beside the return's banner there is room for one column. */
    flex-wrap: wrap;
    gap: 12px 16px;
    padding: 12px 14px;
    background: var(--panel);
    border: 1px solid var(--line);
    border-left: 3px solid var(--rosso);
  }
  .bar.live {
    background: var(--rosso-dim);
  }
  .bar.stop {
    border-left-color: var(--yellow);
  }
  .what {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }
  .name {
    font-size: 14px;
    font-weight: 600;
    color: var(--txt);
  }
  .sub {
    font-size: 11px;
    color: var(--muted);
  }
  .acts {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 14px;
  }
  .link {
    background: none;
    border: none;
    padding: 0;
    font-size: 12px;
    color: var(--muted);
    text-decoration: underline;
    cursor: pointer;
  }
  .link:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .errbox {
    margin: 6px 0 0;
  }
</style>
