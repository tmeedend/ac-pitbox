// The creation wizard's plan (CHAMP§14.1bis): the weekend at a share of its real
// lengths, the field's shape, the calendar matched against the installed
// tracks. Pure: the wizard shows it, `wizardCreate.ts` writes it.
import { dealCategories, setCategory } from "./classes";
import { renumberGrids } from "./edit";
import type {
  DriverCategory,
  Entry,
  EventScale,
  RealClassField,
  RealField,
  RealRound,
  RealSession,
  Recommended,
  RoundWeekend,
  Ruleset,
  SeasonConditions,
  Session,
  SessionKind,
} from "./championship";
import type { LayoutItem, ModCard } from "$lib/library/library";
import { trackMetres } from "$lib/detail/trackLength";
import { AI_LEVEL_MAX, AI_LEVEL_MIN } from "$lib/launch/opponent";
import { provenClassOf, trackLevelRank } from "$lib/library/carClasses";
import { layoutsNamed, layoutWords, preferredLayout, sameTrackName, yearInName } from "./trackNames";

/** The disciplines, in the order of their tiles; each has its car drawn in
 * `assets/disciplines/<id>.png`. */
export const DISCIPLINES = [
  "grand_prix",
  "formula",
  "american_openwheel",
  "touring",
  "one_make_cup",
  "gt",
  "prototypes",
  "sport_prototypes",
  "stock_car",
  "karting",
] as const;
/** The tile of the user's own rulesets, beside the disciplines. */
export const MINE = "mine";

/** The shares of a real weekend a season runs (CHAMP§14.1bis). */
export const SHARES = {
  real: 1,
  half: 0.5,
  quarter: 0.25,
  express: 0.15,
} as const;
export type Share = keyof typeof SHARES | "custom";

/** A distance read as driving time: no source gives a season's average
 * speed, so one figure for all, said as an estimate (« ≈ »).
 * shortcut: one speed for every discipline, per discipline once sourced. */
export const ESTIMATED_KMH = 150;
/** A lap read as driving time when the track is not known yet. */
export const ESTIMATED_LAP_MINUTES = 2;

export interface PlannedSession {
  kind: SessionKind;
  /** Minutes at the share; `null` for a race or a one-lap qualifying. */
  minutes: number | null;
  /** A race's distance at the share, in km, when the real one is known. */
  km: number | null;
  /** A race's laps at the share, when no distance is known. */
  laps: number | null;
  realMinutes: number | null;
  realKm: number | null;
  /** Its stage of a knockout qualifying, 1 for Q1 (DISC§9.4). */
  stage?: number;
}

const isRace = (k: SessionKind) => k === "race" || k === "sprint_race";
const atLeastOne = (n: number) => Math.max(1, Math.round(n));

/** The real weekend a share is taken of: the sourced one, else the race
 * distances every ruleset advises (DISC§3), so a Grand Prix runs its 305 km. */
export function realWeekendOf(r: {
  real?: Ruleset["real"];
  recommended: Pick<Recommended, "race_km" | "sprint_km"> | null;
}): RealSession[] {
  if (r.real?.weekend.length) return r.real.weekend;
  const out: RealSession[] = [];
  const race = r.recommended?.race_km;
  const sprint = r.recommended?.sprint_km;
  if (race) out.push({ kind: "race", minutes: null, km: [race, race] });
  if (sprint)
    out.push({ kind: "sprint_race", minutes: null, km: [sprint, sprint] });
  return out;
}

export type PracticeChoice = "real" | "short" | "none";
export type QualifyingChoice = "real" | "short";

/** What a round keeps of the real weekend (CHAMP§14.1bis): the share of its
 * races, and its practices and qualifying, real or short. */
export interface WeekendChoice {
  share: number;
  practice: PracticeChoice;
  qualifying: QualifyingChoice;
}

/** The practices and qualifying a share presets; the player may change them. */
export function presetOf(share: Share): {
  practice: PracticeChoice;
  qualifying: QualifyingChoice;
} {
  if (share === "real") return { practice: "real", qualifying: "real" };
  if (share === "express") return { practice: "none", qualifying: "short" };
  return { practice: "short", qualifying: "short" };
}

/** The laps of a short session: a qualifying's out lap, three flying laps
 * and its in lap; a practice's six. */
export const SHORT_LAPS = { practice: 6, qualifying: 5 } as const;
/** A stage of a knockout qualifying: out lap, two flying laps, in lap. */
const STAGE_LAPS = 4;

/** Each knockout stage's number, by its rank in the format: the last three
 * qualifying sessions before a race that starts on a knockout, since the race
 * before it (`knockout::stages` on the Rust side). One alone is an ordinary
 * qualifying. */
export function knockoutStages(format: readonly Pick<Session, "kind" | "grid">[]): Map<number, number> {
  const out = new Map<number, number>();
  let since: number[] = [];
  for (const [i, s] of format.entries()) {
    if (!isRace(s.kind)) {
      if (s.kind !== "practice") since.push(i);
      continue;
    }
    const stages = since.slice(-3);
    if (s.grid?.type === "knockout" && stages.length > 1) stages.forEach((rank, n) => out.set(rank, n + 1));
    since = [];
  }
  return out;
}

/** A lap of `lapMetres` at the estimated speed, in minutes. */
export const lapMinutes = (lapMetres: number) =>
  (lapMetres / 1000 / ESTIMATED_KMH) * 60;

/** `laps` of the track in minutes, rounded up to five, never past `real`.
 * The epsilon keeps a float's dust (10.000000002) from adding five minutes. */
function shortMinutes(laps: number, lapMetres: number, real: number): number {
  const m = Math.ceil((laps * lapMinutes(lapMetres)) / 5 - 1e-9) * 5;
  return Math.min(real, m);
}

/** The ranks a practice choice keeps of a weekend: « short » keeps one
 * practice, the last before the qualifying (CHAMP§14.1bis). */
function keptRanks(format: Pick<Session, "kind">[], practice: PracticeChoice): number[] {
  const all = format.map((_, i) => i);
  if (practice === "real") return all;
  const practices = all.filter((i) => format[i].kind === "practice");
  const qualifying = format.findIndex((s) => s.kind !== "practice" && !isRace(s.kind));
  const one = practices.findLast((i) => i < qualifying) ?? practices.at(-1);
  return all.filter((i) => format[i].kind !== "practice" || (practice === "short" && i === one));
}

/** The weekend without the practices a choice drops: a session that ran
 * right behind one takes its place, a grid keeps reading the same session. */
export function keptSessions(format: Session[], practice: PracticeChoice): Session[] {
  const kept = keptRanks(format, practice);
  const sessions = format.map((s) => ({ ...s }));
  for (let i = sessions.length - 2; i >= 0; i--) {
    const [gone, next] = [sessions[i], sessions[i + 1]];
    if (kept.includes(i) || next.start_hours != null || (next.day != null && next.day !== gone.day)) continue;
    Object.assign(next, { day: gone.day, start_hours: gone.start_hours, placed: gone.placed });
  }
  const out = { sessions: kept.map((i) => sessions[i]) };
  renumberGrids(out, (rank) => (kept.includes(rank) ? kept.indexOf(rank) : null));
  return out.sessions;
}

