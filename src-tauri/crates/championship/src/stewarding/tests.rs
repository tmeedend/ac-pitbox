use super::*;
use crate::format::SessionKind;
use crate::model::PenaltyKind;
use crate::ruleset::Judged;

/// DISC§12.3: the 24 h allocation at the share of it played, else the
/// one for 1000 km by km, with its refuels; a class without one, or a
/// 24 h of unknown length, holds nothing.
#[test]
fn a_car_is_held_to_its_class_allocation() {
    let y = |year| crate::ruleset::builtin_by_id(&format!("builtin-group-c-{year}")).unwrap();
    let s1983 = y(1983);
    let km = CarFuel::of(&s1983, Some("c1"), None, None, None).expect("the 1000 km allocation");
    assert_eq!(
        (km.litres, km.per_km, km.refuels_per_km),
        (None, Some(0.6), Some(0.005))
    );
    let le_mans = s1983.event(Some("24h"));
    let quarter = CarFuel::of(&s1983, Some("c2"), le_mans, Some(0.25), None);
    assert_eq!(quarter, None, "no C2 allocation for the 24 h in 1983");
    let c1 = CarFuel::of(&s1983, Some("c1"), le_mans, Some(0.25), None).unwrap();
    assert_eq!(c1.litres, Some(650.0), "2600 L, a quarter of it");
    assert_eq!(
        CarFuel::of(&s1983, Some("c1"), le_mans, None, None),
        None,
        "length unknown"
    );
    assert_eq!(
        CarFuel::of(&y(1986), Some("c1"), None, None, None),
        None,
        "1986: the 24 h only"
    );
    assert_eq!(CarFuel::of(&s1983, None, None, None, None), None, "no class");
}

/// DISC§12.3: Grand Prix 1986 gives every car, whatever its class, 195 L for
/// the race, spread over the length written for the round.
#[test]
fn a_1986_grand_prix_car_has_195_litres_for_the_race() {
    let gp = crate::ruleset::builtin_by_id("builtin-gp-1986").unwrap();
    assert!(gp.judged.fuel_allocation && gp.judged.refuelling_banned);
    let litres = |class, date: Option<&str>, km: f64| {
        let fuel = CarFuel::of(&gp, class, None, None, gp.reference_km(date)).expect("held");
        assert_eq!((fuel.litres, fuel.refuels_per_km), (None, None));
        (fuel.per_km.unwrap() * km).round()
    };
    assert_eq!(litres(None, Some("1986-05-11"), 260.0), 195.0, "Monaco, 260 km");
    assert_eq!(
        litres(Some("x"), Some("1986-07-13"), 315.0),
        195.0,
        "Brands Hatch, 315 km"
    );
    assert_eq!(litres(None, None, 150.0), 98.0, "half of the season's 300 km");
    assert_eq!(CarFuel::of(&gp, None, None, None, None), None, "length unknown");
    for year in [1984, 1985, 1987] {
        let r = crate::ruleset::builtin_by_id(&format!("builtin-gp-{year}")).unwrap();
        assert!(r.fuel.is_empty() && !r.judged.fuel_allocation, "{year}: not filled in");
    }
}

/// DISC§12.3: the allocation follows the consumption the game runs, and goes
/// with it.
#[test]
fn the_fuel_allocation_follows_the_consumption_rate() {
    let fuel = |rate| {
        let mut s = Sanctions {
            fuel: Some(vec![
                Some(CarFuel {
                    litres: Some(650.0),
                    per_km: Some(0.5),
                    refuels_per_km: Some(0.005),
                }),
                None,
            ]),
            ..all()
        };
        s.at_fuel_rate(rate);
        s.fuel
    };
    let ten = fuel(10.0).unwrap();
    let car = ten[0].as_ref().unwrap();
    assert_eq!((car.litres, car.per_km), (Some(6500.0), Some(5.0)));
    assert_eq!(car.refuels_per_km, Some(0.005), "the stops stay");
    assert_eq!(ten[1], None);
    assert_eq!(fuel(0.0), None, "no consumption, nothing to hold");
}

/// DISC§12.3: the lap a car runs dry on, from its consumption: held by km the
/// lap's length is not needed, but where refuelling is banned its tank holds
/// it too, and an amount for the race needs it.
#[test]
fn a_car_runs_dry_where_its_allocation_or_its_tank_ends() {
    let by_km = |per_km| CarFuel {
        litres: None,
        per_km: Some(per_km),
        refuels_per_km: None,
    };
    let f = by_km(0.75);
    assert_eq!(
        f.dry_lap(78, None, 1.0, 1.0, None),
        Some(59),
        "three quarters of the race"
    );
    assert_eq!(f.dry_lap(78, None, 2.0, 1.0, None), None, "it finishes");
    assert_eq!(f.dry_lap(75, Some(4.0), 4.0 / 3.0, 1.0, None), None, "to the last drop");
    assert_eq!(
        f.dry_lap(75, Some(4.0), 1.5, 1.0, Some(100.0)),
        Some(38),
        "150 km on a tank of 100 L"
    );
    assert_eq!(
        by_km(3.0).dry_lap(20, Some(4.0), 1.0, 4.0, None),
        Some(16),
        "at four times the consumption, both follow"
    );
    let whole = CarFuel {
        litres: Some(300.0),
        per_km: None,
        refuels_per_km: None,
    };
    assert_eq!(whole.dry_lap(100, Some(5.0), 1.0, 1.0, None), Some(61));
    assert_eq!(
        whole.dry_lap(100, None, 1.0, 1.0, None),
        None,
        "a lap of unknown length"
    );
}

fn all() -> Sanctions {
    sanctions(
        &Judged {
            track_limits: true,
            jump_start: true,
            rolling_start: false,
            refuelling_banned: true,
            tyre_change_banned: true,
            two_dry_compounds: true,
            drs_one_second: true,
            pit_lane_speed: true,
            american: false,
            stock_car: false,
            mandatory_stop: false,
            params: Default::default(),
            driving_times: false,
            fuel_allocation: false,
            safety_car: false,
            period: None,
        },
        Some(2024),
    )
}

fn at(car: usize, session: usize, fact: Fact) -> Event {
    Event {
        car,
        lap: 5,
        session,
        time_ms: 0,
        fact,
    }
}

const WEEKEND: [(SessionKind, usize); 3] = [
    (SessionKind::Practice, 0),
    (SessionKind::Qualifying, 1),
    (SessionKind::Race, 2),
];

