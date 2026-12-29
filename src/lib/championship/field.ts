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

/** The field's columns (CHAMP§7): the driver, the car and its livery, the AI
 * level and the row's actions by default; the rest in the columns menu, the
 * hierarchy and the balancing setting them for the whole field (CHAMP§4.2). */
export const FIELD_COLUMNS: TableColumn[] = [
  { key: "driver", labelKey: "championship.entries.driver", sortable: false, defaultVisible: true, fixed: true },
  { key: "car", labelKey: "championship.entries.car", sortable: false, defaultVisible: true, fixed: true },
  { key: "team", labelKey: "championship.entries.team", sortable: false, defaultVisible: false },
  { key: "class", labelKey: "championship.entries.class", sortable: false, defaultVisible: true },
  { key: "nationality", labelKey: "championship.entries.nationality", sortable: false, defaultVisible: false },
  { key: "ballast", labelKey: "championship.entries.ballast", sortable: false, defaultVisible: false },
  { key: "restrictor", labelKey: "championship.entries.restrictor", sortable: false, defaultVisible: false },
  { key: "ai", labelKey: "championship.entries.ai", sortable: false, defaultVisible: true },
  { key: "aggression", labelKey: "championship.entries.aggression", sortable: false, defaultVisible: false },
];