/** The format's sessions on a track whose lap is `lapMetres` long: the races
 * at the share of the real weekend, matched session by session in order of
 * kind, else of the format; the practices and qualifying real, short or
 * dropped. A one-lap qualifying stays one lap. */
export function plannedWeekend(
  format: Session[],
  base: Pick<SeasonConditions, "practice_min" | "qualifying_min" | "race_laps">,
  real: RealSession[],
  choice: WeekendChoice,
  lapMetres: number = ESTIMATED_LAP_METRES,
): PlannedSession[] {
  const seen = new Map<SessionKind, number>();
  const planned: PlannedSession[] = [];
  const kept = keptRanks(format, choice.practice);
  const stages = knockoutStages(format);
  for (const [i, s] of format.entries()) {
    const nth = seen.get(s.kind) ?? 0;
    seen.set(s.kind, nth + 1);
    if (!kept.includes(i)) continue;
    const r = real.filter((x) => x.kind === s.kind)[nth];
    const p: PlannedSession = {
      kind: s.kind,
      minutes: null,
      km: null,
      laps: null,
      realMinutes: null,
      realKm: null,
    };
    if (s.kind === "one_lap_qualifying") {
      // One lap whatever the choice.
    } else if (isRace(s.kind)) {
      // A race of a time is run in laps (DISC§12.1): its distance at the
      // estimated speed.
      const realKm = r?.km ? (r.km[0] + r.km[1]) / 2 : r?.minutes ? (r.minutes / 60) * ESTIMATED_KMH : null;
      if (realKm !== null) {
        p.realKm = realKm;
        p.km = Math.round(p.realKm * choice.share * 10) / 10;
      } else {
        p.laps = atLeastOne((s.duration ?? base.race_laps) * choice.share);
      }
    } else {
      const practice = s.kind === "practice";
      p.realMinutes =
        r?.minutes ??
        s.duration ??
        (practice ? base.practice_min : base.qualifying_min);
      const short = practice
        ? choice.practice === "short"
        : choice.qualifying === "short";
      const stage = stages.get(i);
      if (stage) p.stage = stage;
      p.minutes = !short
        ? p.realMinutes
        : stage
          ? // To the minute: rounded to five, three stages of a real
            // knockout would hardly be shortened.
            Math.min(p.realMinutes, Math.ceil(STAGE_LAPS * lapMinutes(lapMetres) - 1e-9))
          : shortMinutes(practice ? SHORT_LAPS.practice : SHORT_LAPS.qualifying, lapMetres, p.realMinutes);
    }
    planned.push(p);
  }
  return planned;
}

/** A round's driving time averaged over the planned rounds, each on its
 * lap and at its own race length; before any round, on the estimated lap. */
export function averageRoundMinutes(
  format: Session[],
  base: Pick<SeasonConditions, "practice_min" | "qualifying_min" | "race_laps">,
  real: RealSession[],
  choice: WeekendChoice,
  rounds: { metres: number; real: RealRound | null }[],
  weekends: RoundWeekend[] = [],
): number {
  const list = rounds.length ? rounds : [{ metres: ESTIMATED_LAP_METRES, real: null }];
  const sum = list.reduce((t, r) => {
    const own = roundPlan(format, real, weekends, r.real);
    return t + roundMinutes(plannedWeekend(own.format, base, own.real, choice, r.metres));
  }, 0);
  return Math.round(sum / list.length);
}

/** The real weekend of one round (CHAMP§7): its own race length, when it has
 * one, in place of the first race's, else the weekend as it is. */
export function roundWeekend(real: RealSession[], round: RealRound | null): RealSession[] {
  if (!round?.race_minutes && !round?.race_km) return real;
  const own: RealSession = {
    kind: "race",
    minutes: round.race_minutes ?? null,
    km: round.race_km ? [round.race_km, round.race_km] : null,
  };
  const at = real.findIndex((x) => x.kind === "race");
  return at < 0 ? [...real, own] : real.map((x, i) => (i === at ? own : x));
}

/** What a round runs (CHAMP§6.3): its real weekend when it is not the
 * season's, else the season's sessions at the real round's days and hours. */
export function roundPlan(
  format: Session[],
  real: RealSession[],
  weekends: RoundWeekend[],
  round: RealRound | null,
): { format: Session[]; real: RealSession[]; own: boolean } {
  const w = round && weekends.find((x) => x.date === round.date);
  if (w?.own) return { format: w.sessions, real: w.real, own: true };
  const same = w && w.sessions.length === format.length && w.sessions.every((s, i) => s.kind === format[i].kind);
  return { format: same ? w.sessions : format, real: roundWeekend(real, round), own: false };
}

/** The days and hours of `own` a round keeps over the season's: those that
 * differ, and those its source gives. The others follow the season. */
export function ownHours(own: Session, season: Session | undefined): Pick<Session, "day" | "start_hours" | "placed"> {
  const same = own.day === season?.day && own.start_hours === season?.start_hours;
  if (!own.placed || (same && own.placed === season?.placed)) return { day: null, start_hours: null, placed: null };
  return { day: own.day, start_hours: own.start_hours, placed: own.placed };
}

/** The days and hours a round's real weekend gives it over the season's
 * (CHAMP§6.3), found by its date, by session of `format`; none for a round of
 * its own weekend, or whose sessions are not the season's. The practices the
 * creation dropped are dropped here too. */
export function realHours(
  format: Session[],
  weekends: RoundWeekend[],
  date: string | null,
): ReturnType<typeof ownHours>[] {
  const w = weekends.find((x) => x.date === date && !x.own);
  if (!w) return [];
  const sessions = (["real", "short", "none"] as const)
    .map((practice) => keptSessions(w.sessions, practice))
    .find((l) => l.length === format.length && l.every((s, i) => s.kind === format[i].kind));
  return (sessions ?? []).map((s, i) => ownHours(s, format[i]));
}

/** Whether the season spreads its weekend until the player says
 * (CHAMP§14.1bis): each day has its own sky to see, unless it is fixed. */
export const spreadDefault = (weather: "fixed" | "drawn" | "real"): boolean => weather !== "fixed";

/** The ruleset's event of a round's own race length (DISC§4.5), if any. */
export function roundEvent(
  events: { id: EventScale["id"]; race_minutes?: number | null; race_km?: number | null }[],
  round: RealRound | null,
): string | null {
  if (!round?.race_minutes && !round?.race_km) return null;
  const e = events.find((x) =>
    round.race_minutes ? x.race_minutes === round.race_minutes : x.race_km === round.race_km,
  );
  return e?.id ?? null;
}

/** A session's driving time in minutes, estimated where it is a distance. */
export function sessionMinutes(
  p: Pick<PlannedSession, "minutes" | "km" | "laps">,
): number {
  if (p.minutes !== null) return p.minutes;
  if (p.km !== null) return (p.km / ESTIMATED_KMH) * 60;
  return (p.laps ?? 0) * ESTIMATED_LAP_MINUTES;
}

