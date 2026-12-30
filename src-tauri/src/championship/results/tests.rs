use super::*;
use crate::raceresult::{Entry as GameEntry, SessionOutcome, Standing};

/// Round "rd" of `template`, its races of 10 laps.
fn round_of(template: pitbox_championship::format::Template) -> pitbox_championship::model::Round {
    let mut round = pitbox_championship::model::Round {
        id: "rd".into(),
        track_id: "spa".into(),
        track_layout: None,
        date: None,
        date_note: None,
        name: None,
        overrides: Default::default(),
        weather_seed: 7,
        real_weather: None,
        real_date: None,
        format_overridden: false,
        days: Default::default(),
        sessions: template.sessions(),
        event: None,
        teammate_qualifying: None,
        points_factor: None,
    };
    round.overrides.race_laps = Some(10);
    round
}

fn entry(id: &str, player: bool, name: &str, car: &str, skin: &str) -> Entry {
    Entry {
        id: id.into(),
        is_player: player,
        driver_name: name.into(),
        nationality: None,
        car_id: car.into(),
        skin: Some(skin.into()),
        team_id: None,
        ballast: 0,
        restrictor: 0,
        ai_level: None,
        aggression: None,
        hand_edited: Vec::new(),
        car_class: None,
        category: None,
        crew: Vec::new(),
        guest: false,
    }
}

fn standing(position: u32, car: usize) -> Standing {
    Standing {
        position,
        car,
        driver_name: String::new(),
        car_id: String::new(),
        skin: String::new(),
        laps: 10,
        best_lap_ms: Some(90_000),
        total_ms: 900_000 + u64::from(position),
        dnf: false,
        laps_led: 0,
        lap_ends_ms: Vec::new(),
        second_best_lap_ms: None,
    }
}

fn outcome(kind: GameKind, order: &[usize]) -> SessionOutcome {
    SessionOutcome {
        name: String::new(),
        kind,
        race_laps: 10,
        duration_minutes: 0,
        standings: order
            .iter()
            .enumerate()
            .map(|(i, car)| standing(i as u32 + 1, *car))
            .collect(),
        player_laps: Vec::new(),
        any_lap_begun: true,
    }
}

/// CHAMP§9.3: the game's cars find their entries even when the game
/// lists them in another order, and each session its championship
/// session.
#[test]
fn the_game_file_becomes_lines_of_the_round() {
    let mut champ: Championship = serde_json::from_value(serde_json::json!({
        "id": "c", "name": "c", "ruleset_id": "builtin-gp-2025",
        "rounds": [], "entries": []
    }))
    .unwrap();
    champ.entries = vec![
        entry("me", true, "", "car_a", "1"),
        entry("x", false, "", "car_b", "blue"),
        entry("y", false, "Ana", "car_b", "red"),
    ];
    let detail = LaunchDetail {
        championship_id: "c".into(),
        round_id: "r1".into(),
        entries: vec!["me".into(), "x".into(), "y".into()],
        sessions: vec![(SessionKind::Qualifying, 1), (SessionKind::Race, 2)],
        in_round: true,
        player_not_starting: false,
        formation_laps: 0,
    };
    // The game wrote Ana first among the AI, under her own name.
    let game = |name: &str, car: &str, skin: &str| GameEntry {
        driver_name: name.into(),
        car_id: car.into(),
        skin: skin.into(),
    };
    let result = SessionResult {
        track: "spa".into(),
        entries: vec![
            game("Me", "car_a", "1"),
            game("Ana", "car_b", "red"),
            game("Livery Name", "car_b", "blue"),
        ],
        sessions: vec![
            outcome(GameKind::Qualifying, &[2, 0, 1]),
            outcome(GameKind::Race, &[1, 0, 2]),
        ],
    };
    let lines = lines_of(&champ, &detail, &result);
    assert_eq!(lines.len(), 6);
    let race: Vec<&str> = lines
        .iter()
        .filter(|l| l.session == 2)
        .map(|l| l.entry_id.as_str())
        .collect();
    assert_eq!(race, ["y", "me", "x"], "Ana won, matched by her name");
    let names = game_names(&champ, &detail, &result);
    assert_eq!(names["x"], "Livery Name", "an entry without a name keeps the game's");
    assert!(lines
        .iter()
        .filter(|l| l.session == 1)
        .all(|l| l.kind == SessionKind::Qualifying));
}

