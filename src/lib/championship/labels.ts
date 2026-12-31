// The words of the championships' screens: every code the backend sends,
// mapped to its i18n key here once — written in full so the conventions check
// can verify each key exists.
import { ISSUE_KEYS as WEATHER_ISSUE_KEYS } from "$lib/weather/plans";
import { i18n, t } from "$lib/i18n/index.svelte";
import { weekendDay } from "./edit";
import type { TableLine } from "./sessionTable";
import { sessionNumber, sprintQualifying } from "./weekend";
import { fieldPlanOf } from "./wizard";
import type {
  CarClass,
  ChampionshipIssue,
  ClassKey,
  DriverCategory,
  EventScale,
  ChampionshipView,
  ChampionshipState,
  GridRule,
  IssueCode,
  Judged,
  Penalty,
  ManualPenalty,
  PenaltyKind,
  PlayoffReset,
  Playoffs,
  PoolMode,
  RealField,
  RealSeason,
  Recommended,
  RecommendedSetting,
  Retained,
  RetainedRounds,
  SafetyCarLapped,
  Round,
  RoundState,
  Ruleset,
  ScaleReach,
  SessionKind,
  Template,
} from "./championship";

export const STATE_KEYS: Record<ChampionshipState, string> = {
  draft: "championship.state.draft",
  active: "championship.state.active",
  finished: "championship.state.finished",
};

export const ROUND_STATE_KEYS: Record<RoundState, string> = {
  run: "championship.round.run",
  next: "championship.round.next",
  upcoming: "championship.round.upcoming",
  blocked: "championship.round.blocked",
};

export const SESSION_KEYS: Record<SessionKind, string> = {
  practice: "championship.session.practice",
  qualifying: "championship.session.qualifying",
  qualifying_by_exit: "championship.session.qualifyingByExit",
  one_lap_qualifying: "championship.session.oneLapQualifying",
  race: "championship.session.race",
  sprint_race: "championship.session.sprintRace",
};

export const TEMPLATE_KEYS: Record<Template, string> = {
  grand_prix: "championship.template.grandPrix",
  grand_prix_three_practices: "championship.template.grandPrixThreePractices",
  grand_prix_two_qualifying: "championship.template.grandPrixTwoQualifying",
  grand_prix_race_apart: "championship.template.grandPrixRaceApart",
  grand_prix_knockout: "championship.template.grandPrixKnockout",
  grand_prix_one_lap: "championship.template.grandPrixOneLap",
  grand_prix_one_lap_single: "championship.template.grandPrixOneLapSingle",
  sprint: "championship.template.sprint",
  modern_sprint: "championship.template.modernSprint",
  race_only: "championship.template.raceOnly",
  endurance: "championship.template.endurance",
  endurance_by_driver: "championship.template.enduranceByDriver",
  oval: "championship.template.oval",
  one_make_double: "championship.template.oneMakeDouble",
  one_make_double_two_practices: "championship.template.oneMakeDoubleTwoPractices",
  one_make_reverse_grid: "championship.template.oneMakeReverseGrid",
  touring_two_races: "championship.template.touringTwoRaces",
  touring_sprint_feature: "championship.template.touringSprintFeature",
  sprint_feature_top10: "championship.template.sprintFeatureTop10",
  sprint_feature_top12: "championship.template.sprintFeatureTop12",
  feature_sprint_top8: "championship.template.featureSprintTop8",
  three_races_reversed: "championship.template.threeRacesReversed",
  regional_two_races: "championship.template.regionalTwoRaces",
  regional_three_races: "championship.template.regionalThreeRaces",
  formula_four_three_races: "championship.template.formulaFourThreeRaces",
  heats_and_final: "championship.template.heatsAndFinal",
  touring_two_stage: "championship.template.touringTwoStage",
  oval_heats_and_final: "championship.template.ovalHeatsAndFinal",
  karting_international: "championship.template.kartingInternational",
  karting_monotype: "championship.template.kartingMonotype",
};
export const TEMPLATES: Template[] = [
  "grand_prix",
  "grand_prix_three_practices",
  "grand_prix_two_qualifying",
  "grand_prix_race_apart",
  "grand_prix_knockout",
  "grand_prix_one_lap",
  "grand_prix_one_lap_single",
  "sprint",
  "modern_sprint",
  "race_only",
  "endurance",
  "endurance_by_driver",
  "oval",
  "one_make_double",
  "one_make_double_two_practices",
  "one_make_reverse_grid",
  "touring_two_races",
  "touring_sprint_feature",
  "sprint_feature_top10",
  "sprint_feature_top12",
  "feature_sprint_top8",
  "three_races_reversed",
  "regional_two_races",
  "regional_three_races",
  "formula_four_three_races",
  "heats_and_final",
  "touring_two_stage",
  "oval_heats_and_final",
  "karting_international",
  "karting_monotype",
];

