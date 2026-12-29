// What the weather and conditions blocks of the round screen reach (CHAMP§14.3):
// the day picked on the weekend, the sessions to come once the round is under
// way, or the whole weekend — and how a value is set there.
import { t } from "$lib/i18n/index.svelte";
import type { ChampionshipView, ConditionOverrides, Round, RoundView } from "./championship";
import { setRoundCondition, type ConditionKey } from "./edit";
import { weekdayLabel } from "./labels";
import { edit } from "./open.svelte";
import { runDaysOf } from "./realWeather";

export interface ScopeTarget {
  view: ChampionshipView;
  round: Round;
  status: RoundView | undefined;
}

export class RoundScope {
  #target: () => ScopeTarget | null;
  /** Forgotten on another round, or when the day no longer runs. */
  #picked = $state<{ round: string; day: number } | null>(null);

  readonly runDays = $derived.by(() => runDaysOf(this.#target()?.status));
  /** The day edited; `null` for the whole weekend. */
  readonly day = $derived.by(() => {
    const p = this.#picked;
    return p && p.round === this.#target()?.round.id && this.runDays.includes(p.day) ? p.day : null;
  });
  readonly level: "round" | "day" = $derived(this.day === null ? "round" : "day");
  readonly dayEdited: ConditionOverrides | null = $derived.by(() =>
    this.day === null ? null : (this.#target()?.round.days[String(this.day)] ?? {}),
  );
  /** A round with a result (CHAMP§3.2). */
  readonly started = $derived.by(() => {
    const target = this.#target();
    return target?.view.locks.started_rounds.includes(target.round.id) ?? false;
  });
  /** The days whose every start ran or was passed: their conditions stay
   * those they ran with (CHAMP§3.2). */
  #daysRun = $derived.by(() => {
    const launches = this.#target()?.status?.launches ?? [];
    return this.runDays.filter((d) => launches.filter((l) => l.day === d).every((l) => l.run || l.passed));
  });
  /** Everything ran, or the day picked did: the blocks are read-only. */
  readonly fixed = $derived.by(
    () => this.#target()?.status?.state === "run" || (this.day !== null && this.#daysRun.includes(this.day)),
  );
  readonly label = $derived.by(() => {
    const target = this.#target();
    if (target && this.day !== null) {
      return weekdayLabel(target.round, this.day, true) ?? t("championship.agenda.dayOffset", { n: this.day });
    }
    return t(this.started ? "championship.round.sessionsToCome" : "championship.round.wholeWeekend");
  });

  constructor(target: () => ScopeTarget | null) {
    this.#target = target;
  }

  pick(day: number | null): void {
    const round = this.#target()?.round.id;
    this.#picked = day === null || !round ? null : { round, day };
  }

  /** `undefined` gives the value back to what is inherited. */
  set = <K extends ConditionKey>(key: K, value: ConditionOverrides[K] | undefined): void => {
    const id = this.#target()?.round.id;
    const day = this.day;
    const ran = this.#daysRun;
    void edit((x) => {
      const r = x.rounds.find((y) => y.id === id);
      if (r) setRoundCondition(x.settings.conditions, r, day, ran, key, value);
    });
  };
}