/// CHAMP§14.3: the places gained count from the grid the race really
/// started on; unknown, there is none.
#[test]
fn a_race_keeps_the_grid_it_started_on() {
    let mut detail = LaunchDetail {
        championship_id: "c".into(),
        round_id: "rd".into(),
        entries: vec!["me".into(), "a".into(), "b".into()],
        sessions: vec![(SessionKind::Qualifying, 1), (SessionKind::Race, 2)],
        in_round: true,
        player_not_starting: false,
        formation_laps: 0,
    };
    let line = |id: &str, session, position| -> ResultLine {
        serde_json::from_value(serde_json::json!({
            "round_id": "rd", "session": session, "kind": "qualifying", "entry_id": id,
            "position": position, "laps": 1, "best_lap_ms": null, "total_ms": 0, "dnf": false
        }))
        .unwrap()
    };
    let lines = [line("a", 1, 2), line("b", 1, 1), line("me", 1, 3), line("me", 2, 1)];
    let lines: Vec<&ResultLine> = lines.iter().collect();
    let order = |d: &LaunchDetail, setup: &str, lines: &[&ResultLine]| starting_grid(d, setup, lines).map(|g| g.order);
    let sent = r#"{"start_position": 2, "laps": 10}"#;
    assert_eq!(
        order(&detail, sent, &lines).unwrap(),
        ["a", "me", "b"],
        "the grid Pit Box sent"
    );
    let game = r#"{"start_position": null}"#;
    assert_eq!(
        order(&detail, game, &lines).unwrap(),
        ["b", "a", "me"],
        "the game's, from its qualifying"
    );
    assert!(
        order(&detail, game, &[]).is_none(),
        "a qualifying without result: unknown"
    );
    for setup in [sent, game] {
        assert!(
            order(&detail, setup, &lines[..3]).is_none(),
            "the race left on its grid, then simulated: it never started"
        );
    }
    detail.player_not_starting = true;
    assert_eq!(
        order(&detail, sent, &lines).unwrap(),
        ["a", "b"],
        "the player's car is no starter"
    );
    detail.sessions.pop();
    assert!(order(&detail, sent, &lines).is_none(), "no race in the launch");
}

/// CHAMP§14.4ter: a race the player leaves on its grid, after the
/// qualifying of the same launch, gives no line — it has no result, it is
/// not a race everyone retired from — while the qualifying counts.
#[test]
fn a_race_left_on_its_grid_gives_no_line() {
    let mut champ: Championship = serde_json::from_value(serde_json::json!({
        "id": "c", "name": "c", "ruleset_id": "builtin-gp-2025",
        "rounds": [], "entries": []
    }))
    .unwrap();
    champ.entries = vec![
        entry("me", true, "", "car_a", "1"),
        entry("x", false, "", "car_b", "blue"),
    ];
    let detail = LaunchDetail {
        championship_id: "c".into(),
        round_id: "r1".into(),
        entries: vec!["me".into(), "x".into()],
        sessions: vec![(SessionKind::OneLapQualifying, 2), (SessionKind::SprintRace, 3)],
        in_round: true,
        player_not_starting: false,
        formation_laps: 0,
    };
    let mut race = outcome(GameKind::Race, &[0, 1]);
    race.any_lap_begun = false;
    for s in &mut race.standings {
        (s.laps, s.best_lap_ms, s.total_ms, s.dnf) = (0, None, 0, true);
    }
    let result = SessionResult {
        track: "spa".into(),
        entries: vec![
            GameEntry {
                driver_name: "Me".into(),
                car_id: "car_a".into(),
                skin: "1".into(),
            },
            GameEntry {
                driver_name: "X".into(),
                car_id: "car_b".into(),
                skin: "blue".into(),
            },
        ],
        sessions: vec![outcome(GameKind::Qualifying, &[1, 0]), race],
    };
    let lines = lines_of(&champ, &detail, &result);
    assert!(
        lines.iter().all(|l| l.session == 2),
        "no line of the race left on its grid: {lines:?}"
    );
    assert_eq!(lines.len(), 2, "the qualifying keeps its two lines");
}

/// DISC§6.3: the formation lap of a rolling start is no racing lap: the
/// race lines lose it, count their time from the green and their laps
/// led again; a qualifying of the same launch is left as it was.
#[test]
fn a_rolling_start_result_drops_its_formation_lap() {
    let line = |session, kind, entry: &str, ends: Vec<u64>| ResultLine {
        round_id: "r1".into(),
        session,
        kind,
        entry_id: entry.into(),
        position: 1,
        laps: ends.len() as u32,
        best_lap_ms: None,
        total_ms: ends.last().copied().unwrap_or(0),
        dnf: false,
        laps_led: 0,
        lap_ends_ms: ends,
        second_best_lap_ms: None,
        stage_laps: Vec::new(),
        absent: false,
    };
    let mut lines = vec![
        line(1, SessionKind::Qualifying, "a", vec![90_000, 180_000]),
        // a crossed the line first at the end of the formation lap only.
        line(2, SessionKind::Race, "a", vec![99_000, 201_000, 301_000]),
        line(2, SessionKind::Race, "b", vec![100_000, 200_000, 300_000]),
    ];
    drop_formation_laps(&mut lines, 1);
    assert_eq!(lines[0].lap_ends_ms, [90_000, 180_000], "the qualifying untouched");
    assert_eq!(lines[1].laps, 2, "two racing laps");
    assert_eq!(lines[1].lap_ends_ms, [102_000, 202_000], "from the green");
    assert_eq!(lines[2].lap_ends_ms, [101_000, 201_000]);
    assert_eq!(lines[2].total_ms, 201_000, "the race time from the green");
    assert_eq!(lines[0].total_ms, 180_000, "the qualifying's time untouched");
    assert_eq!((lines[1].laps_led, lines[2].laps_led), (0, 2), "b led every racing lap");
}