export const GRID_KEYS: Record<GridRule["type"], string> = {
  qualifying: "championship.grid.qualifying",
  best_of_qualifying: "championship.grid.bestOfQualifying",
  average_of_qualifying: "championship.grid.averageOfQualifying",
  by_class: "championship.grid.byClass",
  session_result: "championship.grid.sessionResult",
  standings: "championship.grid.standings",
  reverse_standings: "championship.grid.reverseStandings",
  reverse_top_of_previous_race: "championship.grid.reverseTop",
  reverse_top_of_session: "championship.grid.reverseTopOfSession",
  second_best_qualifying_lap: "championship.grid.secondBestQualifyingLap",
  heat: "championship.grid.heat",
  heats_final: "championship.grid.heatsFinal",
  repechage: "championship.grid.repechage",
  prefinals_final: "championship.grid.prefinalsFinal",
  reverse_drawn_top_of_previous_race: "championship.grid.reverseDrawnTop",
  previous_race_order: "championship.grid.previousRace",
  two_stage_qualifying: "championship.grid.twoStage",
  qualifying_after_top: "championship.grid.qualifyingAfterTop",
  knockout: "championship.grid.knockout",
  random: "championship.grid.random",
  fixed: "championship.grid.fixed",
  reverse_round_points: "championship.grid.reverseRoundPoints",
  reverse_grid_of: "championship.grid.reverseGridOf",
};
export const GRID_TYPES: GridRule["type"][] = [
  "qualifying",
  "best_of_qualifying",
  "average_of_qualifying",
  "by_class",
  "standings",
  "reverse_standings",
  "reverse_top_of_previous_race",
  "reverse_drawn_top_of_previous_race",
  "previous_race_order",
  "two_stage_qualifying",
  "qualifying_after_top",
  "knockout",
  "random",
  "second_best_qualifying_lap",
];
/** The rules that read the round's own sessions: offered in a round only. */
export const ROUND_GRID_TYPES: GridRule["type"][] = [
  "session_result",
  "reverse_top_of_session",
  "heat",
  "heats_final",
  "repechage",
  "prefinals_final",
  "reverse_grid_of",
  "reverse_round_points",
];

export const PENALTY_KEYS: Record<PenaltyKind["type"], string> = {
  time_added: "championship.penalty.timeAdded",
  places_at_finish: "championship.penalty.placesAtFinish",
  points_deducted: "championship.penalty.pointsDeducted",
  grid_places: "championship.penalty.gridPlaces",
  disqualified: "championship.penalty.disqualified",
  not_scored: "championship.penalty.notScored",
  laps_lost: "championship.penalty.lapsLost",
};
/** What the player can give by hand: the stopped scoring comes from the race only. */
export const PENALTY_TYPES: ManualPenalty["type"][] = [
  "time_added",
  "places_at_finish",
  "points_deducted",
  "grid_places",
  "disqualified",
];

export const POOL_KEYS: Record<PoolMode["type"], string> = {
  same_car: "championship.generator.sameCar",
  same_brand_class: "championship.generator.sameBrandClass",
  same_category: "championship.generator.sameCategory",
  manual: "championship.generator.manual",
};

const ISSUE_KEYS: Record<Exclude<IssueCode, "weather">, string> = {
  track_missing: "championship.issue.trackMissing",
  layout_missing: "championship.issue.layoutMissing",
  car_missing: "championship.issue.carMissing",
  car_in_showcase: "championship.issue.carInShowcase",
  track_in_showcase: "championship.issue.trackInShowcase",
  skin_missing: "championship.issue.skinMissing",
  no_entries: "championship.issue.noEntries",
  no_rounds: "championship.issue.noRounds",
  player_not_entered: "championship.issue.playerNotEntered",
  grid_exceeds_track: "championship.issue.gridExceedsTrack",
  points_shorter_than_grid: "championship.issue.pointsShorterThanGrid",
  team_without_entries: "championship.issue.teamWithoutEntries",
  class_unknown: "championship.issue.classUnknown",
  category_missing: "championship.issue.categoryMissing",
  crew_size: "championship.issue.crewSize",
  crew_category_missing: "championship.issue.crewCategoryMissing",
  round_order_undetermined: "championship.issue.roundOrderUndetermined",
  result_without_session: "championship.issue.resultWithoutSession",
  start_before_previous_ends: "championship.issue.startBeforePreviousEnds",
  qualifying_by_exit_as_qualifying: "championship.issue.qualifyingByExit",
  qualifying_race_without_field: "championship.issue.qualifyingRaceWithoutField",
  real_weather_missing: "championship.issue.realWeatherMissing",
  no_ai_line: "championship.issue.noAiLine",
  setting_away_from_ruleset: "championship.issue.settingAwayFromRuleset",
  referee_without_csp: "championship.issue.refereeWithoutCsp",
  playoffs_inconsistent: "championship.issue.playoffsInconsistent",
  playoffs_calendar_too_short: "championship.issue.playoffsCalendarTooShort",
  track_out_of_era: "championship.issue.trackOutOfEra",
  fuel_short_ai: "championship.issue.fuelShortAi",
  fuel_short_player: "championship.issue.fuelShortPlayer",
  fuel_unknown: "championship.issue.fuelUnknown",
  tank_short: "championship.issue.tankShort",
};

