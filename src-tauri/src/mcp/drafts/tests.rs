use super::*;
use crate::config::AppConfig;
use crate::testutil::TempDir;

fn library() -> (TempDir, Connection) {
    let base = crate::testutil::temp_dir("mcp-drafts");
    let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
    for (id, kind) in [("ks_ferrari_488_gt3", "Car"), ("ks_monza", "Track")] {
        overlay::upsert_mod(&conn, id, kind, None, Some(id), "h", None, "2026-01-01").unwrap();
    }
    (base, conn)
}

fn run<T>(conn: &Connection, f: impl FnOnce(&Context) -> T) -> T {
    let cfg = AppConfig::default();
    let grids = serde_json::json!({});
    let dir = crate::testutil::temp_dir("mcp-drafts-config");
    let ctx = Context {
        conn,
        cfg: &cfg,
        config_dir: &dir,
        saved_grids: &grids,
        saved_sessions: &[],
        sessions_dir: std::path::Path::new("."),
    };
    f(&ctx)
}

/// A proposal that fits the library above: one round at Monza, the player
/// and one opponent in a new team.
fn proposal() -> DraftInput {
    serde_json::from_value(serde_json::json!({
        "name": "GT3 Sprint Cup",
        "teams": [{"key": "scuderia", "name": "Scuderia Test", "color": "#ff0000"}],
        "rounds": [{"track_id": "ks_monza"}],
        "entries": [
            {"is_player": true, "driver_name": "Someone", "car_id": "ks_ferrari_488_gt3", "team": "scuderia"},
            {"car_id": "ks_ferrari_488_gt3", "driver_name": "Rival", "team": "scuderia"}
        ]
    }))
    .unwrap()
}

/// MCP§5: a proposal is saved as a draft, whatever it says, with ids and
/// seeds drawn by Pit Box, the player's name left to Pit Box, the new team
/// created and referenced, and the draft marked as proposed.
#[test]
fn a_proposal_becomes_a_marked_draft() {
    let (_base, conn) = library();
    let written = run(&conn, |ctx| {
        create_championship_draft(ctx, "Claude", &proposal()).unwrap()
    });
    let id = written.id.expect("no blocking issue: written");
    let c = overlay::load_championship(&conn, &id).unwrap().unwrap();
    assert_eq!(c.state, ChampionshipState::Draft, "always a draft");
    assert_eq!(c.player().unwrap().driver_name, "", "the player's name is Pit Box's");
    assert_eq!(c.entries[1].driver_name, "Rival", "an opponent keeps its name");
    let team = c.team_ids[0].clone();
    assert!(
        c.entries.iter().all(|e| e.team_id.as_deref() == Some(team.as_str())),
        "key resolved"
    );
    assert_eq!(
        written.created_teams,
        vec!["Scuderia Test".to_string()],
        "the new team is reported"
    );
    assert!(
        overlay::list_teams(&conn).unwrap().iter().any(|t| t.id == team),
        "team created"
    );
    assert_eq!(c.rounds[0].launches.len(), 1, "the season's Grand Prix weekend");
    let proposal = overlay::championship_proposal(&conn, &id).unwrap().unwrap();
    assert_eq!(proposal.client, "Claude", "the client is recorded");
    assert!(
        connector_may_edit(&conn, &c).unwrap(),
        "untouched: still the connector's"
    );
}

/// MCP§5: a blocking issue refuses the write — nothing saved, the issues
/// returned for the assistant to correct.
#[test]
fn a_blocking_issue_saves_nothing() {
    let (_base, conn) = library();
    let mut p = proposal();
    p.entries[1].car_id = "not_installed".into();
    let written = run(&conn, |ctx| create_championship_draft(ctx, "Claude", &p).unwrap());
    assert_eq!(written.id, None, "refused");
    assert!(
        written.issues.iter().any(|i| i.code == IssueCode::CarMissing),
        "{:?}",
        written.issues
    );
    assert!(overlay::list_championships(&conn).unwrap().is_empty(), "nothing saved");
    assert!(overlay::list_teams(&conn).unwrap().is_empty(), "not even the new team");
}

/// MCP§5: a draft the user touched is no longer the connector's — the
/// rewrite is refused; untouched, it is accepted and a named round keeps its
/// seed.
#[test]
fn a_draft_touched_by_the_user_is_no_longer_the_connectors() {
    let (_base, conn) = library();
    let id = run(&conn, |ctx| {
        create_championship_draft(ctx, "Claude", &proposal()).unwrap()
    })
    .id
    .unwrap();
    let before = overlay::load_championship(&conn, &id).unwrap().unwrap();
    let mut again = proposal();
    again.name = "GT3 Sprint Cup, longer".into();
    again.rounds[0].id = Some(before.rounds[0].id.clone());
    again
        .rounds
        .push(serde_json::from_value(serde_json::json!({"track_id": "ks_monza"})).unwrap());
    run(&conn, |ctx| {
        update_championship_draft(ctx, "Claude", &id, &again).unwrap()
    });
    let after = overlay::load_championship(&conn, &id).unwrap().unwrap();
    assert_eq!(after.rounds.len(), 2, "rewritten");
    assert_eq!(
        after.rounds[0].weather_seed, before.rounds[0].weather_seed,
        "a named round keeps its seed"
    );

    let mut edited = after.clone();
    edited.name = "Mine now".into();
    overlay::save_championship(&conn, &edited, "2026-02-01").unwrap();
    let err = run(&conn, |ctx| {
        update_championship_draft(ctx, "Claude", &id, &again).unwrap_err()
    });
    assert_eq!(err.code, "NotEditableByConnector", "the user's edit hands it over");
}