/// DISC§14.4: in a heat of another group, the player's car runs because
/// the game needs it, but their line is no result — the cars behind move
/// up — while their qualifying of the same launch counts.
#[test]
fn a_heat_not_the_players_keeps_no_line_of_theirs() {
    let mut champ: Championship = serde_json::from_value(serde_json::json!({
        "id": "c", "name": "c", "ruleset_id": "builtin-gp-2025",
        "rounds": [], "entries": []
    }))
    .unwrap();
    champ.entries = vec![
        entry("me", true, "", "car_a", "1"),
        entry("x", false, "X", "car_b", "blue"),
        entry("y", false, "Y", "car_b", "red"),
    ];
    let detail = LaunchDetail {
        championship_id: "c".into(),
        round_id: "r1".into(),
        entries: vec!["me".into(), "x".into(), "y".into()],
        sessions: vec![(SessionKind::Qualifying, 1), (SessionKind::SprintRace, 3)],
        in_round: true,
        player_not_starting: true,
        formation_laps: 0,
    };
    let game = |name: &str, car: &str, skin: &str| GameEntry {
        driver_name: name.into(),
        car_id: car.into(),
        skin: skin.into(),
    };
    let result = SessionResult {
        track: "spa".into(),
        entries: vec![
            game("Me", "car_a", "1"),
            game("X", "car_b", "blue"),
            game("Y", "car_b", "red"),
        ],
        sessions: vec![
            outcome(GameKind::Qualifying, &[0, 1, 2]),
            outcome(GameKind::Race, &[1, 0, 2]),
        ],
    };
    let lines = lines_of(&champ, &detail, &result);
    let race: Vec<(&str, u32)> = lines
        .iter()
        .filter(|l| l.session == 3)
        .map(|l| (l.entry_id.as_str(), l.position))
        .collect();
    assert_eq!(race, [("x", 1), ("y", 2)], "the player left out, Y up to second");
    assert_eq!(
        lines.iter().filter(|l| l.session == 1).count(),
        3,
        "the qualifying counts"
    );

    // DISC§9.4: a knockout stage, a launch with no race of its own: the
    // player, already out, drove it for nothing.
    let stage = LaunchDetail {
        sessions: vec![(SessionKind::Qualifying, 4)],
        ..detail
    };
    let lines = lines_of(&champ, &stage, &result);
    let q: Vec<(&str, u32)> = lines.iter().map(|l| (l.entry_id.as_str(), l.position)).collect();
    assert_eq!(
        q,
        [("x", 1), ("y", 2)],
        "the player left out of the stage, the others up"
    );
}

/// DISC§13.2: back from a one-lap qualifying, the player's time is their
/// one lap from the journal, the AI's are drawn and marked; without a
/// journal the game's lines stay.
#[test]
fn a_one_lap_qualifying_is_completed_from_the_journal() {
    let dir = crate::testutil::temp_dir("champ-one-lap");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let mut champ = super::super::create(&conn, "Season").unwrap();
    champ.entries = vec![
        entry("me", true, "", "car", "1"),
        entry("a", false, "A", "car", "2"),
        entry("b", false, "B", "car", "3"),
    ];
    champ.rounds = vec![round_of(pitbox_championship::format::Template::GrandPrix)];
    overlay::save_championship(&conn, &champ, "t").unwrap();
    let game: Vec<StoredResult> = ["me", "a", "b"]
        .iter()
        .enumerate()
        .map(|(i, id)| StoredResult {
            id: format!("g{i}"),
            line: ResultLine {
                round_id: "rd".into(),
                session: 1,
                kind: pitbox_championship::format::SessionKind::OneLapQualifying,
                entry_id: (*id).into(),
                position: i as u32 + 1,
                laps: 3,
                // The game's best: a lap after the one, then the AI's laps it made up.
                best_lap_ms: Some(85_000 + i as u32),
                total_ms: 0,
                dnf: false,
                laps_led: 0,
                lap_ends_ms: Vec::new(),
                second_best_lap_ms: None,
                stage_laps: Vec::new(),
                absent: false,
            },
            session_id: Some(7),
            launch_seed: None,
            recorded_at: "t".into(),
            simulated: false,
        })
        .collect();
    overlay::replace_launch_results(&conn, &champ.id, "rd", &[1], &game).unwrap();
    let detail = LaunchDetail {
        championship_id: champ.id.clone(),
        round_id: "rd".into(),
        entries: vec!["me".into(), "a".into(), "b".into()],
        sessions: vec![(pitbox_championship::format::SessionKind::OneLapQualifying, 1)],
        in_round: true,
        player_not_starting: false,
        formation_laps: 0,
    };
    let launch = Launch {
        id: 1,
        kind: crate::sessionlog::LaunchKind::Championship.as_str().into(),
        started_at: 0,
        ended_at: None,
        car_id: None,
        track_id: None,
        track_layout: None,
        cars: Vec::new(),
        setup: None,
        preset: None,
        detail: Some(serde_json::to_string(&detail).unwrap()),
    };
    let line_of = |id: &str| {
        overlay::list_championship_results(&conn, &champ.id)
            .unwrap()
            .into_iter()
            .find(|s| s.line.session == 1 && s.line.entry_id == id)
            .unwrap()
    };

    complete_one_lap(&conn, &dir, &launch).unwrap();
    assert_eq!(
        line_of("me").line.best_lap_ms,
        Some(85_000),
        "no journal: the game's lines stay"
    );

    let journals = dir.join("referee").join("journals").join(&champ.id);
    std::fs::create_dir_all(&journals).unwrap();
    std::fs::write(
        journals.join("rd-s1-20261210-120000.json"),
        format!(
            r#"{{"job":{{"championship_id":"{}","round_id":"rd","first":1,"entries":["me","a","b"],
                "sessions":[["one_lap_qualifying",1]],"sanctions":{{}}}},
                "events":[{{"kind":"one_lap","car":0,"session":0,"ms":90500,"valid":true}}]}}"#,
            champ.id
        ),
    )
    .unwrap();
    complete_one_lap(&conn, &dir, &launch).unwrap();
    let me = line_of("me");
    assert_eq!(
        me.line.best_lap_ms,
        Some(90_500),
        "the player's one lap, not the game's best"
    );
    assert!(!me.simulated, "the player's lap was run");
    let a = line_of("a");
    assert!(a.simulated, "an AI's time is drawn");
    assert_ne!(a.line.best_lap_ms, Some(85_001), "not the lap the game made up");
    assert_eq!(a.session_id, Some(7), "still the session the game wrote");
}

