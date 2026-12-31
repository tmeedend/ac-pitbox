// The opponents' pool of the creation wizard, every choice counted before
// anything is created (CHAMP§14.1bis): the lists the wizard draws itself are a
// hand-picked pool; « same car » counts the player's car's liveries, « same
// category » is the generator's own, asked of the backend.
import { t } from "$lib/i18n/index.svelte";
import { nearFirst } from "$lib/launch/gridRules";
import { listModSkins, type SkinItem } from "$lib/launch/launch";
import type { ModCard } from "$lib/library/library";
import { generatorPool, type CarClass, type PoolMode, type Ruleset } from "./championship";
import { classDraws, classRepeats } from "./generator";
import {
  closestYearFirst,
  defaultPool,
  ERA_YEARS,
  eraSpan,
  fieldShortfall,
  installedSuggested,
  POOL_CHOICES,
  poolPlaces,
  poolYears,
  repairPool,
  seasonCars,
  withinYears,
  type Fit,
  type PoolChoice,
} from "./wizard";

/** What the pool is drawn from: the wizard's field and library, read live. */
export interface PoolSource {
  ruleset: Ruleset | null;
  cars: ModCard[];
  cardOf: Map<string, ModCard>;
  /** What goes with the ruleset's discipline. */
  fit: Fit | null;
  playerCar: string;
  /** The field's cars, by category or class. */
  counts: Record<string, number>;
  /** The opponents' places. */
  places: number;
  /** A per-class field's classes, each installed car's, and the cars a tag puts there. */
  classRows: CarClass[];
  classOf: Record<string, string>;
  classTagged: Record<string, string>;
  /** How many liveries each installed car has. */
  liveriesOf: Record<string, number>;
}

const ids = (list: ModCard[]) => list.map((m) => m.id_interne);
export const poolName = (k: PoolChoice) => t(`championship.wizard.pool.${k}`);

/** Made while a component starts: it reads the backend in an effect. */
export class WizardPool {
  #src: () => PoolSource;
  // `null`: the default, the first choice that fills the field.
  #chosen = $state<PoolChoice | null>(null);
  // The years of « same era » set by hand; `null`: the season's era.
  #eraYears = $state<[number, number] | null>(null);
  #category = $state<string[]>([]);
  /** The cars picked one by one. */
  manual = $state<string[]>([]);
  /** The player's car's liveries. */
  liveries = $state<SkinItem[]>([]);
  /** The player's livery in the same car; `null`: the first. */
  playerSkin = $state<string | null>(null);