/** A round's driving time in minutes, rounded. */
export function roundMinutes(planned: PlannedSession[]): number {
  return Math.round(planned.reduce((sum, p) => sum + sessionMinutes(p), 0));
}

/** A distance in laps of a track `lapMetres` long, at least one. */
export function lapsOn(km: number, lapMetres: number): number {
  return atLeastOne((km * 1000) / lapMetres);
}

/** Time runs as many times faster as the race is shorter (DISC§3), so that a
 * share keeps a whole race's strategy (SESSION§3.3). */
export function timeMultiplier(share: number): number {
  return atLeastOne(1 / share);
}

export interface FieldPlan {
  /** Cars by driver category id; `""` when the ruleset has none. */
  counts: Record<string, number>;
  perTeam: number;
  /** The category whose cars are in teams; `null`: every car. */
  teamed: string | null;
  /** A per-class field: `counts` is then by car class id. */
  classes?: Record<string, RealClassField>;
}

/** The field the season ran (CHAMP§7): its teams' cars in the one category
 * no other count names — `""` when the ruleset has no categories but the field
 * names cars outside its teams; without a real field, the generator's `cars` dealt in turn
 * over the categories, in teams of two. */
export function fieldPlanOf(
  categories: DriverCategory[],
  real: RealField | null,
  cars: number,
): FieldPlan {
  if (real?.classes && Object.keys(real.classes).length) {
    const classes = Object.entries(real.classes);
    const counts = Object.fromEntries(
      classes.map(([id, c]) => [
        id,
        Object.values(c.others).reduce((a, b) => a + b, c.teams * c.cars_per_team),
      ]),
    );
    return { counts, perTeam: classes[0][1].cars_per_team || 1, teamed: null, classes: real.classes };
  }
  if (real) {
    const teamed =
      categories.length === 0 && Object.keys(real.others).length
        ? ""
        : (categories.find((k) => !(k.id in real.others))?.id ?? null);
    const counts: Record<string, number> = {
      [teamed ?? ""]: real.teams * real.cars_per_team,
      ...real.others,
    };
    return { counts, perTeam: real.cars_per_team, teamed };
  }
  if (categories.length === 0)
    return { counts: { "": cars }, perTeam: 2, teamed: null };
  const counts = Object.fromEntries(
    categories.map((k, i) => [k.id, Math.ceil((cars - i) / categories.length)]),
  );
  return { counts, perTeam: 2, teamed: categories[0].id };
}

/** A part of the field dealt and teamed on its own: a car class, or all. */
export interface FieldGroup {
  entries: Entry[];
  /** By driver category, as `FieldPlan.counts`. */
  counts: Record<string, number>;
  teamed: string | null;
  perTeam: number;
  /** No real count by category: the categories are dealt in turn. */
  inTurn: boolean;
}

/** The category a class's pairs take (CHAMP§7): its own, else the first its
 * lone cars do not name; none when the class deals them in turn. */
export function pairCategory(categories: DriverCategory[], c: RealClassField): string | undefined {
  if (c.category) return c.category;
  if (!Object.values(c.others).some(Boolean)) return undefined;
  return categories.find((k) => !(k.id in c.others))?.id;
}

/** The player's category until they pick one: in a per-class field their
 * class's pairs', else the ruleset's first. */
export function defaultPlayerCategory(
  categories: DriverCategory[],
  plan: FieldPlan | null,
  classId: string | undefined,
): string | null {
  const c = plan?.classes?.[classId ?? ""];
  return (c && pairCategory(categories, c)) ?? categories[0]?.id ?? null;
}

/** The class a car of no class goes with: the first that has cars, else the
 * first. */
export const firstClass = (counts: Readonly<Record<string, number>>): string | undefined =>
  Object.keys(counts).find((k) => counts[k] > 0) ?? Object.keys(counts)[0];

/** The field's groups (CHAMP§14.1bis): one, or two per car class — its pairs,
 * then its lone cars —, the player's first. A car of no class (`classOf`, by
 * car id) goes with `firstClass`. A player who took a lone
 * car's category drives alone. */
export function fieldGroups(
  categories: DriverCategory[],
  plan: FieldPlan,
  entries: Entry[],
  classOf: Readonly<Record<string, string>>,
  playerCategory: string | null,
): FieldGroup[] {
  const { counts, teamed, perTeam, classes } = plan;
  if (!classes) return [{ entries, counts, teamed, perTeam, inTurn: false }];
  const first = firstClass(counts);
  const playerFirst = (a: Entry, b: Entry) => Number(b.is_player) - Number(a.is_player);
  return Object.entries(classes)
    .flatMap(([id, c]) => {
      const own = entries.filter((e) => (classOf[e.car_id] ?? first) === id).sort(playerFirst);
      const lone = Object.values(c.others).reduce((a, b) => a + b, 0);
      const category = pairCategory(categories, c);
      const paired = own
        .filter((e) => !(e.is_player && playerCategory !== category && (playerCategory ?? "") in c.others))
        .slice(0, c.teams * c.cars_per_team);
      const alone = own.filter((e) => !paired.includes(e));
      // More cars than the season ran: the extra ones take the pairs' category.
      const aloneCounts = category
        ? { ...c.others, [category]: (c.others[category] ?? 0) + Math.max(0, alone.length - lone) }
        : c.others;
      const group = (of: Entry[], by: Record<string, number>, inTeams: null | ""): FieldGroup => ({
        entries: of,
        counts: by,
        teamed: inTeams,
        perTeam: c.cars_per_team || 1,
        inTurn: Object.keys(by).length === 0,
      });
      return [group(paired, category ? { [category]: paired.length } : {}, null), group(alone, aloneCounts, "")];
    })
    .filter((g) => g.entries.length)
    .sort((a, b) => Number(b.entries.some((e) => e.is_player)) - Number(a.entries.some((e) => e.is_player)));
}

/** Writes each group's driver categories on its entries (CHAMP§7.3). */
export function dealField(
  categories: DriverCategory[],
  groups: FieldGroup[],
  playerCategory: string | null,
): void {
  for (const g of groups) {
    if (!g.inTurn) {
      dealByCounts(g.entries, categories, g.counts, playerCategory);
      continue;
    }
    for (const e of g.entries) if (e.is_player) e.category = playerCategory;
    dealCategories(g.entries, categories);
  }
}

/** The entries that go in teams: every one (`teamed` null), those of a
 * category, or with no categories (`""`) as many as `count`, the player
 * first: the rest are the field's lone cars. */
export function teamedEntries(
  entries: Entry[],
  teamed: string | null,
  count: number,
): Entry[] {
  if (teamed === null) return entries;
  if (teamed !== "") return entries.filter((e) => e.category === teamed);
  return [...entries]
    .sort((a, b) => Number(b.is_player) - Number(a.is_player))
    .slice(0, count);
}

