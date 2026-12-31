// The championships' bridge to the backend (CHAMP§): the types as Rust sends
// them (`pitbox-championship`), and one typed call per command.
import { invoke } from "@tauri-apps/api/core";
import type { RaceSetup } from "$lib/launch/launch";
import { listLibrary, type ModCard } from "$lib/library/library";
import type { SessionSpan, WeatherArchive, WeatherCondition, WeatherPlanIssue, WeatherSlot } from "$lib/weather/weather";

/** The installed tracks a round can run on, by name. */
export async function installedTracks(): Promise<ModCard[]> {
  return (await listLibrary())
    .filter((m) => m.kind === "Track")
    .sort((a, b) => (a.display_name ?? a.id_interne).localeCompare(b.display_name ?? b.id_interne));
}

export type ChampionshipState = "draft" | "active" | "finished";
export type SessionKind =
  | "practice"
  | "qualifying"
  | "qualifying_by_exit"
  /** One lap alone, one car after the other (DISC§13.2). */
  | "one_lap_qualifying"
  | "race"
  | "sprint_race";
export type Template =
  | "grand_prix"
  | "grand_prix_three_practices"
  | "grand_prix_two_qualifying"
  | "grand_prix_race_apart"
  | "grand_prix_knockout"
  | "grand_prix_one_lap"
  | "grand_prix_one_lap_single"
  | "sprint"
  | "modern_sprint"
  | "race_only"
  | "endurance"
  | "endurance_by_driver"
  | "oval"
  | "one_make_double"
  | "one_make_double_two_practices"
  | "one_make_reverse_grid"
  | "touring_two_races"
  | "touring_sprint_feature"
  | "sprint_feature_top10"
  | "sprint_feature_top12"
  | "feature_sprint_top8"
  | "three_races_reversed"
  | "regional_two_races"
  | "regional_three_races"
  | "formula_four_three_races"
  | "heats_and_final"
  | "touring_two_stage"
  | "oval_heats_and_final"
  | "karting_international"
  | "karting_monotype";

/** How an AI teammate of the player's car qualifies (DISC§11.3). */
export type TeammateQualifying = "simulated" | "driven";

/** Share `heat` of `of` of the cars through, in turn (DISC§18.2). */
export type HeatPart = { heat: number; of: number };
export type GridRule =
  | { type: "qualifying" }
  | { type: "best_of_qualifying" }
  /** The average of the round's qualifying sessions, one per driver (DISC§11.3). */
  | { type: "average_of_qualifying" }
  /** The latest qualifying, each car class behind the one before (DISC§12.2). */
  | { type: "by_class" }
  /** The classification of one earlier session of the round, by its rank. */
  | { type: "session_result"; session: number }
  | { type: "standings" }
  | { type: "reverse_standings" }
  | { type: "reverse_top_of_previous_race"; n: number }
  /** The first `n` of one earlier session of the round, by its rank,
   * reversed: a qualifying or a race (DISC§14.2). */
  | { type: "reverse_top_of_session"; session: number; n: number }
  /** Each car's second best lap of the latest qualifying (DISC§14.3). */
  | { type: "second_best_qualifying_lap" }
  /** Heat `heat` of `of`: its group only, the others not sent (DISC§14.4);
   * with `against`, a second group meets it (DISC§18.1). */
  | { type: "heat"; heat: number; of: number; against?: number | null }
  /** The first `qualified` of the heats' classification (DISC§14.4, DISC§18.2);
   * with `part`, one share of them in turn (a super heat, a prefinal); then
   * the repechage's first `repechage` behind. */
  | { type: "heats_final"; qualified: number; part?: HeatPart | null; repechage?: number }
  /** The cars a final on the first `qualified` of each prefinal leaves out (DISC§18.3). */
  | { type: "repechage"; qualified: number }
  /** The prefinals' first `qualified` each, alternately, then the repechage's
   * first `repechage` (DISC§18.3). */
  | { type: "prefinals_final"; qualified: number; repechage: number }
  /** The same, the number drawn between the bounds (DISC§10.2). */
  | { type: "reverse_drawn_top_of_previous_race"; min: number; max: number }
  | { type: "previous_race_order" }
  /** The first `top` places by the one-lap qualifying, the rest by the finish
   * of the qualifying race (DISC§13). */
  | { type: "two_stage_qualifying"; top: number }
  /** The qualifying from place `top + 1`: the first sit the race out, the
   * player always runs, behind (DISC§13.3). */
  | { type: "qualifying_after_top"; top: number }
  /** Knockout qualifying: Q1, Q2, Q3, each run by the fastest of the one
   * before, the `last` fastest in the final stage (DISC§9.4). */
  | { type: "knockout"; last: number }
  | { type: "random" }
  | { type: "fixed"; entry_ids: string[] }
  /** The fewest points of the round's earlier races first (DISC§16.1). */
  | { type: "reverse_round_points" }
  /** The grid of an earlier race of the round, reversed (DISC§16.1). */
  | { type: "reverse_grid_of"; session: number };

export type WeatherChoice =
  | { type: "simple"; weather: string }
  | { type: "plan"; id: string; name: string }
  /** The real weather of the round's track and date (CHAMP§5.5). */
  | { type: "real" };

export interface SeasonConditions {
  practice_min: number;
  qualifying_min: number;
  race_laps: number;
  weather: WeatherChoice;
  time_hours: number;
  ambient_c: number | null;
  road_c: number | null;
  track_state: unknown | null;
  time_multiplier: number | null;
  /** How long the weather runs when a race has no known length (METEO§2.2). */
  weather_minutes?: number | null;
  /** Tyre wear and fuel consumption follow the time multiplier (SESSION§3.3). */
  wear_follows_time?: boolean | null;
  /** The simulation's rates in percent and the tyre blankets (CHAMP§5.3);
   * `null`: the player's own, from the session screen. */
  damage?: number | null;
  fuel_rate?: number | null;
  tyre_wear?: number | null;
  tyre_blankets?: boolean | null;
}

/** What a round or a day of its weekend overrides; an absent field is
 * inherited. */