/// DISC§4.8: the laps the journal says the stages ended on go to the
/// race's lines; an older result without them reads as the scheduled laps.
#[test]
fn the_stage_laps_come_from_the_journal_onto_the_races_lines() {
    let dir = crate::testutil::temp_dir("champ-stage-laps");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let mut champ = super::super::create(&conn, "Season").unwrap();
    champ.entries = vec![entry("me", true, "", "car", "1"), entry("a", false, "A", "car", "2")];
    champ.rounds = vec![round_of(pitbox_championship::format::Template::GrandPrix)];
    overlay::save_championship(&conn, &champ, "t").unwrap();
    let game: Vec<StoredResult> = ["me", "a"]
        .iter()
        .enumerate()
        .map(|(i, id)| StoredResult {
            id: format!("g{i}"),
            line: ResultLine {
                round_id: "rd".into(),
                session: 2,
                kind: pitbox_championship::format::SessionKind::Race,
                entry_id: (*id).into(),
                position: i as u32 + 1,
                laps: 12,
                best_lap_ms: None,
                total_ms: 1,
                dnf: false,
                laps_led: 0,
                lap_ends_ms: Vec::new(),
                second_best_lap_ms: None,
                stage_laps: Vec::new(),
                absent: false,
            },
            session_id: Some(7),
            launch_seed: None,
            recorded_at: "t".into(),
            simulated: false,
        })
        .collect();
    overlay::replace_launch_results(&conn, &champ.id, "rd", &[2], &game).unwrap();
    let stages = |conn: &Connection| -> Vec<Vec<u32>> {
        overlay::list_championship_results(conn, &champ.id)
            .unwrap()
            .into_iter()
            .map(|s| s.line.stage_laps)
            .collect()
    };
    assert_eq!(
        stages(&conn),
        [Vec::<u32>::new(), Vec::new()],
        "a result without them: the scheduled laps"
    );
    let detail = LaunchDetail {
        championship_id: champ.id.clone(),
        round_id: "rd".into(),
        entries: vec!["me".into(), "a".into()],
        sessions: vec![(pitbox_championship::format::SessionKind::Race, 2)],
        in_round: true,
        player_not_starting: false,
        formation_laps: 0,
    };
    let launch = Launch {
        id: 1,
        kind: crate::sessionlog::LaunchKind::Championship.as_str().into(),
        started_at: 0,
        ended_at: None,
        car_id: None,
        track_id: None,
        track_layout: None,
        cars: Vec::new(),
        setup: None,
        preset: None,
        detail: Some(serde_json::to_string(&detail).unwrap()),
    };
    complete_stages(&conn, &dir, &launch).unwrap();
    assert_eq!(
        stages(&conn),
        [Vec::<u32>::new(), Vec::new()],
        "no journal: nothing changes"
    );

    let journals = dir.join("referee").join("journals").join(&champ.id);
    std::fs::create_dir_all(&journals).unwrap();
    std::fs::write(
            journals.join("rd-s2-20261210-120000.json"),
            format!(
                r#"{{"job":{{"championship_id":"{}","round_id":"rd","first":2,"entries":["me","a"],
                "sessions":[["race",2]],"sanctions":{{}}}},
                "events":[{{"kind":"safety_car","car":0,"session":0,"lap":3,"reason":"stage","stage":1,"stage_lap":3}},
                          {{"kind":"safety_car","car":0,"session":0,"lap":5,"reason":"incident"}},
                          {{"kind":"safety_car","car":0,"session":0,"lap":8,"reason":"stage","stage":2,"stage_lap":7}}]}}"#,
                champ.id
            ),
        )
        .unwrap();
    complete_stages(&conn, &dir, &launch).unwrap();
    assert_eq!(
        stages(&conn),
        [vec![3, 7], vec![3, 7]],
        "the leader's lap each stage ended on, an ordinary caution not one of them"
    );

    // DISC§6.3: the game counts the formation lap, the lines do not: read
    // as noted, a stage was scored a lap after its end.
    let file = journals.join("rd-s2-20261210-120000.json");
    let rolling = std::fs::read_to_string(&file)
        .unwrap()
        .replace(r#""sanctions":{}"#, r#""sanctions":{"rolling_start":true}"#);
    std::fs::write(&file, rolling).unwrap();
    complete_stages(&conn, &dir, &launch).unwrap();
    assert_eq!(
        stages(&conn),
        [vec![2, 6], vec![2, 6]],
        "racing laps after a rolling start"
    );
}

