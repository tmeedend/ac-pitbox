// What the Pit Box app does in the game, for every built-in ruleset, seen
// outside it (`npm run referee:race`), into docs/essais-championnats/: the
// profiles and `matrice.md` (referee-profiles.mjs), then `referee-race.lua`
// races every profile once with LuaJIT, the scripted player tripping each
// rule: the app's script must finish each race. The races are watched, and
// driven, on the live bench (`npm run referee:live`).
// A tool for preparing trials in the game, not a gate: no step of `verify`.

import { spawnSync } from "node:child_process";
import { appScript, buildProfiles, findLuajit, profiles } from "./referee-profiles.mjs";

const ids = buildProfiles();
const luajit = findLuajit();
if (!luajit) {
  console.log("[referee] no LuaJIT (set LUAJIT to luajit.exe): the matrix only, no race.");
  process.exit(0);
}
const race = spawnSync(luajit, ["scripts/referee-race.lua", appScript, profiles, ...ids], { stdio: "inherit" });
process.exit(race.status ?? 1);