export type ConditionOverrides = Partial<{
  practice_min: number;
  qualifying_min: number;
  race_laps: number;
  weather: WeatherChoice;
  time_hours: number;
  ambient_c: number;
  road_c: number;
  track_state: unknown;
  time_multiplier: number;
  weather_minutes: number;
  wear_follows_time: boolean;
  damage: number;
  fuel_rate: number;
  tyre_wear: number;
  tyre_blankets: boolean;
}>;

/** A template's usual hour, the one the real season's source gives, or one
 * from a single source that does not say whether it is the scheduled hour. */
export type Placed = "typical" | "sourced" | "unconfirmed";

export interface Session {
  kind: SessionKind;
  /** Minutes, or laps for a race; `null` inherits. */
  duration: number | null;
  grid: GridRule | null;
  /** Days from the round's date, 0 or less (CHAMP§6.3); `null`: the
   * weekend's default, else the previous session's. */
  day?: number | null;
  /** A start of its own, clock hours: the game restarts there (CHAMP§6). */
  start_hours?: number | null;
  /** Where that day and start come from when nobody typed them; they then
   * apply only while the season spreads its weekend (CHAMP§6.3). */
  placed?: Placed | null;
  /** A qualifying classified in this many groups (DISC§14.3). */
  groups?: number | null;
}

export interface SeasonSettings {
  format: Session[];
  /** The format's days and times apply (CHAMP§6.3); off, everything is
   * chained on race day. */
  spread: boolean;
  conditions: SeasonConditions;
  grid: GridRule;
  reverse_second_race_only: boolean;
  carry_grid_penalties: boolean;
  /** The 107 % rule at the grids Pit Box builds (DISC§9.3). */
  rule_107: boolean;
  ai_level: number;
  ai_spread: number;
  aggression: number;
  aggression_spread: number;
  /** The season's music (`championship/music.ts`), opaque to the backend. */
  music: unknown | null;
  /** The first round's date, `YYYY-MM-DD` (CHAMP§5.6); `null`: the second
   * Sunday of March of the year the library dates the season by. */
  first_date?: string | null;
  /** Days between two rounds a date is given to (CHAMP§5.6). */
  cadence_days?: number;
  /** How an AI teammate of the player's car qualifies (DISC§11.3). */
  teammate_qualifying?: TeammateQualifying;
  /** How far the driver categories' bands are moved from the ruleset's
   * (CHAMP§14.1bis); absent in a season saved before it: 0. The season's
   * view carries its ruleset with the bands already moved. */
  category_shift?: number;
}

export interface Round {
  id: string;
  track_id: string;
  track_layout: string | null;
  /** `YYYY-MM-DD` once saved: every round has one, and the rounds are in its
   * order (CHAMP§5.6). `null` only for a round just added, dated on save. */
  date: string | null;
  /** A date written as free text by an older version or a proposed draft,
   * shown beside the date (CHAMP§5.5). */
  date_note?: string | null;
  /** The date the real season ran it (CHAMP§5.6); absent: of no real season,
   * or saved before it was kept. */
  real_date?: string | null;
  name: string | null;
  overrides: ConditionOverrides;
  /** Decimal: a u64 does not survive a JS number (METEO§5.5). */
  weather_seed: string;
  /** The real weather read for the round's track and date, kept (CHAMP§5.5). */
  real_weather: WeatherArchive | null;
  format_overridden: boolean;
  /** What a day of the weekend overrides, by its offset from the date. */
  days: Record<string, ConditionOverrides>;
  /** The ruleset's event the round runs: its scale and its points on the way (DISC§4.5). */
  event?: string | null;
  /** The season's `teammate_qualifying` for this round; null: the season's. */
  teammate_qualifying?: TeammateQualifying | null;
  /** How many times the round counts its points, in place of the
   * ruleset's last-round factor (DISC§14.2); null: as usual. */
  points_factor?: number | null;
  sessions: Session[];
}

export type HandField = "ballast" | "restrictor" | "car" | "skin" | "name";

export interface Entry {
  id: string;
  is_player: boolean;
  driver_name: string;
  nationality: string | null;
  car_id: string;
  skin: string | null;
  team_id: string | null;
  ballast: number;
  restrictor: number;
  ai_level: number | null;
  aggression: number | null;
  hand_edited: HandField[];
  /** Set by hand; else deduced from the car (CHAMP§7.3). */
  car_class: string | null;
  category: string | null;
  /** Its teammates, after its own driver (CHAMP§7.4). */
  crew: CrewMember[];
  /** Races, scores nothing, its points pass to the next car (DISC§4.7). */
  guest?: boolean;
}

/** A teammate of a crew (CHAMP§7.4); `ai_level` null: the entry's own. */
export interface CrewMember {
  name: string;
  ai_level: number | null;
  human: boolean;
}

/** A car class a ruleset declares (CHAMP§7.3). */
export interface CarClass {
  id: string;
  name?: string;
  /** Ids of the catalogue's classes it takes (a shipped class); `tags` then
   * only refine (C2 among the Group C cars). */
  classes?: string[];
  years?: [number, number] | null;
  tags: string[];
  families: string[];
  /** The category of the driver who qualifies the car (DISC§12.2). */
  qualifying_category?: string | null;
  /** A category the crew must hold, said by the validation (DISC§12). */
  crew_requires?: string | null;
}

/** A driver category and the AI levels it advises, the upper bound to the
 * category above. */
export interface DriverCategory {
  id: string;
  name?: string;
  ai_level: [number, number];
}

/** The points of one kind of event of a ruleset (DISC§4.5). */
export interface EventScale {
  id: string;
  name?: string;
  race_minutes: number | null;
  /** An event run over a distance (1812 km, DISC§12). */
  race_km?: number | null;
  /** Empty: the ruleset's own scale. */
  points: number[];
  intermediate: Intermediate[];
  /** Its whole qualifying scored, in place of the pole (DISC§15.2). */
  qualifying_scale?: number[];
  /** Whether the event has a mandatory stop; absent: as the season. */
  mandatory_stop?: boolean | null;
  /** Its own judged parameters, over the season's. */
  params?: JudgedParams;
  /** How many times a round running it counts its races' points (DISC§4.2:
   * the 24 h doubled, a short race halved); absent: as the ruleset. */
  points_factor?: number | null;
}