/** The teamed cars cut in teams of `size`, the player's team first. */
export function teamChunks(
  ids: string[],
  player: string | null,
  size: number,
): string[][] {
  const order =
    player && ids.includes(player)
      ? [player, ...ids.filter((id) => id !== player)]
      : ids;
  const chunks: string[][] = [];
  for (let i = 0; i < order.length; i += Math.max(1, size))
    chunks.push(order.slice(i, i + Math.max(1, size)));
  return chunks;
}

/** `n` items spread over the list, its first and last kept. */
export function spreadPick<T>(list: T[], n: number): T[] {
  if (n >= list.length) return [...list];
  if (n <= 1) return list.slice(0, Math.max(0, n));
  return Array.from(
    { length: n },
    (_, i) => list[Math.round((i * (list.length - 1)) / (n - 1))],
  );
}

const norm = (s: string) =>
  s
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "")
    .toLowerCase()
    .replace(/^ks_/, "")
    .replace(/[^a-z0-9]/g, "");

/** The installed tracks sorted by how close their year is to the season's,
 * the undated last. */
function byYear(tracks: ModCard[], season: number | null): ModCard[] {
  // A ruleset of today has no year: the most recent tracks first (CHAMP§14.1bis).
  const gap = (m: ModCard) =>
    m.year === null ? Infinity : season === null ? -m.year : Math.abs(m.year - season);
  return [...tracks].sort((a, b) => gap(a) - gap(b));
}

/** The layout of `track` a source names (`Indy`): the one whose name has
 * its words, the fewest other words first (« gp » before « gp_short »), or
 * the main one of a track whose own name has them (« Silverstone
 * International »), or for the Grand Prix the one course of a track that
 * names none; `undefined` when the track does not have it. */
export function realLayout(
  track: Pick<ModCard, "layouts" | "layout_facts" | "display_name" | "id_interne">,
  name: string,
): string | null | undefined {
  const want = layoutWords(name);
  const l = layoutsNamed(track.layouts, want, track.layout_facts)[0];
  if (l !== undefined) return l;
  const gp = want.join(" ") === "gp";
  const own = layoutWords(track.display_name ?? track.id_interne);
  // A mod's own name says « GP » of the mod, not of a course: only another layout's name counts there.
  const named = !gp && want.length > 0 && want.every((x) => own.includes(x));
  // A track of one unnamed course is its full one: the Grand Prix, never a short one.
  const sole = gp && track.layouts.every((x) => x === "");
  return named || sole ? mainLayout(track) : undefined;
}

/** The installed track a real round ran on, by its words or its other names
 * (`aliases`, shipped): an edition that has the round's layout before one
 * that has not, then the closest to the season, an undated one before an
 * edition more than `ERA_YEARS` off. Its layout by the source's name, else
 * the main one; `exact` false when the source names a layout the track does
 * not have: the round then runs « in place of » it (CHAMP§14.1bis). */
export function matchTrack(
  real: RealRound,
  tracks: ModCard[],
  season: number | null,
  aliases: Readonly<Record<string, readonly string[]>> = {},
): { track: ModCard; layout: string | null; exact: boolean } | null {
  const wants = [real.track, ...(aliases[real.track] ?? [])];
  const gap = (m: ModCard) => {
    const year = m.year ?? yearInName(m.display_name ?? m.id_interne);
    if (season === null) return 0;
    return year === null ? ERA_YEARS + 0.5 : Math.abs(year - season);
  };
  const named = [...tracks]
    .sort((a, b) => gap(a) - gap(b))
    .filter((m) =>
      [m.display_name ?? "", m.id_interne.replace(/^ks_/, "")].some((n) =>
        wants.some((w) => sameTrackName(n, w)),
      ),
    );
  const wanted = real.layout;
  if (!wanted) return named[0] ? { track: named[0], layout: mainLayout(named[0]), exact: true } : null;
  for (const m of named) {
    const layout = realLayout(m, wanted);
    if (layout !== undefined) return { track: m, layout, exact: true };
  }
  return named[0] ? { track: named[0], layout: mainLayout(named[0]), exact: false } : null;
}

/** A track's main layout (`preferredLayout`). */
export const mainLayout = (m: Pick<ModCard, "layouts" | "layout_facts">): string | null =>
  preferredLayout(m.layouts, m.layout_facts);

export interface PlannedRound {
  track: ModCard | null;
  layout: string | null;
  /** The real round it stands for. */
  real: RealRound | null;
  /** `replacement`: an installed track in place of the real one;
   * `missing`: no accepted track left to stand for it. */
  status: "installed" | "replacement" | "missing";
  /** A round added by hand: its date, at the season's cadence; else the
   * real round's. */
  date?: string | null;
  /** Its track picked by hand: a new look at the library leaves it. */
  byHand?: boolean;
}

/** What one discipline accepts (`fits.json` of the crate, CHAMP§14.1bis). */
export interface Fit {
  tracks: string[];
  /** Ids of the catalogue's car classes (SPEC-classes.md §7). */
  classes: string[];
  /** The lowest track level proposed, for a circuit that has one. */
  min_track_level?: string;
}

/** The shipped table of what goes with each discipline. */
export interface Fits {
  excluded_track_categories: string[];
  layout_only_categories: string[];
  excluded_words: string[];
  disciplines: Record<string, Fit>;
}

const saysAny = (name: string, words: string[]) => {
  const n = name.toLowerCase();
  return words.some((w) => n.includes(w));
};

/** Whether an installed track is a circuit of a shipped real calendar, by the
 * same words or other names as a round (`matchTrack`). */
export type Recognized = (m: Pick<ModCard, "id_interne" | "display_name">) => boolean;

/** `Recognized` for the circuits `calendarTracks` name (every shipped real
 * calendar), with their `aliases`. Jeddah or Long Beach are no road to drive
 * on, whatever their author tagged: the level is not asked of them. */
export function recognizedCircuits(
  calendarTracks: readonly string[],
  aliases: Readonly<Record<string, readonly string[]>> = {},
): Recognized {
  const wants = [...new Set(calendarTracks)].flatMap((t) => [t, ...(aliases[t] ?? [])]);
  return (m) =>
    [m.display_name ?? "", m.id_interne.replace(/^ks_/, "")].some((n) => wants.some((w) => sameTrackName(n, w)));
}

/** A track goes with the discipline: an accepted category, none that rules
 * the whole track out, no excluded word in its name. Drift and drag only
 * name a layout: they neither accept nor rule out. The minimum level is not
 * asked of a street track, nor of a circuit of a shipped real calendar
 * (`recognized`). */
export function trackFits(
  m: Pick<ModCard, "id_interne" | "display_name" | "categories"> &
    Partial<Pick<ModCard, "track_level">>,
  fit: Fit,
  fits: Fits,
  recognized?: Recognized,
): boolean {
  if (saysAny(`${m.display_name ?? ""} ${m.id_interne}`, fits.excluded_words))
    return false;
  if (m.categories.some((c) => fits.excluded_track_categories.includes(c)))
    return false;
  if (!m.categories.some((c) => fit.tracks.includes(c))) return false;
  // The level is asked of a circuit: a street track is graded on a length a
  // road does not have, and a track the library cannot grade stays.
  const level = m.track_level ?? null;
  if (fit.min_track_level && level && !m.categories.includes("#street") && !recognized?.(m))
    return trackLevelRank(level) <= trackLevelRank(fit.min_track_level);
  return true;
}