fn stop(compound_after: i32, fuel_after: f64) -> Fact {
    Fact::PitStop {
        fuel_before: 10.0,
        fuel_after,
        compound_before: 1,
        compound_after,
        reverted: false,
    }
}

/// DISC§6: a jump start is a drive-through until 2019, graduated after.
#[test]
fn the_jump_start_sanction_follows_the_season() {
    let judged = Judged {
        jump_start: true,
        ..Judged::default()
    };
    assert_eq!(sanctions(&judged, Some(2019)).jump_start, Some(JumpStart::DriveThrough));
    assert_eq!(sanctions(&judged, Some(2020)).jump_start, Some(JumpStart::Graduated));
    assert_eq!(
        sanctions(&Judged::default(), Some(2020)),
        Sanctions {
            black_flag: true,
            black_flag_laps: 3,
            yellow_flags: true,
            ..Sanctions::default()
        },
        "nothing judged but the flags every race has"
    );
}

/// DISC§6.6: every discipline shows the black flag for a penalty left
/// unserved, and the yellow flags where it has no safety car, under the
/// period's sanctions and today's alike.
#[test]
fn the_black_and_yellow_flags_are_every_disciplines() {
    for r in crate::discipline::rulesets() {
        let s = sanctions(&r.judged, r.season);
        for (s, which) in [(s.clone(), "period"), (s.chosen(true), "today's")] {
            assert!(s.black_flag, "{}: the black flag ({which})", r.id);
            assert_eq!(
                s.yellow_flags,
                s.safety_car.is_none(),
                "{}: the yellow flags, for want of a safety car ({which})",
                r.id
            );
        }
    }
}

/// DISC§6.6: a jump start beyond `JUMP_HEAVY_M` under the graduated scale
/// is a drive-through the app called, no time added on the way back.
#[test]
fn a_long_graduated_jump_start_adds_no_time() {
    let s = Sanctions {
        jump_start: Some(JumpStart::Graduated),
        ..Sanctions::default()
    };
    let jump = [at(1, 2, Fact::JumpStart { distance_m: 8.0 })];
    let v = judge(&s, &WEEKEND, &jump);
    assert!(v.is_empty(), "the drive-through called instead: {v:?}");
    let further = Sanctions {
        jump_heavy_m: Some(10.0),
        ..s
    };
    assert_eq!(
        judge(&further, &WEEKEND, &jump)[0].kind,
        PenaltyKind::TimeAdded { seconds: 10 },
        "the line the data sets"
    );
    let gp = gp(2005);
    assert_eq!(gp.jump_heavy_m, Some(5.0), "the Grand Prix's line, from its data");
    assert_eq!(gp.chosen(true).jump_heavy_m, None, "today's: the default");
}

/// DISC§6: a user's ruleset sets the parameters of its rules; what it
/// leaves unset keeps the season's usual value.
#[test]
fn a_ruleset_sets_the_parameters_of_its_rules() {
    let judged = Judged {
        track_limits: true,
        jump_start: true,
        drs_one_second: true,
        params: crate::ruleset::JudgedParams {
            track_limit_warnings: Some(1),
            jump_start_drive_through: Some(true),
            drs_from_lap: Some(2),
            ..Default::default()
        },
        ..Judged::default()
    };
    let s = sanctions(&judged, Some(2024));
    let limits = s.track_limits.expect("judged");
    assert_eq!((limits.warnings, limits.seconds), (1, 5), "warnings set, seconds usual");
    assert_eq!(
        s.jump_start,
        Some(JumpStart::DriveThrough),
        "a drive-through even in 2024"
    );
    let drs = s.drs.expect("judged");
    assert_eq!((drs.gap_ms, drs.from_lap), (1000, 2), "gap usual, first lap set");
}

/// DISC§6: three excursions are warnings, every one after costs 5 s; only
/// in a race, and in a session the launch holds.
#[test]
fn track_limits_cost_time_after_the_warnings() {
    let mut events: Vec<Event> = (0..5).map(|_| at(1, 2, Fact::OffTrack { length_ms: 800 })).collect();
    events.extend((0..9).map(|_| at(1, 1, Fact::OffTrack { length_ms: 800 })));
    let v = judge(&all(), &WEEKEND, &events);
    assert_eq!(
        v,
        vec![Verdict {
            car: 1,
            session: 2,
            kind: PenaltyKind::TimeAdded { seconds: 10 },
            rule: Rule::TrackLimits
        }],
        "two over the warnings, in the race only"
    );
    let lone_qualifying = [(SessionKind::Qualifying, 0)];
    let unkept: Vec<Event> = (0..9).map(|_| at(1, 1, Fact::OffTrack { length_ms: 800 })).collect();
    assert!(
        judge(&all(), &lone_qualifying, &unkept).is_empty(),
        "the race a lone qualifying ends on is never judged"
    );
}

/// A drive-through not served by the end of the race becomes time.
#[test]
fn an_unserved_drive_through_becomes_time() {
    let called = |car| {
        at(
            car,
            2,
            Fact::DriveThrough {
                rule: Rule::PitLaneSpeed,
            },
        )
    };
    let events = vec![called(0), called(1), at(1, 2, Fact::DriveThroughServed)];
    let v = judge(&all(), &WEEKEND, &events);
    assert_eq!(v.len(), 1, "car 1 served it: {v:?}");
    assert_eq!(v[0].car, 0);
    assert_eq!(
        v[0].kind,
        PenaltyKind::TimeAdded {
            seconds: DRIVE_THROUGH_SECONDS
        }
    );
    assert_eq!(v[0].rule, Rule::PitLaneSpeed);
}

/// Fuel added and not put back disqualifies; a tyre change costs a
/// drive-through; a graduated jump start costs 5 or 10 s.
#[test]
fn refuelling_tyres_and_jump_start() {
    let events = vec![
        at(1, 2, stop(1, 40.0)),
        at(2, 2, stop(2, 10.0)),
        at(3, 2, Fact::JumpStart { distance_m: 3.0 }),
        at(
            4,
            2,
            Fact::PitStop {
                fuel_before: 10.0,
                fuel_after: 40.0,
                compound_before: 1,
                compound_after: 1,
                reverted: true,
            },
        ),
    ];
    let v = judge(&all(), &WEEKEND, &events);
    let of = |car| {
        v.iter()
            .filter(|x| x.car == car)
            .map(|x| (x.rule, x.kind))
            .collect::<Vec<_>>()
    };
    assert_eq!(of(1), vec![(Rule::Refuelling, PenaltyKind::Disqualified)]);
    assert_eq!(
        of(2),
        vec![(
            Rule::TyreChange,
            PenaltyKind::TimeAdded {
                seconds: DRIVE_THROUGH_SECONDS
            }
        )]
    );
    assert_eq!(of(3), vec![(Rule::JumpStart, PenaltyKind::TimeAdded { seconds: 10 })]);
    assert!(of(4).is_empty(), "the fuel was put back");
}

