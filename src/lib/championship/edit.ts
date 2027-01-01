// Editing a season (CHAMP§5, CHAMP§6): pure changes on a `Championship`, saved
// whole by the screen. Kept here, out of the components, because their edge
// cases — a round that keeps its own weekend, an override set back to the
// season's value — only show by running them.
import type {
  Championship,
  ConditionOverrides,
  Entry,
  GridRule,
  LaunchView,
  Playoffs,
  RaceRule,
  Round,
  Recommended,
  Ruleset,
  SeasonConditions,
  Session,
  SessionKind,
  Template,
} from "./championship";
import { clampAiLevel } from "$lib/launch/opponent";
import { RATE_NORMAL } from "$lib/launch/simulationRates";
import { appliedRates } from "$lib/launch/wearRates";
import { sessionClocks } from "./weekend";

/** A fresh id: random, never reused, never colliding with an imported season. */
export function newId(prefix: string): string {
  return `${prefix}-${crypto.randomUUID().replaceAll("-", "")}`;
}

/** A round's weather seed, as the decimal the backend reads (METEO§5.5). */
export function newSeed(): string {
  const [n] = crypto.getRandomValues(new BigUint64Array(1));
  return n.toString();
}

/** The season's weekend as a round that follows it carries it: its days and
 * times stay the season's, read from its format while it spreads its
 * weekend (CHAMP§6.3). */
export function following(format: Session[]): Session[] {
  return format.map((s) => ({ ...s, day: null, start_hours: null, placed: null }));
}

/** The laps a round races (CHAMP§5.1): its race's own length, else the
 * round's, else the season's. The race is the last one, a sprint only when
 * the weekend has no other. */