/** A track's layout the wizard may propose: its main one among those whose
 * name holds no excluded word; `false` when none is left. */
export function acceptedLayout(
  m: Pick<ModCard, "layouts" | "layout_facts">,
  fits: Fits,
): string | null | false {
  const ok = m.layouts.filter((l) => !saysAny(l, fits.excluded_words));
  if (ok.length === 0) return false;
  return preferredLayout(ok, m.layout_facts);
}

/** The car facts the matching reads. */
type CarFacts = Pick<ModCard, "id_interne" | "year" | "class_id"> & { class_deduced?: boolean };

/** A car goes with the discipline: its class, as the library gives it, is one
 * the discipline takes (SPEC-classes.md §7). */
export function carFits(car: CarFacts, fit: Fit): boolean {
  const proven = provenClassOf(car);
  return proven != null && fit.classes.includes(proven);
}

const yearGap = (year: number | null, season: number | null) =>
  year === null || season === null ? Infinity : Math.abs(year - season);

/** The cars that go with the discipline, the closest to the season's year
 * first, the undated last. `also` adds cars the discipline's fit leaves out:
 * a season's other classes (the GT3s of an endurance grid). */
export function seasonCars<T extends CarFacts>(
  cars: T[],
  fit: Fit,
  season: number | null,
  also: (car: T) => boolean = () => false,
): T[] {
  return cars
    .filter((c) => also(c) || carFits(c, fit))
    .sort((a, b) => yearGap(a.year, season) - yearGap(b.year, season));
}

/** The cars of the discipline's own families that race in another category —
 * the F2s beside a Grand Prix —, those of the era or, `allEras`, all of them,
 * the closest to the season's year first (CHAMP§14.1bis). */
export function otherCategories<T extends CarFacts & Pick<ModCard, "class_family">>(
  cars: T[],
  fit: Fit,
  season: number | null,
  familiesOf: (car: T) => string[],
  allEras: boolean,
): string[] {
  const own = new Set(cars.filter((c) => carFits(c, fit)).map((c) => c.class_family));
  return (allEras ? seasonCars : eraCars)(cars, fit, season, (c) => familiesOf(c).some((f) => own.has(f)))
    .filter((c) => !carFits(c, fit))
    .map((c) => c.id_interne);
}

/** The ids of a ruleset's suggested cars that are installed, in the order the
 * ruleset lists them: they come before any car the discipline's fit finds. */
export function installedSuggested(
  suggested: readonly { ids: readonly string[] }[],
  cars: readonly Pick<ModCard, "id_interne">[],
): string[] {
  return suggested.flatMap((s) => s.ids).filter((id) => cars.some((m) => m.id_interne === id));
}

/** A track's year when more than `ERA_YEARS` from the season's, the same
 * warning as the season's validation (CHAMP§13); `null` when within, or
 * when either has no year. */
export function outOfEra(track: Pick<ModCard, "year"> | null, season: number | null): number | null {
  const year = track?.year ?? null;
  return year !== null && season !== null && Math.abs(year - season) > ERA_YEARS ? year : null;
}

/** Cars oldest first, the undated last, each year by name: the car
 * picker's order (CHAMP§14.1bis). */
export function chronological<T extends Pick<ModCard, "year" | "display_name" | "id_interne">>(cars: T[]): T[] {
  const name = (c: T) => c.display_name ?? c.id_interne;
  return [...cars].sort(
    (a, b) => (a.year ?? Infinity) - (b.year ?? Infinity) || name(a).localeCompare(name(b)),
  );
}

/** How far from the season a car of its era may be. */
export const ERA_YEARS = 10;

/** The season's cars of its era: of its year or of the `ERA_YEARS` before,
 * never a later one, which had not raced yet; an undated car too, last, as
 * nothing says it is of another era (many period mods carry no year); all of
 * them for a season without a year. */
export function eraCars<T extends CarFacts>(
  cars: T[],
  fit: Fit,
  season: number | null,
  also?: (car: T) => boolean,
): T[] {
  return seasonCars(cars, fit, season, also).filter((c) => ofEra(c.year, season));
}

/** Of the season's era: its year or the `ERA_YEARS` before; undated, or a
 * season without a year, too. */
export const ofEra = (year: number | null, season: number | null) =>
  season === null || year === null || (year <= season && season - year <= ERA_YEARS);

/** The years « same era » may be set within: `ERA_YEARS` on each side of the
 * season, none still to come, or for a season without a year the years of
 * `cars`; `null` when no car is dated there, or all of a single year. */
export function eraSpan(
  cars: readonly Pick<ModCard, "year">[],
  season: number | null,
  thisYear: number,
): [number, number] | null {
  if (season === null) {
    const years = poolYears(cars);
    return years && years[0] < years[1] ? years : null;
  }
  const from = season - ERA_YEARS;
  const to = Math.max(season, Math.min(season + ERA_YEARS, thisYear));
  return cars.some((c) => c.year !== null && c.year >= from && c.year <= to) ? [from, to] : null;
}

/** Of the years asked for, both included. An undated car is in as long as
 * they hold the whole `era`: nothing says it belongs to a part of it
 * (CHAMP§14.1bis). `null`: every year. */
export function withinYears(year: number | null, years: [number, number] | null, era: [number, number] | null): boolean {
  if (!years || !era) return true;
  if (year === null) return years[0] <= era[0] && years[1] >= era[1];
  return year >= years[0] && year <= years[1];
}

/** Where the opponents are drawn from in the wizard, in the order offered. */
export const POOL_CHOICES = [
  "suggested",
  "same_car",
  "era",
  "family",
  "category",
  "manual",
] as const;
export type PoolChoice = (typeof POOL_CHOICES)[number];

/** The choices a default or a repair may take: never by hand. */
const DRAWN = POOL_CHOICES.filter((p) => p !== "manual");

/** The places a pool fills without showing a livery twice: every livery of
 * its cars, one for a car that lists none, the player's own set aside from
 * their car's (CHAMP§14.1bis). A pool that has a car fills at least one. */
export function poolPlaces(pool: string[], liveries: Readonly<Record<string, number>>, playerCar: string): number {
  if (!pool.length) return 0;
  const of = (id: string) => (id === playerCar ? (liveries[id] ?? 1) - 1 : Math.max(1, liveries[id] ?? 1));
  return Math.max(1, pool.reduce((n, id) => n + Math.max(0, of(id)), 0));
}

/** `ids` with the cars closest to the season's year first, the undated last;
 * as they are for a season without a year. */
export function closestYearFirst(
  ids: string[],
  yearOf: (id: string) => number | null | undefined,
  season: number | null,
): string[] {
  if (season === null) return ids;
  const gap = (id: string) => {
    const y = yearOf(id);
    return y == null ? Number.MAX_SAFE_INTEGER : Math.abs(y - season);
  };
  return [...ids].sort((a, b) => gap(a) - gap(b));
}