/// The player must race two dry compounds, unless the track got wet.
#[test]
fn the_player_races_two_compounds_in_the_dry() {
    let sanctions = Sanctions {
        two_dry_compounds: true,
        ..Sanctions::default()
    };
    let one = vec![
        at(0, 2, Fact::RaceStart { compound: 1 }),
        at(1, 2, Fact::RaceStart { compound: 1 }),
    ];
    let v = judge(&sanctions, &WEEKEND, &one);
    assert_eq!(v.len(), 1, "the player only: {v:?}");
    assert_eq!((v[0].car, v[0].rule), (0, Rule::TwoDryCompounds));
    let mut two = one.clone();
    two.push(at(0, 2, stop(2, 10.0)));
    assert!(judge(&sanctions, &WEEKEND, &two).is_empty(), "two compounds");
    let mut wet = one;
    wet.push(at(0, 2, Fact::Wet));
    assert!(judge(&sanctions, &WEEKEND, &wet).is_empty(), "a wet race");
}

/// DISC§10.2: the mandatory stop — in the window and long enough costs
/// nothing; a second short costs 1 s, more 20 s; begun outside the window
/// 5 s; none at all, once the window has closed, disqualifies.
/// DISC§6.1: a window in percent of the distance judges a stop by the
/// car's laps over the race's; a stop that changes fewer tyres than the
/// rule asks does not count, one whose tyres were not counted does.
#[test]
fn a_window_by_distance_and_the_tyres_changed() {
    let judged = Judged {
        mandatory_stop: true,
        params: crate::ruleset::JudgedParams {
            stop_from_percent: Some(15),
            stop_to_percent: Some(70),
            stop_min_tyres: Some(2),
            stop_min_seconds: Some(0),
            ..crate::ruleset::JudgedParams::default()
        },
        ..Judged::default()
    };
    let s = sanctions(&judged, None);
    let rule = s.mandatory_stop.clone().expect("judged");
    let at = |d| StopMade {
        from_ms: 0,
        stationary_ms: 0,
        lane_ms: 0,
        distance_permille: d,
    };
    assert!(rule.holds(&at(Some(150))), "15 % opens it");
    assert!(!rule.holds(&at(Some(149))), "before 15 %");
    assert!(!rule.holds(&at(Some(700))), "70 % has closed it");
    assert!(!rule.holds(&at(None)), "no distance noted: outside");
    let event = |car, fact| Event {
        car,
        lap: 3,
        session: 0,
        time_ms: 0,
        fact,
    };
    let stop = |tyres| Fact::Stop {
        from_start_ms: 0,
        stationary_ms: 20_000,
        lane_ms: 0,
        serving: false,
        driver_changed: false,
        distance_permille: Some(400),
        tyres_changed: tyres,
    };
    let mut events = Vec::new();
    for (car, tyres) in [(0, Some(1)), (1, Some(2)), (2, None)] {
        events.push(event(car, Fact::RaceStart { compound: 0 }));
        events.push(event(car, stop(tyres)));
    }
    events.push(event(0, Fact::StopWindowClosed));
    let verdicts = judge(&s, &[(SessionKind::Race, 0)], &events);
    assert_eq!(
        verdicts.iter().map(|v| (v.car, v.kind)).collect::<Vec<_>>(),
        [(0, PenaltyKind::Disqualified)],
        "one tyre is no mandatory stop; two, or tyres not counted, are"
    );
}

#[test]
fn the_mandatory_stop_is_judged_by_its_window_and_length() {
    let s = sanctions(
        &Judged {
            mandatory_stop: true,
            ..Judged::default()
        },
        None,
    );
    let rule = s.mandatory_stop.clone().expect("judged");
    assert_eq!((rule.from_ms, rule.to_ms, rule.min_ms), (1_200_000, 1_800_000, 60_000));
    let started = |car| at(car, 2, Fact::RaceStart { compound: 1 });
    let stop = |car, minute: u64, seconds: u64| {
        at(
            car,
            2,
            Fact::Stop {
                from_start_ms: minute * 60_000,
                stationary_ms: seconds * 1000,
                lane_ms: 0,
                serving: false,
                driver_changed: false,
                distance_permille: None,
                tyres_changed: None,
            },
        )
    };
    let mut events: Vec<Event> = (0..5).map(started).collect();
    events.extend([
        stop(0, 25, 61),
        stop(1, 25, 59),
        stop(2, 25, 50),
        stop(3, 31, 60),
        at(0, 2, Fact::StopWindowClosed),
    ]);
    let v = judge(&s, &WEEKEND, &events);
    let of = |car| v.iter().filter(|x| x.car == car).map(|x| x.kind).collect::<Vec<_>>();
    assert!(of(0).is_empty(), "in the window, long enough");
    assert_eq!(of(1), [PenaltyKind::TimeAdded { seconds: 1 }], "one second short");
    assert_eq!(of(2), [PenaltyKind::TimeAdded { seconds: 20 }], "ten seconds short");
    assert_eq!(of(3), [PenaltyKind::TimeAdded { seconds: 5 }], "after the window");
    assert_eq!(of(4), [PenaltyKind::Disqualified], "never stopped");
    assert!(v.iter().all(|x| x.rule == Rule::MandatoryStop));
    let short_race: Vec<Event> = (0..2).map(started).collect();
    assert!(
        judge(&s, &WEEKEND, &short_race).is_empty(),
        "a race over before the window closed asks no stop"
    );
}