/** Points given to the race's order at a share of it (DISC§4.5, DISC§4.8). */
export interface Intermediate {
  at_share: number;
  points: number[];
}

/** How far a scale reaches (DISC§4.2). */
export type ScaleReach = "listed" | "repeat_last" | "field_size" | "repeat_last_finishers";

/** Points a qualified driver restarts from (DISC§4.9). */
export interface PlayoffReset {
  base: number;
  per_win: number;
  per_stage_win: number;
  by_place: number[];
}

/** The final phase of a season (DISC§4.9), written for the real calendar. */
export interface Playoffs {
  rounds: number;
  regular_rounds: number;
  qualified: number;
  within_points: number | null;
  winners_first: boolean;
  wildcards: { count: number; from: number; to: number } | null;
  reset: PlayoffReset;
  cuts: { races: number; keep: number; reset: PlayoffReset }[];
  final_race: boolean;
  win_advances: boolean;
}

/** Where a driver stands in the final phase (DISC§4.9). */
export type PlayoffMark = { kind: "qualified" } | { kind: "eliminated"; part: number } | { kind: "finalist" };

/** One table of a multiclass season. */
export interface ClassKey {
  car_class: string | null;
  category: string | null;
}

export interface ClassStandings {
  key: ClassKey;
  drivers: DriverStanding[];
  teams: TeamStanding[];
}

export interface Championship {
  id: string;
  name: string;
  description: string;
  notes: string;
  author: string;
  state: ChampionshipState;
  ruleset_id: string;
  team_ids: string[];
  settings: SeasonSettings;
  generator: unknown | null;
  source: Record<string, unknown> | null;
  rounds: Round[];
  entries: Entry[];
}

export interface Half {
  rounds: number;
  kept: number;
}

/** Which round scores count (DISC§4.1), as the real season had it. */
export type Retained =
  | { kind: "all" }
  | { kind: "best"; n: number; of: number }
  | { kind: "halves"; first: Half; second: Half };

/** What a ruleset advises, copied into the season on request (DISC§3). */
export interface Recommended {
  format: string;
  grid: string;
  rule_107: boolean;
  /** The limit of that rule, in percent of pole; absent: 107. */
  qualifying_percent?: number | null;
  race_km: number | null;
  race_max_hours: number | null;
  sprint_km: number | null;
  /** A race run against the clock (DISC§10), said on the sheet. */
  race_minutes?: number | null;
  tyre_blankets: boolean;
}

/** What the Pit Box app judges, or Pit Box on the way back (DISC§5). */
export interface Judged {
  track_limits: boolean;
  jump_start: boolean;
  /** A formation lap the app paces, the green on the line (DISC§6.3). */
  rolling_start: boolean;
  refuelling_banned: boolean;
  tyre_change_banned: boolean;
  two_dry_compounds: boolean;
  drs_one_second: boolean;
  pit_lane_speed: boolean;
  mandatory_stop: boolean;
  driving_times: boolean;
  /** The fuel a car may take for the race (DISC§12.3). */
  fuel_allocation: boolean;
  /** A safety car after a serious incident or at the player's call (DISC§6.4). */
  safety_car: boolean;
  params: JudgedParams;
  /** How the season sanctioned, by its period (DISC§6.6): kept as it comes,
   * read by the app in game. Absent, as today. */
  period?: Record<string, unknown> | null;
}

/** The parameters of the judged rules (DISC§6); `null` or absent is the
 * season's usual value. */
export interface JudgedParams {
  track_limit_warnings?: number | null;
  track_limit_seconds?: number | null;
  jump_start_drive_through?: boolean | null;
  drs_gap_ms?: number | null;
  drs_from_lap?: number | null;
  stop_from_minute?: number | null;
  stop_to_minute?: number | null;
  stop_min_seconds?: number | null;
  /** The window in percent of the distance, in place of minutes (DISC§6.1). */
  stop_from_percent?: number | null;
  stop_to_percent?: number | null;
  /** A stop that changes fewer tyres is none. */
  stop_min_tyres?: number | null;
  stop_count?: number | null;
  stop_measure?: StopMeasure | null;
  /** The minimum holds for this driver category only (GT: Bronze). */
  stop_min_category?: string | null;
  stop_sanctions?: StopSanctions | null;
  stop_driver_change?: boolean | null;
  max_stint_minutes?: number | null;
  max_continuous_minutes?: number | null;
  min_driver_minutes?: number | null;
  max_driver_minutes?: number | null;
  /** Safety car: the pits closed on its first lap; open when absent. */
  safety_car_pits_closed?: boolean | null;
  /** Safety car: what becomes of the lapped cars; they stay when absent. */
  safety_car_lapped?: SafetyCarLapped | null;
  /** Safety car: a virtual one first, for a short incident. */
  virtual_safety_car?: boolean | null;
  /** Its fixed speed, a full course yellow; the safety car's pace when absent. */
  virtual_safety_car_kmh?: number | null;
  /** The pit entry closed under it. */
  virtual_safety_car_pits_closed?: boolean | null;
}

/** What the minimum of a mandatory stop measures (DISC§6.1). */
export type StopMeasure = "stationary" | "pit_lane";

/** The lapped cars under the safety car (DISC§6.4). */
export type SafetyCarLapped = "stay" | "unlap" | "lucky_dog";

/** One sanction of the mandatory stop, as the real regulations give it. */
export type StopSanction =
  | { type: "none" }
  | { type: "seconds"; seconds: number }
  | { type: "seconds_plus_missing"; seconds: number }
  | { type: "stop_and_go"; seconds: number }
  | { type: "stop_and_go_of_missing" };

export interface StopSanctions {
  outside: StopSanction;
  short_within_second: StopSanction;
  short: StopSanction;
}