/** The default choice, `found` being what each fills (`poolPlaces`): the first that fills the places, else the one that
 * finds the most (CHAMP§14.1bis). */
export function defaultPool(
  found: Record<PoolChoice, number>,
  places: number,
): PoolChoice {
  return (
    DRAWN.find((p) => found[p] >= places) ??
    DRAWN.reduce((best, p) => (found[p] > found[best] ? p : best))
  );
}

/** The choice offered to repair one too short: the first that fills the
 * places; `null` when the chosen one does, or none does. */
export function repairPool(
  chosen: PoolChoice,
  found: Record<PoolChoice, number>,
  places: number,
): { choice: PoolChoice; found: number } | null {
  if (found[chosen] >= places) return null;
  const p = DRAWN.find((x) => x !== chosen && found[x] >= places);
  return p ? { choice: p, found: found[p] } : null;
}

/** A livery as the same-car field reads it. */
export interface LiveryFacts {
  id: string;
  /** The team its `ui_skin.json` declares. */
  team: string | null;
}

/** A livery's team: the one it declares, else its folder name without its
 * numbers and its leading ordering letter (`a_33_Red_Bull_Racing_Honda_RB16B` → « Red
 * Bull Racing Honda RB16B »); `null` when nothing is left. */
export function liveryTeam(l: LiveryFacts): string | null {
  if (l.team?.trim()) return l.team.trim();
  const words = l.id
    .split(/[_\s]+/)
    .map((w) => w.replace(/^-+|-+$/g, ""))
    .filter((w) => w && !/^\d+$/.test(w));
  // A single letter before the name only orders the folders (`a_33_…`).
  while (words.length && words[0].length === 1) words.shift();
  return words.length
    ? words.map((w) => w[0].toUpperCase() + w.slice(1)).join(" ")
    : null;
}

/** The same car's liveries in the order the field takes them, each once
 * (CHAMP§14.1bis): the player's first, with its team; then the teams of
 * `perTeam` liveries, in folder order from the player's, wrapping round;
 * then the others. A team's liveries follow each other. */
export function liveryOrder(
  liveries: LiveryFacts[],
  perTeam: number,
  player: string | null = null,
): string[] {
  const size = Math.max(1, perTeam);
  const groups = new Map<string, string[]>();
  for (const l of liveries) {
    const key = liveryTeam(l) ?? `#${l.id}`;
    groups.set(key, [...(groups.get(key) ?? []), l.id]);
  }
  // The teams of the field, `size` liveries each, in folder order.
  const teams: string[][] = [];
  const rest: string[] = [];
  for (const ids of groups.values()) {
    const whole = ids.length - (ids.length % size);
    for (let i = 0; i < whole; i += size) teams.push(ids.slice(i, i + size));
    rest.push(...ids.slice(whole));
  }
  // Loose liveries in folder order, as listed.
  const at = new Map(liveries.map((l, i) => [l.id, i]));
  rest.sort((a, b) => at.get(a)! - at.get(b)!);
  // The player's livery first: its team, then the teams after it.
  const mine =
    player === null ? -1 : teams.findIndex((tm) => tm.includes(player));
  const ordered =
    mine < 0 ? teams : [...teams.slice(mine), ...teams.slice(0, mine)];
  const flat = [...ordered.flat(), ...rest];
  return player !== null && flat.includes(player)
    ? [player, ...flat.filter((id) => id !== player)]
    : flat;
}

/** The name of a team made of these liveries: their team when they share
 * one, else `null`. */
export function teamNameOf(
  ids: string[],
  liveries: LiveryFacts[],
): string | null {
  const names = new Set(
    ids
      .map((id) => liveries.find((l) => l.id === id))
      .map((l) => (l ? liveryTeam(l) : null)),
  );
  const [only] = names;
  return names.size === 1 ? only : null;
}

/** A pool that fills fewer places (`poolPlaces`) than the field has, said
 * before creation: an empty one leaves the player alone, a short one repeats
 * its liveries. */
export function fieldShortfall(
  found: number,
  places: number,
): { kind: "empty" | "repeats"; found: number; places: number } | null {
  if (places <= 0 || found >= places) return null;
  return { kind: found === 0 ? "empty" : "repeats", found, places };
}

/** `n` rounds: the real calendar spread over its season, each on its
 * installed track or on another one not used yet; without a real calendar,
 * the installed tracks closest to the season's year. */
export function plannedCalendar(
  real: RealRound[],
  tracks: ModCard[],
  n: number,
  season: number | null,
  accept?: { fit: Fit; fits: Fits; recognized?: Recognized },
  aliases: Readonly<Record<string, readonly string[]>> = {},
): PlannedRound[] {
  // With the discipline's table, only its tracks on an accepted layout; too
  // few gives fewer rounds, never a track that does not go (CHAMP§14.1bis).
  const layoutOf = (m: ModCard): string | null => {
    const l = accept ? acceptedLayout(m, accept.fits) : mainLayout(m);
    return l === false ? null : l;
  };
  const sorted = calendarCandidates(tracks, season, accept);
  if (real.length === 0) {
    return sorted.slice(0, n).map((m) => ({
      track: m,
      layout: layoutOf(m),
      real: null,
      status: "installed",
    }));
  }
  const picked = spreadPick(real, n);
  const found = picked.map((r) => {
    const m = matchTrack(r, tracks, season, aliases);
    if (!m || !accept || (r.layout && m.exact)) return m;
    const l = acceptedLayout(m.track, accept.fits);
    return l === false ? null : { ...m, layout: l };
  });
  const used = new Set(found.flatMap((f) => (f ? [f.track.id_interne] : [])));
  return picked.map((r, i) => {
    const f = found[i];
    if (f)
      return { track: f.track, layout: f.layout, real: r, status: f.exact ? "installed" : "replacement" };
    const stand =
      sorted.find((m) => !used.has(m.id_interne)) ??
      (accept ? null : (sorted[0] ?? null));
    if (!stand)
      return { track: null, layout: null, real: r, status: "missing" };
    used.add(stand.id_interne);
    return {
      track: stand,
      layout: layoutOf(stand),
      real: r,
      status: "replacement",
    };
  });
}

/** The tracks a round may run on (CHAMP§14.1bis): with the discipline's
 * table, only its tracks on an accepted layout; the closest to the season's
 * year first, those of no year last. */
export function calendarCandidates(
  tracks: ModCard[],
  season: number | null,
  accept?: { fit: Fit; fits: Fits; recognized?: Recognized },
): ModCard[] {
  const candidates = accept
    ? tracks.filter((m) => trackFits(m, accept.fit, accept.fits, accept.recognized) && acceptedLayout(m, accept.fits) !== false)
    : tracks;
  return byYear(candidates, season);
}

/** A track offered to a round, and why. */
export interface RoundSuggestion {
  track: ModCard;
  why: "inCalendar" | "sameCountry" | "era" | "fits";
}