/// CHAMP§14.4ter: a race left without a lap, simulated on the player's
/// choice, gets every car's line marked as simulated and the season goes
/// on; a race run to the end is not simulated over.
#[test]
fn a_left_race_is_simulated_once_chosen_and_a_run_one_is_not() {
    let dir = crate::testutil::temp_dir("champ-simulate");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let mut champ = super::super::create(&conn, "Season").unwrap();
    champ.entries = vec![
        entry("me", true, "", "car", "1"),
        entry("a", false, "A", "car", "2"),
        entry("b", false, "B", "car", "3"),
    ];
    // A second round: the season goes on after the first (CHAMP§14.4bis).
    let mut next = round_of(pitbox_championship::format::Template::GrandPrix);
    next.id = "rd2".into();
    champ.rounds = vec![round_of(pitbox_championship::format::Template::GrandPrix), next];
    overlay::save_championship(&conn, &champ, "t").unwrap();

    simulate(&conn, &champ.id, "rd", 2).unwrap();
    let race: Vec<StoredResult> = overlay::list_championship_results(&conn, &champ.id)
        .unwrap()
        .into_iter()
        .filter(|s| s.line.session == 2)
        .collect();
    assert_eq!(race.len(), 3, "every car classified");
    assert!(
        race.iter().all(|s| s.simulated && s.session_id.is_none()),
        "marked, never in the history"
    );
    let after = overlay::load_championship(&conn, &champ.id).unwrap().unwrap();
    assert_eq!(
        after.state,
        ChampionshipState::Active,
        "a draft becomes active, like after a race run"
    );

    assert!(
        simulate(&conn, &champ.id, "rd", 2).is_err(),
        "a complete race is not drawn again"
    );
    assert!(
        simulate(&conn, &champ.id, "rd", 1).is_err(),
        "a qualifying is never simulated"
    );
}

/// CHAMP§14.4bis: a round skipped has every race drawn on a grid from the
/// standings, the player last and without points; the race already run
/// keeps its lines, and nothing enters the history of sessions.
#[test]
fn a_round_skipped_draws_the_races_it_has_left() {
    use pitbox_championship::format::Template;
    let dir = crate::testutil::temp_dir("champ-skip");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let cfg = AppConfig::default();
    let mut champ = super::super::create(&conn, "Season").unwrap();
    champ.entries = vec![
        entry("me", true, "", "car", "1"),
        entry("a", false, "A", "car", "2"),
        entry("b", false, "B", "car", "3"),
    ];
    let mut next = round_of(Template::GrandPrix);
    next.id = "rd2".into();
    champ.rounds = vec![round_of(Template::TouringTwoRaces), next];
    overlay::save_championship(&conn, &champ, "t").unwrap();
    assert_eq!(
        skip_round(&conn, &cfg, &champ.id, "rd"),
        Err(crate::errors::CHAMPIONSHIP_ROUND_BLOCKED.to_string()),
        "the entries' car is not installed"
    );
    overlay::upsert_mod(&conn, "car", "Car", None, None, "h", None, "t").unwrap();
    // The first race run in the game: its lines stay.
    let run: Vec<StoredResult> = ["b", "me", "a"]
        .iter()
        .enumerate()
        .map(|(i, id)| StoredResult {
            id: super::super::new_id("res"),
            line: ResultLine {
                round_id: "rd".into(),
                session: 2,
                kind: SessionKind::Race,
                entry_id: (*id).into(),
                position: i as u32 + 1,
                laps: 10,
                best_lap_ms: Some(90_000),
                total_ms: 900_000 + i as u64 * 1000,
                dnf: false,
                laps_led: 0,
                lap_ends_ms: Vec::new(),
                second_best_lap_ms: None,
                stage_laps: Vec::new(),
                absent: false,
            },
            session_id: None,
            launch_seed: None,
            recorded_at: "t".into(),
            simulated: false,
        })
        .collect();
    overlay::replace_launch_results(&conn, &champ.id, "rd", &[2], &run).unwrap();

    // The track "spa" is not installed: the game could not launch it.
    skip_round(&conn, &cfg, &champ.id, "rd").unwrap();
    skip_round(&conn, &cfg, &champ.id, "rd2").unwrap();
    let all = overlay::list_championship_results(&conn, &champ.id).unwrap();
    let of = |round: &str, session: usize| -> Vec<&StoredResult> {
        all.iter()
            .filter(|s| s.line.round_id == round && s.line.session == session)
            .collect()
    };
    assert!(of("rd", 2).iter().all(|s| !s.simulated), "the race run is untouched");
    for race in [of("rd", 3), of("rd2", 2)] {
        assert_eq!(race.len(), 3, "every car once");
        assert!(race.iter().all(|s| s.simulated && s.session_id.is_none()));
        let me = race.iter().find(|s| s.line.entry_id == "me").unwrap();
        assert!(me.line.dnf && me.line.laps == 0 && me.line.absent, "not at the start");
    }
    assert!(
        all.iter().all(|s| s.line.kind == SessionKind::Race),
        "no qualifying is made up"
    );
    assert_eq!(
        super::super::load(&conn, &champ.id).unwrap().state,
        ChampionshipState::Finished,
        "the last round skipped ends the season"
    );
}