/** A season of a discipline, by its discipline (DISC§2). */
export const DISCIPLINE_SEASON_KEYS: Record<string, string> = {
  grand_prix: "disciplines.grandPrix.season",
  prototypes: "disciplines.prototypes.season",
  touring: "disciplines.touring.season",
  stock_car: "disciplines.stockCar.season",
  american_openwheel: "disciplines.americanOpenwheel.season",
};

/** The disciplines cut by format rather than by season (DISC§10), with the
 * root of their texts: `name`, `variant.<id>` and `sheet.<id>` under it. */
export const FORMAT_DISCIPLINES: Record<string, string> = {
  one_make_cup: "disciplines.oneMakeCup.",
  gt: "disciplines.gt.",
  prototypes: "disciplines.prototypes.",
  touring: "disciplines.touring.",
  formula: "disciplines.formula.",
  american_openwheel: "disciplines.americanOpenwheel.",
  stock_car: "disciplines.stockCar.",
  sport_prototypes: "disciplines.sportPrototypes.",
  karting: "disciplines.karting.",
};

/** The German touring seasons (DISC§13): three eras as variants, years that
 * overlap the British ones. */
const isGerman = (r: Ruleset) => r.variant?.startsWith("german_") ?? false;

/** A ruleset's name on screen: a built-in season or format is named in the
 * player's language, a copy or the user's own keeps its name. */
export function rulesetName(r: Ruleset): string {
  if (r.builtin && r.season && isGerman(r)) return t("disciplines.touring.germanSeason", { year: r.season });
  // A season of the world championship, not of Group C (DISC§12).
  if (r.builtin && r.season && r.discipline === "prototypes" && r.variant === "world")
    return t("disciplines.prototypes.worldSeason", { year: r.season });
  // A past GT season, named by its series and its year (DISC§11).
  if (r.builtin && r.season && r.discipline === "gt")
    return t(`disciplines.gt.season.${r.variant}`, { year: r.season });
  const root = r.builtin && r.discipline ? FORMAT_DISCIPLINES[r.discipline] : undefined;
  // A Group C season is named by its year, not by its shared variant.
  if (root && r.variant && !r.season) return t(`${root}variant.${r.variant}`);
  const key = r.builtin && r.discipline ? DISCIPLINE_SEASON_KEYS[r.discipline] : undefined;
  return key && r.season ? t(key, { year: r.season }) : r.name;
}

/** A built-in variant's short name, without its discipline nor its years
 * (« Group C », « World »), as the frieze and its chips write it
 * (CHAMP§14.1bis); `null` when it has none, then its years say it all. */
export function shortVariantName(discipline: string | null | undefined, variant: string | null | undefined): string | null {
  const root = discipline ? FORMAT_DISCIPLINES[discipline] : undefined;
  return root && variant ? optionalText(`${root}short.${variant}`) : null;
}

/** A ruleset's short name on a chip: its variant's, else its full name. */
export function shortRulesetName(r: Ruleset): string {
  return (r.builtin ? shortVariantName(r.discipline, r.variant) : null) ?? rulesetName(r);
}

/** « Real calendar <year> » for a season that ships its real calendar
 * (CHAMP§7), else null. */
export function realCalendarLabel(r: Pick<Ruleset, "real" | "season">): string | null {
  return r.real?.calendar.length && r.season ? t("championship.real.calendarOf", { year: r.season }) : null;
}

/** The pole or the fastest lap a ruleset gives: the most a race gives when
 * each has its own (DISC§14.2). */
export function bonusOf(r: Ruleset, k: "pole" | "fastest_lap"): number {
  if (r.race_bonuses?.length) return Math.max(...r.race_bonuses.map((b) => b[k]));
  return k === "pole" ? r.pole_points : r.fastest_lap_points;
}

/** A shipped text that may not be written yet: `null` when its key is
 * missing (`t` would show the key itself). */
export function optionalText(key: string): string | null {
  const s = t(key);
  return s === key ? null : s;
}