/// MCP§5: a season made by the user is never rewritten by the connector.
#[test]
fn a_season_of_the_user_is_never_rewritten() {
    let (_base, conn) = library();
    let mine = champ::create(&conn, "Mine").unwrap();
    let err = run(&conn, |ctx| {
        update_championship_draft(ctx, "Claude", &mine.id, &proposal()).unwrap_err()
    });
    assert_eq!(err.code, "NotEditableByConnector", "made by the user");
}

/// MCP§5: a reference the proposal cannot resolve is refused with its code,
/// as is a second player.
#[test]
fn unresolved_references_are_refused() {
    let (_base, conn) = library();
    let mut p = proposal();
    p.entries[1].team = Some("nobody".into());
    let err = run(&conn, |ctx| validate_championship(ctx, &p).unwrap_err());
    assert_eq!(err, ToolError::about("UnknownTeam", "nobody"), "an unknown team ref");

    let mut p = proposal();
    p.entries[1].is_player = true;
    assert_eq!(
        run(&conn, |ctx| validate_championship(ctx, &p).unwrap_err()).code,
        "TooManyPlayers",
        "one player at most"
    );

    let mut p = proposal();
    p.ruleset_id = Some("builtin-nope".into());
    assert_eq!(
        run(&conn, |ctx| validate_championship(ctx, &p).unwrap_err()).code,
        "UnknownRuleset",
        "an unknown ruleset"
    );
}

/// MCP§5: an assistant that loops does not fill the base.
#[test]
fn a_proposal_beyond_the_bounds_is_refused() {
    let (_base, conn) = library();
    let mut p = proposal();
    let round = p.rounds[0].clone();
    p.rounds = vec![round; MAX_ROUNDS + 1];
    assert_eq!(
        run(&conn, |ctx| validate_championship(ctx, &p).unwrap_err()).code,
        "TooManyRounds",
        "over the bound"
    );
}

/// MCP§5, CHAMP§5.5: a plan that is not in the library and a real weather
/// without a finished day are refused before anything is written; a real
/// weather of a past day is not, though it is not read yet.
#[test]
fn weather_the_launch_would_drop_is_refused() {
    let (_base, conn) = library();
    let today = chrono::NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();
    let mut p = proposal();
    p.settings.conditions.weather = WeatherChoice::Plan {
        id: "wp-gone".into(),
        name: "Gone".into(),
    };
    let built = build(&conn, &p, None).unwrap();
    assert_eq!(
        weather_checks(&built.champ, &[], today).unwrap_err(),
        ToolError::about("WeatherPlanMissing", "wp-gone"),
        "refused by id"
    );
    assert!(
        weather_checks(&built.champ, &["wp-gone".into()], today).is_ok(),
        "the plan is in the library"
    );

    p.settings.conditions.weather = WeatherChoice::Real;
    p.rounds[0].date = Some("2026-11-28".into());
    let built = build(&conn, &p, None).unwrap();
    assert_eq!(
        weather_checks(&built.champ, &[], today).unwrap_err().code,
        "RealWeatherNeedsPastDate",
        "today is not over"
    );
    p.rounds[0].date = Some("1998-09-13".into());
    let built = build(&conn, &p, None).unwrap();
    assert!(weather_checks(&built.champ, &[], today).is_ok(), "a finished day");
    let written = run(&conn, |ctx| create_championship_draft(ctx, "Claude", &p).unwrap());
    assert!(
        written.id.is_some(),
        "an unread real weather does not refuse: {:?}",
        written.issues
    );
}

/// MCP§5: a rewrite that names again the team and the ruleset its first
/// version created reuses them — the library does not fill with copies.
#[test]
fn a_rewrite_reuses_what_the_first_version_created() {
    let (_base, conn) = library();
    let mut p = proposal();
    p.ruleset =
        Some(serde_json::from_value(serde_json::json!({"name": "Sprint scale", "points": [10, 6, 3]})).unwrap());
    let first = run(&conn, |ctx| create_championship_draft(ctx, "Claude", &p).unwrap());
    let id = first.id.expect("written");
    assert_eq!(
        first.created_ruleset.as_deref(),
        Some("Sprint scale"),
        "created the first time"
    );
    let again = run(&conn, |ctx| update_championship_draft(ctx, "Claude", &id, &p).unwrap());
    assert!(again.created_teams.is_empty(), "the team is the library's now");
    assert_eq!(again.created_ruleset, None, "the ruleset too");
    assert_eq!(overlay::list_teams(&conn).unwrap().len(), 1, "one team in the library");
    assert_eq!(
        overlay::list_user_rulesets(&conn).unwrap().len(),
        1,
        "one ruleset in the library"
    );
}

