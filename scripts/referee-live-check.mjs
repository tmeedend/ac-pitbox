// Checks of the live bench's engine (scripts/referee-live.lua): what the
// page relies on, played through its commands as the page sends them, on a
// profile of its own (no cargo run needed). Run by test-lua.mjs after the
// app's bench, with the same LuaJIT; exits non-zero on a failure.

import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const APP = "src-tauri/resources/csp/pitbox_referee/pitbox_referee.lua";

// A touring race of the bench's profiles (referee_profiles), cut to what the
// checks need.
const PROFILE = `return { id = "T1", race = { cars = 4, lap_s = 90, laps = 6 }, rules = {}, rulesets = { "Check" },
  sanctions = { jump_start = "drive_through", pit_lane_speed = true, rolling_start = false,
    track_limits = { warnings = 3, seconds = 5 }, refuelling_banned = false, two_dry_compounds = false,
    tyre_change_banned = false } }
`;
// A stop window over the first half of its 6 laps.
const STOP = `return { id = "T2", race = { cars = 4, lap_s = 90, laps = 6 }, rules = {}, rulesets = { "Check" },
  sanctions = { mandatory_stop = { count = 1, from_ms = 0, to_ms = 270000, min_ms = 0, measure = "stationary",
    min_tyres = 0, sanctions = { outside = { type = "seconds", seconds = 5 }, short = { type = "seconds", seconds = 20 },
    short_within_second = { type = "seconds", seconds = 1 } } } } }
`;

let failures = 0;
function check(ok, what) {
  if (!ok) {
    failures++;
    console.log(`FAIL live bench: ${what}`);
  }
}