/** The explanation of a built-in ruleset (DISC§2): a Grand Prix season's era,
 * its text under the era's first year, or a format's own. `null` for a
 * ruleset of no discipline. */
export function eraTextKey(r: Ruleset): string | null {
  const root = r.discipline ? FORMAT_DISCIPLINES[r.discipline] : undefined;
  if (root && r.variant) return `${root}sheet.${r.variant}`;
  if (r.discipline !== "grand_prix" || !r.era) return null;
  return `disciplines.grandPrix.era.y${r.era.slice(0, 4)}`;
}

/** The disciplines whose sheets open on what the discipline itself is, for
 * series a European reader may take for something else (DISC§15, DISC§16),
 * or whose title is not the drivers' (DISC§17), or that runs no single race
 * but session after session up to a final (DISC§18). */
export const DISCIPLINE_ABOUT_KEYS: Record<string, string> = {
  american_openwheel: "disciplines.americanOpenwheel.about",
  stock_car: "disciplines.stockCar.about",
  sport_prototypes: "disciplines.sportPrototypes.about",
  karting: "disciplines.karting.about",
};

/** The disciplines whose seasons add a line to their explanation. */
const NOTE_ROOTS: Record<string, string> = {
  grand_prix: "disciplines.grandPrix.note.",
  touring: "disciplines.touring.note.",
};

/** The line a season adds to its era's explanation, when it has one. */
export function seasonNoteKey(r: Ruleset): string | null {
  const root = r.discipline ? NOTE_ROOTS[r.discipline] : undefined;
  if (!root || !r.has_note || !r.season) return null;
  return isGerman(r) ? `${root}german.y${r.season}` : `${root}y${r.season}`;
}

/** The key of an issue, the weather's own when it comes from the plan. */
export function issueKey(i: ChampionshipIssue): string {
  if (i.code === "weather" && i.weather) return WEATHER_ISSUE_KEYS[i.weather.code];
  return ISSUE_KEYS[i.code as Exclude<IssueCode, "weather">] ?? "championship.issue.unknown";
}

/** An issue's text. */
export const issueText = (i: ChampionshipIssue): string => t(issueKey(i), { subject: i.subject ?? "", lap: i.lap ?? "" });

/** An issue's text where a season's rounds are read together: fuel running
 * short says no lap, each round has its own. */
export function seasonIssueText(i: ChampionshipIssue): string {
  const subject = i.subject ?? "";
  if (i.code === "tank_short") return t("championship.issue.tankShortSeason", { subject });
  if (i.code === "fuel_short_ai" || i.code === "fuel_short_player") return t("championship.issue.fuelShortSeason", { subject });
  return issueText(i);
}

/** A discipline's own name (CHAMP§14.1bis). */
export const disciplineName = (id: string): string =>
  id === "grand_prix" ? t("disciplines.grandPrix.name") : t(`${FORMAT_DISCIPLINES[id]}name`);

/** Why a car is out of the classification: disqualified, or scored no more. */
export const outText = (c: { not_scored: boolean }): string =>
  t(c.not_scored ? "championship.results.notScored" : "championship.results.dsq");

/** What the player did of a race, in a word: `place`, or what took it away. */
export function outcomeText(l: TableLine, place: number | null): string {
  if (l.car.disqualified) return outText(l.car);
  if (l.behind?.kind === "absent") return t("championship.results.absent");
  if (l.behind?.kind === "dnf") return t("championship.results.dnfLap", { n: l.behind.lap });
  return `P${place}`;
}

export type Counted =
  | "rounds" | "entries" | "teams" | "laps" | "days" | "cars" | "drivers" | "roundsRun"
  | "items" | "contacts" | "penalties" | "wins" | "podiums" | "missing" | "ownRounds" | "sprintRounds" | "sprintWeekends" | "reachedRounds" | "seasons" | "formats" | "realSeasons";

/** « 23 rounds », « 1 round »: a number and what it counts. */
export function counted(what: Counted, n: number): string {
  return t(`championship.count.${what}`, { count: n });
}

