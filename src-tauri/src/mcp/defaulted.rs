//! What a proposal leaves to Pit Box's defaults (MCP§5), said back by every
//! writing tool so a default never passes for a choice. Read from the raw
//! arguments: once deserialized, an absent value is indistinguishable from
//! its default.

use std::collections::HashSet;

use serde_json::Value;

/// The conditions an assistant is expected to choose, or ask about.
const CONDITIONS: [&str; 11] = [
    "practice_min",
    "qualifying_min",
    "race_laps",
    "weather",
    "time_hours",
    "time_multiplier",
    "wear_follows_time",
    "damage",
    "fuel_rate",
    "tyre_wear",
    "tyre_blankets",
];

/// What a proposal leaves to Pit Box (MCP§5): a condition set nowhere —
/// season, round, launch, or as a session's own length —, AI strength, the
/// default ruleset, an opponent without a livery. Read from the raw arguments:
/// once deserialized, an absent season condition is indistinguishable from
/// its default. Said back so a default never passes for a choice.
pub fn championship(raw: &Value) -> Vec<&'static str> {
    fn note(set: &mut HashSet<&'static str>, overrides: &Value) {
        // A key sent as `null` is a condition left to the default, not a choice.
        let keys = overrides
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(_, v)| !v.is_null());
        set.extend(keys.filter_map(|(k, _)| CONDITIONS.into_iter().find(|c| c == k)));
    }
    let mut set = HashSet::new();
    let settings = &raw["settings"];
    note(&mut set, &settings["conditions"]);
    let rounds = raw["rounds"].as_array().map(Vec::as_slice).unwrap_or_default();
    for r in rounds {
        note(&mut set, &r["overrides"]);
    }
    // Sessions, and the former shape's launches of sessions; the overrides of
    // a day, and those of a former launch.
    let lists = settings["format"]
        .as_array()
        .into_iter()
        .chain(rounds.iter().filter_map(|r| r["sessions"].as_array()))
        .chain(rounds.iter().filter_map(|r| r["launches"].as_array()))
        .flatten();
    for r in rounds {
        for day in r["days"].as_object().into_iter().flatten() {
            note(&mut set, day.1);
        }
    }
    for item in lists {
        note(&mut set, &item["overrides"]);
        let sessions = item["sessions"]
            .as_array()
            .map_or_else(|| std::slice::from_ref(item), Vec::as_slice);
        for s in sessions {
            if !s["duration"].is_null() {
                set.insert(match s["kind"].as_str() {
                    Some("practice") => "practice_min",
                    Some("qualifying" | "qualifying_by_exit" | "one_lap_qualifying") => "qualifying_min",
                    _ => "race_laps",
                });
            }
        }
    }
    let mut out: Vec<&'static str> = CONDITIONS.into_iter().filter(|c| !set.contains(c)).collect();
    if raw["ruleset_id"].is_null() && raw["ruleset"].is_null() {
        out.push("ruleset");
    }
    let opponents = raw["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["is_player"] != true);
    out.extend(opponent_defaults(
        opponents,
        !settings["ai_level"].is_null(),
        !raw["grid"].is_null(),
    ));
    out
}

/// What a saved session leaves to the session screen's defaults: the player's
/// livery, the start time and the weather always; for a race, its length,
/// the practice and qualifying before it (none when absent) and the start
/// position; for a race or a track day, the field's strength and liveries.
/// The temperature is not said, as for a championship: it follows the weather.
pub fn session(raw: &Value) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = ["car_skin", "time_hours", "weather"]
        .into_iter()
        .filter(|k| raw[k].is_null())
        .collect();
    let kind = raw["session_type"].as_str();
    if kind == Some("race") {
        out.extend(
            ["laps", "practice_minutes", "qualify_minutes", "start_mode"]
                .into_iter()
                .filter(|k| raw[k].is_null()),
        );
    }
    if matches!(kind, Some("race" | "trackday")) {
        let opponents = raw["opponents"].as_array().into_iter().flatten();
        out.extend(opponent_defaults(
            opponents,
            !raw["ai_level"].is_null(),
            !raw["grid"].is_null(),
        ));
    }
    out
}

/// What a saved grid leaves to Pit Box: the strength of its field and the
/// liveries of its opponents.
pub fn grid(raw: &Value) -> Vec<&'static str> {
    let level_set = !raw["ai_level_min"].is_null() || !raw["ai_level_max"].is_null();
    opponent_defaults(raw["opponents"].as_array().into_iter().flatten(), level_set, false)
}

/// What a weather plan leaves to Pit Box: what its slots do once the last one
/// is over, or how long a recipe's draw lasts.
pub fn weather_plan(raw: &Value) -> Vec<&'static str> {
    let mut out = Vec::new();
    if !raw["slots"].is_null() && raw["loop_at_end"].is_null() {
        out.push("loop_at_end");
    }
    if !raw["recipe"].is_null() && raw["recipe"]["target_duration_min"].is_null() {
        out.push("target_duration_min");
    }
    out
}

/// What a field of opponents leaves to Pit Box: the AI strength, when neither
/// the field (`level_set`) nor every opponent sets it, and a livery, when one
/// opponent has none. A saved grid named beside them (`grid`) is the user's
/// own choice: its opponents count as chosen.
fn opponent_defaults<'a>(opponents: impl Iterator<Item = &'a Value>, level_set: bool, grid: bool) -> Vec<&'static str> {
    let opponents: Vec<&Value> = opponents.collect();
    let each_has_level = opponents.iter().all(|e| !e["ai_level"].is_null());
    let mut out = Vec::new();
    if !level_set && !(each_has_level && (!opponents.is_empty() || grid)) {
        out.push("ai_level");
    }
    if opponents.iter().any(|e| e["skin"].is_null()) {
        out.push("skin");
    }
    out
}

#[cfg(test)]
mod tests;