/** The tracks offered in place of round `index` (CHAMP§14.1bis): the
 * calendar's own filter, those matching `query` by name, the ones not in
 * the calendar yet first, those of the round's country before the others. */
export function roundSuggestions(
  candidates: ModCard[],
  rounds: readonly Pick<PlannedRound, "track">[],
  index: number,
  season: number | null,
  query: string,
  limit = 6,
): RoundSuggestion[] {
  const q = norm(query.trim());
  const used = new Set(rounds.flatMap((r, i) => (i !== index && r.track ? [r.track.id_interne] : [])));
  const country = rounds[index]?.track?.country ?? null;
  const why = (m: ModCard): RoundSuggestion["why"] =>
    used.has(m.id_interne)
      ? "inCalendar"
      : country && m.country === country
        ? "sameCountry"
        : season !== null && m.year !== null && Math.abs(m.year - season) <= ERA_YEARS
          ? "era"
          : "fits";
  const rank = { sameCountry: 0, era: 1, fits: 2, inCalendar: 3 } as const;
  return candidates
    .filter((m) => m.id_interne !== rounds[index]?.track?.id_interne)
    .filter((m) => !q || norm(`${m.display_name ?? ""} ${m.id_interne}`).includes(q))
    .map((m) => ({ track: m, why: why(m) }))
    .sort((a, b) => rank[a.why] - rank[b.why])
    .slice(0, limit);
}

/** Round `index` on another track (CHAMP§14.1bis): it keeps its date and
 * the real round it stands for, said « in place of » unless it is that
 * very track - on the layout the source names when it has it. */
export function replaceRound(
  rounds: PlannedRound[],
  index: number,
  track: ModCard,
  layout: string | null,
): PlannedRound[] {
  return rounds.map((r, i) => {
    if (i !== index) return r;
    if (!r.real) return { ...r, track, layout, status: "installed", byHand: true };
    const own = r.real.layout ? realLayout(track, r.real.layout) : layout;
    const same = sameTrackName(r.real.track, track.display_name ?? track.id_interne) && own !== undefined;
    return { ...r, track, layout: same ? (own ?? null) : layout, status: same ? "installed" : "replacement", byHand: true };
  });
}

/** The real round a round stands for, as « in place of » names it: its
 * circuit and the layout the source gives. */
export const realName = (r: RealRound): string => (r.layout ? `${r.track} ${r.layout}` : r.track);

/** The rounds changed by hand, seen again against a library that has
 * changed (CHAMP§14.1bis): a real round still waiting for its track — missing,
 * or stood in for by the wizard — takes it once `proposed` finds it
 * installed; a track picked by hand and a round added by hand stay. */
export function refreshRounds(edited: PlannedRound[], proposed: PlannedRound[]): PlannedRound[] {
  const key = (r: RealRound) => `${r.track}|${r.date}`;
  const found = new Map(
    proposed.flatMap((p) => (p.real && p.status === "installed" ? [[key(p.real), p] as const] : [])),
  );
  return edited.map((r) => {
    if (!r.real || r.byHand || r.status === "installed") return r;
    const p = found.get(key(r.real));
    return p ? { ...p, date: r.date } : r;
  });
}

/** A round's date: its own, else its real round's. */
export const roundDate = (r: Pick<PlannedRound, "date" | "real">): string | null => r.date ?? r.real?.date ?? null;

/** `YYYY-MM-DD` plus `days`. */
function addDays(date: string, days: number): string {
  const d = new Date(`${date}T00:00:00Z`);
  d.setUTCDate(d.getUTCDate() + days);
  return d.toISOString().slice(0, 10);
}

/** The calendar with a round added at its end, of no track yet, dated at
 * the season's cadence after the last dated round; undated when none is. */
export function addPlannedRound(rounds: PlannedRound[], cadenceDays: number): PlannedRound[] {
  const last = [...rounds].reverse().map(roundDate).find((d) => d !== null) ?? null;
  return [
    ...rounds,
    { track: null, layout: null, real: null, status: "missing", date: last ? addDays(last, cadenceDays) : null },
  ];
}

/** The rounds' race lengths in a line (« 6 h ×5, 1 812 km, 24 h »): each
 * length once, in the order it first comes, with how many rounds run it. */
export function lengthsRecap(lengths: readonly string[]): string {
  const counted = new Map<string, number>();
  for (const l of lengths) counted.set(l, (counted.get(l) ?? 0) + 1);
  return [...counted].map(([l, n]) => (n > 1 ? `${l} ×${n}` : l)).join(", ");
}

/** The three calendar lengths offered: short, half the season, all of it. */
export function roundCounts(full: number): {
  short: number;
  half: number;
  full: number;
} {
  return {
    short: Math.max(1, Math.round(full / 4)),
    half: Math.max(1, Math.round(full / 2)),
    full,
  };
}

/** The cars dealt over the categories by count (CHAMP§7): the player in
 * theirs, the others in order until each count is met. */
export function dealByCounts(
  entries: Entry[],
  categories: DriverCategory[],
  counts: Record<string, number>,
  player: string | null,
): void {
  if (categories.length === 0) return;
  const left = { ...counts };
  for (const e of entries.filter((x) => x.is_player)) {
    const k = categories.find((c) => c.id === player) ?? categories[0];
    setCategory(e, k);
    left[k.id] = (left[k.id] ?? 0) - 1;
  }
  for (const e of entries.filter((x) => !x.is_player)) {
    const k =
      categories.find((c) => (left[c.id] ?? 0) > 0) ??
      categories[categories.length - 1];
    setCategory(e, k);
    left[k.id] = (left[k.id] ?? 0) - 1;
  }
}

/** The lap a race distance is counted in when the track's length is not
 * known: the estimated lap at the estimated speed. */
export const ESTIMATED_LAP_METRES =
  (ESTIMATED_KMH * 1000 * ESTIMATED_LAP_MINUTES) / 60;

/** A layout's lap and the cars it can start, `null` when it says none. With no
 * such layout, the places are the first one's, as the season's check reads
 * them. */
export function layoutFacts(
  layouts: (Pick<LayoutItem, "id" | "length" | "pit_boxes"> & Partial<Pick<LayoutItem, "name">>)[],
  layout: string | null,
): { metres: number; pitBoxes: number | null; name: string | null } {
  const exact = layouts.find((x) => x.id === (layout ?? ""));
  return {
    metres: trackMetres(exact?.length) ?? ESTIMATED_LAP_METRES,
    pitBoxes: (exact ?? layouts[0])?.pit_boxes ?? null,
    name: exact?.name ?? null,
  };
}

export interface SeasonBand {
  /** The era or series: a ruleset's variant, else its era; `today` for the
   * band of today's rulesets. */
  key: string;
  from: number;
  to: number;
  /** Its seasons' rulesets, by year; those of a period's band are its real ones. */
  seasons: { year: number; id: string }[];
  /** A ruleset over several years (`years`): a full band. Real seasons of
   * its period may sit in it (`seasons`); with none, it is picked whole. */
  whole: string | null;
  /** Today's rulesets, those of no year: only on the last band, `today`. */
  today: string[];
}