/** The weekend a season advises (DISC§3). */
export const ADVISED_FORMAT_KEYS: Record<string, string> = {
  grand_prix: "disciplines.format.grandPrix",
  grand_prix_two_qualifying: "disciplines.format.grandPrixTwoQualifying",
  grand_prix_or_sprint: "disciplines.format.grandPrixOrSprint",
  grand_prix_knockout: "disciplines.format.grandPrixKnockout",
  grand_prix_knockout_or_sprint: "disciplines.format.grandPrixKnockoutOrSprint",
  grand_prix_one_lap: "disciplines.format.grandPrixOneLap",
  grand_prix_one_lap_single: "disciplines.format.grandPrixOneLapSingle",
  one_make_single: "disciplines.format.oneMakeSingle",
  one_make_double: "disciplines.format.oneMakeDouble",
  one_make_double_two_practices: "disciplines.format.oneMakeDoubleTwoPractices",
  one_make_reverse_grid: "disciplines.format.oneMakeReverseGrid",
  endurance_by_driver: "disciplines.format.endurance",
  endurance: "disciplines.format.enduranceSingle",
  touring_two_races: "disciplines.format.touringTwoRaces",
  touring_sprint_feature: "disciplines.format.touringSprintFeature",
  sprint_feature_top10: "disciplines.format.sprintFeatureTop10",
  sprint_feature_top12: "disciplines.format.sprintFeatureTop12",
  feature_sprint_top8: "disciplines.format.featureSprintTop8",
  three_races_reversed: "disciplines.format.threeRacesReversed",
  regional_two_races: "disciplines.format.regionalTwoRaces",
  regional_three_races: "disciplines.format.regionalThreeRaces",
  formula_four_three_races: "disciplines.format.formulaFourThreeRaces",
  heats_and_final: "disciplines.format.heatsAndFinal",
  touring_single: "disciplines.format.touringSingle",
  touring_two_stage: "disciplines.format.touringTwoStage",
  oval: "disciplines.format.oval",
  oval_heats_and_final: "disciplines.format.ovalHeatsAndFinal",
  karting_international: "disciplines.format.kartingInternational",
  karting_monotype: "disciplines.format.kartingMonotype",
};

/** The grid a season advises (DISC§3). */
export const ADVISED_GRID_KEYS: Record<string, string> = {
  qualifying: "disciplines.grid.qualifying",
  best_of_two_qualifying: "disciplines.grid.bestOfTwoQualifying",
  average_qualifying: "disciplines.grid.averageQualifying",
  by_class: "disciplines.grid.byClass",
};

/** What Pit Box judges of a season (DISC§5), in the data's order. */
export type JudgedRule = Exclude<keyof Judged, "params" | "period">;
export const JUDGED_KEYS: Record<JudgedRule, string> = {
  track_limits: "disciplines.judged.trackLimits",
  jump_start: "disciplines.judged.jumpStart",
  rolling_start: "disciplines.judged.rollingStart",
  refuelling_banned: "disciplines.judged.refuellingBanned",
  tyre_change_banned: "disciplines.judged.tyreChangeBanned",
  two_dry_compounds: "disciplines.judged.twoDryCompounds",
  drs_one_second: "disciplines.judged.drsOneSecond",
  pit_lane_speed: "disciplines.judged.pitLaneSpeed",
  mandatory_stop: "disciplines.judged.mandatoryStop",
  driving_times: "disciplines.judged.drivingTimes",
  fuel_allocation: "disciplines.judged.fuelAllocation",
  safety_car: "disciplines.judged.safetyCar",
};

/** What becomes of the lapped cars under the safety car (DISC§6.4). */
export const SAFETY_CAR_LAPPED_KEYS: Record<SafetyCarLapped, string> = {
  stay: "disciplines.sheet.safetyCarStay",
  unlap: "disciplines.sheet.safetyCarUnlap",
  lucky_dog: "disciplines.sheet.safetyCarLuckyDog",
};

/** The rule an automatic penalty was given for (DISC§6), by the id the
 * referee stores as its reason. */
const RULE_KEYS: Record<string, string> = {
  track_limits: JUDGED_KEYS.track_limits,
  jump_start: JUDGED_KEYS.jump_start,
  pit_lane_speed: JUDGED_KEYS.pit_lane_speed,
  refuelling: JUDGED_KEYS.refuelling_banned,
  tyre_change: JUDGED_KEYS.tyre_change_banned,
  two_dry_compounds: JUDGED_KEYS.two_dry_compounds,
  mandatory_stop: JUDGED_KEYS.mandatory_stop,
  driving_times: JUDGED_KEYS.driving_times,
  fuel_allocation: JUDGED_KEYS.fuel_allocation,
  safety_car: JUDGED_KEYS.safety_car,
};

/** A penalty's reason as shown: the rule's name for an automatic one, the
 * player's words otherwise. */
export function penaltyReason(p: Penalty): string {
  const key = p.source === "auto" ? RULE_KEYS[p.reason] : undefined;
  return key ? t(key) : p.reason;
}

/** How far the scales reach (DISC§4.2), for the editor and the sheet. */
export const REACH_KEYS: Record<ScaleReach, string> = {
  listed: "championship.ruleset.reachListed",
  repeat_last: "disciplines.sheet.reachRepeatLast",
  field_size: "disciplines.sheet.reachFieldSize",
  repeat_last_finishers: "disciplines.sheet.reachRepeatLastFinishers",
};

