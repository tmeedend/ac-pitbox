// What the Pit Box app does in the game, for every built-in ruleset, seen
// outside it (`npm run referee:race`), into docs/essais-championnats/:
//   1. `referee_profiles` (crates/championship/examples) groups the rulesets
//      that send the app the same job into profiles, and writes `matrice.md`
//      (versioned: a ruleset change that changes the app's job shows there);
//   2. `referee-race.lua` runs a simulated race per profile with LuaJIT and
//      writes `apercu/index.html`, the in-game display replayed (not versioned).
// A tool for preparing trials in the game, not a gate: no step of `verify`.

import { spawnSync } from "node:child_process";
import { readdirSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";

const dir = resolve("docs", "essais-championnats");
const profiles = join(dir, "apercu", "profiles");

// Profiles of a previous run would be replayed as if they still were.
rmSync(profiles, { recursive: true, force: true });
const cargo = spawnSync(
  "cargo",
  ["run", "-q", "-p", "pitbox-championship", "--example", "referee_profiles", "--", join(dir, "matrice.md"), profiles],
  { cwd: "src-tauri", stdio: "inherit" },
);
if (cargo.status !== 0) process.exit(cargo.status ?? 1);

// As test-lua.mjs: LuaJIT from the LUAJIT variable, else the PATH.
const candidates = [process.env.LUAJIT, "luajit"].filter(Boolean);
const luajit = candidates.find((exe) => spawnSync(exe, ["-v"], { stdio: "ignore" }).status === 0);
if (!luajit) {
  console.log("[referee] no LuaJIT (set LUAJIT to luajit.exe): the matrix only, no preview.");
  process.exit(0);
}

const ids = readdirSync(profiles)
  .filter((f) => f.endsWith(".lua"))
  .map((f) => f.slice(0, -4))
  .sort();
const race = spawnSync(
  luajit,
  [
    "scripts/referee-race.lua",
    "src-tauri/resources/csp/pitbox_referee/pitbox_referee.lua",
    profiles,
    join(dir, "apercu", "index.html"),
    ...ids,
  ],
  { stdio: "inherit" },
);
process.exit(race.status ?? 1);
