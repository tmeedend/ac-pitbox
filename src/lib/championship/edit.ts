// Editing a season (CHAMP§5, CHAMP§6): pure changes on a `Championship`, saved
// whole by the screen. Kept here, out of the components, because their edge
// cases — a round that keeps its own weekend, an override set back to the
// season's value — only show by running them.
import type {
  Championship,
  ConditionOverrides,
  Entry,
  GridRule,
  Launch,
  LaunchSpec,
  Round,
  Ruleset,
  SeasonConditions,
  Session,
  SessionKind,
  Template,
} from "./championship";

/** A fresh id: random, never reused, never colliding with an imported season. */
export function newId(prefix: string): string {
  return `${prefix}-${crypto.randomUUID().replaceAll("-", "")}`;
}

/** A round's weather seed, as the decimal the backend reads (METEO§5.5). */
export function newSeed(): string {
  const [n] = crypto.getRandomValues(new BigUint64Array(1));
  return n.toString();
}

export function launchesOf(specs: LaunchSpec[]): Launch[] {
  return specs.map((s) => ({ overrides: {}, sessions: s.sessions.map((x) => ({ ...x })) }));
}

/** A new round at the end of the calendar, on the season's weekend. */
export function addRound(c: Championship, trackId: string, layout: string | null): Round {
  const round: Round = {
    id: newId("rd"),
    track_id: trackId,
    track_layout: layout,
    date: null,
    name: null,
    overrides: {},
    weather_seed: newSeed(),
    real_weather: null,
    format_overridden: false,
    launches: launchesOf(c.settings.format),
  };
  c.rounds.push(round);
  return round;
}

/** A round moves to another track (CHAMP§5.2): the one the season named may
 * be missing, or a better one is installed under another id. The layout
 * falls back on the main one, else the first; a real-weather reading was
 * for the old track's place and is dropped. Nothing changes if the track is
 * the same — its chosen layout stays. */
export function setRoundTrack(r: Round, trackId: string, layouts: string[]): void {
  if (r.track_id === trackId) return;
  r.track_id = trackId;
  r.track_layout = layouts.length === 0 || layouts.includes("") ? null : layouts[0];
  r.real_weather = null;
}

/** The season's weekend changes: every round that does not have its own
 * follows (CHAMP§6.1 — applied to the season, then the round that differs). */
export function applySeasonFormat(c: Championship, specs: LaunchSpec[]): void {
  c.settings.format = specs.map((s) => ({ sessions: s.sessions.map((x) => ({ ...x })) }));
  for (const r of c.rounds) {
    if (!r.format_overridden) r.launches = launchesOf(specs);
  }
}

/** The template a weekend is, by its sessions' kinds and lengths — the grid
 * rule aside, which the advice of a ruleset may set on a template's race.
 * `null` for a weekend of the user's own making. */
export function templateOf(
  launches: { sessions: Session[] }[],
  templates: Partial<Record<Template, LaunchSpec[]>>,
): Template | null {
  const shape = (ls: { sessions: Session[] }[]) =>
    JSON.stringify(ls.map((l) => l.sessions.map((s) => [s.kind, s.duration])));
  const mine = shape(launches);
  const found = Object.entries(templates).find(([, specs]) => specs && shape(specs) === mine);
  return found ? (found[0] as Template) : null;
}

/** A round takes a weekend of its own. */
export function setRoundFormat(r: Round, specs: LaunchSpec[]): void {
  r.launches = launchesOf(specs);
  r.format_overridden = true;
}

/** A round goes back to the season's weekend. */
export function resetRoundFormat(c: Championship, r: Round): void {
  r.launches = launchesOf(c.settings.format);
  r.format_overridden = false;
}

/** `YYYY-MM-DD` plus `days`, on the calendar (no time zone to shift it). */
export function addDays(iso: string, days: number): string {
  const d = new Date(`${iso}T00:00:00Z`);
  d.setUTCDate(d.getUTCDate() + days);
  return d.toISOString().slice(0, 10);
}

/** How many days launch `launch` runs before the race (CHAMP§6.3): the last
 * launch on the round's date, each one before on the day before. */
export function daysBeforeRace(r: Round, launch: number): number {
  return Math.max(0, r.launches.length - 1 - launch);
}

/** The day launch `launch` runs, `YYYY-MM-DD`; `null` for an undated round. */
export function launchDay(r: Round, launch: number): string | null {
  return r.date ? addDays(r.date.trim(), -daysBeforeRace(r, launch)) : null;
}

/** A round moved in the calendar (CHAMP§5.7). The dates belong to the slots,
 * not to the rounds: the dates stay where they are and the rounds take them
 * in their new order — moved from R5 to R2, a round takes R2's date and R2 to
 * R4 move down a slot. Its id stays, so its results follow it. */
export function moveToSlot(c: Championship, from: number, to: number): void {
  if (from === to || from < 0 || to < 0 || from >= c.rounds.length || to >= c.rounds.length) return;
  const dates = c.rounds.map((r) => r.date);
  const [r] = c.rounds.splice(from, 1);
  c.rounds.splice(to, 0, r);
  c.rounds.forEach((x, i) => (x.date = dates[i]));
}

/** What changing a round's date did (CHAMP§5.7): refused because another
 * round has that day, or the rank it had and the one it has now. */
export type DateChange = { taken: true } | { taken: false; from: number; to: number };

/** Gives a round a date, and puts it where that date sorts it (CHAMP§5.6):
 * changing a date moves the round. Two rounds never share a day. */