/** What a season had that Pit Box does not judge (DISC§18). */
export const UNJUDGED_KEYS: Record<string, string> = {
  make_ballast: "disciplines.unjudged.makeBallast",
  two_group_qualifying: "disciplines.unjudged.twoGroupQualifying",
  safety_car: "disciplines.unjudged.safetyCar",
  virtual_safety_car: "disciplines.unjudged.virtualSafetyCar",
  single_lap_qualifying: "disciplines.unjudged.singleLapQualifying",
  knockout_qualifying: "disciplines.unjudged.knockoutQualifying",
  rolling_start: "disciplines.unjudged.rollingStart",
  split_pit_window: "disciplines.unjudged.splitPitWindow",
  pro_am: "disciplines.unjudged.proAm",
  superpole: "disciplines.unjudged.superpole",
  one_qualifying_per_class: "disciplines.unjudged.oneQualifyingPerClass",
  endurance_cup: "disciplines.unjudged.enduranceCup",
  other_classes: "disciplines.unjudged.otherClasses",
  push_to_pass: "disciplines.unjudged.pushToPass",
  four_lap_qualifying: "disciplines.unjudged.fourLapQualifying",
  le_mans_start: "disciplines.unjudged.leMansStart",
  hill_climbs: "disciplines.unjudged.hillClimbs",
  success_ballast: "disciplines.unjudged.successBallast",
  restrictors: "disciplines.unjudged.restrictors",
  driving_times: "disciplines.unjudged.drivingTimes",
  endurance_stops: "disciplines.unjudged.enduranceStops",
  min_stop_time: "disciplines.unjudged.minStopTime",
  three_part_qualifying: "disciplines.unjudged.threePartQualifying",
};

/** The advised value of one season setting, in words. */
export function advisedValue(r: Recommended, setting: RecommendedSetting): string {
  if (setting === "format") return t(ADVISED_FORMAT_KEYS[r.format] ?? r.format);
  if (setting === "grid") return t(ADVISED_GRID_KEYS[r.grid] ?? r.grid);
  const on = setting === "rule_107" ? r.rule_107 : r.tyre_blankets;
  return t(on ? "championship.cond.on" : "championship.cond.off");
}

/** Which round scores count, as the real season had them (DISC§4.1). */
/** Who scores for a team under a ruleset (DISC§4.2, DISC§17.2), in a sentence. */
export function teamScoringText(r: Ruleset): string {
  if (r.team.makes_title) return t("disciplines.sheet.teamsMakesTitle");
  if (r.team.no_standings) return t("disciplines.sheet.teamsNone");
  if (r.team.best_per_session === 1) return t("disciplines.sheet.teamsBest");
  if (r.team.best_per_session) return t("disciplines.sheet.teamsBestN", { n: r.team.best_per_session });
  return t("disciplines.sheet.teamsAll");
}

/** A real weekend in a line: each session, with its length or distance. */
export function realWeekendText(real: RealSeason): string {
  return real.weekend
    .map((s) => {
      const name = t(SESSION_KEYS[s.kind]);
      if (s.minutes) return `${name} ${t("championship.real.minutes", { n: s.minutes })}`;
      if (s.km) return `${name} ${t("championship.real.km", { from: s.km[0], to: s.km[1] })}`;
      return name;
    })
    .join(" · ");
}

/** A per-class field in a line, in the ruleset's order: "19 Hypercar, 18 LMGT3". */
export function classCountsText(counts: Record<string, number | null>, r: Pick<Ruleset, "car_classes">): string {
  return r.car_classes
    .filter((c) => c.id in counts)
    .map((c) =>
      counts[c.id] === null
        ? t("championship.wizard.classStaysEmpty", { name: carClassName(c) })
        : `${counts[c.id]} ${carClassName(c)}`,
    )
    .join(", ");
}

/** A real field in a line: its teams, then the cars outside them by category. */
export function realFieldText(f: RealField, r: Ruleset): string {
  if (f.classes && Object.keys(f.classes).length) return classCountsText(fieldPlanOf(r.categories, f, 0).counts, r);
  const others = Object.entries(f.others).map(([id, count]) => {
    const k = r.categories.find((c) => c.id === id);
    // A series without categories still counts its "independent" cars.
    return t("championship.real.ofCategory", { count, name: categoryName(k ?? { id }) });
  });
  return [t("championship.field.teamsOf", { count: f.teams, size: f.cars_per_team }), ...others].join(" · ");
}

/** A real field in a sentence (CHAMP§14.1bis): each class with its teams and
 * its cars alone, else as `realFieldText`. */
