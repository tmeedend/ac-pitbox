//! What the Pit Box app enforces in the game (DISC§6), for every built-in
//! ruleset: the rulesets that send the app the same sanctions are one
//! profile, and one profile needs one trial in the game, not one per season.
//!
//! Writes:
//! - `<matrix>`: the fewest trials that see every rule, then rule by rule the
//!   profiles that run it, then each profile, its rulesets and its rules;
//! - `<profiles>/<id>.lua`: each profile's sanctions as the app reads them in
//!   its job, for a race of `RACE_LAPS` laps of `LAP_S` seconds, and that race,
//!   for the simulated race of `scripts/referee-toy.lua` — a Lua table, as
//!   plain LuaJIT reads no JSON;
//! - `<profiles>/rulesets.json`: each ruleset and event, its discipline, its
//!   season, its real calendar, its weekend, its profile and its race's
//!   points scale, for the live
//!   bench to choose a discipline, its circuit and a session
//!   (`scripts/referee-live.mjs`).
//!
//! `cargo run -p pitbox-championship --example referee_profiles -- <matrix> <profiles>`,
//! or `npm run referee:race`, which runs both (docs/essais-championnats/).
//!
//! What a launch adds from its round and its cars (`referee::sanctions_of` in
//! the app) is stood in for here: every car in the ruleset's first fuel class,
//! crews of the smallest size the ruleset allows, no qualifying by driver
//! (only the race is simulated).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use pitbox_championship::format::{SessionKind, Template};
use pitbox_championship::grid::GridRule;
use pitbox_championship::ruleset::{builtins, RealRound, Ruleset};
use pitbox_championship::stewarding::{self, CarFuel, Lapped, Sanctions, Seat, StopSanction};
use serde::Serialize;

/// The simulated race: 20 laps of 1:30, half an hour.
const RACE_LAPS: u32 = 20;
const LAP_S: u32 = 90;
/// The field of the simulated race, the player's car first.
const CARS: usize = 8;

#[derive(Serialize)]
struct Race {
    laps: u32,
    lap_s: u32,
    cars: usize,
}

/// A ruleset or one of its events, as the live bench lists them.
#[derive(Serialize)]
struct Entry<'a> {
    label: String,
    discipline: Option<&'a str>,
    season: Option<u16>,
    calendar: &'a [RealRound],
    weekend: Vec<WeekendSession>,
    profile: String,
    /// The race's points scale, for the bench's result to pay as the season.
    points: &'a [f64],
}

/// A session of the weekend the live bench offers: its kind, and its length
/// in minutes when the real season says so.
#[derive(Serialize)]
struct WeekendSession {
    kind: SessionKind,
    minutes: Option<u32>,
}

/// The weekend of a ruleset: the real season's when sourced, else the one
/// it advises (`Recommended::template`), else a Grand Prix's.
fn weekend_of(ruleset: &Ruleset) -> Vec<WeekendSession> {
    if let Some(real) = ruleset.real.as_ref().filter(|r| !r.weekend.is_empty()) {
        return real
            .weekend
            .iter()
            .map(|s| WeekendSession {
                kind: s.kind,
                minutes: s.minutes,
            })
            .collect();
    }
    let template = ruleset
        .recommended
        .as_ref()
        .map_or(Template::GrandPrix, |r| r.template());
    template
        .sessions()
        .into_iter()
        .map(|s| WeekendSession {
            kind: s.kind,
            minutes: if s.kind.is_race() { None } else { s.duration },
        })
        .collect()
}

#[derive(Serialize)]
struct Profile<'a> {
    id: String,
    rulesets: Vec<String>,
    rules: Vec<String>,
    race: &'a Race,
    sanctions: &'a Sanctions,
}