  constructor(source: () => PoolSource, onerror: (e: unknown) => void) {
    this.#src = source;
    const playerCar = $derived(source().playerCar);
    $effect(() => {
      const car = playerCar;
      this.#category = [];
      this.liveries = [];
      this.playerSkin = null;
      if (!car) return;
      let current = true;
      generatorPool({ mode: { type: "same_category" }, opponents: 0, player_car: car, player_skin: null })
        .then((p) => current && (this.#category = p))
        .catch(onerror);
      listModSkins(car)
        .then((sk) => current && (this.liveries = sk))
        .catch(onerror);
      return () => (current = false);
    });
  }

  readonly #season = $derived.by(() => this.#src().ruleset?.season ?? null);
  // In a per-class season, a car of no class is never drawn: not counted either.
  tagged = (m: ModCard) => m.id_interne in this.#src().classTagged;
  #inClass = (id: string) => !this.#src().classRows.length || id in this.#src().classOf;

  readonly #everyYear = $derived.by(() => {
    const { fit, cars } = this.#src();
    return fit ? seasonCars(cars, fit, this.#season, this.tagged) : [];
  });
  readonly #eraCandidates = $derived(this.#everyYear.filter((m) => this.#inClass(m.id_interne)));
  /** The years the handles may reach; `null`: nothing to choose. */
  readonly span = $derived(eraSpan(this.#eraCandidates, this.#season, new Date().getFullYear()));
  /** The season's own era, where the handles start. */
  readonly #ownEra = $derived<[number, number] | null>(
    this.#season !== null ? [this.#season - ERA_YEARS, this.#season] : this.span,
  );
  /** The years « same era » takes now. */
  readonly years = $derived(this.#eraYears ?? this.#ownEra);
  inEraYears = (year: number | null) => withinYears(year, this.years, this.#ownEra);
  readonly undatedOut = $derived(
    this.inEraYears(null) ? 0 : this.#eraCandidates.filter((m) => m.year === null).length,
  );

  readonly #lists = $derived.by(() => {
    const { ruleset, cars } = this.#src();
    return {
      suggested: ruleset ? installedSuggested(ruleset.suggested_cars, cars) : [],
      era: ids(this.#everyYear.filter((m) => this.inEraYears(m.year))),
      family: ids(this.#everyYear),
      manual: this.manual,
    };
  });
  readonly #counts = $derived<Record<PoolChoice, number>>({
    ...Object.fromEntries(Object.entries(this.#lists).map(([k, v]) => [k, v.filter(this.#inClass).length])),
    same_car: Math.max(0, this.liveries.length - 1),
    category: this.#category.filter(this.#inClass).length,
  } as Record<PoolChoice, number>);

  /** A choice's cars in the order the field takes them: the closest to the
   * season's year first, and among those of a year the player's equals. The
   * ruleset's own list and the player's keep their order. */
  #idsOf(k: PoolChoice): string[] {
    const { playerCar, cardOf } = this.#src();
    if (k === "same_car") return [playerCar];
    if (k === "suggested" || k === "manual") return this.#lists[k];
    const near = nearFirst(k === "category" ? this.#category : this.#lists[k], (id) => cardOf.get(id), cardOf.get(playerCar) ?? null);
    return closestYearFirst(near, (id) => cardOf.get(id)?.year, this.#season);
  }
  /** The places some of a choice's cars fill, liveries counted. */
  #placesOf(k: PoolChoice, pool: string[]): number {
    return k === "same_car" ? this.#counts.same_car : poolPlaces(pool, this.#src().liveriesOf, this.#src().playerCar);
  }
  /** The places a choice fills: class by class, one class's liveries never
   * filling another's places. */
  #filledBy(k: PoolChoice): number {
    const { classRows, counts, classOf, playerCar } = this.#src();
    return classRows.length
      ? classDraws(this.#idsOf(k), counts, classOf, playerCar).reduce(
          (n, d) => n + (d.cars.length ? Math.min(d.opponents, this.#placesOf(k, d.cars)) : 0),
          0,
        )
      : this.#placesOf(k, this.#idsOf(k));
  }
  readonly #filled = $derived(
    Object.fromEntries(POOL_CHOICES.map((k) => [k, this.#filledBy(k)])) as Record<PoolChoice, number>,
  );
  #lacks(pool: string[], classId: string): boolean {
    return !pool.some((id) => this.#src().classOf[id] === classId);
  }
  /** No installed car is of that class. */
  noneInstalled = (classId: string) => this.#lacks(Object.keys(this.#src().classOf), classId);
  // The default never leaves empty a class another choice would fill.
  readonly #defaults = $derived<Record<PoolChoice, number>>(
    Object.fromEntries(
      POOL_CHOICES.map((k) => [
        k,
        this.#src().classRows.some((c) => !this.noneInstalled(c.id) && this.#lacks(this.#idsOf(k), c.id))
          ? 0
          : this.#filled[k],
      ]),
    ) as Record<PoolChoice, number>,
  );
  // When every choice leaves a class empty, the one that finds the most.
  readonly choice = $derived.by<PoolChoice>(
    () =>
      this.#chosen ??
      defaultPool(Object.values(this.#defaults).some(Boolean) ? this.#defaults : this.#filled, this.#src().places),
  );
  /** The chosen pool's cars, in the order the field takes them. */
  readonly ids = $derived(this.#idsOf(this.choice));
  readonly emptyClasses = $derived.by(() =>
    this.#src().classRows.filter((c) => this.#src().counts[c.id] > 0 && this.#lacks(this.ids, c.id)),
  );
  readonly repeatingClasses = $derived.by(() => {
    const { counts, classOf, playerCar } = this.#src();
    return classRepeats(this.ids, counts, classOf, playerCar, (pool) => this.#placesOf(this.choice, pool));
  });
  readonly mode = $derived.by<PoolMode>(() => {
    if (this.choice === "same_car") return { type: "same_car" };
    if (this.choice === "category") return { type: "same_category" };
    return { type: "manual", car_ids: this.#lists[this.choice] };
  });
  readonly shortfall = $derived.by(() => fieldShortfall(this.#filled[this.choice], this.#src().places));
  readonly repair = $derived.by(() => repairPool(this.choice, this.#filled, this.#src().places));
  readonly items = $derived(
    POOL_CHOICES.map((k) => ({
      value: k,
      label: `${poolName(k)} · ${k === "same_car" ? t("championship.wizard.liveryCount", { count: this.#counts[k] }) : this.#counts[k]}`,
      // A choice that finds nothing is greyed; « By hand » opens the picker,
      // and the years of « same era » may be widened to cars it has.
      disabled: k !== "manual" && this.#counts[k] === 0 && k !== this.choice && !(k === "era" && this.span),
    })),
  );
  /** What the chosen pool gives, or why it is empty (CHAMP§14.1bis). */
  readonly line = $derived.by(() => {
    const count = this.#counts[this.choice];
    const hand = this.#eraYears;
    if (!count && hand) return t("championship.wizard.poolWhyEmpty.eraYears", { from: hand[0], to: hand[1] });
    if (!count) return t(`championship.wizard.poolWhyEmpty.${this.choice}`);
    if (this.choice === "same_car") return t("championship.wizard.poolGives.liveries", { count });
    const { cars, classRows } = this.#src();
    const years = poolYears(cars.filter((m) => this.ids.includes(m.id_interne) && this.#inClass(m.id_interne)));
    const key = classRows.length ? "byClass" : "plain";
    return years
      ? t(`championship.wizard.poolGives.${key}Years`, { count, from: years[0], to: years[1] })
      : t(`championship.wizard.poolGives.${key}`, { count });
  });

  /** Another choice; `null`: back to the default. The same one clicked again
   * keeps its years. */
  pick(k: PoolChoice | null) {
    if (k !== this.choice) this.#eraYears = null;
    this.#chosen = k;
  }
  /** The years of « same era ». It becomes the choice made: left the default,
   * too few years would pass the field to another choice under the hand. */
  pickYears(years: [number, number]) {
    this.pick("era");
    this.#eraYears = years;
  }
}