export function realFieldLine(f: RealField, r: Ruleset): string {
  if (!f.classes || !Object.keys(f.classes).length) return realFieldText(f, r);
  return r.car_classes
    .filter((k) => f.classes![k.id])
    .map((k) => {
      const c = f.classes![k.id];
      const alone = Object.values(c.others).reduce((a, b) => a + b, 0);
      return t("championship.wizard.realClass", {
        count: c.teams * c.cars_per_team + alone,
        name: carClassName(k),
        teams: c.teams,
        size: c.cars_per_team,
        alone,
      });
    })
    .join(", ");
}

export function retainedText(r: Retained): string {
  if (r.kind === "best") return t("disciplines.sheet.retainedBest", { n: r.n, of: r.of });
  if (r.kind === "halves")
    return t("disciplines.sheet.retainedHalves", {
      k1: r.first.kept,
      r1: r.first.rounds,
      k2: r.second.kept,
      r2: r.second.rounds,
    });
  return t("disciplines.sheet.retainedAll");
}

/** What a qualified driver restarts from (DISC§4.9), in one line. */
export function resetText(r: PlayoffReset): string {
  return [
    t("disciplines.playoffs.reset", { n: r.base }),
    r.per_win ? t("disciplines.playoffs.perWin", { n: r.per_win }) : null,
    r.per_stage_win ? t("disciplines.playoffs.perStageWin", { n: r.per_stage_win }) : null,
    r.by_place.length ? t("disciplines.playoffs.byPlace", { list: r.by_place.join(" · ") }) : null,
  ]
    .filter(Boolean)
    .join(" · ");
}

/** A season's final phase (DISC§4.9), one line per step, for its sheet. */
export function playoffLines(p: Playoffs): string[] {
  const who = [
    t("disciplines.playoffs.qualified", { n: p.qualified, of: p.regular_rounds }),
    p.winners_first ? t("disciplines.playoffs.winnersFirst") : null,
    p.within_points != null ? t("disciplines.playoffs.within", { n: p.within_points }) : null,
    p.wildcards ? t("disciplines.playoffs.wildcards", { ...p.wildcards }) : null,
  ];
  return [
    t("disciplines.playoffs.phase", { n: p.rounds - p.regular_rounds, of: p.rounds }),
    who.filter(Boolean).join(" · "),
    resetText(p.reset),
    ...p.cuts.map((c) => t("disciplines.playoffs.cut", { races: c.races, keep: c.keep }) + " " + resetText(c.reset)),
    p.win_advances ? t("disciplines.playoffs.winAdvances") : null,
    p.final_race ? t("disciplines.playoffs.final") : null,
  ].filter((l): l is string => !!l);
}

/** Which round scores count on this calendar, and where it was transposed
 * from when the calendar is not the real season's (DISC§4.1). `null` when
 * every result counts. */
export function transposedText(ruleset: Ruleset, on: RetainedRounds, rounds: number): string | null {
  const real = ruleset.retained;
  if (on.kind === "best" && real.kind === "best") {
    if (on.n === real.n && rounds === real.of) return t("championship.retained.best", { n: on.n, rounds });
    return t("championship.retained.transposed", { n: on.n, rounds, real: real.n, of: real.of, season: ruleset.season ?? "" });
  }
  if (on.kind === "halves") {
    const text = t("disciplines.sheet.retainedHalves", {
      k1: on.first.kept,
      r1: on.first.rounds,
      k2: on.second.kept,
      r2: on.second.rounds,
    });
    const same =
      real.kind === "halves" &&
      real.first.kept === on.first.kept &&
      real.first.rounds === on.first.rounds &&
      real.second.kept === on.second.kept &&
      real.second.rounds === on.second.rounds;
    return same ? text : t("championship.retained.halvesTransposed", { text, season: ruleset.season ?? "" });
  }
  if (on.kind === "all" && on.dropped > 0) return t("championship.chip.dropped", { n: on.dropped });
  return null;
}

/** A calendar date (`YYYY-MM-DD`) as the language writes it, read in UTC: in
 * local time it is the day before, west of Greenwich. */
export const calendarDate = (iso: string): string =>
  new Date(`${iso}T00:00:00Z`).toLocaleDateString(i18n.locale, { dateStyle: "medium", timeZone: "UTC" });

/** Day `day` of a round's weekend as a weekday (« Sat », or « Saturday 27
 * April » with `long`); `null` for an undated round (CHAMP§6.3). */
export function weekdayLabel(round: Round, day: number, long = false): string | null {
  const iso = weekendDay(round, day);
  if (!iso) return null;
  return new Date(`${iso}T00:00:00Z`).toLocaleDateString(
    i18n.locale,
    long ? { weekday: "long", day: "numeric", month: "long", timeZone: "UTC" } : { weekday: "short", timeZone: "UTC" },
  );
}

