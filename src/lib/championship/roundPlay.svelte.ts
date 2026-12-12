// A round's run state, shared by the round screen and the return screen
// (CHAMP§14.3, CHAMP§14.4): its season's last start from the launch journal —
// the one in the game first —, the action bar it gives, the lone practices
// passed on screen, and the launch of a start. Built during a component's
// init: its effect lives and dies with the screen.
import { errorText } from "$lib/errors";
import { canStartSession, gameSession } from "$lib/launch/gameSession.svelte";
import { LaunchSequence } from "$lib/launch/launchSequence.svelte";
import { lastLaunch, type LaunchState, type RoundView, type StoredResult } from "./championship";
import { liveLaunch, liveVersion } from "./live.svelte";
import { barOf, type Bar } from "./roundRun";
import { startLaunch } from "./run";

export interface PlayTarget {
  championship: string;
  round: string;
  status: RoundView | undefined;
  /** The season's results: a new list each time they are read again. */
  results: readonly StoredResult[];
}

export class RoundPlay {
  /** Why the last start did not leave. */
  error = $state<string | null>(null);
  readonly sequence: LaunchSequence;

  #target: () => PlayTarget | null;
  #lastRead = $state<LaunchState | null>(null);
  /** Lone practice starts passed on screen, for one round; forgotten on leaving. */
  #skipped = $state<{ round: string; firsts: number[] }>({ round: "", firsts: [] });
  #pending: number | null = null;

  readonly bar: Bar = $derived.by(() => {
    const target = this.#target();
    const live = liveLaunch();
    return barOf({
      status: target?.status,
      results: target?.results ?? [],
      last: live && live.championship_id === target?.championship ? live : this.#lastRead,
      inGame: gameSession.phase !== "idle",
      skipped: this.#skipped.round === target?.round ? this.#skipped.firsts : [],
    });
  });

  constructor(target: () => PlayTarget | null) {
    this.#target = target;
    // Read again when the game starts or stops and when results come in.
    $effect(() => {
      const t = target();
      liveVersion();
      void t?.results;
      if (!t) return;
      let stale = false;
      lastLaunch(t.championship)
        .then((l) => {
          if (!stale) this.#lastRead = l;
        })
        .catch((e) => console.warn("championship_last_launch", e));
      return () => {
        stale = true;
      };
    });
    this.sequence = new LaunchSequence({
      canLaunch: () => this.#pending !== null && canStartSession(),
      run: async () => {
        const t = this.#target();
        if (!t || this.#pending === null) return;
        try {
          this.error = null;
          await startLaunch(t.championship, t.round, this.#pending);
        } catch (e) {
          this.error = errorText(e);
        }
      },
    });
  }

  /** A start is leaving, or the game runs. */
  get busy(): boolean {
    return this.sequence.launching || gameSession.phase !== "idle";
  }

  /** Starts the launch holding session `from`, from that session on. */
  start(from: number): void {
    this.#pending = from;
    void this.sequence.launch();
  }

  /** Passes the lone practice start `first`, on screen only. */
  skip(first: number): void {
    const round = this.#target()?.round ?? "";
    const kept = this.#skipped.round === round ? this.#skipped.firsts : [];
    this.#skipped = { round, firsts: [...kept, first] };
  }
}