export function roundLaps(round: Pick<Round, "sessions" | "overrides">, season: Pick<SeasonConditions, "race_laps">): number {
  const race =
    round.sessions.findLast((s) => s.kind === "race") ?? round.sessions.findLast((s) => s.kind === "sprint_race");
  return race?.duration ?? round.overrides.race_laps ?? season.race_laps;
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
    days: {},
    sessions: following(c.settings.format),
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
 * follows (CHAMP§6.1 — applied to the season, then the round that differs).
 * A round keeps its real hours while its sessions stay the same. */
export function applySeasonFormat(c: Championship, sessions: Session[]): void {
  c.settings.format = sessions.map((s) => ({ ...s }));
  for (const r of c.rounds) {
    if (r.format_overridden) continue;
    const old = r.sessions;
    const same = old.length === sessions.length && old.every((s, i) => s.kind === sessions[i].kind);
    r.sessions = following(sessions).map((s, i) =>
      same && old[i].placed ? { ...s, day: old[i].day, start_hours: old[i].start_hours, placed: old[i].placed } : s,
    );
  }
}

/** The template a weekend is, by its sessions' kinds and lengths — days,
 * times and the grid rule aside, which the advice of a ruleset may set on a
 * template's race. `null` for a weekend of the user's own making. */
export function templateOf(sessions: Session[], templates: Partial<Record<Template, Session[]>>): Template | null {
  const found = Object.entries(templates).find(([, list]) => list && sameWeekend(list, sessions));
  return found ? (found[0] as Template) : null;
}

/** The template a ruleset's advised format (DISC§3) stands for, as the backend
 * reads it: several say the same weekend, « or sprint » among them. */
function advisedTemplate(advised: string, templates: Partial<Record<Template, Session[]>>): Template {
  if (advised in templates) return advised as Template;
  return advised.startsWith("grand_prix_knockout") ? "grand_prix_knockout" : "grand_prix";
}

/** The template that names a weekend, its lengths changed or not: the one it
 * is, lengths included — the ruleset's advice (`advised`) first —; else the
 * advice when it has the same sessions, its practices counted or not; else the
 * first of the same sessions, else of the same ones but for the practices. A
 * name only: `templateOf` says whether applying it would change anything. */
export function templateNamed(
  sessions: Session[],
  templates: Partial<Record<Template, Session[]>>,
  advised: string | undefined,
): Template | null {
  const kinds = (l: Session[], practices: boolean) =>
    l.flatMap((s) => (practices || s.kind !== "practice" ? [s.kind] : [])).join();
  const same = (l: Session[] | undefined, practices: boolean) => !!l && kinds(l, practices) === kinds(sessions, practices);
  const first = advised === undefined ? null : advisedTemplate(advised, templates);
  const advice = first && templates[first];
  if (advice && sameWeekend(advice, sessions)) return first;
  const exact = templateOf(sessions, templates);
  if (exact) return exact;
  if (advice && same(advice, false)) return first;
  const all = Object.entries(templates) as [Template, Session[]][];
  return (all.find(([, l]) => same(l, true)) ?? all.find(([, l]) => same(l, false)))?.[0] ?? null;
}

/** Two weekends are the same by their sessions' kinds and lengths. */
export function sameWeekend(a: Session[], b: Session[]): boolean {
  return a.length === b.length && a.every((s, i) => s.kind === b[i].kind && (s.duration ?? null) === (b[i].duration ?? null));
}

/** A round takes a weekend of its own: a template's sessions, with the days
 * and times the season's spread gives them (CHAMP§6.3). */
export function setRoundFormat(r: Round, sessions: Session[]): void {
  r.sessions = sessions.map((s) => ({ ...s }));
  r.format_overridden = true;
}

/** A round goes back to the season's weekend; its days keep what they
 * override. `own`: the days and hours its real round ran at (`realHours`). */
export function resetRoundFormat(c: Championship, r: Round, own: Pick<Session, "day" | "start_hours" | "placed">[] = []): void {
  r.sessions = following(c.settings.format).map((s, i) => ({ ...s, ...own[i] }));
  r.format_overridden = false;
}

/** Before a round's own sessions are edited: a round that followed the season
 * takes its weekend as its own, the days and times it ran on included, so
 * that nothing moves under the edit (CHAMP§6.3). */
export function ownWeekend(c: Championship, r: Round): void {
  if (r.format_overridden) return;
  r.sessions = r.sessions.map((s, i) => {
    const own = { ...s, day: s.day ?? null, start_hours: s.start_hours ?? null };
    const d = c.settings.format[i];
    // Not spread, only hours nobody typed are worth keeping: they wait.
    if (!d || !(c.settings.spread || d.placed)) return own;
    return {
      ...own,
      day: own.day ?? d.day ?? null,
      start_hours: own.start_hours ?? d.start_hours ?? null,
      placed: s.placed ?? (own.day === null && own.start_hours === null ? (d.placed ?? null) : null),
    };
  });
  r.format_overridden = true;
}

/** Each session's day, by its rank in the round, as the launches deduced by
 * the backend run it (CHAMP§6). */
export function sessionDays(launches: LaunchView[]): Map<number, number> {
  return new Map(launches.flatMap((l) => l.sessions.map((rank) => [rank, l.day] as const)));
}

/** The days a session or a whole day may move to (CHAMP§6.3): never before
 * the day before it, never after the day after it, never after race day. */
export function movableDays(days: number[], day: number, span = 3): number[] {
  const sorted = [...new Set(days)].sort((a, b) => a - b);
  const at = sorted.indexOf(day);
  const low = at > 0 ? sorted[at - 1] + 1 : day - span;
  const high = at >= 0 && at < sorted.length - 1 ? sorted[at + 1] - 1 : 0;
  const out: number[] = [];
  for (let d = Math.min(low, day); d <= Math.min(high, 0); d++) out.push(d);
  return out;
}

/** Session `s` set by hand on `day`: its hour stays, unless it waited for a
 * season that spreads its weekend. */
function pin(s: Session, day: number, spread: boolean): void {
  if (s.placed && !spread) s.start_hours = null;
  s.day = day;
  s.placed = null;
}

/** Moves a whole day of the weekend: its sessions and what it overrides. */
export function moveDay(r: Round, days: Map<number, number>, from: number, to: number, spread = false): void {
  if (from === to) return;
  // Every day pinned: a session after the moved day must not follow it.
  r.sessions.forEach((s, rank) => {
    const d = days.get(rank) ?? 0;
    if (d === from) pin(s, to, spread);
    else if (!s.placed) s.day = d;
  });
  const own = r.days[String(from)];
  if (own) {
    r.days[String(to)] = own;
    delete r.days[String(from)];
  }
}

/** The days session `rank` may go to (CHAMP§6.3): from the previous one's to
 * the next one's, never after race day; the first, up to `span` earlier. */
export function sessionDayChoices(days: Map<number, number>, rank: number, span = 3): number[] {
  const day = days.get(rank) ?? 0;
  const low = days.get(rank - 1) ?? day - span;
  const high = Math.min(0, days.get(rank + 1) ?? 0);
  return Array.from({ length: Math.max(0, high - low) + 1 }, (_, i) => low + i);
}

/** The hours session `rank` may start at on `day`: from the end of the
 * previous one to the next start, less what it runs — with the sessions
 * chained to it while it stays on its day, alone when it changes. The starts
 * are read again only once the round is saved: an hour typed since moves its
 * session, and those chained behind it. */
function startHours(r: Round, launches: LaunchView[], rank: number, day: number): { low: number; high: number } {
  const all = launches.flatMap((l, li) => {
    let chain = li;
    let by = 0;
    return sessionClocks(l).map((k, at) => {
      const s = r.sessions[k.rank];
      if (s?.start_hours != null && !s.placed && k.start !== null) {
        by = s.start_hours - k.start;
        // A session given an hour is no longer chained to the one before.
        if (at > 0) chain = li + at / l.sessions.length;
      }
      return { rank: k.rank, start: k.start === null ? null : k.start + by, end: k.end === null ? null : k.end + by, day: l.day, li: chain };
    });
  });
  const at = all.findIndex((k) => k.rank === rank);
  const me = all[at];
  const last = me.day === day ? all.findLastIndex((k) => k.li === me.li) : at;
  const [prev, next] = [all[at - 1], all[last + 1]];
  const length = Math.max(0, (all[last].end ?? all[last].start ?? 0) - (me.start ?? 0));
  const low = prev?.day === day ? (prev.end ?? prev.start ?? 0) : 0;
  const high = next?.day === day && next.start !== null ? next.start - length : 23 + 55 / 60;
  return { low: Math.ceil(low * 12 - 0.01) / 12, high: Math.floor(high * 12 + 0.01) / 12 };
}

/** Gives session `rank` a start by hand (CHAMP§6.3), on `day` and as near
 * `hour` as its neighbours leave room for; after the previous one first. A
 * session that was chained behind it and stays keeps the hour it ran at. */
export function setSessionStart(r: Round, launches: LaunchView[], rank: number, day: number, hour: number, spread: boolean): void {
  const days = sessionDays(launches);
  const from = days.get(rank) ?? 0;
  const { low, high } = startHours(r, launches, rank, day);
  if (day !== from) {
    const l = launches.find((x) => x.sessions.includes(rank));
    const behind = l && sessionClocks(l)[l.sessions.indexOf(rank) + 1];
    r.sessions.forEach((s, i) => {
      if (!s.placed) s.day = days.get(i) ?? 0;
    });
    if (behind) {
      pin(r.sessions[behind.rank], from, spread);
      r.sessions[behind.rank].start_hours = behind.start === null ? null : onFive(behind.start);
    }
  }
  pin(r.sessions[rank], day, spread);
  r.sessions[rank].start_hours = Math.min(23 + 55 / 60, Math.max(low, Math.min(onFive(hour), high)));
}

/** A clock hour on five minutes, still on its day. */
const onFive = (h: number) => Math.min(Math.round(h * 12) / 12, 23 + 55 / 60);

/** A session added at the end of day `day`; its rank. */
export function addSession(r: Round, days: Map<number, number>, day: number, kind: SessionKind): number {
  let at = r.sessions.length;
  for (let rank = r.sessions.length - 1; rank >= 0; rank--) {
    const d = days.get(rank) ?? 0;
    if (d <= day) {
      at = rank + 1;
      break;
    }
    at = rank;
  }
  // On a day nobody typed, it follows the season's spread as that day does.
  const beside = r.sessions[at - 1] ?? r.sessions[at];
  r.sessions.splice(at, 0, { kind, duration: null, grid: null, day, placed: beside?.placed ? "typical" : null });
  renumberGrids(r, (rank) => (rank >= at ? rank + 1 : rank));
  return at;
}

/** Keeps every grid that names a session — its result, or its first N
 * reversed (DISC§14.2), its own grid reversed (DISC§16.1) — on the same session once ranks move; one whose
 * session is gone falls back to the season's rule. */
export function renumberGrids(r: Pick<Round, "sessions">, to: (rank: number) => number | null): void {
  for (const s of r.sessions) {
    const g = s.grid;
    if (g?.type !== "session_result" && g?.type !== "reverse_top_of_session" && g?.type !== "reverse_grid_of") continue;
    const rank = to(g.session);
    s.grid = rank === null ? null : { ...g, session: rank };
  }
}

/** A session removed; the next one keeps its day. */
export function removeSession(r: Round, days: Map<number, number>, rank: number): void {
  const next = r.sessions[rank + 1];
  if (next && next.day == null) {
    next.day = days.get(rank + 1) ?? null;
    // An hour typed on it stays one, whatever the day it gets.
    if (next.start_hours == null) next.placed = r.sessions[rank].placed ?? null;
  }
  r.sessions.splice(rank, 1);
  renumberGrids(r, (x) => (x === rank ? null : x > rank ? x - 1 : x));
}

/** `YYYY-MM-DD` plus `days`, on the calendar (no time zone to shift it). */
export function addDays(iso: string, days: number): string {
  const d = new Date(`${iso}T00:00:00Z`);
  d.setUTCDate(d.getUTCDate() + days);
  return d.toISOString().slice(0, 10);
}

/** Day `day` of a round's weekend, `YYYY-MM-DD`; `null` for an undated round. */
export function weekendDay(r: Round, day: number): string | null {
  return r.date ? addDays(r.date.trim(), day) : null;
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

/** The date the real season ran a round, `calendar` being its dates: the one
 * kept on the round, else its own while every round still sits on a real date
 * (a season saved before the real date was kept). */
export function realDates(c: Championship, calendar: readonly string[]): Map<string, string> {
  const known = new Set(calendar);
  const untouched = c.rounds.every((r) => r.date !== null && known.has(r.date));
  return new Map(
    c.rounds.flatMap((r) => {
      const real = r.real_date ?? (untouched ? r.date : null);
      return real ? [[r.id, real] as const] : [];
    }),
  );
}

/** The dates are the real season's: every round it knows sits on its own. */
export function onRealDates(c: Championship, calendar: readonly string[]): boolean {
  const real = realDates(c, calendar);
  return real.size > 0 && c.rounds.every((r) => !real.has(r.id) || real.get(r.id) === r.date);
}

/** A free day at or after `date`, two rounds never sharing one. */
function freeDay(date: string, taken: Set<string>): string {
  let day = date;
  while (taken.has(day)) day = addDays(day, 1);
  taken.add(day);
  return day;
}

/** « Space the rounds evenly… » (CHAMP§5.6): the first round at `start`,
 * each next one `cadenceDays` after the one before. A round already run
 * (`run`) keeps its date, and the order of the rounds never changes: one
 * ahead of a run round with no room left before it keeps its date too. The
 * real dates are kept to be put back. Returns the rounds left where they were
 * for lack of room. */
export function spaceDates(
  c: Championship,
  start: string,
  cadenceDays: number,
  run: readonly string[] = [],
  calendar: readonly string[] = [],
): string[] {
  const step = Math.max(1, Math.round(cadenceDays));
  const real = realDates(c, calendar);
  let previous: string | null = null;
  const targets = c.rounds.map((r) => {
    previous = run.includes(r.id) && r.date ? r.date : previous ? addDays(previous, step) : start;
    return previous;
  });
  // Backwards, each round under the one after it.
  let ceiling: string | null = null;
  const blocked: string[] = [];
  for (let i = c.rounds.length - 1; i >= 0; i--) {
    const r = c.rounds[i];
    if (real.has(r.id)) r.real_date = real.get(r.id);
    if (!run.includes(r.id)) {
      if (ceiling === null || targets[i] < ceiling) r.date = targets[i];
      else blocked.push(r.id);
    }
    ceiling = r.date;
  }
  return blocked;
}

/** The rounds « Back to the real dates » moves, with the date each takes:
 * not run, known of the real season, off it, and whose real date crosses no
 * round already run. */
export function restorableDates(c: Championship, run: readonly string[], calendar: readonly string[]): Map<string, string> {
  const real = realDates(c, calendar);
  return new Map(
    c.rounds.flatMap((r, i) => {
      const date = real.get(r.id);
      if (!date || date === r.date || run.includes(r.id)) return [];
      const fits = c.rounds.every((o, k) => !run.includes(o.id) || !o.date || (k < i ? o.date < date : o.date > date));
      return fits ? [[r.id, date] as const] : [];
    }),
  );
}

/** « Back to the real dates » (CHAMP§5.6): the rounds of `restorableDates`
 * take theirs back; the others keep theirs, a day later when one of those
 * takes it. */
export function restoreRealDates(c: Championship, run: readonly string[], calendar: readonly string[]): void {
  const real = restorableDates(c, run, calendar);
  const taken = new Set(c.rounds.flatMap((r) => (run.includes(r.id) && r.date ? [r.date] : [])));
  for (const r of c.rounds.filter((r) => real.has(r.id))) r.date = freeDay(real.get(r.id)!, taken);
  for (const r of c.rounds.filter((r) => !real.has(r.id) && !run.includes(r.id) && r.date)) r.date = freeDay(r.date!, taken);
  c.rounds.sort((a, b) => (a.date ?? "").localeCompare(b.date ?? ""));
}

/** A condition both the season and an override carry — the same names. */
export type ConditionKey = keyof ConditionOverrides & keyof SeasonConditions;

/** Sets a season condition; `undefined` clears an optional one. */
export function setSeasonCondition(c: SeasonConditions, key: ConditionKey, value: unknown): void {
  Object.assign(c, { [key]: value ?? null });
}

export type ConditionLevel = "season" | "round" | "day";

/** A condition as a level sees it (CHAMP§5.3): the day's override, else
 * the round's, else the season's — and where it came from. Without a round,
 * the season's own value. */
export function readCondition<K extends ConditionKey>(
  season: SeasonConditions,
  round: Round | null,
  day: ConditionOverrides | null,
  key: K,
): { value: ConditionOverrides[K] | SeasonConditions[K] | null; from: ConditionLevel } {
  if (day && day[key] !== undefined) return { value: day[key], from: "day" };
  if (round && round.overrides[key] !== undefined) return { value: round.overrides[key], from: "round" };
  return { value: season[key] ?? null, from: "season" };
}

/** Where tyre wear and fuel use come from (CHAMP§5.3), one choice at a time:
 * the player's session screen, rates set here, or the time multiplier. */
export type WearSource = "session" | "own" | "time";

export const WEAR_KEYS = ["wear_follows_time", "fuel_rate", "tyre_wear"] as const;

/** The source at a level, and what the game gets: `null` is the player's own
 * rate, which a championship does not know. */
export function wearAt(
  season: SeasonConditions,
  round: Round | null,
  day: ConditionOverrides | null,
): { source: WearSource; fuel_rate: number | null; tyre_wear: number | null } {
  const read = <K extends ConditionKey>(key: K) => readCondition(season, round, day, key).value;
  if (read("wear_follows_time")) {
    const { fuel, tyre } = appliedRates({
      fuel_rate: RATE_NORMAL,
      tyre_wear: RATE_NORMAL,
      time_multiplier: (read("time_multiplier") as number | null) ?? 1,
      wear_follows_time: true,
      weather_live: null,
    });
    return { source: "time", fuel_rate: fuel, tyre_wear: tyre };
  }
  const fuel_rate = read("fuel_rate") as number | null;
  const tyre_wear = read("tyre_wear") as number | null;
  return { source: fuel_rate === null && tyre_wear === null ? "session" : "own", fuel_rate, tyre_wear };
}

/** What choosing a source writes: its own keys, the others cleared. */
export function wearChoice(source: WearSource): Pick<ConditionOverrides, (typeof WEAR_KEYS)[number]> {
  const rate = source === "own" ? RATE_NORMAL : undefined;
  return { wear_follows_time: source === "time", fuel_rate: rate, tyre_wear: rate };
}

/** The line under a field edited at `level` (CHAMP§5.3): "override" for a
 * value set here, else where it is inherited from. An i18n key. */
export function originLabelKey(from: ConditionLevel, level: ConditionLevel): string {
  if (from === level) return "championship.origin.override";
  return from === "season" ? "championship.origin.season" : "championship.origin.round";
}

/** Where a day's condition comes from (CHAMP§5.3): the line under every
 * field says it. */
export function originOf(r: Round, day: ConditionOverrides | null, key: ConditionKey): ConditionLevel {
  if (day && day[key] !== undefined) return "day";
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

/** Sets a condition of a round under way or to come, for one `day` or for the
 * whole weekend (`null`). A change for the round reaches only the sessions to
 * come: each day of `ran` keeps, as its own, the value it ran with
 * (CHAMP§3.2). */
export function setRoundCondition<K extends ConditionKey>(
  season: SeasonConditions,
  r: Round,
  day: number | null,
  ran: readonly number[],
  key: K,
  value: ConditionOverrides[K] | undefined,
): void {
  if (day !== null) {
    const own = (r.days[String(day)] ??= {});
    setOverride(own, key, value);
    if (Object.keys(own).length === 0) delete r.days[String(day)];
    return;
  }
  for (const d of ran) {
    const own = (r.days[String(d)] ??= {});
    if (own[key] === undefined) setOverride(own, key, readCondition(season, r, own, key).value as ConditionOverrides[K]);
  }
  setOverride(r.overrides, key, value);
}

export const isRace = (k: SessionKind) => k === "race" || k === "sprint_race";

/** A session's length, in laps for a race and minutes otherwise: its own,
 * else the round's, else the season's. */
export function sessionLength(s: Session, round: Pick<Round, "overrides">, season: SeasonConditions): number {
  const key = isRace(s.kind) ? "race_laps" : s.kind === "practice" ? "practice_min" : "qualifying_min";
  return s.duration ?? round.overrides[key] ?? season[key];
}

/** The grid of a race whose rule is `own` (`null`: the season's): the rule it
 * will really start on, and the one to show as picked (`null`: the season's) —
 * its own, until the sessions that one reads are gone (CHAMP§8.1). `judged` is
 * the crate's word on it, left out while it is still about an earlier rule. */
export function gridOf(
  c: Championship,
  own: GridRule | null,
  judged: RaceRule | null | undefined,
): { rule: GridRule; picked: GridRule | null } {
  const asked = own ?? c.settings.grid;
  if (!judged || !sameRule(judged.asked, asked)) return { rule: asked, picked: own };
  const season = sameRule(judged.runs, c.settings.grid);
  return { rule: judged.runs, picked: judged.lost ? (season ? null : judged.runs) : own };
}

/** The same rule with the same numbers; a number absent or `null` is one. */
function sameRule(a: GridRule, b: GridRule): boolean {
  const flat = (r: GridRule) =>
    JSON.stringify(
      Object.entries(r)
        .filter(([, v]) => v != null)
        .sort(([x], [y]) => x.localeCompare(y)),
    );
  return flat(a) === flat(b);
}

/** A class or category table renamed to `to`, or gone (`null`): its own
 * retained results (DISC§4.1) and its place at the back of the grid
 * (DISC§16.1) follow it, or go with it. */
export function renameTable(r: Ruleset, from: string, to: string | null): void {
  const own = r.retained_by_table?.[from];
  if (own) {
    const all = { ...r.retained_by_table };
    delete all[from];
    // A table renamed onto another keeps the other's own rule.
    if (to && !all[to]) all[to] = own;
    r.retained_by_table = all;
  }
  if (r.back_of_grid === from) r.back_of_grid = to;
}

/** A ruleset of the user's own, from nothing (DISC§7.1): no points, nothing
 * advised, nothing judged. Its id is given on save. */
export function emptyRuleset(name: string): Ruleset {
  return {
    id: "",
    name,
    points: [],
    sprint_points: [],
    points_by_race: [],
    qualifying_points: 0,
    round_fastest_lap_points: 0,
    most_laps_led_points: 0,
    lap_led_points: 0,
    participation_points: 0,
    pole_points: 0,
    fastest_lap_points: 0,
    fastest_lap_within: null,
    dropped_results: 0,
    retained: { kind: "all" },
    last_round_factor: 1,
    team: { best_per_session: null, no_standings: false, makes_title: false },
    builtin: false,
    discipline: null,
    variant: null,
    car_families: [],
    car_classes: [],
    categories: [],
    overall_classification: true,
    events: [],
    season: null,
    era: null,
    has_note: false,
    recommended: null,
    judged: {
      track_limits: false,
      jump_start: false,
      rolling_start: false,
      refuelling_banned: false,
      tyre_change_banned: false,
      two_dry_compounds: false,
      drs_one_second: false,
      pit_lane_speed: false,
      mandatory_stop: false,
      driving_times: false,
      fuel_allocation: false,
      safety_car: false,
      params: {},
    },
    unjudged: [],
    sources: [],
    suggested_cars: [],
  };
}

/** What a ruleset advises once the user turns advice on: a plain Grand Prix
 * weekend. */
/** The final phase the editor's switch starts from (DISC§4.9): the shape of
 * the stock car seasons since 2014, a regular season of 26 rounds out of 36. */
export const NEW_PLAYOFFS: Playoffs = {
  rounds: 36,
  regular_rounds: 26,
  qualified: 16,
  within_points: null,
  winners_first: true,
  wildcards: null,
  reset: { base: 2000, per_win: 5, per_stage_win: 1, by_place: [] },
  cuts: [],
  final_race: false,
  win_advances: false,
};

export const NEW_ADVICE: Recommended = {
  format: "grand_prix",
  grid: "qualifying",
  rule_107: false,
  race_km: null,
  race_max_hours: null,
  sprint_km: null,
  tyre_blankets: true,
};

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
  const e = blankEntry(newId("e"), carId, c.entries.length === 0);
  c.entries.push(e);
  return e;
}

/** An entry that says nothing but its car. */
export function blankEntry(id: string, carId: string, isPlayer: boolean): Entry {
  return {
    id,
    is_player: isPlayer,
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
    car_class: null,
    category: null,
    crew: [],
  };
}

/** Completes each crew to the ruleset's least (CHAMP§7.4): unnamed teammates
 * at the car's level, to name by hand — Pit Box has no names of its own. */
export function fillCrews(entries: Pick<Entry, "crew">[], size: Ruleset["crew"]): void {
  if (!size) return;
  for (const e of entries) {
    while (e.crew.length + 1 < size.min) e.crew.push({ name: "", ai_level: null, human: false });
  }
}

/** Moves the driver categories' bands to `shift` (CHAMP§14.1bis), and every
 * AI driver's own level with them, so each stays in its category's band. */
export function setCategoryShift(c: Championship, shift: number): void {
  const delta = shift - (c.settings.category_shift ?? 0);
  const moved = (l: number | null) => (l === null ? null : clampAiLevel(l + delta));
  for (const e of c.entries) {
    if (!e.is_player) e.ai_level = moved(e.ai_level);
    for (const m of e.crew) if (!m.human) m.ai_level = moved(m.ai_level);
  }
  c.settings.category_shift = shift;
}

/** The player's line: only one, and never a guest's (CHAMP§7). */
export function setPlayer(c: Championship, id: string): void {
  for (const e of c.entries) {
    e.is_player = e.id === id;
    if (e.is_player) e.guest = false;
  }
}

/** An entry taken out of the field, and the rank it had. */
export interface TakenOut {
  entry: Entry;
  at: number;
}

/** Takes the entries out; what it returns puts them all back (`putAllBack`). */
export function takeOut(c: Championship, ids: ReadonlySet<string>): TakenOut[] {
  const out = c.entries.flatMap((entry, at) => (ids.has(entry.id) ? [{ entry, at }] : []));
  c.entries = c.entries.filter((e) => !ids.has(e.id));
  return out;
}

/** In the order they stood, each finds its rank again. */
export function putAllBack(c: Championship, out: readonly TakenOut[]): void {
  for (const { entry, at } of out) putBack(c, entry, at);
}

/** A car taken out, put back as it was: same id, same rank, same settings.
 * Past the end of a field that shrank since, it goes last. */
export function putBack(c: Championship, removed: Entry, at: number): void {
  if (!c.entries.some((e) => e.id === removed.id)) c.entries.splice(at, 0, removed);
}

/** Round `i`'s label: `R5`. */
export const roundTag = (i: number) => `R${i + 1}`;