/// A base in memory, with the car every entry drives.
fn base_in_memory() -> Connection {
    let conn = overlay::open(Path::new(":memory:")).unwrap();
    overlay::upsert_mod(&conn, "car", "Car", None, None, "h", None, "t").unwrap();
    conn
}

/// A season of one round under `ruleset`, its advised weekend.
fn advised_season(conn: &Connection, ruleset: &Ruleset) -> Championship {
    let mut champ = super::super::create(conn, "Season").unwrap();
    champ.ruleset_id = ruleset.id.clone();
    champ.settings = pitbox_championship::recommended::advised(ruleset);
    champ.rounds = vec![round_of(pitbox_championship::format::Template::GrandPrix)];
    champ.rounds[0].sessions = champ.settings.format.clone();
    champ
}

/// The season's round emptied, then skipped with `cars` cars, spread over
/// the ruleset's classes, and `seed`: its results, or what went wrong.
fn skipped(
    conn: &Connection,
    champ: &mut Championship,
    ruleset: &Ruleset,
    cars: usize,
    seed: u64,
) -> Result<Vec<StoredResult>, String> {
    let classes = &ruleset.car_classes;
    champ.entries = (0..cars)
        .map(|i| Entry {
            car_class: (!classes.is_empty()).then(|| classes[i % classes.len()].id.clone()),
            ..entry(&format!("e{i}"), i == 1, "", "car", &i.to_string())
        })
        .collect();
    champ.rounds[0].weather_seed = seed;
    overlay::save_championship(conn, champ, "t").unwrap();
    let every: Vec<usize> = (0..champ.rounds[0].sessions.len()).collect();
    overlay::replace_launch_results(conn, &champ.id, "rd", &every, &[]).unwrap();
    skip_round(conn, &AppConfig::default(), &champ.id, "rd")?;
    let stored = overlay::list_championship_results(conn, &champ.id).unwrap();
    let left = left_now(conn, champ);
    if !left.is_empty() || super::super::load(conn, &champ.id)?.state != ChampionshipState::Finished {
        return Err(format!("races {left:?} left"));
    }
    Ok(stored)
}

/// The races the round still has, as its screen reads them.
fn left_now(conn: &Connection, champ: &Championship) -> Vec<usize> {
    let ruleset = super::super::season_ruleset(conn, champ);
    let stored = overlay::list_championship_results(conn, &champ.id).unwrap();
    let lines = super::super::result_lines(conn, &champ.id).unwrap();
    let empty = pitbox_championship::simulate::empty_races(champ, &ruleset, &lines, &[], 0);
    races_left(champ, &stored, &empty, 0)
}

/// CHAMP§14.4bis: whatever the ruleset and the field, a round is skipped in
/// one go and nothing is left to run. A repechage every kart went past has
/// nobody to draw: it stops nothing.
#[test]
fn a_round_is_skipped_under_every_shipped_ruleset_from_4_to_40_cars() {
    let rulesets = pitbox_championship::ruleset::builtins();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    let failed: Vec<String> = std::thread::scope(|s| {
        let parts: Vec<_> = (0..threads)
            .map(|part| {
                let mine = rulesets.iter().skip(part).step_by(threads);
                s.spawn(move || {
                    let conn = base_in_memory();
                    let mut failed = Vec::new();
                    for ruleset in mine {
                        let mut champ = advised_season(&conn, ruleset);
                        for cars in 4..=40 {
                            if let Err(e) = skipped(&conn, &mut champ, ruleset, cars, cars as u64) {
                                failed.push(format!("{}, {cars} cars: {e}", ruleset.id));
                            }
                        }
                        // An entry's id is unique in a base.
                        overlay::delete_championship(&conn, &champ.id).unwrap();
                    }
                    failed
                })
            })
            .collect();
        parts.into_iter().flat_map(|p| p.join().unwrap()).collect()
    });
    assert!(failed.is_empty(), "{} rounds not skipped: {failed:#?}", failed.len());
}