// The engine fed `lines`, then closed: its JSON lines, the state file it kept.
function run(luajit, dir, lines) {
  const out = spawnSync(luajit, ["scripts/referee-live.lua", APP, dir, join(dir, "state.lua"), "T1", "T2", "T3", "T4", "T5"], {
    input: lines.join("\n") + "\n",
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
  if (out.status !== 0) throw new Error(`engine exited ${out.status}: ${out.stderr}`);
  const objects = out.stdout.split("\n").filter(Boolean).map((l) => JSON.parse(l));
  for (const o of objects) if (o.type === "error") check(false, `the engine reported: ${o.message}`);
  return objects;
}

const rows = (objects) => objects.filter((o) => o.type === "frame").flatMap((o) => o.rows);
const said = (objects, text) => rows(objects).some((r) => r.kind === "message" && r.text.includes(text));
const noted = (objects, kind) =>
  rows(objects).some((r) => r.kind === "event" && r.who === "player" && r.text.startsWith(kind));
const ticks = (n) => Array(n).fill("tick 600");

export function checkLiveBench(luajit) {
  const dir = mkdtempSync(join(tmpdir(), "pitbox-live-"));
  try {
    writeFileSync(join(dir, "T1.lua"), PROFILE);
    writeFileSync(join(dir, "T2.lua"), STOP);
    // T1 with a grid from the best of the qualifyings.
    // T1 with the black flag, for the scripted player who serves nothing.
    writeFileSync(join(dir, "T5.lua"), PROFILE.replace('"T1"', '"T5"').replace("sanctions = {", "sanctions = { black_flag = true,"));
    writeFileSync(join(dir, "T3.lua"), PROFILE.replace('"T1"', '"T3"').replace("sanctions = {", "sanctions = { best_of_qualifying = true,"));
    // T1 before excursions were counted: a place gained to give back.
    writeFileSync(join(dir, "T4.lua"), PROFILE.replace('"T1"', '"T4"').replace("track_limits = { warnings = 3, seconds = 5 }", "track_gain = true"));
    const load = "load T1 0 0 0 1";

    // Two loads with no frame between them (a setting changed, then
    // Restart) keep the windows where the app laid them.
    run(luajit, dir, [load, "tick 20", load, load, "tick 5"]);
    const state = readFileSync(join(dir, "state.lua"), "utf8");
    const race = state.match(/\["race"\] = \{[^}]*\["x"\] = ([\d.]+), \["y"\] = ([\d.]+)\}/);
    check(race && Number(race[1]) === 750 && Number(race[2]) === 18, `race control kept at 750,18: ${race && race[0]}`);

    // Called in at the next lap, the player driving: at the box.
    const boxed = run(luajit, dir, [load, "input 1 0 0 0", "pit 1 1", ...ticks(3)]);
    check(noted(boxed, "pit_stop"), "the player driving, called in: a stop at the box");
    // Straight through on the limiter: a passage, no stop, no penalty.
    const through = run(luajit, dir, ["driver script", load, "pit 1 0", ...ticks(3)]);
    check(noted(through, "pit_lane") && !noted(through, "pit_stop"), "through the pits: a passage, no stop");
    check(!noted(through, "drive_through rule=pit_lane_speed"), "on the limiter: no drive-through for speeding");
    // The faults, each as the app sees it.
    const fast = run(luajit, dir, ["driver script", load, "fault speeding", ...ticks(3)]);
    check(said(fast, "Speeding in the pit lane") && noted(fast, "drive_through rule=pit_lane_speed"), "too fast in the pit lane: called");
    const off = run(luajit, dir, ["driver script", load, "fault limits", ...ticks(1)]);
    check(said(off, "Track limits: warning 1 of 3"), "wheels off once: the first warning");
    const penalty = run(luajit, dir, ["driver script", load, "fault penalty", ...ticks(1)]);
    check(said(penalty, "Track limits: +5 s"), "wheels off until the penalty: +5 s");
    // The car passed overtakes again on its own pace: the place given back.
    const gain = run(luajit, dir, ["driver script", "load T4 0 0 0 1", ...ticks(1), "fault gain", ...ticks(3)]);
    check(said(gain, "place gained, give it back"), "a place gained off the track: to give back");
    const jump = run(luajit, dir, [load, "fault jump", ...ticks(1)]);
    check(said(jump, "Drive-through: box within 3 laps"), "a jump start asked for: called");
    // The scripted player told to serve nothing: the black flag three laps on.
    const unserved = run(luajit, dir, ["serve 0", "driver script", "load T5 0 0 0 1", ...ticks(1), "fault speeding", ...ticks(12)]);
    check(noted(unserved, "black_flag"), "penalties left unserved: the black flag");

    // A race twice the profile's laps: its stop window twice as long, as
    // Pit Box brings it to the race it launches.
    const twice = run(luajit, dir, ["load T2 0 0 0 1 0 race:12", ...ticks(10)]);
    const closed = rows(twice).find((r) => r.kind === "event" && r.text.startsWith("stop_window_closed"));
    check(closed && closed.t > 530000 && closed.t < 560000, `the window closes at 9 min of racing: ${closed && closed.t}`);

    // The weekend's next session in the same game: the app keeps the
    // player's first qualifying, and says it in the second (DISC§9.2).
    const quali = "0 0 0 1 0 qualifying:3,qualifying:3,race:6";
    // Four ticks: the scripted player's first timed lap.
    const second = ["carry", `load T3 ${quali.replace(" 0 qualifying", " 1 qualifying")}`, "tick 1"];
    const two = run(luajit, dir, ["driver script", `load T3 ${quali}`, ...ticks(4), ...second]);
    const start = two.findIndex((o) => o.type === "loaded" && o.session === 1);
    const first = two.slice(start).find((o) => o.type === "frame");
    const texts = JSON.stringify(first?.windows.qualifying?.items ?? []);
    check(first?.t === 0 && texts.includes("BEST · Q1"), `the second qualifying shows the first one's best: ${texts.slice(0, 300)}`);
    // Without `carry`, a new game: nothing of the first qualifying.
    const fresh = run(luajit, dir, ["driver script", `load T3 ${quali}`, ...ticks(4), ...second.slice(1)]);
    const anew = fresh.slice(fresh.findIndex((o) => o.type === "loaded" && o.session === 1)).find((o) => o.type === "frame");
    check(!JSON.stringify(anew?.windows.qualifying?.items ?? []).includes("Q1"), "Restart on the second session: a new game");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
  return failures;
}
