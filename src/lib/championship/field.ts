// The field as the Plateau tab shows it (CHAMP§4, CHAMP§7): the cars grouped
// by team, the season's teams first in their order, then the cars without a
// team, then the guests (DISC§4.7); the shape of the field in figures; and the
// library's teams the season does not enter, by the seasons entering them.
// Pure, for Vitest.
import type { TableColumn } from "$lib/tableColumns";
import { clampAiLevel, type Opponent } from "$lib/launch/opponent";
import { markHand } from "./edit";
import type { Entry, Team } from "./championship";

export type FieldGroup =
  | { kind: "team"; team: Team; entries: Entry[] }
  | { kind: "alone"; entries: Entry[] }
  | { kind: "guests"; entries: Entry[] };

/** `entered`: the season's teams, in its order. A car's team the season does
 * not enter still gets its group, after them; a team gone from the library
 * leaves its cars without a team. */
export function fieldGroups(entries: readonly Entry[], teams: readonly Team[], entered: readonly string[]): FieldGroup[] {
  const known = new Map(teams.map((tm) => [tm.id, tm]));
  const ids = entered.filter((id) => known.has(id));
  for (const e of entries) {
    if (!e.guest && e.team_id && known.has(e.team_id) && !ids.includes(e.team_id)) ids.push(e.team_id);
  }
  const groups: FieldGroup[] = ids.map((id) => ({
    kind: "team",
    team: known.get(id)!,
    entries: entries.filter((e) => !e.guest && e.team_id === id),
  }));
  const alone = entries.filter((e) => !e.guest && !(e.team_id && ids.includes(e.team_id)));
  const guests = entries.filter((e) => e.guest);
  if (alone.length) groups.push({ kind: "alone", entries: alone });
  if (guests.length) groups.push({ kind: "guests", entries: guests });
  return groups;
}

export interface FieldShape {
  cars: number;
  /** Teams with at least one car. */
  teams: number;
  /** The number of cars every team has, when they all have the same. */
  teamSize: number | null;
  alone: number;
  guests: number;
}

export function fieldShape(groups: readonly FieldGroup[]): FieldShape {
  const sizes = groups.flatMap((g) => (g.kind === "team" && g.entries.length ? [g.entries.length] : []));
  const count = (kind: FieldGroup["kind"]) =>
    groups.filter((g) => g.kind === kind).reduce((n, g) => n + g.entries.length, 0);
  return {
    cars: groups.reduce((n, g) => n + g.entries.length, 0),
    teams: sizes.length,
    teamSize: sizes.length && sizes.every((s) => s === sizes[0]) ? sizes[0] : null,
    alone: count("alone"),
    guests: count("guests"),
  };
}

/** The library's teams the season does not enter, under each season entering
 * them — a team in two seasons shows under both —, the seasons in the order
 * met; `season: null` last, for those no season enters. */
export function savedTeams(
  teams: readonly Team[],
  entered: readonly string[],
  seasons: Readonly<Record<string, readonly string[]>>,
): { season: string | null; teams: Team[] }[] {
  const out: { season: string | null; teams: Team[] }[] = [];
  const nowhere: Team[] = [];
  for (const tm of teams) {
    if (entered.includes(tm.id)) continue;
    const of = seasons[tm.id] ?? [];
    if (!of.length) nowhere.push(tm);
    for (const season of of) {
      const group = out.find((g) => g.season === season);
      if (group) group.teams.push(tm);
      else out.push({ season, teams: [tm] });
    }
  }
  if (nowhere.length) out.push({ season: null, teams: nowhere });
  return out;
}

/** The saved teams offered for a season of `discipline`: those of seasons of
 * the same discipline, unless `all` is asked (CHAMP§14.1bis). */
export function teamsOfDiscipline(
  teams: readonly Team[],
  discipline: string | null,
  disciplines: Readonly<Record<string, readonly string[]>>,
  all: boolean,
): Team[] {
  if (all || !discipline) return [...teams];
  return teams.filter((tm) => disciplines[tm.id]?.includes(discipline));
}

/** The Teams window's list: the season's own teams first, then the others
 * of its discipline (or all), filtered by name. */
export function teamsListed(
  teams: readonly Team[],
  entered: readonly string[],
  discipline: string | null,
  disciplines: Readonly<Record<string, readonly string[]>>,
  all: boolean,
  query: string,
): Team[] {
  const q = query.trim().toLowerCase();
  const own = teams.filter((tm) => entered.includes(tm.id));
  const others = teamsOfDiscipline(teams, discipline, disciplines, all).filter((tm) => !entered.includes(tm.id));
  return [...own, ...others].filter((tm) => !q || tm.name.toLowerCase().includes(q));
}

/** An entry as a row of the session's opponents table (`OpponentTable`).
 * `country`: the game's own name for what the entry says, which an imported
 * season may write as a code. */