fn main() {
    let usage = "usage: referee_profiles <matrix.md> <profiles dir>";
    let matrix_path = PathBuf::from(std::env::args().nth(1).expect(usage));
    let dir = PathBuf::from(std::env::args().nth(2).expect(usage));
    let race = Race {
        laps: RACE_LAPS,
        lap_s: LAP_S,
        cars: CARS,
    };
    // The same sanctions, the same profile: keyed by their JSON, in the
    // order they are first met.
    let mut profiles: Vec<(Sanctions, Vec<String>)> = Vec::new();
    let mut by_json: BTreeMap<String, usize> = BTreeMap::new();
    let rulesets = builtins();
    // Each label, its ruleset and the key of its sanctions.
    let mut labels: Vec<(String, &Ruleset, String)> = Vec::new();
    for ruleset in &rulesets {
        for event in std::iter::once(None).chain(ruleset.events.iter().map(|e| Some(e.id.as_str()))) {
            let sanctions = sanctions_of(ruleset, event);
            let label = match event {
                Some(e) => format!("{} [{e}]", ruleset.name),
                None => ruleset.name.clone(),
            };
            let key = serde_json::to_string(&sanctions).expect("sanctions serialize");
            labels.push((label.clone(), ruleset, key.clone()));
            match by_json.get(&key) {
                Some(&k) => profiles[k].1.push(label),
                None => {
                    by_json.insert(key, profiles.len());
                    profiles.push((sanctions, vec![label]));
                }
            }
        }
    }
    // The profiles most rulesets share first: the first trials to run.
    profiles.sort_by_key(|(_, rulesets)| std::cmp::Reverse(rulesets.len()));

    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let ids: Vec<String> = (1..=profiles.len()).map(|n| format!("P{n:02}")).collect();
    for ((sanctions, rulesets), id) in profiles.iter().zip(&ids) {
        let profile = Profile {
            id: id.clone(),
            rulesets: rulesets.clone(),
            rules: describe(sanctions),
            race: &race,
            sanctions,
        };
        let path = dir.join(format!("{id}.lua"));
        let value = serde_json::to_value(&profile).expect("profile serializes");
        std::fs::write(&path, format!("return {}\n", lua(&value)))
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    }
    let id_of: BTreeMap<String, &String> = profiles
        .iter()
        .zip(&ids)
        .map(|((sanctions, _), id)| (serde_json::to_string(sanctions).expect("sanctions serialize"), id))
        .collect();
    let entries: Vec<Entry> = labels
        .iter()
        .map(|(label, ruleset, key)| Entry {
            label: label.clone(),
            discipline: ruleset.discipline.as_deref(),
            season: ruleset.season,
            calendar: ruleset.real.as_ref().map_or(&[][..], |r| &r.calendar[..]),
            weekend: weekend_of(ruleset),
            profile: id_of[key].clone(),
            points: &ruleset.points,
        })
        .collect();
    let path = dir.join("rulesets.json");
    std::fs::write(
        &path,
        serde_json::to_string_pretty(&entries).expect("rulesets serialize"),
    )
    .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    std::fs::write(&matrix_path, matrix(&profiles, &ids)).unwrap_or_else(|e| panic!("{}: {e}", matrix_path.display()));
    println!(
        "{} profiles for {} built-in rulesets: {}",
        profiles.len(),
        builtins().len(),
        matrix_path.display()
    );
}

/// The sanctions a launch of `ruleset` sends the app, for the simulated race.
fn sanctions_of(ruleset: &Ruleset, event: Option<&str>) -> Sanctions {
    let mut s = stewarding::sanctions(&ruleset.judged_for(event), ruleset.season);
    let minutes = f64::from(RACE_LAPS * LAP_S) / 60.0;
    let played = ruleset
        .reference_minutes(event)
        .map(|written| minutes / f64::from(written));
    if let Some(share) = played {
        s.fit(share);
    }
    s.stages = ruleset.stages.iter().map(|st| st.at_share).collect();
    s.best_of_qualifying = ruleset
        .recommended
        .as_ref()
        .is_some_and(|r| r.grid() == GridRule::BestOfQualifying);
    if ruleset.judged_for(event).fuel_allocation {
        let class = ruleset.fuel.first().map(|f| f.class.as_str());
        let fuel = CarFuel::of(ruleset, class, ruleset.event(event), played, ruleset.reference_km(None));
        s.fuel = fuel.map(|f| vec![Some(f); CARS]);
    }
    if let Some(crew) = ruleset.crew.filter(|c| c.max > 1) {
        let size = crew.min.max(2) as usize;
        let car = |player: bool| {
            (0..size)
                .map(|k| Seat {
                    name: if k == 0 { String::new() } else { format!("Teammate {k}") },
                    ai_level: None,
                    human: player && k == 0,
                })
                .collect::<Vec<_>>()
        };
        s.crews = (0..CARS).map(|i| car(i == 0)).collect();
    }
    s
}