/// DISC§6.1, the GT's rules: measured through the pit lane, a minimum
/// for some cars only, the first second missing forgiven once, ten
/// seconds plus the time missing beyond; a stop begun outside the window
/// calls a stop-and-go, which costs a drive-through's time plus its length
/// only when not served; a stop-and-go of the time missing.
#[test]
fn the_shared_mandatory_stop_takes_the_rulesets_sanctions() {
    let mut s = sanctions(
        &Judged {
            mandatory_stop: true,
            params: crate::ruleset::JudgedParams {
                stop_from_minute: Some(25),
                stop_to_minute: Some(35),
                stop_min_seconds: Some(80),
                stop_measure: Some(StopMeasure::PitLane),
                stop_sanctions: Some(StopSanctions {
                    outside: StopSanction::StopAndGo { seconds: 0 },
                    short_within_second: StopSanction::None,
                    short: StopSanction::SecondsPlusMissing { seconds: 10 },
                }),
                ..Default::default()
            },
            ..Judged::default()
        },
        None,
    );
    let bronze = Some("bronze");
    s.mandatory_stop
        .as_mut()
        .expect("judged")
        .only_for("bronze", &[None, bronze, bronze, Some("pro"), None]);
    let rule = s.mandatory_stop.clone().expect("judged");
    let started = |car| at(car, 2, Fact::RaceStart { compound: 1 });
    let stop = |car, minute: u64, lane_s: f64| {
        at(
            car,
            2,
            Fact::Stop {
                from_start_ms: minute * 60_000,
                stationary_ms: 30_000,
                lane_ms: (lane_s * 1000.0) as u64,
                serving: false,
                driver_changed: false,
                distance_permille: None,
                tyres_changed: None,
            },
        )
    };
    let mut events: Vec<Event> = (0..5).map(started).collect();
    events.extend([
        stop(0, 26, 40.0),
        stop(1, 26, 79.5),
        stop(2, 26, 70.0),
        stop(3, 20, 40.0),
        at(3, 2, Fact::StopAndGoServed),
        stop(4, 20, 40.0),
        at(0, 2, Fact::StopWindowClosed),
    ]);
    let v = judge(&s, &WEEKEND, &events);
    let of = |car| v.iter().filter(|x| x.car == car).map(|x| x.kind).collect::<Vec<_>>();
    assert!(of(0).is_empty(), "no minimum for this car");
    assert!(of(1).is_empty(), "half a second short, forgiven once");
    assert_eq!(
        of(2),
        [PenaltyKind::TimeAdded { seconds: 20 }],
        "10 s plus the 10 s missing"
    );
    assert!(of(3).is_empty(), "outside the window, the stop-and-go served");
    assert_eq!(
        of(4),
        [PenaltyKind::TimeAdded { seconds: 20 }],
        "not served: a drive-through's time"
    );

    let missing = MandatoryStop {
        sanctions: StopSanctions {
            outside: StopSanction::StopAndGoOfMissing,
            short_within_second: StopSanction::StopAndGoOfMissing,
            short: StopSanction::StopAndGoOfMissing,
        },
        count: 2,
        ..rule.clone()
    };
    let made = [StopMade {
        from_ms: 26 * 60_000,
        stationary_ms: 0,
        lane_ms: 50_000,
        distance_permille: None,
    }];
    let judged = judge_stops(&missing, 80_000, &made, true);
    assert_eq!(judged.stop_and_go, [30], "a stop-and-go of the 30 s missing");
    assert_eq!(
        judged.penalties,
        [PenaltyKind::Disqualified],
        "the second stop never made"
    );
}

/// DISC§6.2: a crew's driving times — a stint or a run at the wheel
/// over its limit costs a drive-through's time up to five minutes over,
/// a stop-and-go's beyond; a driver short of the minimum, the time
/// missing. A driver alone is held to none.
#[test]
fn a_crews_driving_times_are_judged_on_the_way_back() {
    let min = 60_000;
    let rule = Driving {
        max_stint_ms: Some(65 * min),
        max_continuous_ms: Some(100 * min),
        min_driver_ms: Some(30 * min),
        max_driver_ms: Some(150 * min),
    };
    let fine = [(0, 60 * min), (1, 60 * min), (2, 60 * min)];
    assert!(judge_driving(&rule, 3, &fine).is_empty(), "every limit kept");
    assert!(judge_driving(&rule, 1, &[(0, 300 * min)]).is_empty(), "alone, no limit");

    let long_stint = [(0, 68 * min), (1, 60 * min), (2, 60 * min)];
    assert_eq!(
        judge_driving(&rule, 3, &long_stint),
        [PenaltyKind::TimeAdded { seconds: 20 }]
    );
    let longer = [(0, 75 * min), (1, 60 * min), (2, 60 * min)];
    assert_eq!(
        judge_driving(&rule, 3, &longer),
        [PenaltyKind::TimeAdded { seconds: 30 }]
    );

    // Two stints of one driver without a change: one run of 120 min.
    let run = [(0, 60 * min), (0, 60 * min), (1, 40 * min), (2, 40 * min)];
    assert_eq!(judge_driving(&rule, 3, &run), [PenaltyKind::TimeAdded { seconds: 30 }]);

    let short = [(0, 64 * min), (1, 64 * min), (0, 40 * min), (2, 29 * min)];
    assert_eq!(
        judge_driving(&rule, 3, &short),
        [PenaltyKind::TimeAdded { seconds: 60 }],
        "a minute short of the minimum"
    );
}

/// DISC§6.1: with a driver change, a crew's stop where the same driver
/// goes on is not its mandatory stop; a driver alone makes it anyway.
#[test]
fn a_crew_changes_driver_at_its_mandatory_stop() {
    let mut s = sanctions(
        &Judged {
            mandatory_stop: true,
            params: crate::ruleset::JudgedParams {
                stop_driver_change: Some(true),
                ..Default::default()
            },
            ..Judged::default()
        },
        None,
    );
    let seat = |name: &str| Seat {
        name: name.into(),
        ai_level: None,
        human: false,
    };
    s.crews = vec![vec![seat("a"), seat("b")], vec![seat("c")], vec![seat("d"), seat("e")]];
    let stop = |car, changed| {
        at(
            car,
            2,
            Fact::Stop {
                from_start_ms: 25 * 60_000,
                stationary_ms: 70_000,
                lane_ms: 0,
                serving: false,
                driver_changed: changed,
                distance_permille: None,
                tyres_changed: None,
            },
        )
    };
    let mut events: Vec<Event> = (0..3).map(|c| at(c, 2, Fact::RaceStart { compound: 1 })).collect();
    events.extend([
        stop(0, false),
        stop(1, false),
        stop(2, true),
        at(0, 2, Fact::StopWindowClosed),
    ]);
    let v = judge(&s, &WEEKEND, &events);
    let of = |car| v.iter().filter(|x| x.car == car).map(|x| x.kind).collect::<Vec<_>>();
    assert_eq!(
        of(0),
        [PenaltyKind::Disqualified],
        "no driver change, no mandatory stop"
    );
    assert!(of(1).is_empty(), "a driver alone");
    assert!(of(2).is_empty(), "changed driver");
}

