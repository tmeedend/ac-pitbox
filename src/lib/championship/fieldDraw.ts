// The field drawn from the library (CHAMP§14.1bis), as one pure function: the
// creation wizard shows what it returns then writes it, and « Fill from the
// library » draws a season's again (CHAMP§7.1). A team
// runs one car, in as many liveries as it has places; the cars outside the
// teams go round the pool.
import type { Championship, DriverCategory, Entry, RealField } from "./championship";
import { blankEntry, newId } from "./edit";
import { classDraws } from "./generator";
import {
  dealField,
  fieldGroups,
  fieldPlanOf,
  firstClass,
  teamChunks,
  teamedEntries,
  teamNameOf,
  type FieldPlan,
  type LiveryFacts,
} from "./wizard";

/** What tells two cars apart when one completes the other's team. */
export interface CarClose {
  year: number | null;
  /** kg/hp, null when unread. */
  ratio: number | null;
}

export interface FieldInput {
  plan: FieldPlan;
  /** The ruleset's driver categories, their bands already moved. */
  categories: DriverCategory[];
  playerCategory: string | null;
  /** Cars in teams, or every car on its own. */
  inTeams: boolean;
  playerCar: string;
  /** Null: the first livery of the player's car. */
  playerSkin: string | null;
  /** The opponents' cars, in the order the field takes them. */
  pool: string[];
  /** In the same car, its liveries in the order the field takes them
   * (`liveryOrder`); null for any other pool. */
  sameCar: string[] | null;
  /** Each installed car's liveries, in folder order. */
  liveries: Readonly<Record<string, string[]>>;
  close: Readonly<Record<string, CarClose>>;
  /** Each car's class, for a per-class field. */
  classOf: Readonly<Record<string, string>>;
  /** The cars put in a team by hand, by `FieldUnit.key`. */
  byHand: Readonly<Record<string, string>>;
}

/** A team, or a car on its own. */
export interface FieldUnit {
  /** Its class and its rank in it: the same from one draw to the next. */
  key: string;
  /** The car class; `""` for a single field. */
  classId: string;
  team: boolean;
  /** The team's car; a livery short, some entries run another one. */
  car: string;
  entries: Entry[];
}

export interface FieldDraw {
  /** The player first. */
  entries: Entry[];
  units: FieldUnit[];
  /** The pool's cars that no place was left for. */
  unused: string[];
}

export function drawField(input: FieldInput): FieldDraw {
  const { plan, categories, playerCategory, playerCar, sameCar, liveries, classOf } = input;
  const { counts, classes } = plan;
  const playerSkin = input.playerSkin ?? liveries[playerCar]?.[0] ?? null;
  const pool = [...new Set(sameCar ? [playerCar] : input.pool)];
  const total = Object.values(counts).reduce((a, b) => a + b, 0);
  const draws = classes
    ? classDraws(pool, counts, classOf, playerCar)
    : [{ id: "", cars: pool, opponents: Math.max(0, total - 1) }];

  // Every place first, in a car of its class; its own car comes after.
  const player: Entry = { ...blankEntry("e0", playerCar, true), skin: playerSkin };
  const entries = [player];
  for (const { cars, opponents } of draws) {
    if (!cars.length) continue;
    for (let i = 0; i < opponents; i++) entries.push(blankEntry(`e${entries.length}`, cars[0], false));
  }
  const groups = fieldGroups(categories, plan, entries, classOf, playerCategory);
  dealField(categories, groups, playerCategory);

  const units: FieldUnit[] = [];
  const add = (classId: string, team: boolean, of: Entry[]) => {
    const rank = units.filter((u) => u.classId === classId && u.team === team).length;
    units.push({ key: `${classId}/${team ? "team" : "car"}${rank}`, classId, team, car: of[0].car_id, entries: of });
  };
  for (const g of groups) {
    const classId = classes ? (classOf[g.entries[0].car_id] ?? firstClass(counts) ?? "") : "";
    const teamed = input.inTeams ? teamedEntries(g.entries, g.teamed, g.counts[""] ?? 0) : [];
    const byId = new Map(teamed.map((e) => [e.id, e]));
    for (const ids of teamChunks([...byId.keys()], player.id, g.perTeam)) add(classId, true, ids.map((id) => byId.get(id)!));
    for (const e of g.entries) if (!byId.has(e.id)) add(classId, false, [e]);
  }

  if (sameCar) {
    const others = units.flatMap((u) => u.entries).filter((e) => !e.is_player);
    [player, ...others].forEach((e, i) => (e.skin = sameCar[i % sameCar.length] ?? null));
  } else for (const d of draws) dealCars(input, playerSkin, d.cars, units.filter((u) => u.classId === d.id));

  const seated = new Set(entries.map((e) => e.car_id));
  return { entries, units, unused: draws.flatMap((d) => d.cars).filter((id) => !seated.has(id)) };
}

/** Gives the units of one class their cars and liveries. No livery comes back
 * while another car of the class has one left. */