/** The one-make cup's, the default when a ruleset sets none (DISC§10.2). */
export const CUP_STOP_SANCTIONS: StopSanctions = {
  outside: { type: "seconds", seconds: 5 },
  short_within_second: { type: "seconds", seconds: 1 },
  short: { type: "seconds", seconds: 20 },
};

/** The fuel of one car class (empty: every car) for a whole race, in litres (DISC§12.3). */
export interface FuelAllocation {
  class: string;
  per_1000_km: number | null;
  per_24h: number | null;
  /** For a race whatever its length (Grand Prix 1986). */
  per_race?: number | null;
  max_refuels_per_1000_km: number | null;
}

/** Weight added by results, applied to the following weekend (DISC§4.6). */
export interface SuccessBallast {
  by_place: number[];
  out_of_points_kg: number;
  max_kg: number | null;
  guest_takes_make_leader: boolean;
}

export interface Ruleset {
  success_ballast?: SuccessBallast | null;
  id: string;
  /** The user's own name; a built-in one is labelled by `rulesetName`. */
  name: string;
  points: number[];
  /** Absent in a ruleset saved before it: as written. */
  reach?: ScaleReach;
  /** To the winner of a race, on top of the scale (DISC§4.2). */
  win_points?: number;
  /** The stages of a race, scored and neutralised (DISC§4.8). */
  stages?: Intermediate[];
  sprint_points: number[];
  /** The scale of each race of a round of several (DISC§10.2). */
  points_by_race: number[][];
  qualifying_points: number;
  /** Points at every place of each qualifying (DISC§12.2); in place of
   * `qualifying_points` when not empty. */
  qualifying_scale?: number[];
  round_fastest_lap_points: number;
  most_laps_led_points: number;
  /** Points for leading a lap of a race, once per race (DISC§4.2). */
  lap_led_points: number;
  participation_points: number;
  pole_points: number;
  fastest_lap_points: number;
  fastest_lap_within: number | null;
  /** The fastest lap scores only past this share of the winner's laps,
   * percent (DISC§14.2). */
  fastest_lap_min_laps_percent?: number | null;
  /** The pole and fastest lap of each race of a round, in place of the two
   * above (DISC§14.2). */
  race_bonuses?: RaceBonus[];
  dropped_results: number;
  retained: Retained;
  /** A class table's own retained results, by class or category id (DISC§4.1). */
  retained_by_table?: Record<string, Retained>;
  last_round_factor: number;
  /** `makes_title`: the makes' table is the official one, the drivers'
   * unofficial (DISC§17.2). */
  team: { best_per_session: number | null; no_standings: boolean; makes_title?: boolean };
  builtin: boolean;
  discipline: string | null;
  /** The format of a discipline cut by format (DISC§10). */
  variant: string | null;
  /** Advised car families, taxonomy ids. */
  car_families: string[];
  /** Multiclass (DISC§4.4). */
  car_classes: CarClass[];
  categories: DriverCategory[];
  /** The category that starts every race from the back (DISC§16.1). */
  back_of_grid?: string | null;
  overall_classification: boolean;
  /** The car classes tabled alone, no category table; absent: all (DISC§12.2). */
  class_tables?: string[] | null;
  /** The fuel of each car class for the race (DISC§12.3). */
  fuel?: FuelAllocation[];
  /** Scales of their own for some events, chosen by the round (DISC§4.5). */
  events: EventScale[];
  /** How many drivers a car has, its own included (CHAMP§7.4). */
  crew?: { min: number; max: number } | null;
  /** One qualifying session per driver, the grid at the average (DISC§11.3). */
  qualifying_by_driver?: boolean;
  season: number | null;
  /** The years a ruleset of no single season covers (CHAMP§14.1bis). */
  years?: [number, number] | null;
  era: string | null;
  has_note: boolean;
  recommended: Recommended | null;
  judged: Judged;
  unjudged: string[];
  /** Where the season's facts come from (DISC§9). */
  sources: string[];
  /** Cars to race it with, by name, with where to find them (DISC§13). */
  suggested_cars: SuggestedCar[];
  /** The title decided by a final phase (DISC§4.9). */
  playoffs?: Playoffs | null;
  /** The heats' own scales, making the intermediate classification
   * (DISC§18.2); not edited on screen, kept through a copy. */
  heats?: HeatScoring | null;
  /** What the real season ran, shipped sourced or not at all (CHAMP§7). */
  real?: RealSeason | null;
}

/** What a real season ran (CHAMP§7): each piece sourced, or absent. */
export interface RealSeason {
  weekend: RealSession[];
  field: RealField | null;
  calendar: RealRound[];
}

/** Its length in minutes, or its distance as the regulations' range in km. */
export interface RealSession {
  kind: SessionKind;
  minutes: number | null;
  km: [number, number] | null;
  /** 0 is race day; `start` is the hour at the track. */
  day?: number | null;
  start?: number | null;
  grid?: GridRule | null;
}

/** A round of the real season (CHAMP§6.3): its sessions with their days and
 * hours, what its source says of each, and whether its weekend is not the
 * season's (a sprint weekend). */
export interface RoundWeekend {
  date: string;
  sessions: Session[];
  real: RealSession[];
  own: boolean;
}

/** Its teams and their size, then the cars outside them by driver category. */
export interface RealField {
  teams: number;
  cars_per_team: number;
  others: Record<string, number>;
  /** A multiclass season's field, by car class id; its teams are then there. */
  classes?: Record<string, RealClassField>;
}

export interface RealClassField {
  teams: number;
  cars_per_team: number;
  /** Its teams' cars' driver category; else the first `others` does not name. */
  category?: string | null;
  others: Record<string, number>;
}

export interface RealRound {
  track: string;
  /** Its event's own name (« Chinese Grand Prix »), when it has one. */
  name?: string | null;
  layout: string | null;
  /** `YYYY-MM-DD`. */
  date: string;
  /** Its own race length, over the real weekend's (CHAMP§7); one at most. */
  race_minutes?: number | null;
  race_km?: number | null;
  race_start?: number | null;
  race_start_unconfirmed?: boolean;
  weekend?: RealSession[];
}

