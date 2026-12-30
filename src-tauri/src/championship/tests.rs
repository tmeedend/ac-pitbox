use super::returning::next_grid;
use super::season_view::{estimated_race, passed};
use super::*;
use crate::overlay::StoredResult;
use pitbox_championship::format::SessionKind;
use pitbox_championship::model::{Entry, Penalty, PenaltyKind, PenaltySource, Round};
use pitbox_weather::plan::SessionSpan;

/// DISC§12.3: a length the driver typed for the weather is no estimate of
/// the race: neither the launch nor the fuel warning scales by it.
#[test]
fn a_length_typed_for_the_weather_is_no_estimate_of_the_race() {
    let race = |duration_min| SessionSpan {
        kind: pitbox_weather::plan::SessionKind::Race,
        start_min: 0.0,
        duration_min,
        estimated: true,
    };
    assert_eq!(estimated_race(&[race(30.0)], false), Some(30.0), "estimated");
    assert_eq!(estimated_race(&[race(30.0)], true), None, "typed");
    assert_eq!(estimated_race(&[race(0.0)], false), None, "no lap history");
}

fn entry(id: &str) -> Entry {
    Entry {
        id: id.into(),
        is_player: id == "me",
        driver_name: String::new(),
        nationality: None,
        car_id: "car".into(),
        skin: None,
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

/// CHAMP§14.4: the result screen shows the grid a qualifying gives the
/// race after it when Pit Box builds it, with the cars the 107 % rule
/// leaves out; when the game builds it in the race's own launch, none.
#[test]
fn a_qualifying_shows_the_grid_pit_box_builds_from_it() {
    let mut champ: Championship = serde_json::from_value(serde_json::json!({
        "id": "c", "name": "c", "ruleset_id": "builtin-gp-2025",
        "rounds": [], "entries": []
    }))
    .unwrap();
    champ.entries = vec![entry("me"), entry("a"), entry("slow")];
    champ.rounds = vec![Round {
        id: "rd".into(),
        track_id: "spa".into(),
        track_layout: None,
        date: None,
        date_note: None,
        name: None,
        overrides: Default::default(),
        weather_seed: 1,
        real_weather: None,
        real_date: None,
        format_overridden: false,
        days: Default::default(),
        sessions: pitbox_championship::format::Template::GrandPrix.sessions(),
        event: None,
        teammate_qualifying: None,
        points_factor: None,
    }];
    let ruleset = ruleset_of_builtin();
    let line = |entry: &str, position, best| ResultLine {
        round_id: "rd".into(),
        session: 1,
        kind: SessionKind::Qualifying,
        entry_id: entry.into(),
        position,
        laps: 3,
        best_lap_ms: Some(best),
        total_ms: 0,
        dnf: false,
        laps_led: 0,
        lap_ends_ms: Vec::new(),
        second_best_lap_ms: None,
        stage_laps: Vec::new(),
        absent: false,
    };
    let lines = vec![line("a", 1, 90_000), line("me", 2, 91_000), line("slow", 3, 120_000)];

    assert!(
        next_grid(&champ, &lines, &[], &ruleset, 0, &[0, 1, 2]).is_none(),
        "the game builds the grid from the qualifying it runs before the race"
    );
    champ.settings.rule_107 = true;
    let grid = next_grid(&champ, &lines, &[], &ruleset, 0, &[0, 1]).expect("Pit Box builds it under the 107 % rule");
    assert_eq!(grid.race, 2, "the race after the qualifying");
    assert_eq!(grid.order, ["a", "me"], "in qualifying order, the slow car left out");
    assert_eq!(grid.not_qualified, ["slow"], "beyond 107 % of the pole");
}

/// CHAMP§14.1bis: a season reads its ruleset with the categories' bands
/// moved by its shift, so the Entries tab sees the bands the field was
/// dealt in; the ruleset itself is unchanged.
#[test]
fn a_season_reads_its_categories_moved_by_its_shift() {
    let dir = crate::testutil::temp_dir("champ-shift");
    let conn = overlay::open(&dir.join("o.sqlite")).unwrap();
    let mut c = create(&conn, "Season").unwrap();
    c.ruleset_id = "builtin-proto-european".into();
    let band = |r: &Ruleset| r.categories.iter().find(|k| k.id == "bronze").unwrap().ai_level;
    let own = band(&ruleset_of(&conn, &c.ruleset_id));
    assert_eq!(band(&season_ruleset(&conn, &c)), own, "no shift: the ruleset's bands");
    c.settings.category_shift = -3;
    assert_eq!(
        band(&season_ruleset(&conn, &c)),
        [own[0] - 3, own[1] - 3],
        "moved down by 3"
    );
    assert_eq!(
        band(&ruleset_of(&conn, &c.ruleset_id)),
        own,
        "the ruleset is left as it is"
    );
}

fn ruleset_of_builtin() -> Ruleset {
    ruleset::builtin_by_id("builtin-gp-2025").expect("a shipped ruleset")
}

/// A launched season of one round, `me` and `ai` entered; `ran` gives
/// `me` a race result, simulated or not.
fn launched(conn: &Connection, ran: Option<bool>) -> Championship {
    let mut c = create(conn, "Season").unwrap();
    let round = new_id("rd");
    c.entries = vec![entry("me"), entry("ai")];
    c.rounds = vec![Round {
        id: round.clone(),
        track_id: "spa".into(),
        track_layout: None,
        date: None,
        date_note: None,
        name: None,
        overrides: Default::default(),
        weather_seed: 1,
        real_weather: None,
        real_date: None,
        format_overridden: false,
        days: Default::default(),
        sessions: pitbox_championship::format::Template::GrandPrix.sessions(),
        event: None,
        teammate_qualifying: None,
        points_factor: None,
    }];
    overlay::save_championship(conn, &c, "t").unwrap();
    set_state(conn, &c.id, ChampionshipState::Active).unwrap();
    if let Some(simulated) = ran {
        let line = ResultLine {
            round_id: round,
            session: 2,
            kind: SessionKind::Race,
            entry_id: "me".into(),
            position: 1,
            laps: 10,
            best_lap_ms: None,
            total_ms: 1,
            dnf: false,
            laps_led: 0,
            lap_ends_ms: Vec::new(),
            second_best_lap_ms: None,
            stage_laps: Vec::new(),
            absent: false,
        };
        let stored = StoredResult {
            id: new_id("res"),
            line,
            session_id: None,
            launch_seed: None,
            recorded_at: "t".into(),
            simulated,
        };
        overlay::insert_championship_results(conn, &c.id, &[stored]).unwrap();
    }
    load(conn, &c.id).unwrap()
}

/// CHAMP§3.2: a save that changes what the season's time fixes is
/// refused with its key, and nothing of it is written.
#[test]
fn a_launched_season_refuses_a_save_that_changes_its_shape() {
    let dir = crate::testutil::temp_dir("champ-lock-save");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let c = launched(&conn, Some(false));
    let mut other = c.clone();
    other.ruleset_id = "builtin-gp-1991".into();
    other.name = "Renamed".into();
    assert_eq!(
        save(&conn, other),
        Err(crate::errors::CHAMPIONSHIP_FROZEN_RULESET.to_string())
    );
    assert_eq!(load(&conn, &c.id).unwrap(), c, "nothing written, the name neither");
    let mut fewer = c.clone();
    fewer.entries.retain(|e| e.id != "me");
    assert_eq!(
        save(&conn, fewer),
        Err(crate::errors::CHAMPIONSHIP_FROZEN_ENTRY.to_string())
    );
    let mut renamed = c.clone();
    renamed.name = "Renamed".into();
    save(&conn, renamed).expect("what the time does not fix changes");
    assert_eq!(load(&conn, &c.id).unwrap().name, "Renamed");
}

/// CHAMP§3.2: a save keeps the stored state — a copy read before the
/// launch made the season active does not put it back to a draft.
#[test]
fn a_save_keeps_the_stored_state() {
    let dir = crate::testutil::temp_dir("champ-lock-state");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let mut stale = launched(&conn, None);
    stale.state = ChampionshipState::Draft;
    save(&conn, stale.clone()).unwrap();
    assert_eq!(load(&conn, &stale.id).unwrap().state, ChampionshipState::Active);
}

/// CHAMP§3.2: « Start the season » is undone while no session has a
/// result; a simulated race is one (CHAMP§14.4ter).
#[test]
fn back_to_draft_until_a_session_has_a_result_even_simulated() {
    let dir = crate::testutil::temp_dir("champ-lock-draft");
    let base = |name: &str| overlay::open(&dir.join(name)).unwrap();
    let conn = base("free.sqlite");
    let free = launched(&conn, None);
    set_state(&conn, &free.id, ChampionshipState::Draft).expect("nothing run yet");
    assert_eq!(load(&conn, &free.id).unwrap().state, ChampionshipState::Draft);
    for simulated in [false, true] {
        let conn = base(&format!("ran-{simulated}.sqlite"));
        let ran = launched(&conn, Some(simulated));
        assert_eq!(
            set_state(&conn, &ran.id, ChampionshipState::Draft),
            Err(crate::errors::CHAMPIONSHIP_HAS_RESULTS.to_string()),
            "simulated: {simulated}"
        );
        assert_eq!(load(&conn, &ran.id).unwrap().state, ChampionshipState::Active);
    }
}

/// CHAMP§14.4bis: a launch left behind is passed once a later one ran;
/// the last ones not run yet are still to run.
#[test]
fn a_launch_is_passed_once_a_later_one_ran() {
    assert_eq!(passed(&[false, true, false]), [true, false, false]);
    assert_eq!(
        passed(&[true, false, false]),
        [false, false, false],
        "nothing ran after them"
    );
    assert!(passed(&[]).is_empty());
}

/// A result line of `me` at the session of rank `session` of the round.
fn result_at(round: &str, session: usize, kind: SessionKind) -> StoredResult {
    StoredResult {
        id: new_id("res"),
        line: ResultLine {
            round_id: round.into(),
            session,
            kind,
            entry_id: "me".into(),
            position: 1,
            laps: 10,
            best_lap_ms: None,
            total_ms: 1,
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
    }
}

#[test]
fn a_team_names_the_other_seasons_entering_it() {
    // CHAMP§4: a saved team says which seasons it comes from; the season
    // asking is not one of them.
    let dir = crate::testutil::temp_dir("champ-team-seasons");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let mut f1 = create(&conn, "F1 1991").unwrap();
    f1.team_ids = vec!["rossa".into(), "bianca".into()];
    save(&conn, f1.clone()).unwrap();
    let mut btcc = create(&conn, "BTCC").unwrap();
    btcc.team_ids = vec!["rossa".into()];
    save(&conn, btcc.clone()).unwrap();
    let seen = team_origins(&conn, &btcc.id).unwrap().0;
    assert_eq!(
        seen.get("rossa"),
        Some(&vec!["F1 1991".to_string()]),
        "the season asking is left out"
    );
    assert_eq!(
        seen.get("bianca"),
        Some(&vec!["F1 1991".to_string()]),
        "a team of another season"
    );
    assert_eq!(
        team_origins(&conn, &f1.id).unwrap().0.get("bianca"),
        None,
        "entered nowhere else"
    );
}

#[test]
fn a_team_names_the_disciplines_of_the_other_seasons_entering_it() {
    // CHAMP§14.1bis: saved teams are offered by discipline first.
    let dir = crate::testutil::temp_dir("champ-team-disciplines");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let mut f1 = create(&conn, "F1 2021").unwrap();
    f1.ruleset_id = "builtin-gp-2021".into();
    f1.team_ids = vec!["rossa".into()];
    save(&conn, f1.clone()).unwrap();
    let mut gp = create(&conn, "F1 1991").unwrap();
    gp.ruleset_id = "builtin-gp-1991".into();
    gp.team_ids = vec!["rossa".into()];
    save(&conn, gp.clone()).unwrap();
    let other = create(&conn, "Mine").unwrap();
    let seen = team_origins(&conn, &other.id).unwrap().1;
    assert_eq!(
        seen.get("rossa"),
        Some(&vec!["grand_prix".to_string()]),
        "each discipline once"
    );
    assert_eq!(
        team_origins(&conn, &f1.id).unwrap().1.get("rossa"),
        Some(&vec!["grand_prix".to_string()]),
        "from the other season"
    );
}

/// CHAMP§14.4: running a launch again clears what it left — results and
/// penalties of its sessions — and nothing of the launches around it.
#[test]
fn run_again_clears_its_launch_and_nothing_else() {
    let dir = crate::testutil::temp_dir("champ-run-again");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let mut c = launched(&conn, None);
    // The race on its own start: qualifying and race are two launches.
    c.rounds[0].sessions[2].start_hours = Some(15.0);
    c.rounds[0].format_overridden = true;
    save(&conn, c.clone()).unwrap();
    let round = c.rounds[0].id.clone();
    overlay::insert_championship_results(
        &conn,
        &c.id,
        &[
            result_at(&round, 1, SessionKind::Qualifying),
            result_at(&round, 2, SessionKind::Race),
        ],
    )
    .unwrap();
    let penalty = |id: &str, session: usize| Penalty {
        id: id.into(),
        entry_id: "me".into(),
        round_id: round.clone(),
        session,
        kind: PenaltyKind::Disqualified,
        reason: String::new(),
        source: PenaltySource::Manual,
    };
    for p in [penalty("p-race", 2), penalty("p-quali", 1)] {
        overlay::insert_championship_penalty(&conn, &c.id, &p, "t").unwrap();
    }
    clear_launch(&conn, &c.id, &round, 2).unwrap();
    let left: Vec<usize> = result_lines(&conn, &c.id).unwrap().iter().map(|l| l.session).collect();
    assert_eq!(left, [1], "the qualifying's result stays");
    let penalties: Vec<String> = overlay::list_championship_penalties(&conn, &c.id)
        .unwrap()
        .into_iter()
        .map(|p| p.id)
        .collect();
    assert_eq!(penalties, ["p-quali"], "the race's penalty went with its result");
}

/// CHAMP§3.2: a finished season keeps its results; « Run again » is
/// refused and clears nothing.
#[test]
fn a_finished_season_refuses_to_run_a_launch_again() {
    let dir = crate::testutil::temp_dir("champ-run-again-finished");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let c = launched(&conn, Some(false));
    set_state(&conn, &c.id, ChampionshipState::Finished).unwrap();
    assert_eq!(
        clear_launch(&conn, &c.id, &c.rounds[0].id, 0),
        Err(crate::errors::CHAMPIONSHIP_FROZEN_FINISHED.to_string())
    );
    assert_eq!(result_lines(&conn, &c.id).unwrap().len(), 1, "the result stays");
}

/// CHAMP§14.4bis: a season whose first start was passed ends once its
/// last start has run, as the round screen counts it.
#[test]
fn a_season_ends_when_a_passed_launch_has_no_result() {
    let dir = crate::testutil::temp_dir("champ-passed-complete");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let c = launched(&conn, None);
    let round = c.rounds[0].id.clone();
    let race = [result_at(&round, 2, SessionKind::Race).line];
    assert!(
        c.rounds[0].launches(&c.settings).len() > 1,
        "the race on a start of its own"
    );
    assert!(results::season_complete(&c, &race), "the first start was passed");
    assert!(
        !results::season_complete(&c, &[result_at(&round, 0, SessionKind::Practice).line]),
        "the last start has not run"
    );
}

/// CHAMP§3.2: a started round takes another weekend only by clearing its
/// results; a refused save clears nothing.
#[test]
fn a_started_round_changes_its_format_by_clearing_its_results() {
    let dir = crate::testutil::temp_dir("champ-reformat");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let c = launched(&conn, Some(false));
    let round = c.rounds[0].id.clone();
    let mut sprint = c.clone();
    sprint.rounds[0].sessions = pitbox_championship::format::Template::Sprint.sessions();
    sprint.rounds[0].format_overridden = true;
    assert_eq!(
        save(&conn, sprint.clone()),
        Err(crate::errors::CHAMPIONSHIP_FROZEN_ROUND_SHAPE.to_string()),
        "a plain save is refused"
    );
    let mut refused = sprint.clone();
    refused.ruleset_id = "builtin-other".into();
    assert!(reformat(&conn, refused, &round).is_err(), "the ruleset stays fixed");
    assert_eq!(
        result_lines(&conn, &c.id).unwrap().len(),
        1,
        "a refused save clears nothing"
    );
    reformat(&conn, sprint.clone(), &round).expect("the round's results go first");
    assert!(
        result_lines(&conn, &c.id).unwrap().is_empty(),
        "the round has no result left"
    );
    assert_eq!(
        load(&conn, &c.id).unwrap().rounds[0].sessions,
        sprint.rounds[0].sessions
    );
}

/// CHAMP§3.1: a duplicate is a new draft with the source's definition and
/// picture, and none of its results or penalties; the source is untouched.
#[test]
fn a_duplicate_starts_the_season_anew() {
    let dir = crate::testutil::temp_dir("champ-duplicate");
    let conn = overlay::open(&dir.join("overlay.sqlite")).unwrap();
    let mut src = create(&conn, "Season").unwrap();
    src.state = ChampionshipState::Active;
    src.entries = vec![entry("me"), entry("ai")];
    src.rounds = vec![Round {
        id: "rd-1".into(),
        track_id: "spa".into(),
        track_layout: None,
        date: None,
        date_note: None,
        name: Some("Belgian GP".into()),
        overrides: Default::default(),
        weather_seed: 1,
        real_weather: None,
        real_date: None,
        format_overridden: false,
        days: Default::default(),
        sessions: pitbox_championship::format::Template::GrandPrix.sessions(),
        event: None,
        teammate_qualifying: None,
        points_factor: None,
    }];
    overlay::save_championship(&conn, &src, "t").unwrap();
    overlay::set_championship_image(&conn, &src.id, Some(b"jpeg")).unwrap();
    let line = ResultLine {
        round_id: "rd-1".into(),
        session: 2,
        kind: SessionKind::Race,
        entry_id: "me".into(),
        position: 1,
        laps: 10,
        best_lap_ms: None,
        total_ms: 1,
        dnf: false,
        laps_led: 0,
        lap_ends_ms: Vec::new(),
        second_best_lap_ms: None,
        stage_laps: Vec::new(),
        absent: false,
    };
    overlay::insert_championship_results(
        &conn,
        &src.id,
        &[StoredResult {
            id: "res-1".into(),
            line,
            session_id: None,
            launch_seed: None,
            recorded_at: "t".into(),
            simulated: false,
        }],
    )
    .unwrap();
    let penalty = Penalty {
        id: "pen-1".into(),
        entry_id: "ai".into(),
        round_id: "rd-1".into(),
        session: 2,
        kind: PenaltyKind::Disqualified,
        reason: String::new(),
        source: PenaltySource::Manual,
    };
    overlay::insert_championship_penalty(&conn, &src.id, &penalty, "t").unwrap();
    let link = overlay::ProposedSource {
        kind: "car".into(),
        id: "car".into(),
        name: "Car".into(),
        url: "https://example.com/car".into(),
        client: "Claude".into(),
    };
    overlay::set_championship_sources(&conn, &src.id, std::slice::from_ref(&link)).unwrap();
    let proposal = overlay::Proposal {
        client: "Claude".into(),
        digest: "digest".into(),
    };
    overlay::set_championship_proposal(&conn, &src.id, &proposal).unwrap();

    let copy = duplicate(&conn, &src.id, "Season (copy)").unwrap();
    let stored = load(&conn, &copy.id).unwrap();
    assert_eq!(stored, copy, "the copy is saved as returned");
    assert_eq!(stored.state, ChampionshipState::Draft);
    assert_eq!(
        stored.rounds[0].name.as_deref(),
        Some("Belgian GP"),
        "the calendar came"
    );
    assert_eq!(stored.entries.len(), 2, "the entries came");
    assert!(
        overlay::list_championship_results(&conn, &copy.id).unwrap().is_empty(),
        "no results"
    );
    assert!(
        overlay::list_championship_penalties(&conn, &copy.id)
            .unwrap()
            .is_empty(),
        "no penalties"
    );
    assert_eq!(
        overlay::championship_image(&conn, &copy.id).unwrap().as_deref(),
        Some(&b"jpeg"[..]),
        "the picture came"
    );
    assert_eq!(
        overlay::championship_sources(&conn, &copy.id).unwrap(),
        vec![link],
        "the sources proposed for its content came (MCP§8)"
    );
    let summary = |id: &str| {
        overlay::list_championships(&conn)
            .unwrap()
            .into_iter()
            .find(|s| s.id == id)
            .unwrap()
    };
    assert_eq!(
        summary(&copy.id).proposed_by,
        None,
        "the copy is the user's, not the connector's"
    );
    assert_eq!(summary(&src.id).proposed_by.as_deref(), Some("Claude"));
    // The source as it reads back: dated and sorted, as every season is
    // (CHAMP§5.6) — untouched by the copy beyond that.
    let mut expected = src.clone();
    let year = overlay::calendar_year(&conn, &expected);
    pitbox_championship::calendar::settle(&mut expected, year);
    assert_eq!(load(&conn, &src.id).unwrap(), expected, "the source is untouched");
    assert_eq!(overlay::list_championship_results(&conn, &src.id).unwrap().len(), 1);
    assert_eq!(overlay::list_championship_penalties(&conn, &src.id).unwrap().len(), 1);
}
