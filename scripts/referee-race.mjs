// What the Pit Box app does in the game, for every built-in ruleset, seen
// outside it (`npm run referee:race`):
//   1. `referee_profiles` (crates/championship/examples) groups the rulesets
//      that send the app the same job into profiles, and writes the matrix;
//   2. `referee-race.lua` runs a simulated race per profile with LuaJIT and
//      writes the timeline of each as one HTML page.
// Output in src-tauri/target/referee-race/: matrix.md, races.html.
// A tool for preparing trials in the game, not a gate: no step of `verify`.

import { spawnSync } from "node:child_process";
import { readdirSync } from "node:fs";
import { join } from "node:path";

const out = join("src-tauri", "target", "referee-race");

const cargo = spawnSync(
  "cargo",
  ["run", "-q", "-p", "pitbox-championship", "--example", "referee_profiles", "--", join("target", "referee-race")],
  { cwd: "src-tauri", stdio: "inherit" },
);
if (cargo.status !== 0) process.exit(cargo.status ?? 1);

// As test-lua.mjs: LuaJIT from the LUAJIT variable, else the PATH.
const candidates = [process.env.LUAJIT, "luajit"].filter(Boolean);
const luajit = candidates.find((exe) => spawnSync(exe, ["-v"], { stdio: "ignore" }).status === 0);
if (!luajit) {
  console.log(`[referee] no LuaJIT (set LUAJIT to luajit.exe): ${join(out, "matrix.md")} only, no simulated races.`);
  process.exit(0);
}

const ids = readdirSync(join(out, "profiles"))
  .filter((f) => f.endsWith(".lua"))
  .map((f) => f.slice(0, -4))
  .sort();
const race = spawnSync(
  luajit,
  [
    "scripts/referee-race.lua",
    "src-tauri/resources/csp/pitbox_referee/pitbox_referee.lua",
    join(out, "profiles"),
    join(out, "races.html"),
    ...ids,
  ],
  { stdio: "inherit" },
);
process.exit(race.status ?? 1);