/** The scales of a round's heats (DISC§18.2): none scores the championship
 * but `classification`, given to each intermediate classification. */
export interface HeatScoring {
  heat: number[];
  /** Penalty points: the fewest first. */
  fewest_first: boolean;
  /** Added to the heats' points for the cars of the super heats. */
  super_heat: number[];
  classification: number[];
}

export interface SuggestedCar {
  name: string;
  /** Its folder ids, to say whether the library has it. */
  ids: string[];
  url: string;
}

export interface Team {
  id: string;
  name: string;
  color: string;
  has_logo: boolean;
}

export interface RaceBonus {
  pole: number;
  fastest_lap: number;
}

export interface ResultLine {
  round_id: string;
  /** The session's rank in the round (CHAMP§3). */
  session: number;
  kind: SessionKind;
  entry_id: string;
  position: number;
  laps: number;
  best_lap_ms: number | null;
  total_ms: number;
  dnf: boolean;
  laps_led: number;
}

export interface StoredResult {
  id: string;
  line: ResultLine;
  session_id: number | null;
  launch_seed: string | null;
  recorded_at: string;
  /** Drawn on the player's choice, not run (CHAMP§14.4ter). */
  simulated: boolean;
}

export type PenaltyKind =
  | { type: "time_added"; seconds: number }
  | { type: "places_at_finish"; places: number }
  | { type: "points_deducted"; points: number }
  | { type: "grid_places"; places: number }
  | { type: "disqualified" }
  /** Scored no more: out of the classification, without a disqualification (DISC§6.6). */
  | { type: "not_scored"; after?: number }
  /** Laps run while the scoring was stopped, before it resumed (DISC§6.6). */
  | { type: "laps_lost"; laps: number; after: number };

/** What the player can give by hand. */
export type ManualPenalty = Exclude<PenaltyKind, { type: "not_scored" | "laps_lost" }>;

export interface Penalty {
  id: string;
  entry_id: string;
  round_id: string;
  session: number;
  kind: PenaltyKind;
  reason: string;
  source: "manual" | "auto";
}

export interface Classified {
  entry_id: string;
  position: number;
  game_position: number;
  laps: number;
  best_lap_ms: number | null;
  total_ms: number;
  dnf: boolean;
  /** Out of the classification: disqualified or, `not_scored`, scored no more. */
  disqualified: boolean;
  not_scored: boolean;
  /** Not at the start of a race drawn without them: scores nothing. */
  absent: boolean;
  laps_led: number;
  points: number;
  class_position: number | null;
  class_points: number;
}

export interface ScoredSession {
  round_id: string;
  session: number;
  kind: SessionKind;
  cars: Classified[];
  /** The first of each stage of the race (DISC§4.8). */
  stage_winners?: string[];
}

export interface RoundScore {
  round_id: string;
  points: number;
  best_position: number | null;
  /** The same among its main races alone: a sprint won is no win. */
  main_position: number | null;
  dropped: boolean;
}

export interface DriverStanding {
  entry_id: string;
  position: number;
  points: number;
  wins: number;
  rounds: RoundScore[];
  penalties: Penalty[];
  /** Once the final phase has begun (DISC§4.9). */
  playoff?: PlayoffMark | null;
}

export interface TeamStanding {
  team_id: string;
  position: number;
  points: number;
  wins: number;
}

export interface Standings {
  drivers: DriverStanding[];
  teams: TeamStanding[];
  sessions: ScoredSession[];
  rounds_run: number;
  classes: ClassStandings[];
}

export type IssueCode =
  | "track_missing"
  | "layout_missing"
  | "car_missing"
  | "car_in_showcase"
  | "track_in_showcase"
  | "skin_missing"
  | "no_entries"
  | "no_rounds"
  | "player_not_entered"
  | "grid_exceeds_track"
  | "points_shorter_than_grid"
  | "team_without_entries"
  | "class_unknown"
  | "category_missing"
  | "crew_size"
  | "crew_category_missing"
  | "round_order_undetermined"
  | "result_without_session"
  | "start_before_previous_ends"
  | "qualifying_by_exit_as_qualifying"
  | "qualifying_race_without_field"
  | "real_weather_missing"
  | "no_ai_line"
  | "setting_away_from_ruleset"
  | "referee_without_csp"
  | "playoffs_inconsistent"
  | "playoffs_calendar_too_short"
  | "track_out_of_era"
  | "fuel_short_ai"
  | "fuel_short_player"
  | "fuel_unknown"
  | "tank_short"
  | "weather";

export interface ChampionshipIssue {
  code: IssueCode;
  severity: "blocking" | "warning" | "info";
  round_id: string | null;
  /** The first session of the launch it concerns, by rank in the round. */
  session: number | null;
  entry_id: string | null;
  subject: string | null;
  /** The lap of the race it is about. */
  lap: number | null;
  weather: WeatherPlanIssue | null;
}

export type RoundState = "run" | "next" | "upcoming" | "blocked";

/** A start of the game, deduced from the round's sessions (CHAMP§6). */
export interface LaunchView {
  /** Its sessions, by rank in the round: the first names it. */
  sessions: number[];
  /** Days from the round's date. */
  day: number;
  /** The game clock at its start, and how fast it runs. */
  start_hours: number;
  placed?: Placed | null;
  time_multiplier: number;
  timeline: SessionSpan[];
  weather_found: boolean;
  /** The slots made from the round's real weather. */
  weather_slots: WeatherSlot[] | null;
  /** The race has no known length of its own: the round asks how long its
   * weather runs (METEO§2.2). */
  open_length: boolean;
  run: boolean;
  /** Not run, and a later launch of the round has: the player went past it
   * (CHAMP§14.4bis). */
  passed: boolean;
  /** The races whose grid the game builds from the qualifying before them. */
  game_grids: number[];
}

