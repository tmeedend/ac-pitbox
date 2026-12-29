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
        shown_language: "en",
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
    assert_eq!(
        c.rounds[0].launches(&c.settings).len(),
        1,
        "the season's Grand Prix weekend"
    );
    let proposal = overlay::championship_proposal(&conn, &id).unwrap().unwrap();
    assert_eq!(proposal.client, "Claude", "the client is recorded");
    assert!(connector_may_edit(&c), "untouched: still the connector's");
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
        written.issues.iter().any(|i| i.issue.code == IssueCode::CarMissing),
        "{:?}",
        written.issues
    );
    assert!(overlay::list_championships(&conn).unwrap().is_empty(), "nothing saved");
    assert!(overlay::list_teams(&conn).unwrap().is_empty(), "not even the new team");
}

/// MCP§5: a missing id comes back with what it is about — the entry
/// counted from 1, as the assistant sent it — and the ids it most likely
/// meant, so the assistant corrects itself instead of giving up.
#[test]
fn a_misspelt_car_comes_back_with_the_nearest_ids() {
    let (_base, conn) = library();
    let mut p = proposal();
    p.entries[1].car_id = "ks_ferarri_488_gt3".into();
    let written = run(&conn, |ctx| validate_championship(ctx, &p).unwrap());
    let missing = written
        .issues
        .iter()
        .find(|i| i.issue.code == IssueCode::CarMissing)
        .expect("the car is missing");
    assert_eq!(missing.entry, Some(2), "the second entry sent");
    assert_eq!(missing.closest, ["ks_ferrari_488_gt3"], "the car it meant");
    let json = serde_json::to_value(missing).unwrap();
    assert_eq!(json["code"], "car_missing", "the issue's own fields, flattened");
}

/// MCP§5: a draft is rewritten, a named round keeping its seed — even after
/// the user edited it.
#[test]
fn a_draft_is_rewritten_even_after_the_user_edited_it() {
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
    run(&conn, |ctx| {
        update_championship_draft(ctx, "Claude", &id, &again).unwrap()
    });
    assert_eq!(
        overlay::load_championship(&conn, &id).unwrap().unwrap().name,
        "GT3 Sprint Cup, longer",
        "the user's edit does not hand it over"
    );
}

