use super::*;
use pitbox_championship::conditions::ConditionOverrides;

/// MCP§5: what a proposal leaves to Pit Box is said back — a condition set
/// nowhere, the default ruleset, an opponent without a livery — and a value
/// given at any level, a session's own length included, is the assistant's.
#[test]
fn what_the_proposal_left_to_defaults_is_said_back() {
    let bare = serde_json::json!({
        "name": "Cup",
        "rounds": [{"track_id": "ks_monza"}],
        "entries": [
            {"is_player": true, "car_id": "ks_ferrari_488_gt3"},
            {"car_id": "ks_ferrari_488_gt3"}
        ]
    });
    let left = championship(&bare);
    for key in [
        "race_laps",
        "weather",
        "fuel_rate",
        "tyre_wear",
        "ai_level",
        "ruleset",
        "skin",
    ] {
        assert!(left.contains(&key), "{key} left to Pit Box: {left:?}");
    }

    let chosen = serde_json::json!({
        "name": "Cup",
        "ruleset_id": "f1_1991",
        "settings": {
            "ai_level": 90,
            "conditions": {"weather": {"type": "real"}},
            "format": [{"sessions": [{"kind": "race", "duration": 25}]}]
        },
        "rounds": [{
            "track_id": "ks_monza",
            "overrides": {"time_multiplier": 3},
            "launches": [{"overrides": {"wear_follows_time": true}, "sessions": [{"kind": "qualifying", "duration": 15}]}]
        }],
        "entries": [
            {"is_player": true, "car_id": "ks_ferrari_488_gt3"},
            {"car_id": "ks_ferrari_488_gt3", "skin": "red"}
        ]
    });
    let left = championship(&chosen);
    for key in [
        "race_laps",
        "qualifying_min",
        "weather",
        "time_multiplier",
        "wear_follows_time",
        "ai_level",
        "ruleset",
        "skin",
    ] {
        assert!(!left.contains(&key), "{key} was chosen: {left:?}");
    }
    assert!(left.contains(&"fuel_rate"), "still left: {left:?}");
}

/// MCP§5: an override sent as `null`, opponents each given their strength,
/// and the opponents of a saved grid: what counts as chosen and what does not.
#[test]
fn a_null_override_is_a_default_and_per_entry_strength_is_a_choice() {
    let null_override = serde_json::json!({
        "name": "Cup",
        "settings": {"conditions": {"weather": null, "fuel_rate": 2}},
        "rounds": [{"track_id": "ks_monza"}],
        "entries": [{"car_id": "ks_ferrari_488_gt3", "skin": "red", "ai_level": 95}]
    });
    let left = championship(&null_override);
    assert!(
        left.contains(&"weather"),
        "a null weather is still the default: {left:?}"
    );
    assert!(!left.contains(&"fuel_rate"), "fuel_rate was chosen: {left:?}");
    assert!(!left.contains(&"ai_level"), "every opponent has its strength: {left:?}");

    let one_without = serde_json::json!({
        "name": "Cup",
        "rounds": [{"track_id": "ks_monza"}],
        "entries": [{"car_id": "a", "ai_level": 95}, {"car_id": "b"}]
    });
    assert!(
        championship(&one_without).contains(&"ai_level"),
        "an opponent left at the default"
    );

    let grid = serde_json::json!({
        "name": "Cup",
        "grid": "My grid",
        "rounds": [{"track_id": "ks_monza"}],
        "entries": [{"is_player": true, "car_id": "a"}]
    });
    let left = championship(&grid);
    assert!(
        !left.contains(&"ai_level") && !left.contains(&"skin"),
        "a saved grid is the user's: {left:?}"
    );
}

/// `CONDITIONS` names every override an assistant should choose: a field
/// added to `ConditionOverrides` must be listed there or here on purpose.
#[test]
fn conditions_cover_every_override() {
    // No `..Default::default()`: a new field breaks the build here.
    let all = ConditionOverrides {
        practice_min: Some(1),
        qualifying_min: Some(1),
        race_laps: Some(1),
        weather: Some(serde_json::from_value(serde_json::json!({"type": "real"})).unwrap()),
        time_hours: Some(1.0),
        ambient_c: Some(1),
        road_c: Some(1),
        track_state: Some(serde_json::json!({})),
        time_multiplier: Some(1),
        weather_minutes: Some(1),
        wear_follows_time: Some(true),
        damage: Some(1),
        fuel_rate: Some(1),
        tyre_wear: Some(1),
        tyre_blankets: Some(true),
    };
    // Follow from the weather or the time of day, never asked for alone.
    let derived = ["ambient_c", "road_c", "track_state", "weather_minutes"];
    let value = serde_json::to_value(all).unwrap();
    let mut keys: Vec<&str> = value.as_object().unwrap().keys().map(String::as_str).collect();
    let mut expected: Vec<&str> = CONDITIONS.into_iter().chain(derived).collect();
    keys.sort_unstable();
    expected.sort_unstable();
    assert_eq!(keys, expected, "every override is a condition or a derived one");
}

/// MCP§9: a saved session says what it left to the session screen — always
/// the livery, start time and weather; for a race its length, practice,
/// qualifying and start; the field only where a session has one.
#[test]
fn a_session_says_what_it_left_to_the_screen() {
    let race = serde_json::json!({
        "name": "Spa", "car_id": "a", "track_id": "spa", "session_type": "race",
        "laps": 10, "opponents": [{"car_id": "b", "skin": "red"}]
    });
    let left = session(&race);
    for key in [
        "car_skin",
        "time_hours",
        "weather",
        "practice_minutes",
        "qualify_minutes",
        "start_mode",
        "ai_level",
    ] {
        assert!(left.contains(&key), "{key} left to the screen: {left:?}");
    }
    assert!(!left.contains(&"laps") && !left.contains(&"skin"), "chosen: {left:?}");

    let hotlap = serde_json::json!({
        "name": "Spa", "car_id": "a", "car_skin": "red", "track_id": "spa", "session_type": "hotlap",
        "time_hours": 14, "weather": "3_clear"
    });
    assert!(session(&hotlap).is_empty(), "a hotlap has no length nor field to leave");

    let from_grid = serde_json::json!({
        "name": "Spa", "car_id": "a", "track_id": "spa", "session_type": "trackday", "grid": "GT3"
    });
    assert!(
        !session(&from_grid).contains(&"ai_level"),
        "a saved grid's strength is the user's"
    );
}

/// MCP§9: a saved grid says when its strength or a livery were left open, and
/// a weather plan what happens past its last slot or how long a recipe lasts.
#[test]
fn a_grid_and_a_weather_plan_say_what_they_left() {
    let bare = serde_json::json!({"name": "G", "opponents": [{"car_id": "b"}]});
    assert_eq!(grid(&bare), ["ai_level", "skin"], "nothing chosen");
    let banded = serde_json::json!({"name": "G", "ai_level_min": 85, "opponents": [{"car_id": "b", "skin": "x"}]});
    assert!(grid(&banded).is_empty(), "a band and every livery: all chosen");

    let slots = serde_json::json!({"name": "P", "slots": [{"condition": "clear", "duration_min": 30}]});
    assert_eq!(weather_plan(&slots), ["loop_at_end"]);
    let recipe = serde_json::json!({"name": "P", "recipe": {"intent": "wet", "volatility": 0.5}, "loop_at_end": false});
    assert_eq!(weather_plan(&recipe), ["target_duration_min"]);
}