export function fieldRow(e: Entry, country: (raw: string) => string): Opponent {
  return {
    car_id: e.car_id,
    car_skin: e.skin,
    ai_level: e.ai_level,
    aggression: e.aggression,
    driver_name: e.driver_name.trim() || null,
    nationality: e.nationality ? country(e.nationality) : null,
    ballast: e.ballast,
    restrictor: e.restrictor,
  };
}

/** What a cell of that table changed, written on the entry; what the hierarchy
 * and the generator would write over is marked as typed (CHAMP§4.2, CHAMP§7.1). */
export function patchEntry(e: Entry, patch: Partial<Opponent>): void {
  if ("driver_name" in patch) {
    e.driver_name = patch.driver_name ?? "";
    markHand(e, "name");
  }
  if ("car_skin" in patch) {
    e.skin = patch.car_skin ?? null;
    markHand(e, "skin");
  }
  if (patch.ballast !== undefined) {
    e.ballast = patch.ballast;
    markHand(e, "ballast");
  }
  if (patch.restrictor !== undefined) {
    e.restrictor = patch.restrictor;
    markHand(e, "restrictor");
  }
  if ("nationality" in patch) e.nationality = patch.nationality ?? null;
  if ("aggression" in patch) e.aggression = patch.aggression ?? null;
  if ("ai_level" in patch) e.ai_level = patch.ai_level == null ? null : clampAiLevel(patch.ai_level);
}

/** Another car for an entry: the livery was the old car's, so it goes. */
export function putCar(e: Entry, carId: string): void {
  if (e.car_id === carId) return;
  e.car_id = carId;
  e.skin = null;
  markHand(e, "car");
}

/** One car for several entries (CHAMP§7). Each gets a livery of its own while
 * there are some left, then they come round again — never the player's, as in
 * a field drawn (CHAMP§7.1). An entry already in that car keeps its own. */
export function putCars(entries: readonly Entry[], ids: ReadonlySet<string>, carId: string, liveries: readonly string[]): void {
  const changed = entries.filter((e) => ids.has(e.id) && e.car_id !== carId).sort((a, b) => +b.is_player - +a.is_player);
  const worn = new Set(entries.filter((e) => e.car_id === carId).map((e) => e.skin));
  const players = entries.find((e) => e.is_player && e.car_id === carId)?.skin ?? null;
  const fresh = liveries.filter((s) => !worn.has(s));
  let again: string[] = [];
  let kept = players;
  for (const e of changed) {
    putCar(e, carId);
    if (!fresh.length && !again.length) again = liveries.filter((s) => s !== kept);
    e.skin = fresh.shift() ?? again.shift() ?? null;
    if (e.is_player) kept = e.skin;
  }
}

/** What the cars ticked allow together (CHAMP§7), under the rules of one: the
 * player's is neither taken out nor made a guest, and an entry with a result
 * stays. */
export interface Lot {
  /** Those that can be taken out. */
  removable: Entry[];
  /** What the guest button does, and to which: all guests already, they are
   * classified; `null`, nothing to change. */
  guests: { guest: boolean; entries: Entry[] } | null;
  /** The team they share, `null` for none; `undefined` when they differ. */
  team: string | null | undefined;
}

export function lotOf(picked: readonly Entry[], ran: ReadonlySet<string>): Lot {
  const invited = picked.filter((e) => !e.is_player && !e.guest);
  const guests = picked.filter((e) => e.guest);
  const teams = new Set(picked.map((e) => e.team_id));
  return {
    removable: picked.filter((e) => !e.is_player && !ran.has(e.id)),
    guests: invited.length
      ? { guest: true, entries: invited }
      : guests.length
        ? { guest: false, entries: guests }
        : null,
    team: teams.size === 1 ? [...teams][0] : undefined,
  };
}

/** The field's columns (CHAMP§7): the car and its livery, the driver and the
 * AI level by default; the rest in the columns menu, the
 * hierarchy and the balancing setting them for the whole field (CHAMP§4.2). */
export const FIELD_COLUMNS: TableColumn[] = [
  { key: "driver", labelKey: "launch.colDriver", sortable: false, defaultVisible: true, fixed: true },
  { key: "car", labelKey: "championship.entries.car", sortable: false, defaultVisible: true, fixed: true },
  { key: "class", labelKey: "championship.entries.class", sortable: false, defaultVisible: true },
  { key: "nationality", labelKey: "launch.colNationality", sortable: false, defaultVisible: false },
  { key: "ratio", labelKey: "launch.colRatio", sortable: false, defaultVisible: false },
  { key: "ballast", labelKey: "launch.colBallast", sortable: false, defaultVisible: false },
  { key: "restrictor", labelKey: "launch.colRestrictor", sortable: false, defaultVisible: false },
  { key: "ai", labelKey: "launch.colStrength", sortable: false, defaultVisible: true },
  { key: "aggression", labelKey: "launch.colAggression", sortable: false, defaultVisible: false },
];