/// CHAMP§14.4ter: a race drawn is run, even when a small old field loses
/// every car before the flag; one the player left before it is still theirs
/// to run again or to simulate, once.
#[test]
fn a_race_drawn_short_of_its_distance_is_run_and_one_left_is_not() {
    for id in ["builtin-group-c-1982", "builtin-german-touring-1984"] {
        let ruleset = pitbox_championship::ruleset::builtin_by_id(id).unwrap();
        let conn = base_in_memory();
        let mut champ = advised_season(&conn, &ruleset);
        let mut short = None;
        for seed in 0..60 {
            let stored =
                skipped(&conn, &mut champ, &ruleset, 4, seed).unwrap_or_else(|e| panic!("{id}, seed {seed}: {e}"));
            let race = stored.iter().map(|s| s.line.session).max().unwrap();
            let laps = pitbox_championship::simulate::race_laps(&champ, 0, race);
            let of: Vec<StoredResult> = stored.into_iter().filter(|s| s.line.session == race).collect();
            if of.iter().all(|s| s.line.laps < laps) && of.iter().any(|s| s.line.laps > 0) {
                short = Some((race, of));
                break;
            }
        }
        let (race, mut lines) = short.expect("some season loses its four cars");
        assert_eq!(
            simulate(&conn, &champ.id, "rd", race),
            Err(crate::errors::CHAMPIONSHIP_RACE_NOT_LEFT.to_string()),
            "{id}: drawn once"
        );
        for l in &mut lines {
            l.simulated = false;
        }
        overlay::replace_launch_results(&conn, &champ.id, "rd", &[race], &lines).unwrap();
        assert_eq!(
            left_now(&conn, &champ),
            [race],
            "{id}: the same lines from the game: left"
        );
        simulate(&conn, &champ.id, "rd", race).unwrap();
        assert!(left_now(&conn, &champ).is_empty(), "{id}: simulated, run");
    }
}

/// DISC§18.4: once the qualifying is in, the heats the player does not
/// run are drawn, marked as simulated, up to the next one they run; a
/// qualifying run again draws them again, and a heat drawn before that has
/// become the player's is left for them to run.
#[test]
fn heats_without_the_player_are_drawn_up_to_their_next() {
    use pitbox_championship::format::Template;
    let dir = crate::testutil::temp_dir("champ-ahead");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let mut champ = super::super::create(&conn, "Season").unwrap();
    champ.ruleset_id = "builtin-karting-international_ok".into();
    champ.entries = (0..8)
        .map(|i| match i {
            0 => entry("me", true, "", "car", "0"),
            _ => entry(&format!("a{i}"), false, "", "car", &i.to_string()),
        })
        .collect();
    champ.rounds = vec![round_of(Template::KartingInternational)];
    overlay::save_championship(&conn, &champ, "t").unwrap();
    let qualify = |order: &[&str]| {
        let lines: Vec<StoredResult> = order
            .iter()
            .enumerate()
            .map(|(i, id)| StoredResult {
                id: format!("q-{id}"),
                line: ResultLine {
                    round_id: "rd".into(),
                    session: 1,
                    kind: SessionKind::Qualifying,
                    entry_id: (*id).into(),
                    position: i as u32 + 1,
                    laps: 5,
                    best_lap_ms: Some(50_000 + i as u32 * 100),
                    total_ms: 0,
                    dnf: false,
                    laps_led: 0,
                    lap_ends_ms: Vec::new(),
                    second_best_lap_ms: None,
                    stage_laps: Vec::new(),
                    absent: false,
                },
                session_id: Some(1),
                launch_seed: None,
                recorded_at: "t".into(),
                simulated: false,
            })
            .collect();
        overlay::replace_launch_results(&conn, &champ.id, "rd", &[1], &lines).unwrap();
        simulate_ahead(&conn, &champ, "rd", "t").unwrap();
    };
    let drawn = || -> Vec<usize> {
        let mut ranks: Vec<usize> = overlay::list_championship_results(&conn, &champ.id)
            .unwrap()
            .into_iter()
            .filter(|s| s.simulated)
            .map(|s| s.line.session)
            .collect();
        ranks.sort();
        ranks.dedup();
        ranks
    };
    // Third: group C, which first races in the second heat (C against D).
    qualify(&["a1", "a2", "me", "a3", "a4", "a5", "a6", "a7"]);
    assert_eq!(drawn(), [2], "A against B drawn, the player's own heat next");
    let heat = overlay::list_championship_results(&conn, &champ.id).unwrap();
    let heat: Vec<&StoredResult> = heat.iter().filter(|s| s.line.session == 2).collect();
    assert_eq!(heat.len(), 4, "groups A and B, two cars each");
    assert!(heat.iter().all(|s| s.session_id.is_none() && s.line.entry_id != "me"));
    // First again: group A, whose first heat is that one.
    qualify(&["me", "a1", "a2", "a3", "a4", "a5", "a6", "a7"]);
    assert!(drawn().is_empty(), "the heat drawn before is now the player's to run");
}

