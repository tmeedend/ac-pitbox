// What a session's rules say to the player, line by line, before it runs
// (DISC§7.5): what counts in a qualifying, what the places pay, then what
// Pit Box judges in a race. Each line is an i18n key and its numbers; the
// round page says them under the session.
import type { SessionRules } from "./championship";
import { JUDGED_KEYS } from "./labels";

export interface RuleLine {
  key: string;
  params?: Record<string, number>;
}

export function ruleLines(rules: SessionRules | undefined): RuleLine[] {
  if (!rules) return [];
  const out: RuleLine[] = [];
  if (rules.counts === "best_lap") out.push({ key: "championship.rules.bestLap" });
  if (rules.counts === "one_flying_lap") out.push({ key: "championship.rules.oneFlyingLap" });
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
            params: { from: stop.from_ms / 60000, to: stop.to_ms / 60000, seconds: stop.min_ms / 1000 },
          },
    );
  }
  if (s.track_limits) {
    out.push({ key: "championship.rules.trackLimits", params: { ...s.track_limits } });
  }
  if (s.jump_start) out.push({ key: JUDGED_KEYS.jump_start });
  if (s.drs) out.push({ key: JUDGED_KEYS.drs_one_second });
  if (s.pit_lane_speed) out.push({ key: JUDGED_KEYS.pit_lane_speed });
  if (s.refuelling_banned) out.push({ key: JUDGED_KEYS.refuelling_banned });
  if (s.tyre_change_banned) out.push({ key: JUDGED_KEYS.tyre_change_banned });
  if (s.two_dry_compounds) out.push({ key: JUDGED_KEYS.two_dry_compounds });
  if (rules.fuel_allocation) out.push({ key: JUDGED_KEYS.fuel_allocation });
  if (s.driving) out.push({ key: JUDGED_KEYS.driving_times });
  if (s.safety_car) {
    out.push({ key: s.safety_car.pits_closed ? "championship.rules.safetyCarPitsClosed" : JUDGED_KEYS.safety_car });
  }
  return out;
}