export interface RoundView {
  round_id: string;
  state: RoundState;
  launches: LaunchView[];
  player_position: number | null;
  player_points: number;
  /** Races whose grid reverses a drawn number: [rank, number] (DISC§10.2). */
  drawn_reversals: [number, number][];
  /** Its races not run to the end, by rank: to run again or to simulate (CHAMP§14.4ter). */
  left_races: number[];
  /** What each session's rules say, by rank (DISC§7.5). */
  session_rules: SessionRules[];
  /** Its knockout qualifyings, each its stages in order (DISC§9.4). */
  knockouts: KnockoutStage[][];
  /** The grid each race will really start on, by session rank; `null` for the
   * other sessions (CHAMP§8.1). */
  grids: (RaceRule | null)[];
  brief: RoundBrief;
}

/** A round in a few words (CHAMP§14.2). */
export interface RoundBrief {
  /** The first day first. */
  days: DaySky[];
  /** Its races, by rank, with their hour and laps. */
  races: { session: number; hour: number; laps: number }[];
}

/** The sky of a day of the weekend: at its race's hour, or its first
 * session's on a day without a race. */
export interface DaySky {
  day: number;
  hour: number;
  weather: WeatherChoice;
  /** What a real weather, once read, has at that hour. */
  condition: WeatherCondition | null;
  air_c: number | null;
}

/** A race's grid rule, as the crate judges it. */
export interface RaceRule {
  /** The one it is given, its own or the season's. */
  asked: GridRule;
  /** The one its grid will really follow. */
  runs: GridRule;
  /** The sessions the one it is given reads are gone from the round. */
  lost: boolean;
}

export interface KnockoutStage {
  /** Its rank in the round. */
  session: number;
  /** How many cars run it. */
  cars: number;
}

/** What a session's rules say to the player before it runs (DISC§7.5), as
 *  the crate's `session_rules` gives them. */
export interface SessionRules {
  counts: "best_lap" | "one_flying_lap" | null;
  /** The running order and the fuel of a one-lap qualifying (DISC§9.5). */
  one_lap?: {
    order: "standings" | "previous_race" | "reversed_previous_race" | "reversed_first";
    /** The player's place in it, and how many go out; absent until known. */
    place?: [number, number];
    race_fuel: boolean;
  } | null;
  pay: { places: number[]; lap_led: number };
  fastest_lap: number;
  fastest_lap_within: number | null;
  /** What Pit Box judges in a race, with the season's numbers; null outside one. */
  sanctions: RaceSanctions | null;
  fuel_allocation: boolean;
}

/** The part of the app's sanctions the round page says; a rule absent is off. */
export interface RaceSanctions {
  track_limits?: { warnings: number; seconds: number };
  jump_start?: "drive_through" | "graduated" | "drive_through_or_stop_and_go" | "minute_added" | "stop_and_go";
  rolling_start: boolean;
  stages?: number[];
  safety_car?: {
    pits_closed: boolean;
    lapped: SafetyCarLapped;
    virtual?: boolean;
    virtual_kmh?: number;
    virtual_pits_closed?: boolean;
  };
  pit_lane_speed: boolean;
  refuelling_banned: boolean;
  tyre_change_banned: boolean;
  two_dry_compounds: boolean;
  drs?: { gap_ms: number; from_lap: number };
  mandatory_stop?: {
    from_ms: number;
    to_ms: number;
    min_ms: number;
    from_percent?: number | null;
    to_percent?: number | null;
    min_tyres: number;
    count?: number;
    driver_change?: boolean;
  };
  /** Driving times in milliseconds; absent or null: no limit (DISC§6.2). */
  driving?: {
    max_stint_ms?: number | null;
    max_continuous_ms?: number | null;
    min_driver_ms?: number | null;
    max_driver_ms?: number | null;
  };
}

export interface TrackLabel {
  name: string;
  country: string | null;
  layouts: { id: string; name: string }[];
}

export interface CarLabel {
  name: string;
  brand: string | null;
  car_class: string | null;
  class_id: string | null;
  skins: string[];
}

export interface ChampionshipView {
  championship: Championship;
  ruleset: Ruleset;
  standings: Standings;
  /** The standings before the last round run; `null` before a second one. */
  previous: Standings | null;
  deduced_classes: Record<string, string>;
  results: StoredResult[];
  penalties: Penalty[];
  issues: ChampionshipIssue[];
  rounds: RoundView[];
  tracks: Record<string, TrackLabel>;
  cars: Record<string, CarLabel>;
  teams: Team[];
  /** Team id → the other seasons entering it, by name (CHAMP§4). */
  team_seasons: Record<string, string[]>;
  /** Team id → the disciplines of the other seasons entering it (CHAMP§14.1bis). */
  team_disciplines: Record<string, string[]>;
  has_image: boolean;
  /** The retained results on this calendar (DISC§4.1). */
  retained: RetainedRounds;
  /** Kilograms each entry carries in the next round to run (DISC§4.6). */
  success_ballast: Record<string, number>;
  /** The season settings away from the ruleset's advice (DISC§3). */
  drift: RecommendedSetting[];
  /** Where the first round falls (CHAMP§5.6): what « Regenerate the
   * dates » starts from. */
  calendar_start: string;
  /** What the season's time fixes, shown read-only (CHAMP§3.2). */
  locks: Locks;
  created_at: string;
  updated_at: string;
  /** Entry id → driver, as the latest launch named them: read through
   * `driverName` (CHAMP§9.3). */
  drivers: Record<string, string>;
  /** The grids its races really started on, pole first (CHAMP§14.3); a race
   * simulated has none. */
  starts: { round_id: string; session: number; order: string[] }[];
}

/** What a launched season keeps as it is (CHAMP§3.2). */
export interface Locks {
  /** Launched or finished: its ruleset and its weekend format are fixed. */
  season: boolean;
  /** Rounds with a result: their sessions keep their kinds and order, and they stay. */
  started_rounds: string[];
  /** Entries with a result: they stay in the field. */
  entries_with_results: string[];
  /** Launched, no session has a result yet: « Start the season » can be undone. */
  back_to_draft: boolean;
}

/** The retained results of a ruleset on a given calendar (DISC§4.1). */
export type RetainedRounds =
  | { kind: "all"; dropped: number }
  | { kind: "best"; n: number }
  | { kind: "halves"; first: Half; second: Half };