/** The key of the band of today's rulesets. */
export const TODAY_BAND = "today";

/** A discipline's rulesets as bands on the frieze (CHAMP§14.1bis): one per era
 * or series and one per ruleset over several years, in order of their first
 * year, then one for all the rulesets of no year, last, when there are any.
 * A real season that shares the variant of a ruleset over several years is
 * one of that period's: its mark sits in the period's band. */
export function seasonBands(
  rulesets: readonly Pick<Ruleset, "id" | "season" | "variant" | "era" | "years">[],
): SeasonBand[] {
  const byKey = new Map<string, SeasonBand>();
  const periods = new Map<string, SeasonBand>();
  const today: string[] = [];
  for (const r of rulesets) {
    if (r.season == null && r.years) {
      const band: SeasonBand = {
        key: r.variant ?? r.id,
        from: r.years[0],
        to: r.years[1],
        seasons: [],
        whole: r.id,
        today: [],
      };
      byKey.set(`whole:${r.id}`, band);
      periods.set(band.key, band);
    }
  }
  for (const r of rulesets) {
    if (r.season == null) {
      if (!r.years) today.push(r.id);
      continue;
    }
    const key = r.variant ?? r.era ?? "";
    const band = periods.get(key) ??
      byKey.get(key) ?? {
        key,
        from: r.season,
        to: r.season,
        seasons: [],
        whole: null,
        today: [],
      };
    band.from = Math.min(band.from, r.season);
    band.to = Math.max(band.to, r.season);
    band.seasons.push({ year: r.season, id: r.id });
    if (!periods.has(key)) byKey.set(key, band);
  }
  const bands = [...byKey.values()].sort((a, b) => a.from - b.from);
  for (const b of bands) b.seasons.sort((x, y) => x.year - y.year);
  if (today.length) {
    const last = bands[bands.length - 1]?.to ?? 0;
    bands.push({ key: TODAY_BAND, from: last, to: last, seasons: [], whole: null, today });
  }
  return bands;
}

/** The frieze's compressed time (CHAMP§14.1bis), in years: an era is never
 * narrower than this, so a lone season stays a band one can click. */
const ERA_MIN_YEARS = 4;
/** A hole longer than this between two eras becomes a break… */
const HOLE_MAX_YEARS = 3;
/** …of this fixed width, whatever its length. */
const BREAK_YEARS = 2;
/** Today's band: a small space before it, no break, and wider than a lone
 * season. */
const TODAY_GAP_YEARS = 1;
const TODAY_YEARS = 6;

const bandYears = (b: Pick<SeasonBand, "from" | "to" | "today">) =>
  b.today.length ? TODAY_YEARS : Math.max(ERA_MIN_YEARS, b.to - b.from + 1);

export interface FriezeLayout {
  /** Each band's place, in percent of the frieze, in the bands' order. */
  slots: { left: number; width: number }[];
  /** The holes of more than three years, each drawn as a fixed-width break
   * that says how long it is. */
  breaks: { left: number; width: number; years: number }[];
}

/** The bands laid one after the other (CHAMP§14.1bis): each as wide as its
 * years, never less than four; a hole of three years or less keeps its true
 * width, a longer one is a two-year break. Two bands that overlap in years sit
 * side by side: the frieze has a single row. */
export function friezeLayout(bands: readonly Pick<SeasonBand, "from" | "to" | "today">[]): FriezeLayout {
  const slots: { at: number; w: number }[] = [];
  const breaks: { at: number; w: number; years: number }[] = [];
  let total = 0;
  let lastTo: number | null = null;
  for (const b of bands) {
    if (b.today.length) {
      if (slots.length) total += TODAY_GAP_YEARS;
    } else if (lastTo !== null) {
      const hole = b.from - lastTo - 1;
      if (hole > HOLE_MAX_YEARS) {
        breaks.push({ at: total, w: BREAK_YEARS, years: hole });
        total += BREAK_YEARS;
      } else if (hole > 0) total += hole;
    }
    const w = bandYears(b);
    slots.push({ at: total, w });
    total += w;
    if (!b.today.length) lastTo = Math.max(lastTo ?? b.to, b.to);
  }
  const pct = (u: number) => (total ? (u / total) * 100 : 0);
  return {
    slots: slots.map((s) => ({ left: pct(s.at), width: pct(s.w) })),
    breaks: breaks.map((x) => ({ left: pct(x.at), width: pct(x.w), years: x.years })),
  };
}

/** Where a season sits in its band, in percent of the band: its years
 * centred when the band is wider than they are. */
export function seasonAt(band: Pick<SeasonBand, "from" | "to" | "today">, year: number): number {
  const w = bandYears(band);
  return (((w - (band.to - band.from + 1)) / 2 + (year - band.from) + 0.5) / w) * 100;
}

/** The ruleset picking a band picks: its most recent real season, else the
 * ruleset over several years that is the band, else its last season; today's
 * band, its first ruleset. */
export function bandPick(
  band: Pick<SeasonBand, "seasons" | "whole" | "today">,
  isReal: (id: string) => boolean,
): string | null {
  if (band.today.length) return band.today[0];
  const real = band.seasons.filter((s) => isReal(s.id));
  if (real.length) return real[real.length - 1].id;
  return band.whole ?? band.seasons[band.seasons.length - 1]?.id ?? null;
}

/** The ruleset picking a discipline picks: its most recent real season, else
 * its most recent one, else its first format. */
export function disciplinePick<T extends Pick<Ruleset, "season" | "real">>(rulesets: readonly T[]): T | null {
  const latest = [...rulesets].sort((a, b) => (b.season ?? -1) - (a.season ?? -1));
  return latest.find((r) => r.season != null && r.real) ?? latest[0] ?? null;
}

/** The driver categories' bands moved by `shift` together (CHAMP§14.1bis):
 * each keeps its gap to the others, within the game's range of AI levels. */
export function shiftedBands(categories: DriverCategory[], shift: number): DriverCategory[] {
  const clamp = (n: number) => Math.max(AI_LEVEL_MIN, Math.min(AI_LEVEL_MAX, n));
  return categories.map((c) => ({ ...c, ai_level: [clamp(c.ai_level[0] + shift), clamp(c.ai_level[1] + shift)] }));
}

/** The word of an AI level, from beginner to very fast. */
export function levelWord(level: number): "beginner" | "intermediate" | "confirmed" | "veryFast" {
  return level < 82 ? "beginner" : level < 89 ? "intermediate" : level < 95 ? "confirmed" : "veryFast";
}

/** The word of an aggression: careful, normal or combative. */
export function aggressionWord(aggression: number): "careful" | "normal" | "combative" {
  return aggression < 34 ? "careful" : aggression < 67 ? "normal" : "combative";
}

/** The years a pool's cars span, `null` when none is dated. */
export function poolYears(cars: readonly Pick<ModCard, "year">[]): [number, number] | null {
  const years = cars.flatMap((m) => (m.year ? [m.year] : []));
  return years.length ? [Math.min(...years), Math.max(...years)] : null;
}