/// CHAMP§14.4bis: whatever the ruleset, passing its qualifying sessions one
/// after the other leaves the player last and without a time in each, every
/// race still to run, and the first of them on a grid of its own.
#[test]
fn a_qualifying_is_passed_under_every_shipped_ruleset() {
    use pitbox_championship::format::Template;
    let conn = base_in_memory();
    let mut on_the_grid = 0;
    for ruleset in pitbox_championship::ruleset::builtins() {
        let mut champ = advised_season(&conn, &ruleset);
        champ.entries = (0..12)
            .map(|i| entry(&format!("e{i}"), i == 1, "", "car", &i.to_string()))
            .collect();
        overlay::save_championship(&conn, &champ, "t").unwrap();
        let kinds: Vec<SessionKind> = champ.rounds[0].sessions.iter().map(|s| s.kind).collect();
        let first_race = kinds.iter().position(|k| k.is_race()).unwrap_or(kinds.len());
        for rank in (0..first_race).filter(|&k| kinds[k].is_qualifying()) {
            // A knockout's later stages went with its first.
            let done = super::super::result_lines(&conn, &champ.id).unwrap();
            if !done.iter().any(|l| l.session == rank) {
                pass_qualifying(&conn, &champ.id, "rd", rank).unwrap_or_else(|e| panic!("{}: {e}", ruleset.id));
            }
            let lines = super::super::result_lines(&conn, &champ.id).unwrap();
            let me = lines.iter().find(|l| l.session == rank && l.entry_id == "e1").unwrap();
            let last = lines.iter().filter(|l| l.session == rank).map(|l| l.position).max();
            assert_eq!(Some(me.position), last, "{}, session {rank}: last", ruleset.id);
            assert!(me.absent && me.best_lap_ms.is_none(), "{}: no time", ruleset.id);
        }
        let lines = super::super::result_lines(&conn, &champ.id).unwrap();
        // A heat of other groups is drawn at once (DISC§18.4), none of theirs.
        assert!(
            !lines.iter().any(|l| l.kind.is_race() && l.entry_id == "e1"),
            "{}: the player's races are still to run",
            ruleset.id
        );
        // The rules that order the whole field by the qualifying put them last.
        use pitbox_championship::grid::{built_grid, effective_rule, GridRule, RaceGrid};
        let whole_field = first_race < kinds.len()
            && matches!(
                effective_rule(&champ.settings, &champ.rounds[0], first_race),
                GridRule::Qualifying
                    | GridRule::BestOfQualifying
                    | GridRule::AverageOfQualifying
                    | GridRule::SecondBestQualifyingLap
                    | GridRule::Knockout { .. }
            )
            && champ.rounds[0].sessions.iter().all(|s| s.groups.is_none())
            && ruleset.back_of_grid.is_none();
        if whole_field && !lines.is_empty() {
            let RaceGrid::Ordered { order, .. } = built_grid(&champ, &lines, &[], &ruleset, (0, first_race)) else {
                panic!("Pit Box builds it");
            };
            assert_eq!(
                order.last().map(String::as_str),
                Some("e1"),
                "{}: last on the grid",
                ruleset.id
            );
            on_the_grid += 1;
        }
        overlay::delete_championship(&conn, &champ.id).unwrap();
    }
    assert!(
        on_the_grid > 50,
        "most rulesets order the field that way: {on_the_grid}"
    );
    // The ordinary weekend, qualifying and race in one start.
    let mut champ = super::super::create(&conn, "Season").unwrap();
    champ.entries = (0..4)
        .map(|i| entry(&format!("e{i}"), i == 1, "", "car", &i.to_string()))
        .collect();
    champ.rounds = vec![round_of(Template::GrandPrix)];
    champ.rounds[0].sessions = Template::GrandPrix.chained();
    overlay::save_championship(&conn, &champ, "t").unwrap();
    assert!(
        pass_qualifying(&conn, &champ.id, "rd", 2).is_err(),
        "a race is not passed"
    );
    pass_qualifying(&conn, &champ.id, "rd", 1).unwrap();
    assert!(pass_qualifying(&conn, &champ.id, "rd", 1).is_err(), "once");
    let after = super::super::load(&conn, &champ.id).unwrap();
    assert_eq!(
        after.state,
        ChampionshipState::Active,
        "its race left, the season goes on"
    );
    let lines = super::super::result_lines(&conn, &champ.id).unwrap();
    assert!(
        lines.iter().all(|l| l.best_lap_ms.is_none()),
        "no real time, none made up"
    );
    let (_, launch) = after.rounds[0].launch_of(&after.settings, 2).unwrap();
    assert!(!launch.ran("rd", &lines), "its race is still to run");
    let ruleset = super::super::season_ruleset(&conn, &after);
    let (setup, _) =
        super::super::launch::build_setup(&after, &lines, &[], &ruleset, 0, 2, serde_json::json!({}), &|_| None)
            .unwrap();
    assert_eq!(setup["start_position"], 4, "last on the grid");
}