/// MCP§5: a draft made by the user is rewritten too; a season that has
/// started never is.
#[test]
fn a_draft_of_the_user_is_rewritten_a_started_season_never() {
    let (_base, conn) = library();
    let mut mine = champ::create(&conn, "Mine").unwrap();
    run(&conn, |ctx| {
        update_championship_draft(ctx, "Claude", &mine.id, &proposal()).unwrap()
    });
    mine = overlay::load_championship(&conn, &mine.id).unwrap().unwrap();
    assert_eq!(mine.name, proposal().name, "the user's draft rewritten");
    overlay::set_championship_state(&conn, &mine.id, ChampionshipState::Active, "t").unwrap();
    let err = run(&conn, |ctx| {
        update_championship_draft(ctx, "Claude", &mine.id, &proposal()).unwrap_err()
    });
    assert_eq!(err.code, "NotEditableByConnector", "a started season");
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
        written.issues.iter().any(|i| i.issue.code == IssueCode::CarMissing),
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

/// MCP§9, lot 6: a draft that asks for its ruleset's advice gets it copied
/// over its own settings (DISC§3); without asking, its settings stay.
#[test]
fn the_recommended_settings_are_applied_on_request() {
    let (_base, conn) = library();
    let mut p = proposal();
    p.ruleset_id = Some("builtin-gp-1988".into());
    p.settings.conditions.tyre_blankets = Some(false);
    let kept = run(&conn, |ctx| validate_championship(ctx, &p).unwrap());
    assert!(
        kept.issues
            .iter()
            .any(|i| i.issue.code == IssueCode::SettingAwayFromRuleset),
        "the drift is said: {:?}",
        kept.issues
    );
    p.apply_recommended = true;
    let applied = run(&conn, |ctx| validate_championship(ctx, &p).unwrap());
    assert!(
        !applied
            .issues
            .iter()
            .any(|i| i.issue.code == IssueCode::SettingAwayFromRuleset),
        "the advice replaced the draft's own: {:?}",
        applied.issues
    );
}

/// MCP§9, lot 6: a scale made by hand for a season Pit Box ships is pointed
/// to the built-in one — information only, the draft is still written.
#[test]
fn a_handmade_ruleset_for_a_shipped_season_is_pointed_out() {
    let (_base, conn) = library();
    let mut p = proposal();
    p.discipline = Some("grand_prix".into());
    p.rounds[0].date = Some("1988-04-03".into());
    p.ruleset =
        Some(serde_json::from_value(serde_json::json!({"name": "1988", "points": [9, 6, 4, 3, 2, 1]})).unwrap());
    let written = run(&conn, |ctx| create_championship_draft(ctx, "Claude", &p).unwrap());
    assert!(written.id.is_some(), "never blocking");
    let hint = written
        .issues
        .iter()
        .find(|i| i.issue.code == IssueCode::HandmadeRulesetForPeriod)
        .expect("the built-in season is pointed to");
    assert_eq!(hint.issue.subject.as_deref(), Some("builtin-gp-1988"));
}

/// MCP§5, CHAMP§3: a draft in the former shape — launches of sessions, at the
/// season and in a round — is still accepted, flattened into sessions with
/// their days, a launch's own start becoming its first session's and the
/// rest of its overrides its day's; the launches deduced are the same.
#[test]
fn a_draft_in_launches_is_flattened_into_sessions() {
    let (_base, conn) = library();
    let input: DraftInput = serde_json::from_value(serde_json::json!({
        "name": "Old shape",
        "settings": {"format": [
            {"sessions": [{"kind": "practice"}, {"kind": "qualifying"}]},
            {"sessions": [{"kind": "race"}]}
        ]},
        "rounds": [
            {"track_id": "ks_monza"},
            {"track_id": "ks_monza", "launches": [
                {"sessions": [{"kind": "qualifying", "duration": 15}]},
                {"overrides": {"time_hours": 16.0, "ambient_c": 30}, "sessions": [{"kind": "race", "duration": 12}]}
            ]}
        ],
        "entries": [{"is_player": true, "car_id": "ks_ferrari_488_gt3"}]
    }))
    .unwrap();
    let built = build(&conn, &input, None).unwrap();
    let c = &built.champ;
    assert!(c.settings.spread, "a season of several launches keeps them spread");
    let kinds = |r: &Round| r.sessions.iter().map(|s| s.kind).collect::<Vec<_>>();
    use pitbox_championship::format::SessionKind::*;
    assert_eq!(
        kinds(&c.rounds[0]),
        [Practice, Qualifying, Race],
        "the season's weekend"
    );
    assert_eq!(c.rounds[0].launches(&c.settings).len(), 2, "the same two launches");
    let own = &c.rounds[1];
    assert!(own.format_overridden, "the round's own weekend");
    assert_eq!(kinds(own), [Qualifying, Race]);
    assert_eq!(
        (own.sessions[1].day, own.sessions[1].start_hours),
        (Some(0), Some(16.0)),
        "the race on race day, at its launch's hour"
    );
    assert_eq!(own.days[&0].ambient_c, Some(30), "the rest of its overrides: its day's");
    let launches = own.launches(&c.settings);
    assert_eq!(
        launches.iter().map(|l| l.day).collect::<Vec<_>>(),
        [-1, 0],
        "a day apart, as before"
    );
}

/// MCP§5, DISC§3, DISC§6: a ruleset made with the draft carries what it
/// advises and what it judges, parameters included, and `apply_recommended`
/// copies its advice over the season.
#[test]
fn a_new_ruleset_carries_its_advice_and_its_judged_rules() {
    let (_base, conn) = library();
    let mut p = proposal();
    p.apply_recommended = true;
    p.ruleset = Some(
        serde_json::from_value(serde_json::json!({
            "name": "House rules", "points": [10, 6, 4],
            "recommended": {"format": "grand_prix_two_qualifying", "grid": "best_of_two_qualifying", "tyre_blankets": false},
            "judged": {"track_limits": true, "params": {"track_limit_warnings": 1}}
        }))
        .unwrap(),
    );
    let built = build(&conn, &p, None).unwrap();
    let r = &built.ruleset;
    assert_eq!(
        r.recommended.as_ref().map(|a| a.format.as_str()),
        Some("grand_prix_two_qualifying"),
        "advice kept"
    );
    assert!(r.judged.track_limits, "rule kept");
    assert_eq!(r.judged.params.track_limit_warnings, Some(1), "parameter kept");
    let s = &built.champ.settings;
    assert_eq!(
        s.grid,
        pitbox_championship::grid::GridRule::BestOfQualifying,
        "the advice reached the season"
    );
    assert_eq!(s.conditions.tyre_blankets, Some(false));
}

/// MCP§5, DISC§4.2, DISC§4.8, DISC§4.9: a ruleset made with the draft keeps
/// its scale reach, its win and lap-led bonuses, its stages, its retained
/// results by table, its category at the back and its final phase.
#[test]
fn a_new_ruleset_carries_the_oval_rules() {
    let (_base, conn) = library();
    let mut p = proposal();
    p.ruleset = Some(
        serde_json::from_value(serde_json::json!({
            "name": "Oval", "points": [40, 35], "reach": "repeat_last",
            "win_points": 5, "lap_led_points": 1,
            "stages": [{"at_share": 0.3, "points": [10, 9]}],
            "retained_by_table": {"pro_am": {"kind": "best", "n": 9, "of": 12}},
            "back_of_grid": "rookie",
            "judged": {"rolling_start": true},
            "playoffs": {"rounds": 36, "regular_rounds": 26, "qualified": 16, "reset": {"base": 2000}}
        }))
        .unwrap(),
    );
    let r = build(&conn, &p, None).unwrap().ruleset;
    assert_eq!(
        r.reach,
        pitbox_championship::ruleset::ScaleReach::RepeatLast,
        "reach kept"
    );
    assert_eq!((r.win_points, r.lap_led_points), (5, 1), "bonuses kept");
    assert_eq!(r.stages.len(), 1, "stage kept");
    assert!(r.retained_by_table.contains_key("pro_am"), "retained by table kept");
    assert_eq!(r.back_of_grid.as_deref(), Some("rookie"), "back of grid kept");
    assert!(r.judged.rolling_start, "rolling start kept");
    assert_eq!(r.playoffs.map(|p| p.qualified), Some(16), "final phase kept");
}

/// MCP§5: advice naming a weekend Pit Box does not know is refused rather
/// than read as a plain Grand Prix.
#[test]
fn an_unknown_advised_weekend_is_refused() {
    let (_base, conn) = library();
    let mut p = proposal();
    p.ruleset = Some(
        serde_json::from_value(serde_json::json!({
            "name": "Odd", "recommended": {"format": "le_mans", "grid": "qualifying"}
        }))
        .unwrap(),
    );
    assert_eq!(
        build(&conn, &p, None).err(),
        Some(ToolError::about("OutOfRange", "ruleset.recommended.format"))
    );
}

/// CHAMP§6.3: an assistant copies back a session as Pit Box gave it, `placed`
/// included. One whose hour it changed was set by hand: it applies whatever
/// the season; one left as it was still waits for a spread season.
#[test]
fn an_hour_the_assistant_changes_is_no_longer_a_typical_one() {
    let (_base, conn) = library();
    let mut input = proposal();
    let mut sessions = pitbox_championship::format::Template::GrandPrix.sessions();
    let race = sessions.len() - 1;
    sessions[race].start_hours = Some(17.0);
    input.rounds[0].sessions = Some(sessions.clone());
    let c = build(&conn, &input, None).unwrap().champ;
    let own = &c.rounds[0].sessions;
    assert_eq!(own[race].placed, None, "typed by the assistant");
    assert_eq!(own[0].placed, sessions[0].placed, "left as given: still typical");
    let last = c.rounds[0].launches(&c.settings).pop().unwrap();
    assert_eq!(
        last.start_hours,
        Some(17.0),
        "the hour asked for, in a season not spread"
    );
}