/** The same, or « Day −1 » when the round has no date. */
export function dayLabel(round: Round, day: number, long = false): string {
  return weekdayLabel(round, day, long) ?? t("championship.agenda.dayOffset", { n: day });
}

/** A session within its day: its kind, numbered when the round runs several,
 * its stage of a knockout (« Q2 », DISC§9.4), or « Sprint qualifying ». */
export function sessionName(view: ChampionshipView, round: Round, rank: number, kind = round.sessions[rank]?.kind): string {
  const status = view.rounds.find((r) => r.round_id === round.id);
  const stages = status?.knockouts.find((k) => k.some((s) => s.session === rank));
  if (stages) return t("championship.agenda.stage", { n: stages.findIndex((s) => s.session === rank) + 1 });
  const sprint = sprintQualifying(round.sessions, status?.grids.map((g) => g?.runs) ?? []);
  if (rank === sprint) return t("championship.session.sprintQualifying");
  const n = sessionNumber(round.sessions, rank, sprint);
  return n === null ? t(SESSION_KEYS[kind]) : `${t(SESSION_KEYS[kind])} ${n}`;
}

/** A session of a round as the results name it: its name, after its weekday
 * when the weekend runs on several days. */
export function sessionLabel(view: ChampionshipView, round: Round, rank: number, kind: SessionKind): string {
  const launches = view.rounds.find((r) => r.round_id === round.id)?.launches ?? [];
  const day = launches.find((l) => l.sessions.includes(rank))?.day;
  const several = new Set(launches.map((l) => l.day)).size > 1;
  const weekday = several && day !== undefined ? weekdayLabel(round, day) : null;
  const name = sessionName(view, round, rank, kind);
  return weekday ? `${weekday} · ${name}` : name;
}

/** The built-in driver categories (CHAMP§7.3): name and meaning. */
const CATEGORY_KEYS: Record<string, [string, string]> = {
  pro: ["championship.category.pro", "championship.categoryHint.pro"],
  gold: ["championship.category.gold", "championship.categoryHint.gold"],
  silver: ["championship.category.silver", "championship.categoryHint.silver"],
  bronze: ["championship.category.bronze", "championship.categoryHint.bronze"],
  platinum: ["championship.category.platinum", "championship.categoryHint.platinum"],
  works: ["championship.category.works", "championship.categoryHint.works"],
  independent: ["championship.category.independent", "championship.categoryHint.independent"],
  rookie: ["championship.category.rookie", "championship.categoryHint.rookie"],
  regular: ["championship.category.regular", "championship.categoryHint.regular"],
  pro_am: ["championship.category.proAm", "championship.categoryHint.proAm"],
  am: ["championship.category.am", "championship.categoryHint.am"],
};

/** A category's name: the user's own, else the built-in one's in the player's language. */
export function categoryName(c: Pick<DriverCategory, "id" | "name">): string {
  const keys = CATEGORY_KEYS[c.id];
  return c.name ?? (keys ? t(keys[0]) : c.id);
}

/** What a category means, for the badge's tooltip. */
export function categoryHint(c: DriverCategory): string {
  const keys = CATEGORY_KEYS[c.id];
  const band = t("championship.categoryBand", { min: c.ai_level[0], max: c.ai_level[1] });
  return !c.name && keys ? `${t(keys[1])}\n${band}` : band;
}

export const carClassName = (c: CarClass): string => c.name ?? c.id.toUpperCase();

/** A class table's title: its car class, its category, or both. */
export function classTitle(r: Ruleset, k: ClassKey): string {
  const car = r.car_classes.find((c) => c.id === k.car_class);
  const cat = r.categories.find((c) => c.id === k.category);
  return [car && carClassName(car), cat && categoryName(cat)].filter(Boolean).join(" · ");
}

/** An event's name: the user's own, else its length (DISC§4.5). */
export function eventName(e: EventScale): string {
  if (e.name) return e.name;
  if (e.race_km) return t("championship.event.km", { n: e.race_km });
  const m = e.race_minutes;
  if (!m) return e.id;
  return m % 60 === 0 ? t("championship.event.hours", { n: m / 60 }) : t("championship.event.minutes", { n: m });
}

/** A driving time: « 45 min », « 1 h 30 ». */
export function durationText(minutes: number): string {
  const m = Math.round(minutes);
  return m < 60
    ? t("championship.wizard.minutes", { n: m })
    : t("championship.wizard.hours", { h: Math.floor(m / 60), m: String(m % 60).padStart(2, "0") });
}
/** A race's length, whole hours without their minutes: « 24 h ». */
export const lengthText = (minutes: number) =>
  minutes % 60 === 0 ? t("championship.wizard.hoursOnly", { h: minutes / 60 }) : durationText(minutes);