/** A season setting a ruleset advises (DISC§3). */
export type RecommendedSetting = "format" | "grid" | "rule_107" | "tyre_blankets";

export interface ListItem {
  id: string;
  name: string;
  author: string;
  state: ChampionshipState;
  rounds: number;
  entries: number;
  has_image: boolean;
  updated_at: string;
  /** The AI client that proposed it, when the connector did (MCP§5). */
  proposed_by: string | null;
  rounds_run: number;
  /** Its ruleset's discipline: the picture of a season without its own. */
  discipline: string | null;
  /** In the table the player follows: their class's in a multiclass season. */
  player_position: number | null;
  player_points: number;
  /** Points behind its first; none when the player is it. */
  player_gap: number | null;
  /** The blocking anomalies, without the weather's; none once finished. */
  blocking: ChampionshipIssue[];
  player: { entry_id: string; car_id: string; skin: string | null } | null;
  /** The next round, else the last. */
  round: { index: number; round: Round; track: TrackLabel | null; brief: RoundBrief } | null;
  /** The last race the player took part in. */
  last_result: { round: number; name: string; position: number; points: number; dnf: boolean; disqualified: boolean; not_scored: boolean } | null;
  /** When last launched or given a result, in milliseconds since the epoch. */
  last_run_at: number | null;
}

export interface ImportReport {
  tracks_missing: { round: number; value: string }[];
  cars_missing: string[];
  discrepancies: { round: number; champ: string; sidecar: string }[];
  nationalities_unresolved: string[];
  weather_unknown: { round: number; value: string }[];
  round_counts: [number, number] | null;
  no_sidecar: boolean;
}

export interface Imported {
  championship_id: string;
  name: string;
  report: ImportReport;
}

export interface LaunchDetail {
  championship_id: string;
  round_id: string;
  entries: string[];
  /** Each game session's championship session, by rank in the round. */
  sessions: [SessionKind, number][];
  in_round: boolean;
  /** The race is a heat the player does not run (DISC§14.4). */
  player_not_starting?: boolean;
  /** The formation laps the race was lengthened by; its result drops them (DISC§6.3). */
  formation_laps?: number;
}

export interface ReturnView {
  championship_id: string;
  name: string;
  round_id: string;
  round_index: number;
  /** The sessions of the launch, by rank in the round. */
  sessions: number[];
  before: Standings;
  after: Standings;
  /** Entry id → driver, as this launch named them: `driverName` (CHAMP§9.3). */
  drivers: Record<string, string>;
  player_id: string | null;
  /** This launch ends the season: the Title music plays (CHAMP§14.6). */
  finished: boolean;
  music: unknown | null;
  /** The season's ruleset: its classes name the class tables (CHAMP§7.3). */
  ruleset: Ruleset;
  /** The kinds of the round's sessions, by rank (CHAMP§14.4). */
  round_sessions: SessionKind[];
  /** The grid the launch's qualifying gives the round's next race, when
   * Pit Box builds it (CHAMP§14.4). */
  next_grid: NextGrid | null;
  /** The contacts the Pit Box app noted (DISC§7.3). */
  incidents: Incident[];
  /** This launch's penalties, automatic or not. */
  penalties: Penalty[];
}

/** A race's grid on the result screen (CHAMP§14.4): entry ids, pole first. */
export interface NextGrid {
  /** The race's rank in the round. */
  race: number;
  order: string[];
  /** Beyond 107 % of the best qualifying time (DISC§9.3). */
  not_qualified: string[];
  /** Placed already, they sit the race out (DISC§13.3). */
  sits_out: string[];
}

/** A contact between two cars, noted by the Pit Box app (DISC§7.3). */
export interface Incident {
  session: number;
  kind: SessionKind;
  lap: number;
  time_ms: number;
  /** The car that noted it, then the car it touched. */
  entries: [string, string];
  speed_kmh: number;
}

export type PoolMode =
  | { type: "same_car" }
  | { type: "same_brand_class" }
  | { type: "same_category" }
  | { type: "manual"; car_ids: string[] };

export interface Generator {
  mode: PoolMode;
  opponents: number;
  player_car: string;
  player_skin: string | null;
}

/** Where to find what a season lacks (MCP§8): the sources an AI assistant
 * proposed, and the registry's line when it lists the id. Mirrors
 * `championship::sources::SourceLink`. */
export interface SourceLink {
  kind: "car" | "track";
  id: string;
  name: string;
  origin: "cup" | "assistant";
  client: string | null;
  link: import("$lib/workshop/linkList.svelte").Link;
}

export const championshipSources = (id: string) => invoke<SourceLink[]>("championship_sources", { id });
export const listChampionships = () => invoke<ListItem[]>("championship_list");
export const championshipView = (id: string) => invoke<ChampionshipView>("championship_view", { id });
/** The fuel warnings of a season not saved yet (CHAMP§14.1bis). */
export const fuelIssues = (championship: Championship) =>
  invoke<ChampionshipIssue[]>("championship_fuel_issues", { championship });
export const createChampionship = (name: string) => invoke<Championship>("championship_create", { name });
export const duplicateChampionship = (id: string, name: string) =>
  invoke<Championship>("championship_duplicate", { id, name });
export const saveChampionship = (championship: Championship) =>
  invoke<void>("championship_save", { championship });
export const deleteChampionship = (id: string) => invoke<void>("championship_delete", { id });
export const setChampionshipState = (id: string, state: ChampionshipState) =>
  invoke<void>("championship_set_state", { id, state });
export const championshipImage = (id: string) => invoke<string | null>("championship_image", { id });
export const setChampionshipImage = (id: string, path: string | null) =>
  invoke<void>("championship_set_image", { id, path });
export const importChampionship = (path: string) => invoke<Imported>("championship_import", { path });
export const listRulesets = () => invoke<Ruleset[]>("championship_rulesets");
export const saveRuleset = (ruleset: Ruleset) => invoke<Ruleset>("championship_save_ruleset", { ruleset });
/** The season settings with a ruleset's advice copied in: all of it, or one
 * setting (DISC§3). Nothing is saved: the caller saves the season. */
