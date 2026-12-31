// What a session's rules say to the player, line by line, before it runs
// (DISC§7.5): what counts in a qualifying, what the places pay, then what
// Pit Box judges in a race. Each line is an i18n key and its numbers; the
// round page says them under the session.
import type { RaceSanctions, SafetyCarLapped, SessionRules } from "./championship";
import { JUDGED_KEYS } from "./labels";

export interface RuleLine {
  key: string;
  params?: Record<string, number>;
}

/** The running order of a one-lap qualifying (DISC§9.5). */
const ONE_LAP_ORDER_KEYS = {
  standings: "championship.rules.oneLapStandings",
  previous_race: "championship.rules.oneLapPreviousRace",
  reversed_previous_race: "championship.rules.oneLapReversedPreviousRace",
  reversed_first: "championship.rules.oneLapReversedFirst",
};

export function ruleLines(rules: SessionRules | undefined): RuleLine[] {
  if (!rules) return [];
  const out: RuleLine[] = [];
  if (rules.counts === "best_lap") out.push({ key: "championship.rules.bestLap" });
  if (rules.counts === "one_flying_lap") out.push({ key: "championship.rules.oneFlyingLap" });
  if (rules.one_lap) {
    const { order, place, race_fuel } = rules.one_lap;
    out.push({ key: ONE_LAP_ORDER_KEYS[order] });
    if (place) out.push({ key: "championship.rules.oneLapPlace", params: { n: place[0], of: place[1] } });
    if (race_fuel) out.push({ key: "championship.rules.oneLapRaceFuel" });
  }
  const places = rules.pay.places;
  const scoring = places.filter((p) => p > 0).length;
  if (rules.counts && places.length === 1 && places[0] > 0) {
    out.push({ key: "championship.rules.pole", params: { points: places[0] } });
  } else if (rules.counts && scoring > 0) {
    out.push({ key: "championship.rules.qualifyingPoints", params: { n: scoring } });
  } else if (scoring > 0) {
    out.push({ key: "championship.rules.points", params: { n: scoring, first: places[0] } });
  }
  if (rules.pay.lap_led > 0) out.push({ key: "championship.rules.lapLed", params: { points: rules.pay.lap_led } });
  if (rules.fastest_lap > 0) {
    out.push(
      rules.fastest_lap_within != null
        ? { key: "championship.rules.fastestLapWithin", params: { points: rules.fastest_lap, n: rules.fastest_lap_within } }
        : { key: "championship.rules.fastestLap", params: { points: rules.fastest_lap } },
    );
  }
  const s = rules.sanctions;
  if (!s) return out;
  if (s.rolling_start) out.push({ key: JUDGED_KEYS.rolling_start });
  if (s.stages?.length) out.push({ key: "championship.rules.stages", params: { n: s.stages.length + 1 } });
  const stop = s.mandatory_stop;
  if (stop) {
    const tyres: Record<string, number> = stop.min_tyres > 0 ? { tyres: stop.min_tyres } : {};
    out.push(
      stop.from_percent != null && stop.to_percent != null
        ? {
            key: stop.min_tyres > 0 ? "championship.rules.stopPercentTyres" : "championship.rules.stopPercent",
            params: { from: stop.from_percent, to: stop.to_percent, ...tyres },
          }
        : {
            key: "championship.rules.stopMinutes",
            // Brought to a shortened race, a window falls between two minutes.
            params: {
              from: Math.round(stop.from_ms / 60000),
              to: Math.round(stop.to_ms / 60000),
              seconds: stop.min_ms / 1000,
            },
          },
    );
  }
  if (stop && (stop.count ?? 1) > 1) out.push({ key: "championship.rules.stopCount", params: { n: stop.count! } });
  if (stop?.driver_change) out.push({ key: "championship.rules.stopDriverChange" });
  if (s.track_limits) {
    out.push({ key: "championship.rules.trackLimits", params: { ...s.track_limits } });
  }
  if (s.jump_start) out.push({ key: JUMP_START_KEYS[s.jump_start] });
  // The season's own gap and lap: an edited ruleset may differ from the one second.
  if (s.drs) out.push({ key: "championship.rules.drs", params: { seconds: s.drs.gap_ms / 1000, lap: s.drs.from_lap } });
  if (s.pit_lane_speed) out.push({ key: JUDGED_KEYS.pit_lane_speed });
  if (s.refuelling_banned) out.push({ key: JUDGED_KEYS.refuelling_banned });
  if (s.tyre_change_banned) out.push({ key: JUDGED_KEYS.tyre_change_banned });
  if (s.two_dry_compounds) out.push({ key: JUDGED_KEYS.two_dry_compounds });
  if (rules.fuel_allocation) out.push({ key: JUDGED_KEYS.fuel_allocation });
  if (s.driving) out.push(...drivingLines(s.driving));
  if (s.safety_car) {
    out.push({ key: s.safety_car.pits_closed ? "championship.rules.safetyCarPitsClosed" : JUDGED_KEYS.safety_car });
    out.push({ key: LAPPED_KEYS[s.safety_car.lapped ?? "stay"] });
    const kmh = s.safety_car.virtual_kmh;
    if (s.safety_car.virtual) {
      out.push(
        kmh
          ? { key: "championship.rules.fullCourseYellow", params: { kmh } }
          : { key: "championship.rules.virtualSafetyCar" },
      );
      if (s.safety_car.virtual_pits_closed) out.push({ key: "championship.rules.virtualPitsClosed" });
    }
  }
  return out;
}

/** A line's numbers as `locale` writes them (0,8 in French), to one decimal;
 * no grouping, a lap number is not a quantity. */
export function localParams(
  params: Record<string, number> | undefined,
  locale: string,
): Record<string, string> | undefined {
  if (!params) return undefined;
  const fmt = new Intl.NumberFormat(locale, { maximumFractionDigits: 1, useGrouping: false });
  return Object.fromEntries(Object.entries(params).map(([k, v]) => [k, fmt.format(v)]));
}

const JUMP_START_KEYS: Record<NonNullable<RaceSanctions["jump_start"]>, string> = {
  drive_through: "championship.rules.jumpStartDriveThrough",
  graduated: "championship.rules.jumpStartGraduated",
  drive_through_or_stop_and_go: "championship.rules.jumpStartDriveThroughOrStopAndGo",
  minute_added: "championship.rules.jumpStartMinuteAdded",
  stop_and_go: "championship.rules.jumpStartStopAndGo",
};

const LAPPED_KEYS: Record<SafetyCarLapped, string> = {
  stay: "championship.rules.lappedStay",
  unlap: "championship.rules.lappedUnlap",
  lucky_dog: "championship.rules.lappedLuckyDog",
};

/** Each driving time the season sets, in minutes; the rule's name alone when it sets none. */
function drivingLines(d: NonNullable<RaceSanctions["driving"]>): RuleLine[] {
  const limits: [number | null | undefined, string][] = [
    [d.max_stint_ms, "championship.rules.maxStint"],
    [d.max_continuous_ms, "championship.rules.maxContinuous"],
    [d.min_driver_ms, "championship.rules.minDriver"],
    [d.max_driver_ms, "championship.rules.maxDriver"],
  ];
  const lines = limits
    .filter(([ms]) => ms != null)
    .map(([ms, key]) => ({ key, params: { minutes: Math.round(ms! / 60000) } }));
  return lines.length ? lines : [{ key: JUDGED_KEYS.driving_times }];
}