/// MCP§5: the same team twice in a proposal is refused rather than resolved
/// silently onto one of them.
#[test]
fn a_team_named_twice_is_refused() {
    let (_base, conn) = library();
    let mut p = proposal();
    p.teams.push(p.teams[0].clone());
    assert_eq!(
        run(&conn, |ctx| validate_championship(ctx, &p).unwrap_err()).code,
        "DuplicateTeam",
        "two teams under one key"
    );
}

/// MCP§5, CHAMP§5.5: the real weather Pit Box reads after the save is not
/// an edit of the user — the draft stays the connector's.
#[test]
fn the_real_weather_read_after_the_save_is_not_an_edit() {
    let (_base, conn) = library();
    let id = run(&conn, |ctx| {
        create_championship_draft(ctx, "Claude", &proposal()).unwrap()
    })
    .id
    .unwrap();
    let mut c = overlay::load_championship(&conn, &id).unwrap().unwrap();
    c.rounds[0].real_weather = Some(pitbox_weather::archive::WeatherArchive {
        track_id: "ks_monza".into(),
        track_layout: None,
        date: "1998-09-13".into(),
        hours: Vec::new(),
    });
    overlay::save_championship(&conn, &c, "2026-02-01").unwrap();
    let stored = overlay::load_championship(&conn, &id).unwrap().unwrap();
    assert!(stored.rounds[0].real_weather.is_some(), "the reading is stored");
    assert!(connector_may_edit(&conn, &stored).unwrap(), "still the connector's");
}

/// MCP§8: a missing car the proposal says where to find does not refuse the
/// draft — the issue stays, for the screen to show, and the source is kept.
#[test]
fn missing_content_with_a_source_is_drafted() {
    let (_base, conn) = library();
    let mut p = proposal();
    p.entries[1].car_id = "f1_1991_mclaren".into();
    p.rounds
        .push(serde_json::from_value(serde_json::json!({"track_id": "suzuka_1991"})).unwrap());
    p.sources = serde_json::from_value(serde_json::json!([
        {"kind": "car", "id": "F1_1991_McLaren", "name": "McLaren MP4/6", "url": "https://example.com/mp4-6"},
        {"kind": "track", "id": "suzuka_1991", "url": "https://example.com/suzuka.zip"}
    ]))
    .unwrap();
    let written = run(&conn, |ctx| create_championship_draft(ctx, "Claude", &p).unwrap());
    let id = written.id.expect("covered: written");
    assert!(
        written.issues.iter().any(|i| i.code == IssueCode::CarMissing),
        "the issue stays for the screen"
    );
    let kept = overlay::championship_sources(&conn, &id).unwrap();
    assert_eq!(kept.len(), 2, "both sources kept");
    assert_eq!(
        (kept[0].name.as_str(), kept[0].client.as_str()),
        ("McLaren MP4/6", "Claude"),
        "named, by whom"
    );
    assert_eq!(kept[1].name, "suzuka_1991", "the id when no name is given");

    let mut uncovered = proposal();
    uncovered.entries[1].car_id = "f1_1991_ferrari".into();
    uncovered.sources = p.sources.clone();
    let refused = run(&conn, |ctx| {
        create_championship_draft(ctx, "Claude", &uncovered).unwrap()
    });
    assert_eq!(refused.id, None, "a source for another car covers nothing");
}

/// MCP§8, §4.8: a source that could be used for nothing is refused with the
/// proposal — an address of this machine's network, or no web address.
#[test]
fn unusable_sources_are_refused() {
    let (_base, conn) = library();
    for (url, code) in [
        ("http://192.168.1.20/mod.zip", "SourceRefused"),
        ("https://user:pw@example.com/mod.zip", "SourceRefused"),
        ("file:///C:/mods/mod.zip", "InvalidSource"),
    ] {
        let mut p = proposal();
        p.sources = serde_json::from_value(serde_json::json!([{"kind": "car", "id": "x", "url": url}])).unwrap();
        let err = run(&conn, |ctx| validate_championship(ctx, &p).unwrap_err());
        assert_eq!(err.code, code, "{url}");
    }
}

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
    let left = defaulted(&bare);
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
    let left = defaulted(&chosen);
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
    let left = defaulted(&null_override);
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
        defaulted(&one_without).contains(&"ai_level"),
        "an opponent left at the default"
    );

    let grid = serde_json::json!({
        "name": "Cup",
        "grid": "My grid",
        "rounds": [{"track_id": "ks_monza"}],
        "entries": [{"is_player": true, "car_id": "a"}]
    });
    let left = defaulted(&grid);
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