/** The settings a new season of the ruleset starts from: its advised weekend (CHAMP§14.1bis). */
export const roundWeekends = (rulesetId: string) => invoke<RoundWeekend[]>("championship_round_weekends", { rulesetId });
export const advisedSettings = (rulesetId: string) => invoke<SeasonSettings>("championship_advised_settings", { rulesetId });
export const applyRecommended = (rulesetId: string, settings: SeasonSettings, setting: RecommendedSetting | null = null) =>
  invoke<SeasonSettings>("championship_apply_recommended", { rulesetId, settings, setting });
export const deleteRuleset = (id: string) => invoke<void>("championship_delete_ruleset", { id });
export const listTeams = () => invoke<Team[]>("championship_teams");
/** Team id → the seasons entering it, every championship's. */
export const teamSeasons = () => invoke<Record<string, string[]>>("championship_team_seasons");
export const teamDisciplines = () => invoke<Record<string, string[]>>("championship_team_disciplines");
/** The car class of each car that falls in one (CHAMP§14.1bis). */
export const championshipCarClasses = (carIds: string[], classes: CarClass[]) =>
  invoke<Record<string, string>>("championship_car_classes", { carIds, classes });
/** The cars a generator would draw from, by id (CHAMP§14.1bis). */
export const generatorPool = (generator: Generator) => invoke<string[]>("championship_generator_pool", { generator });
/** Each installed car's liveries, in folder order (CHAMP§14.1bis). */
export const carLiveries = () => invoke<Record<string, string[]>>("championship_liveries");
/** Each installed track's layouts, by their names and lengths (CHAMP§14.1bis). */
export const trackLayouts = () => invoke<Record<string, import("./trackNames").LayoutFact[]>>("championship_track_layouts");
/** What goes with each discipline, shipped data (CHAMP§14.1bis). */
/** The other names of each real circuit, shipped data (CHAMP§14.1bis). */
export const trackAliases = () => invoke<Record<string, string[]>>("championship_track_aliases");
export const disciplineFits = () => invoke<import("./wizard").Fits>("championship_fits");
export const saveTeam = (team: Team) => invoke<Team>("championship_save_team", { team });
export const deleteTeam = (id: string) => invoke<void>("championship_delete_team", { id });
export const teamLogo = (id: string) => invoke<string | null>("championship_team_logo", { id });
export const setTeamLogo = (id: string, path: string | null) =>
  invoke<void>("championship_set_team_logo", { id, path });
export const addPenalty = (championshipId: string, penalty: Penalty) =>
  invoke<void>("championship_add_penalty", { championshipId, penalty });
export const deletePenalty = (id: string) => invoke<void>("championship_delete_penalty", { id });
/** Completes a race the player left by a draw, on their choice (CHAMP§14.4ter). */
export const simulateRace = (championshipId: string, roundId: string, rank: number) =>
  invoke<void>("championship_simulate_race", { championshipId, roundId, rank });
/** Passes a qualifying: the player last on it, without a time (CHAMP§14.4bis). */
export const passQualifying = (championshipId: string, roundId: string, rank: number) =>
  invoke<void>("championship_pass_qualifying", { championshipId, roundId, rank });
/** Draws every race a round has left, without the player (CHAMP§14.4bis). */
export const skipRound = (championshipId: string, roundId: string) =>
  invoke<void>("championship_skip_round", { championshipId, roundId });
/** Clears what the launch that `first` opens left, for it to be run again (CHAMP§14.4). */
export const clearLaunch = (championshipId: string, roundId: string, first: number) =>
  invoke<void>("championship_clear_launch", { championshipId, roundId, first });
/** Saves the season whose started round takes another weekend, clearing that
 * round's results (CHAMP§3.2). */
export const reformatRound = (championship: Championship, roundId: string) =>
  invoke<void>("championship_reformat_round", { championship, roundId });

/** A championship launch as the launch journal knows it (CHAMP§14.4). */
export interface LaunchState {
  championship_id: string;
  round_id: string;
  /** The ranks, in the round, of the sessions it ran. */
  sessions: number[];
  /** Milliseconds since the epoch. */
  started_at: number;
  /** null while the game has not been seen closing. */
  ended_at: number | null;
  /** The game wrote a session back for it. */
  recorded: boolean;
  /** One of its sessions has a result in its round. */
  resulted: boolean;
}
export const lastLaunch = (id: string) => invoke<LaunchState | null>("championship_last_launch", { id });
export const openLaunch = () => invoke<LaunchState | null>("championship_open_launch");
/** Brings the game's window to the front; false when none is shown. */
export const focusGame = () => invoke<boolean>("focus_game");
/** The setup of the launch that holds session `first` of the round, sent from
 * that session on (CHAMP§14.4bis). */
export const launchSetup = (championshipId: string, roundId: string, first: number, base: unknown) =>
  invoke<{ setup: RaceSetup; detail: LaunchDetail }>("championship_launch_setup", {
    championshipId,
    roundId,
    first,
    base,
  });
export const readRealWeather = (trackId: string, layout: string | null, date: string, daysBefore: number) =>
  invoke<WeatherArchive>("championship_real_weather", { trackId, layout, date, daysBefore });
/** Keeps a round's reading, and nothing else of the season. */
export const keepRealWeather = (id: string, roundId: string, archive: WeatherArchive) =>
  invoke<void>("championship_keep_real_weather", { id, roundId, archive });
export const championshipReturn = (launchId: number) =>
  invoke<ReturnView | null>("championship_return", { launchId });
export const spreadHierarchy = (championship: Championship, gap: { ballast: number; restrictor: number }) =>
  invoke<{ entries: Entry[]; overwritten: string[] }>("championship_spread", { championship, gap });
/** A shipped weekend's sessions: with their days and times when the season
 * spreads its weekend, chained on race day when it does not (CHAMP§6.3). */
export const templateSessions = (template: Template, spread: boolean) =>
  invoke<Session[]>("championship_template", { template, spread });