/// A JSON value as a Lua literal: `null` is `nil`, which leaves a hole in a
/// list — as the app reads `fuel`, a car without an allocation.
fn lua(v: &serde_json::Value) -> String {
    use serde_json::Value;
    match v {
        Value::Null => "nil".to_owned(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        // Rust's escapes are Lua's, `\u{…}` included (LuaJIT 2.1).
        Value::String(s) => format!("{s:?}"),
        Value::Array(a) => format!("{{{}}}", a.iter().map(lua).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, v)| format!("[{k:?}] = {}", lua(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// The variants of a profile's rules a trial has to see once each: every
/// rule, and the variants that change what the app does in the race.
fn variants(s: &Sanctions) -> Vec<String> {
    let mut v: Vec<String> = RULES
        .iter()
        .filter(|(_, has)| has(s))
        .map(|(name, _)| (*name).to_owned())
        .collect();
    if let Some(j) = &s.jump_start {
        v.push(format!(
            "Jump start {j:?}{}",
            if s.rolling_start { " at a rolling start" } else { "" }
        ));
    }
    if let Some(m) = &s.mandatory_stop {
        let by = if m.from_percent.is_some() { "distance" } else { "time" };
        v.push(format!("Mandatory stop by {by}, measured {:?}", m.measure));
        if m.driver_change {
            v.push("Mandatory stop with a driver change".to_owned());
        }
    }
    if let Some(sc) = &s.safety_car {
        v.push(format!("Safety car, pits closed: {}", sc.pits_closed));
        v.push(format!("Safety car, lapped: {:?}", sc.lapped));
        if sc.virtual_first {
            v.push(match sc.virtual_kmh {
                Some(kmh) => format!("Full course yellow at {kmh} km/h"),
                None => "Virtual safety car".to_owned(),
            });
            if sc.virtual_pits_closed {
                v.push("Full course yellow, pits closed".to_owned());
            }
        }
    }
    if let Some(Some(f)) = s.fuel.as_ref().and_then(|f| f.first()) {
        v.push(format!(
            "Fuel allocation {}",
            if f.litres.is_some() { "whole" } else { "by km" }
        ));
    }
    v
}

/// The fewest profiles that, together, show every variant once: greedily,
/// the one that adds the most first, the more common at a tie.
fn trials(profiles: &[(Sanctions, Vec<String>)]) -> Vec<(usize, Vec<String>)> {
    let mut left: Vec<String> = profiles.iter().flat_map(|(s, _)| variants(s)).collect();
    left.sort();
    left.dedup();
    let mut picked = Vec::new();
    while !left.is_empty() {
        let (k, adds) = profiles
            .iter()
            .enumerate()
            .map(|(k, (s, _))| {
                (
                    k,
                    variants(s).into_iter().filter(|x| left.contains(x)).collect::<Vec<_>>(),
                )
            })
            .max_by_key(|(k, adds)| (adds.len(), std::cmp::Reverse(*k)))
            .expect("profiles");
        left.retain(|x| !adds.contains(x));
        picked.push((k, adds));
    }
    picked
}

fn matrix(profiles: &[(Sanctions, Vec<String>)], ids: &[String]) -> String {
    let mut md = String::new();
    let rulesets: usize = profiles.iter().map(|(_, r)| r.len()).sum();
    let _ = writeln!(
        md,
        "# What the Pit Box app enforces in the game, by built-in ruleset\n\n\
         Generated by `npm run referee:race` (`crates/championship/examples/referee_profiles.rs`): \
         not to edit, to regenerate after a change to a built-in ruleset. The trials are in `README.md`. \
         {rulesets} rulesets and events send the app {} different jobs: one trial in the game per \
         profile covers all its rulesets. Timed values are for a race of {RACE_LAPS} laps of {LAP_S} s.\n",
        profiles.len()
    );
    let _ = writeln!(md, "## The fewest trials that see every rule\n");
    let _ = writeln!(
        md,
        "| Trial | Rulesets it stands for | What it shows first |\n| --- | --- | --- |"
    );
    for (k, adds) in trials(profiles) {
        let (_, rulesets) = &profiles[k];
        let shown: Vec<&str> = rulesets.iter().take(3).map(String::as_str).collect();
        let more = rulesets.len().saturating_sub(3);
        let more = if more > 0 {
            format!(" and {more} more")
        } else {
            String::new()
        };
        let _ = writeln!(md, "| {} | {}{more} | {} |", ids[k], shown.join(", "), adds.join(", "));
    }
    let _ = writeln!(md, "\n## Rule by rule: the profiles that run it\n");
    let _ = writeln!(md, "| Rule | Profiles (most rulesets first) |\n| --- | --- |");
    for (name, has) in RULES {
        let using: Vec<String> = profiles
            .iter()
            .zip(ids)
            .filter(|((s, _), _)| has(s))
            .map(|((_, r), id)| format!("{id} ({})", r.len()))
            .collect();
        let shown = if using.is_empty() {
            "none".to_owned()
        } else {
            using.join(", ")
        };
        let _ = writeln!(md, "| {name} | {shown} |");
    }
    let _ = writeln!(md, "\n## Profile by profile\n");
    for ((s, rulesets), id) in profiles.iter().zip(ids) {
        let _ = writeln!(md, "### {id} — {} ruleset(s)\n", rulesets.len());
        let rules = describe(s);
        let _ = writeln!(
            md,
            "{}\n",
            if rules.is_empty() {
                "Nothing for the app: no trial in the game.".to_owned()
            } else {
                rules.iter().map(|r| format!("- {r}")).collect::<Vec<_>>().join("\n")
            }
        );
        let _ = writeln!(md, "Rulesets: {}\n", rulesets.join(" · "));
    }
    md
}

type Has = fn(&Sanctions) -> bool;

/// The app's rules, as the matrix names them.
const RULES: &[(&str, Has)] = &[
    ("Rolling start", |s| s.rolling_start),
    ("Jump start", |s| s.jump_start.is_some()),
    ("Track limits", |s| s.track_limits.is_some()),
    ("Pit-lane speed", |s| s.pit_lane_speed),
    ("Refuelling banned", |s| s.refuelling_banned),
    ("Tyre change banned", |s| s.tyre_change_banned),
    ("Two dry compounds", |s| s.two_dry_compounds),
    ("DRS within a gap", |s| s.drs.is_some()),
    ("Mandatory stop", |s| s.mandatory_stop.is_some()),
    ("Crews and relays", |s| !s.crews.is_empty()),
    ("Driving times", |s| s.driving.is_some()),
    ("Fuel allocation", |s| s.fuel.is_some()),
    ("Stages", |s| !s.stages.is_empty()),
    ("Safety car", |s| s.safety_car.is_some()),
];

/// One line per rule of the profile, with its parameters.
fn describe(s: &Sanctions) -> Vec<String> {
    let mut r = Vec::new();
    let min = |ms: u64| format!("{:.1} min", ms as f64 / 60_000.0);
    if s.rolling_start {
        r.push("Rolling start".to_owned());
    }
    if let Some(j) = &s.jump_start {
        r.push(format!("Jump start: {j:?}"));
    }
    if let Some(t) = &s.track_limits {
        r.push(format!(
            "Track limits: {} warning(s), then +{} s",
            t.warnings, t.seconds
        ));
    }
    for (on, name) in [
        (s.pit_lane_speed, "Pit-lane speed"),
        (s.refuelling_banned, "Refuelling banned"),
        (s.tyre_change_banned, "Tyre change banned"),
        (s.two_dry_compounds, "Two dry compounds"),
    ] {
        if on {
            r.push(name.to_owned());
        }
    }
    if let Some(d) = &s.drs {
        r.push(format!("DRS within {} ms, from lap {}", d.gap_ms, d.from_lap));
    }
    if let Some(m) = &s.mandatory_stop {
        let window = match (m.from_percent, m.to_percent) {
            (Some(a), Some(b)) => format!("{a}–{b} % of the distance"),
            _ => format!("{}–{}", min(m.from_ms), min(m.to_ms)),
        };
        let sanction = |x: &StopSanction| format!("{x:?}");
        r.push(format!(
            "Mandatory stop: {} in {window}, {} s minimum ({:?}){}{}; outside {}, short {}",
            m.count,
            m.min_ms / 1000,
            m.measure,
            if m.min_tyres > 0 {
                format!(", {} tyres", m.min_tyres)
            } else {
                String::new()
            },
            if m.driver_change { ", driver change" } else { "" },
            sanction(&m.sanctions.outside),
            sanction(&m.sanctions.short),
        ));
    }
    if !s.crews.is_empty() {
        r.push(format!("Crews of {}", s.crew_size(0)));
    }
    if let Some(d) = &s.driving {
        let opt = |v: Option<u64>| v.map_or("—".to_owned(), min);
        r.push(format!(
            "Driving times: stint {}, continuous {}, driver min {} max {}",
            opt(d.max_stint_ms),
            opt(d.max_continuous_ms),
            opt(d.min_driver_ms),
            opt(d.max_driver_ms)
        ));
    }
    if let Some(Some(f)) = s.fuel.as_ref().and_then(|f| f.first()) {
        r.push(format!("Fuel allocation: {f:?}"));
    }
    if !s.stages.is_empty() {
        let at: Vec<String> = s.stages.iter().map(|x| format!("{:.0} %", x * 100.0)).collect();
        r.push(format!("Stages at {}", at.join(", ")));
    }
    if let Some(sc) = &s.safety_car {
        let lapped = match sc.lapped {
            Lapped::Stay => "lapped keep their place",
            Lapped::Unlap => "lapped take their lap back",
            Lapped::LuckyDog => "the first lapped takes its lap back",
        };
        r.push(format!(
            "Safety car{}: pits {}, {lapped}",
            match sc.virtual_kmh.filter(|_| sc.virtual_first) {
                Some(kmh) => format!(
                    ", full course yellow at {kmh} km/h first (pits {})",
                    if sc.virtual_pits_closed { "closed" } else { "open" }
                ),
                None if sc.virtual_first => ", virtual first".into(),
                None => String::new(),
            },
            if sc.pits_closed { "closed" } else { "open" }
        ));
    }
    r
}