export function setRoundDate(c: Championship, id: string, date: string): DateChange {
  const from = c.rounds.findIndex((r) => r.id === id);
  if (from < 0) return { taken: false, from: -1, to: -1 };
  if (c.rounds.some((r) => r.id !== id && r.date === date)) return { taken: true };
  c.rounds[from].date = date;
  c.rounds.sort((a, b) => (a.date ?? "").localeCompare(b.date ?? ""));
  return { taken: false, from, to: c.rounds.findIndex((r) => r.id === id) };
}

/** « Regenerate the dates » (CHAMP§5.6): the rounds in their order, the first
 * at `start`, each next one `cadenceDays` later. */
export function regenerateDates(c: Championship, start: string, cadenceDays: number): void {
  const step = Math.max(1, Math.round(cadenceDays));
  c.rounds.forEach((r, i) => (r.date = addDays(start, i * step)));
}

/** A condition both the season and an override carry — the same names. */
export type ConditionKey = keyof ConditionOverrides & keyof SeasonConditions;

/** Sets a season condition; `undefined` clears an optional one. */
export function setSeasonCondition(c: SeasonConditions, key: ConditionKey, value: unknown): void {
  Object.assign(c, { [key]: value ?? null });
}

export type ConditionLevel = "season" | "round" | "launch";

/** A condition as a level sees it (CHAMP§5.3): the launch's override, else
 * the round's, else the season's — and where it came from. Without a round,
 * the season's own value. */
export function readCondition<K extends ConditionKey>(
  season: SeasonConditions,
  round: Round | null,
  launch: Launch | null,
  key: K,
): { value: ConditionOverrides[K] | SeasonConditions[K] | null; from: ConditionLevel } {
  if (launch && launch.overrides[key] !== undefined) return { value: launch.overrides[key], from: "launch" };
  if (round && round.overrides[key] !== undefined) return { value: round.overrides[key], from: "round" };
  return { value: season[key] ?? null, from: "season" };
}

/** The line under a field edited at `level` (CHAMP§5.3): "override" for a
 * value set here, else where it is inherited from. An i18n key. */
export function originLabelKey(from: ConditionLevel, level: ConditionLevel): string {
  if (from === level) return "championship.origin.override";
  return from === "season" ? "championship.origin.season" : "championship.origin.round";
}

/** Where a launch's condition comes from (CHAMP§5.3): the line under every
 * field says it. */
export function originOf(r: Round, l: Launch | null, key: ConditionKey): ConditionLevel {
  if (l && l.overrides[key] !== undefined) return "launch";
  if (r.overrides[key] !== undefined) return "round";
  return "season";
}

/** Sets or clears an override. `undefined` goes back to what is inherited. */
export function setOverride<K extends ConditionKey>(
  o: ConditionOverrides,
  key: K,
  value: ConditionOverrides[K] | undefined,
): void {
  if (value === undefined) delete o[key];
  else o[key] = value;
}

/** A second race in a weekend is a second launch (CHAMP§6.2): the game
 * cannot chain two races in one start. */
export function addRaceLaunch(r: Round): void {
  r.launches.push({ overrides: {}, sessions: [{ kind: "race", duration: null, grid: null }] });
  r.format_overridden = true;
}

/** The session kinds a launch can take next, in Quick Drive's order
 * (CHAMP§6.2): practice, then qualifying, then one race, which ends it. */
export function nextKinds(l: Launch): SessionKind[] {
  const has = (k: (s: SessionKind) => boolean) => l.sessions.some((s) => k(s.kind));
  if (has((k) => k === "race" || k === "sprint_race")) return [];
  const out: SessionKind[] = [];
  if (!l.sessions.length) out.push("practice");
  if (!has((k) => k === "qualifying" || k === "qualifying_by_exit")) out.push("qualifying", "qualifying_by_exit");
  out.push("race", "sprint_race");
  return out;
}

export const isRace = (k: SessionKind) => k === "race" || k === "sprint_race";

/** The grid rule a race of the round reads: its own, else the season's. */
export function gridOf(c: Championship, own: GridRule | null): { rule: GridRule; inherited: boolean } {
  return own ? { rule: own, inherited: false } : { rule: c.settings.grid, inherited: true };
}

/** The scale as the season header shows it: the positions that score, no
 * trailing zeros (CHAMP§9.2 — the scale itself is kept as it is). */
export function scaleLabel(r: Ruleset): string {
  const last = r.points.findLastIndex((p) => p > 0);
  return r.points.slice(0, last + 1).join("·");
}

/** Marks a field of an entry as typed by hand (CHAMP§4.2, CHAMP§7.1). */
export function markHand(e: Entry, field: Entry["hand_edited"][number]): void {
  if (!e.hand_edited.includes(field)) e.hand_edited.push(field);
}

/** A blank opponent at the end of the list, in the player's car. */
export function addEntry(c: Championship, carId: string): Entry {
  const e: Entry = {
    id: newId("e"),
    is_player: c.entries.length === 0,
    driver_name: "",
    nationality: null,
    car_id: carId,
    skin: null,
    team_id: null,
    ballast: 0,
    restrictor: 0,
    ai_level: null,
    aggression: null,
    hand_edited: [],
  };
  c.entries.push(e);
  return e;
}

/** The player's line: only one. */
export function setPlayer(c: Championship, id: string): void {
  for (const e of c.entries) e.is_player = e.id === id;
}

/** Round `i`'s label: `R5`. */
export const roundTag = (i: number) => `R${i + 1}`;