/// A job and a stop written before DISC§6.1 read back as the cup's rule:
/// one stop, measured at the stop, the cup's sanctions.
#[test]
fn an_older_mandatory_stop_reads_as_the_cups() {
    let stop: MandatoryStop =
        serde_json::from_str(r#"{"from_ms":1200000,"to_ms":1800000,"min_ms":60000}"#).expect("older job");
    assert_eq!(stop.count, 1);
    assert_eq!(stop.measure, StopMeasure::Stationary);
    assert_eq!(stop.sanctions, StopSanctions::default());
    assert_eq!(stop.min_of(3), 60_000, "the same minimum for every car");
    let e: Event =
        serde_json::from_str(r#"{"car":0,"kind":"stop","from_start_ms":5,"stationary_ms":7}"#).expect("older stop");
    assert_eq!(
        e.fact,
        Fact::Stop {
            from_start_ms: 5,
            stationary_ms: 7,
            lane_ms: 0,
            serving: false,
            driver_changed: false,
            distance_permille: None,
            tyres_changed: None,
        }
    );
}

/// The journal as the app writes it reads back, unknown facts included.
#[test]
fn the_journal_events_read_back() {
    let raw = r#"[{"kind":"off_track","car":2,"lap":3,"session":2,"time_ms":1000,"length_ms":500},
        {"kind":"contact","car":1,"lap":1,"session":2,"time_ms":5,"with":3,"depth":0.1,"speed_kmh":120},
        {"kind":"drive_through","car":0,"session":2,"rule":"jump_start"},
        {"kind":"something_new","car":0},
        {"kind":"cut","car":0,"lap":2,"count":3},
        {"kind":"pit_stop","car":1,"fuel_before":10.5,"fuel_after":10.5,"compound_before":1,"compound_after":2,"reverted":false},
        {"kind":"one_lap","car":0,"lap":2,"session":0,"time_ms":200000,"ms":90500,"valid":true},
        {"kind":"cut","car":0,"lap":4,"session":1,"time_ms":-1.7976931348623e+308}]"#;
    let events: Vec<Event> = serde_json::from_str(raw).unwrap();
    assert_eq!(events[0].fact, Fact::OffTrack { length_ms: 500 });
    assert_eq!(
        events[7].time_ms, 0,
        "a clock between two sessions reads as zero, the journal kept"
    );
    assert_eq!(
        events[1].fact,
        Fact::Contact {
            with: Some(3),
            speed_kmh: 120.0
        }
    );
    assert_eq!(events[2].fact, Fact::DriveThrough { rule: Rule::JumpStart });
    assert_eq!(events[3].fact, Fact::Other);
    assert_eq!(events[4].fact, Fact::Cut, "extra fields of a fact are ignored");
    assert!(matches!(events[5].fact, Fact::PitStop { compound_after: 2, .. }));
    assert_eq!(
        events[6].fact,
        Fact::OneLap {
            ms: 90_500,
            valid: true
        }
    );
}

/// The Grand Prix of a season, its sanctions as its period gave them.
fn gp(year: u16) -> Sanctions {
    let r = crate::ruleset::builtin_by_id(&format!("builtin-gp-{year}")).expect("a shipped season");
    sanctions(&r.judged, r.season)
}

/// DISC§6.6: each period of the Grand Prix sanctions its own way, and
/// today's sanctions stay at hand for the player who prefers them.
#[test]
fn each_grand_prix_period_sanctions_its_own_way() {
    let s = gp(1975);
    assert_eq!(s.jump_start, Some(JumpStart::MinuteAdded), "1975: a minute added");
    assert!(s.track_limits.is_none(), "1975: no excursion counted");
    assert!(
        !s.pit_lane_speed && s.pit_lane_fine.is_none(),
        "1975: no pit lane limit"
    );
    assert!(
        s.black_flag && s.yellow_flags,
        "1975: black flag, yellow flags for want of a safety car"
    );
    let m = s.modern.expect("today's kept");
    assert_eq!(m.jump_start, Some(JumpStart::DriveThrough), "today's: a drive-through");
    assert!(m.track_limits.is_some(), "today's: excursions counted");

    let s = gp(1998);
    assert_eq!(s.jump_start, Some(JumpStart::StopAndGo), "1998: a stop-and-go");
    assert_eq!(
        s.pit_lane_penalty,
        PitLanePenalty::StopAndGo,
        "1998: a stop-and-go in the pit lane"
    );
    assert_eq!(
        s.pit_lane_fine,
        Some(Fine::default()),
        "1998: a fine of no known amount"
    );
    assert!(!s.yellow_flags, "1998 has its safety car");

    let s = gp(2005);
    assert_eq!(
        s.jump_start,
        Some(JumpStart::DriveThroughOrStopAndGo),
        "2005: by the lead"
    );
    assert_eq!(s.pit_lane_penalty, PitLanePenalty::DriveThrough);

    let s = gp(2015);
    assert_eq!(s.pit_lane_penalty, PitLanePenalty::Graduated, "2015: by the excess");
    let fine = Fine {
        per_kmh: Some(100),
        max: Some(1000),
        dollars: false,
    };
    assert_eq!(s.pit_lane_fine, Some(fine), "2015: the sourced fine");
    assert!(s.track_limits.is_none(), "2015: not counted yet");
    for year in 2009..=2013 {
        let fine = gp(year).pit_lane_fine.expect("a fine");
        assert_eq!(
            (fine.per_kmh, fine.max, fine.dollars),
            (Some(200), None, false),
            "{year}: 200 euros, no ceiling"
        );
    }
    assert_eq!(
        gp(2008).pit_lane_fine,
        Some(Fine {
            per_kmh: Some(250),
            max: None,
            dollars: true
        }),
        "2008: 250 US dollars, as its regulations say"
    );
    assert!(gp(2016).track_limits.is_some(), "2016: counted");
    assert_eq!(
        gp(2024).jump_start,
        Some(JumpStart::Graduated),
        "2024: 5 s, 10 s or a drive-through by the lead"
    );
}

/// DISC§6.6: each season has its own laps before the black flag; before 1991
/// no penalty was served in the race, so none are left to run.
#[test]
fn the_laps_before_the_black_flag_are_the_seasons() {
    for year in [1998, 2008, 2012, 2026] {
        assert_eq!(gp(year).black_flag_laps, 3, "{year}: three laps to serve");
    }
    let s = gp(1975);
    assert_eq!(s.black_flag_laps, 0, "1975: at once");
    assert_eq!(s.chosen(true).black_flag_laps, 3, "today's: three laps");

    let of = |id: &str| {
        let r = crate::ruleset::builtin_by_id(id).expect("shipped");
        let unsourced = r.judged.period.expect("a period").unsourced;
        (sanctions(&r.judged, r.season), unsourced.has(Cell::BlackFlag))
    };
    let (indycar, starred) = of("builtin-american-indianapolis");
    assert_eq!(
        (indycar.black_flag_laps, starred),
        (2, false),
        "IndyCar: the next lap, sourced"
    );
    assert_eq!(indycar.chosen(true).black_flag_laps, 2, "and today still");
    let (stock_car, starred) = of("builtin-stock-car-y2026");
    assert_eq!(
        (stock_car.black_flag_laps, starred),
        (3, true),
        "stock car today: three, starred"
    );
}

/// DISC§6.6: the laps behind the safety car do not count towards them where a
/// season's regulations say so, nor those under the virtual one from 2016.
#[test]
fn the_laps_behind_the_safety_car_are_out_of_the_deadline_where_sourced() {
    use ExcludedLaps::*;
    for (year, want) in [
        (1998, None),
        (2007, None),
        (2008, Some(SafetyCar)),
        (2010, Some(SafetyCar)),
        (2015, Some(SafetyCar)),
        (2016, Some(SafetyCarOrVirtual)),
        (2026, Some(SafetyCarOrVirtual)),
    ] {
        let s = gp(year);
        assert_eq!(s.black_flag_laps_excluded, want, "{year}");
        assert_eq!(
            s.chosen(true).black_flag_laps_excluded,
            Some(SafetyCarOrVirtual),
            "{year}, today's"
        );
    }
    let of = |id: &str| {
        let r = crate::ruleset::builtin_by_id(id).expect("shipped");
        let s = sanctions(&r.judged, r.season);
        (s.black_flag_laps_excluded, s.chosen(true).black_flag_laps_excluded)
    };
    assert_eq!(
        of("builtin-american-indianapolis"),
        (Some(SafetyCar), Some(SafetyCar)),
        "IndyCar: served under green only"
    );
    assert_eq!(of("builtin-stock-car-y2026"), (None, None), "stock car: not sourced");
}

/// A round launched before the seasons had their laps keeps the three it ran
/// under, in both choices.
#[test]
fn a_job_from_before_the_laps_were_the_seasons_reads_three() {
    let mut old = serde_json::to_value(gp(1975)).expect("a job");
    old.as_object_mut().expect("an object").remove("black_flag_laps");
    old["modern"]
        .as_object_mut()
        .expect("today's")
        .remove("black_flag_laps");
    let s: Sanctions = serde_json::from_value(old).expect("still reads");
    assert_eq!(s.black_flag_laps, 3);
    assert_eq!(s.chosen(true).black_flag_laps, 3);
}

/// DISC§6.6: in 1994 the pit lane limit arrives at Monaco, the fourth
/// round; today's sanctions judge it all season.
#[test]
fn the_1994_pit_lane_limit_arrives_at_monaco() {
    let r = crate::ruleset::builtin_by_id("builtin-gp-1994").expect("1994");
    let at = |round| {
        let mut s = sanctions(&r.judged, r.season);
        s.at_round(&r.judged, round);
        s
    };
    let imola = at(3);
    assert!(
        !imola.pit_lane_speed && imola.pit_lane_fine.is_none(),
        "no limit before Monaco"
    );
    assert!(imola.chosen(true).pit_lane_speed, "today's judge it");
    assert!(at(4).pit_lane_speed, "Monaco: the limit");
}

/// DISC§6.6: the Touring seasons sanction as their real races did, a
/// rule known from one season holding from it on; a value not known is
/// marked unsourced, value by value.
#[test]
fn touring_seasons_sanction_as_their_races_did() {
    let of = |id: &str| {
        let r = crate::ruleset::builtin_by_id(id).unwrap_or_else(|| panic!("{id} shipped"));
        let unsourced = r.judged.period.map(|p| p.unsourced).unwrap_or_default();
        (sanctions(&r.judged, r.season), unsourced)
    };
    let (s, u) = of("builtin-touring-1998");
    assert!(
        !u.has(Cell::JumpStart) && !u.has(Cell::PitLane) && u.has(Cell::TrackLimits),
        "1998: from its races, but the warnings"
    );
    assert_eq!(
        s.jump_start,
        Some(JumpStart::StopAndGo),
        "1998: a stop-and-go at the jump"
    );
    assert_eq!(
        s.pit_lane_penalty,
        PitLanePenalty::StopAndGo,
        "1998: a stop-and-go in the pit lane"
    );
    assert_eq!(
        s.track_limits.map(|t| (t.warnings, t.seconds)),
        Some((3, 30)),
        "1998: 30 s an excursion"
    );
    assert!(s.safety_car.is_some() && !s.yellow_flags, "1998: the safety car");
    let (s, u) = of("builtin-touring-1995");
    assert!(
        s.safety_car.is_none() && s.yellow_flags && u.has(Cell::Neutralised),
        "1995: no safety car known, the yellow flags, unsourced"
    );
    assert!(!u.has(Cell::JumpStart), "the jump start's stop-and-go: Rouse, 1994");
    assert_eq!(
        s.pit_lane_penalty,
        PitLanePenalty::StopAndGo,
        "1995: 1998's stop-and-go in the pit lane"
    );
    assert!(u.has(Cell::PitLane), "unsourced");
    assert_eq!(s.track_limits.map(|t| t.seconds), Some(5), "1995: today's 5 s");
    let (s, u) = of("builtin-german-touring-1988");
    assert_eq!(s.jump_start, Some(JumpStart::MinuteAdded), "German 1988: the minute");
    assert!(s.safety_car.is_none() && s.yellow_flags, "German 1988: yellow flags");
    assert_eq!(
        Vec::<Cell>::from(u),
        vec![
            Cell::PitLane,
            Cell::PitLaneFine,
            Cell::TrackLimits,
            Cell::Neutralised,
            Cell::LatePenalty,
            Cell::SafetyCarPass,
            Cell::BlackFlag
        ],
        "German 1984-1990: only the minute sourced"
    );
    let (s, u) = of("builtin-german-touring-1992");
    assert!(
        u.has(Cell::JumpStart) && s.jump_start == Some(JumpStart::MinuteAdded),
        "1992: the minute kept, not sourced"
    );
    assert!(
        s.safety_car.is_some() && s.restart_disqualifies,
        "from 1991: the restart disqualifies"
    );
    let (s, _) = of("builtin-german-touring-1994");
    assert_eq!(s.jump_start, Some(JumpStart::StopAndGo), "German 1994: a stop-and-go");
    assert!(!s.cut_stop_and_go, "1994: cuts not judged yet");
    assert!(
        of("builtin-german-touring-1995").0.cut_stop_and_go,
        "from 1995: a cut is a stop-and-go"
    );
    let today = of("builtin-german-touring-1995").0.chosen(true);
    assert!(
        !today.cut_stop_and_go && !today.restart_disqualifies,
        "today's: neither"
    );
}

/// A value the user's ruleset sets wins over the period's.
#[test]
fn a_users_value_wins_over_the_period() {
    let r = crate::ruleset::builtin_by_id("builtin-gp-1998").expect("1998");
    let mut judged = r.judged.clone();
    judged.params.jump_start_drive_through = Some(true);
    judged.params.track_limit_warnings = Some(5);
    let s = sanctions(&judged, r.season);
    assert_eq!(s.jump_start, Some(JumpStart::DriveThrough), "the user's drive-through");
    assert_eq!(s.track_limits.map(|t| t.warnings), Some(5), "the user's warnings");
}

fn black_flag(not_scored: bool) -> Fact {
    Fact::BlackFlag {
        rule: Rule::JumpStart,
        not_scored,
    }
}

/// DISC§6.6: a penalty called too late costs the season's time: 25 s for
/// either in 2008 and 2009, 20 and 30 s from 2010 to 2012 and from 2014, the
/// other seasons starred; today's under « Penalties: modern ».
#[test]
fn a_late_penalty_costs_the_seasons_time() {
    let late = |year: u16| {
        let events = [
            at(0, 2, Fact::DriveThrough { rule: Rule::JumpStart }),
            at(
                1,
                2,
                Fact::StopAndGo {
                    seconds: 10,
                    rule: Some(Rule::JumpStart),
                },
            ),
        ];
        judge(&gp(year), &WEEKEND, &events)
            .iter()
            .map(|v| v.kind)
            .collect::<Vec<_>>()
    };
    let time = |seconds| PenaltyKind::TimeAdded { seconds };
    assert_eq!(late(2008), [time(25), time(25)]);
    assert_eq!(late(2009), [time(25), time(25)]);
    for year in [2007, 2010, 2012, 2013, 2014, 2026] {
        assert_eq!(late(year), [time(20), time(30)], "{year}");
    }
    let starred = |year: u16| {
        let r = crate::ruleset::builtin_by_id(&format!("builtin-gp-{year}")).unwrap();
        r.judged.period.is_some_and(|p| p.unsourced.has(Cell::LatePenalty))
    };
    for (year, expected) in [
        (2007, true),
        (2008, false),
        (2009, false),
        (2010, false),
        (2012, false),
        (2013, false),
        (2014, false),
    ] {
        assert_eq!(starred(year), expected, "{year}");
    }
    assert_eq!(
        gp(2008).chosen(true).late_penalty,
        LatePenalty::default(),
        "modern: today's"
    );
}

/// DISC§6.6: the scoring stopped resumes once the penalty is served: the
/// laps run meanwhile are lost, the race counts; the formation lap the game
/// counts is none of them; never resumed, the car is not scored.
#[test]
fn the_scoring_resumes_once_the_penalty_is_served() {
    let s = Sanctions {
        rolling_start: true,
        ..gp(1998)
    };
    let lap = |lap, fact| Event { lap, ..at(0, 2, fact) };
    let flag = lap(4, black_flag(true));
    let resumed = |laps_lost| lap(6, Fact::ScoringResumed { laps_lost });
    let kinds = |events: &[Event]| judge(&s, &WEEKEND, events).iter().map(|v| v.kind).collect::<Vec<_>>();
    assert_eq!(
        kinds(std::slice::from_ref(&flag)),
        [PenaltyKind::NotScored { after: Some(3) }]
    );
    let lost = PenaltyKind::LapsLost { laps: 2, after: 3 };
    assert_eq!(
        kinds(&[flag.clone(), resumed(2)]),
        [lost],
        "resumed: classified, two laps down"
    );
    assert!(
        kinds(&[flag.clone(), resumed(0)]).is_empty(),
        "served within the lap: none lost"
    );
    let again = [flag.clone(), resumed(2), lap(9, black_flag(true))];
    assert_eq!(
        kinds(&again),
        [lost, PenaltyKind::NotScored { after: Some(8) }],
        "stopped again to the end"
    );
    let out = [lap(4, black_flag(false)), resumed(2)];
    assert_eq!(kinds(&out), [PenaltyKind::Disqualified], "a disqualification stays");
}

/// DISC§6.6: in the American series a black flag ignored stops the scoring,
/// under modern penalties too; elsewhere, and in a job from before, it
/// disqualifies.
#[test]
fn a_black_flag_ignored_stops_the_scoring_in_the_american_series() {
    for id in [
        "builtin-american-indycar",
        "builtin-american-indianapolis",
        "builtin-stock-car-y2017_2025",
    ] {
        let r = crate::ruleset::builtin_by_id(id).unwrap_or_else(|| panic!("{id}"));
        let s = sanctions(&r.judged, r.season);
        assert!(
            s.black_flag_stops_scoring && s.chosen(true).black_flag_stops_scoring,
            "{id}"
        );
    }
    assert!(!gp(1998).black_flag_stops_scoring);
    let old: Sanctions = serde_json::from_str(r#"{"black_flag":true}"#).unwrap();
    assert!(!old.black_flag_stops_scoring, "an old job disqualifies");
    assert_eq!(old.late_penalty, LatePenalty::default(), "and adds 20 and 30 s");
    let noted: Fact = serde_json::from_str(r#"{"kind":"black_flag","rule":"jump_start"}"#).unwrap();
    assert_eq!(noted, black_flag(false), "an old journal too");
}

/// DISC§6.6, on the way back: a minute for a jump start before 1991, a
/// stop-and-go unserved becomes time, the black flag disqualifies alone,
/// the light pit-lane excess costs 5 s; « modern » judges by today's.
#[test]
fn period_sanctions_are_judged_on_the_way_back() {
    let jump = |car| at(car, 2, Fact::JumpStart { distance_m: 3.0 });
    let v = judge(&gp(1975), &WEEKEND, &[jump(0)]);
    let minute = PenaltyKind::TimeAdded { seconds: 60 };
    assert_eq!(
        v.iter().map(|v| &v.kind).collect::<Vec<_>>(),
        [&minute],
        "a minute: {v:?}"
    );

    let modern = [at(0, 2, Fact::Penalties { modern: true }), jump(0)];
    assert!(
        judge(&gp(1975), &WEEKEND, &modern).is_empty(),
        "today's: the drive-through was called in the race"
    );

    let called = Fact::StopAndGo {
        seconds: 10,
        rule: Some(Rule::JumpStart),
    };
    let v = judge(&gp(1998), &WEEKEND, &[at(0, 2, called.clone())]);
    assert_eq!(
        v[0].kind,
        PenaltyKind::TimeAdded {
            seconds: DRIVE_THROUGH_SECONDS + 10
        },
        "unserved: {v:?}"
    );
    assert_eq!(v[0].rule, Rule::JumpStart);
    let served = [at(0, 2, called.clone()), at(0, 2, Fact::StopAndGoServed)];
    assert!(judge(&gp(1998), &WEEKEND, &served).is_empty(), "served");

    let flagged = [at(0, 2, called), at(0, 2, black_flag(false))];
    let v = judge(&gp(1998), &WEEKEND, &flagged);
    assert_eq!(v.len(), 1, "the black flag alone: {v:?}");
    assert_eq!(v[0].kind, PenaltyKind::Disqualified);
    let v = judge(&gp(1998), &WEEKEND, &[at(0, 2, black_flag(true))]);
    assert_eq!(
        v[0].kind,
        PenaltyKind::NotScored { after: Some(5) },
        "scoring stopped: not a disqualification"
    );

    let light = [
        at(0, 2, Fact::Speeding { over_kmh: 4.0 }),
        at(1, 2, Fact::Speeding { over_kmh: 9.0 }),
    ];
    let v = judge(&gp(2024), &WEEKEND, &light);
    assert_eq!(v.len(), 1, "only the light excess is time: {v:?}");
    assert_eq!((v[0].car, v[0].kind), (0, PenaltyKind::TimeAdded { seconds: 5 }));
}

/// DISC§6.6: a pass under the safety car costs a 10 s stop-and-go to
/// 2001, a drive-through after; today's under « Penalties: modern ».
#[test]
fn a_pass_under_the_safety_car_costs_the_periods_sanction() {
    assert!(gp(1998).safety_car_stop_and_go, "1998: a stop-and-go");
    assert!(!gp(1992).safety_car_stop_and_go, "1992: no safety car yet");
    assert!(!gp(2005).safety_car_stop_and_go, "2005: a drive-through");
    assert!(
        !gp(1998).chosen(true).safety_car_stop_and_go,
        "today's: a drive-through"
    );
}

/// DISC§6.6: a place gained off the track is to give back; kept, it
/// costs the period's sanction before 2016 — a minute before 1991, on the
/// way back —, then 5 s, and 10 s from 2024, beside the excursions.
#[test]
fn a_place_kept_off_the_track_costs_the_periods_sanction() {
    assert!(gp(1975).track_gain && gp(2010).track_gain, "before 2016");
    assert_eq!(gp(2010).track_gain_seconds, None, "before 2016: the jump start's");
    assert!(
        gp(2016).track_gain && gp(2016).track_limits.is_some(),
        "2016: beside the count"
    );
    assert_eq!(gp(2016).track_gain_seconds, Some(5), "2016-2023: 5 s");
    assert_eq!(gp(2024).track_gain_seconds, Some(10), "from 2024: 10 s");
    assert_eq!(gp(1975).chosen(true).track_gain_seconds, Some(10), "today's: 10 s");
    let kept = [at(0, 2, Fact::PlaceKept)];
    assert_eq!(
        judge(&gp(2016), &WEEKEND, &kept)[0].kind,
        PenaltyKind::TimeAdded { seconds: 5 },
        "2016: added on the way back"
    );
    let v = judge(&gp(1975), &WEEKEND, &[at(0, 2, Fact::PlaceKept)]);
    assert_eq!(v.len(), 1, "{v:?}");
    assert_eq!(
        (v[0].kind, v[0].rule),
        (PenaltyKind::TimeAdded { seconds: 60 }, Rule::TrackLimits)
    );
    assert!(
        judge(&gp(1998), &WEEKEND, &[at(0, 2, Fact::PlaceKept)]).is_empty(),
        "1998: the stop-and-go was called"
    );
}

/// A journal from before the period sanctions still reads: its
/// stop-and-goes are the mandatory stop's.
#[test]
fn a_stop_and_go_noted_without_its_rule_still_reads() {
    let e: Event = serde_json::from_str(r#"{"car":0,"session":2,"kind":"stop_and_go","seconds":10}"#).unwrap();
    assert_eq!(
        e.fact,
        Fact::StopAndGo {
            seconds: 10,
            rule: None
        }
    );
}

/// DISC§6.5: stock car says pass-through and pit road, IndyCar keeps
/// drive-through and pit lane; both say caution and read mph.
#[test]
fn only_stock_car_says_pass_through_and_pit_road() {
    use crate::ruleset::builtin_by_id;
    let of = |id: &str| {
        let r = builtin_by_id(id).unwrap_or_else(|| panic!("{id}"));
        sanctions(&r.judged_for(None), r.season)
    };
    let indy = of("builtin-american-indycar");
    assert!(
        indy.american && !indy.stock_car,
        "IndyCar: mph and caution, not pit road"
    );
    let stock = of("builtin-stock-car-2021");
    assert!(stock.american && stock.stock_car, "stock car: both");
    let gp = of("builtin-gp-2021");
    assert!(!gp.american && !gp.stock_car, "elsewhere: neither");
}