function dealCars(input: FieldInput, playerSkin: string | null, order: string[], units: FieldUnit[]): void {
  // The player's livery is never given to an opponent.
  const own = (car: string): (string | null)[] => {
    const all = input.liveries[car] ?? [];
    if (car === input.playerCar) return all.filter((s) => s !== playerSkin);
    // A car without a livery to give still counts for one place.
    return all.length ? all : [null];
  };
  const left = new Map<string, (string | null)[]>();
  const uses = new Map<string, number>();
  const leftOf = (car: string) => {
    if (!left.has(car)) left.set(car, [...own(car)]);
    return left.get(car)!;
  };
  const usesOf = (car: string) => uses.get(car) ?? 0;
  const repeated = new Map<string, number>();
  const seat = (e: Entry, car: string) => {
    e.car_id = car;
    const fresh = leftOf(car);
    if (fresh.length) {
      e.skin = fresh.shift()!;
      return;
    }
    const n = repeated.get(car) ?? 0;
    repeated.set(car, n + 1);
    const all = own(car);
    e.skin = all[n % all.length] ?? null;
  };
  /** The next car of the pool: one not out yet, then one with a livery for
   * each of `size` places, then one that has any. */
  const next = (size: number): string => {
    if (!order.some((car) => leftOf(car).length)) {
      // Every livery is out: a new round.
      for (const car of order) {
        const all = own(car);
        left.set(car, all.length ? [...all] : [null]);
        uses.set(car, 0);
      }
    }
    const rank = (car: string) => (usesOf(car) === 0 ? 0 : leftOf(car).length >= size ? 1 : 2);
    return order
      .filter((car) => leftOf(car).length)
      .reduce((a, b) => (rank(b) - rank(a) || usesOf(b) - usesOf(a)) < 0 ? b : a);
  };
  const open = (u: FieldUnit) => u.entries.filter((e) => !e.is_player);
  const hand = (u: FieldUnit) => (u.entries.some((e) => e.is_player) ? undefined : input.byHand[u.key]);
  /** A unit runs `car`, on as many of its places as it has liveries. */
  const run = (u: FieldUnit, car: string): Entry[] => {
    u.car = car;
    uses.set(car, usesOf(car) + 1);
    const places = open(u);
    const mine = u.entries.length > places.length;
    const n = Math.min(places.length, Math.max(mine ? 0 : 1, leftOf(car).length));
    places.slice(0, n).forEach((e) => seat(e, car));
    return places.slice(n);
  };

  /** Runs the pool over `list`. A unit with a car put by hand holds the one it
   * would have had until the others have theirs: replacing it moves nobody. */
  const runAll = (list: FieldUnit[]): Map<FieldUnit, Entry[]> => {
    const short = new Map<FieldUnit, Entry[]>();
    const held: { car: string; skins: (string | null)[] }[] = [];
    for (const u of list) {
      const car = next(u.entries.length);
      if (!hand(u)) {
        short.set(u, run(u, car));
        continue;
      }
      uses.set(car, usesOf(car) + 1);
      held.push({ car, skins: leftOf(car).splice(0, u.entries.length) });
    }
    for (const { car, skins } of held.reverse()) {
      uses.set(car, usesOf(car) - 1);
      left.set(car, [...skins, ...leftOf(car).filter((s) => !skins.includes(s))]);
    }
    for (const u of list) if (hand(u)) short.set(u, run(u, hand(u)!));
    return short;
  };

  const teams = units.filter((u) => u.team);
  const mine = teams.filter((u) => u.entries.length > open(u).length);
  const short = new Map(mine.map((u) => [u, run(u, input.playerCar)]));
  for (const [u, places] of runAll(teams.filter((u) => !mine.includes(u)))) short.set(u, places);
  // A livery short: the closest car that has one left, by year then kg/hp.
  for (const u of teams)
    for (const e of short.get(u)!) {
      const spare = order.filter((car) => car !== u.car && leftOf(car).length);
      seat(e, spare.length ? closest(spare, u.car, input.close) : u.car);
    }
  runAll(units.filter((u) => !u.team && open(u).length));
}

/** The car of `cars` closest to `to`: in year, then in kg/hp. */
function closest(cars: string[], to: string, close: FieldInput["close"]): string {
  const gap = (car: string, k: keyof CarClose) => {
    const [a, b] = [close[car]?.[k], close[to]?.[k]];
    return a == null || b == null ? Number.MAX_VALUE : Math.abs(a - b);
  };
  return cars.reduce((a, b) => (gap(b, "year") - gap(a, "year") || gap(b, "ratio") - gap(a, "ratio")) < 0 ? b : a);
}

/** Where a car left out goes in: the last unit that is not the player's, a
 * team before a car on its own, one not already chosen by hand first. Null
 * when the player's is alone in the class. */
export function placeFor(draw: FieldDraw, classId: string, byHand: Readonly<Record<string, string>>): string | null {
  const units = draw.units.filter((u) => u.classId === classId && !u.entries.some((e) => e.is_player));
  const teams = units.filter((u) => u.team);
  const among = teams.length ? teams : units;
  return (among.findLast((u) => !byHand[u.key]) ?? among.at(-1))?.key ?? null;
}

/** The field's shape for `cars` cars (CHAMP§7.1): the real one's teams and
 * lone cars, fewer of these in a smaller field; the teams take the rest.
 * `perTeam`: how many cars the season's teams run, over the shape's own. */
export function planOfSize(
  categories: DriverCategory[],
  real: RealField | null,
  cars: number,
  perTeam: number | null = null,
): FieldPlan {
  const whole = fieldPlanOf(categories, real, cars);
  const plan = whole.classes ? whole : { ...whole, perTeam: perTeam ?? whole.perTeam };
  if (!real || plan.classes) return plan;
  const size = Object.values(plan.counts).reduce((a, b) => a + b, 0);
  const share = size ? Math.min(1, cars / size) : 0;
  const counts = Object.fromEntries(Object.entries(real.others).map(([k, n]) => [k, Math.floor(n * share)]));
  const lone = Object.values(counts).reduce((a, b) => a + b, 0);
  return { ...plan, counts: { [plan.teamed ?? ""]: cars - lone, ...counts } };
}

type Teamed = Pick<Championship, "entries" | "team_ids">;

/** The value seen most often, the first of those as frequent; null of none. */
function mostOften<T>(values: T[]): T | null {
  const seen = new Map<T, number>();
  for (const v of values) seen.set(v, (seen.get(v) ?? 0) + 1);
  return [...seen].reduce<[T, number] | null>((a, b) => (a && a[1] >= b[1] ? a : b), null)?.[0] ?? null;
}

/** The car each of the season's teams runs, the player's team left out: their
 * car is chosen apart. A team without a car is absent. */
export function teamCars(c: Teamed): Map<string, string> {
  const mine = c.entries.find((e) => e.is_player)?.team_id;
  const out = new Map<string, string>();
  for (const id of c.team_ids) {
    const car = id === mine ? null : mostOften(c.entries.filter((e) => e.team_id === id).map((e) => e.car_id));
    if (car) out.set(id, car);
  }
  return out;
}

/** How many cars the season's teams run (CHAMP§7.1): what most of them have;
 * null without a car in a team. */
export function carsPerTeam(c: Teamed): number | null {
  const sizes = c.team_ids.map((id) => c.entries.filter((e) => e.team_id === id).length).filter((n) => n > 0);
  return mostOften(sizes.sort((a, b) => b - a));
}

/** A drawn field as the season's entries (CHAMP§7.1): the player keeps their
 * line and their team; a team whose car is drawn again keeps it, the other
 * cars go to the teams left, in order; those past them stay without a team. */
export function seasonEntries(c: Teamed, draw: FieldDraw): Entry[] {
  const player = c.entries.find((e) => e.is_player);
  const teamOf = new Map<Entry, string | null>();
  const give = (u: FieldUnit, id: string | null) => u.entries.forEach((e) => teamOf.set(e, id));
  const teams = draw.units.filter((u) => u.team);
  const left = teams.filter((u) => !u.entries.some((e) => e.is_player));
  for (const u of teams) if (!left.includes(u)) give(u, player?.team_id ?? null);
  const waiting = c.team_ids.filter((id) => id !== player?.team_id);
  for (const [id, car] of teamCars(c)) {
    const at = left.findIndex((u) => u.car === car);
    if (at < 0) continue;
    give(left.splice(at, 1)[0], id);
    waiting.splice(waiting.indexOf(id), 1);
  }
  for (const u of left) give(u, waiting.shift() ?? null);
  return draw.entries.map((e) =>
    e.is_player && player
      ? { ...player, car_id: e.car_id, skin: e.skin, category: e.category }
      : { ...e, id: newId("e"), team_id: teamOf.get(e) ?? null },
  );
}

/** Team colours, in turn: data of the user's teams, not of the interface. */
const TEAM_COLORS = ["#c8102e", "#1f5fbf", "#e8a317", "#2e8b57", "#7b3fa0", "#d2691e", "#20a0a0", "#808080"];

/** The teams a draw creates, in order: named after the team their liveries
 * share in the same car, else after their car (`named`), each name once. */
export function drawnTeams(
  units: FieldUnit[],
  sameCar: LiveryFacts[] | null,
  named: (carId: string) => string,
): { name: string; color: string }[] {
  const names = new Set<string>();
  return units
    .filter((u) => u.team)
    .map((u, i) => {
      const base = (sameCar && teamNameOf(u.entries.map((e) => e.skin ?? ""), sameCar)) ?? named(u.car);
      let name = base;
      for (let n = 2; names.has(name); n++) name = `${base} ${n}`;
      names.add(name);
      return { name, color: TEAM_COLORS[i % TEAM_COLORS.length] };
    });
}
