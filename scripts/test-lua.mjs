// Runs the bench of the Pit Box app (scripts/referee-bench.lua) with LuaJIT,
// the Lua CSP runs. Part of `npm run verify`.
//
// LuaJIT is found in the LUAJIT environment variable, else on the PATH.
// Without it the bench is skipped, and says so: the CI has no LuaJIT, and a
// missing interpreter must not pass for a green bench.

import { spawnSync } from "node:child_process";

const candidates = [process.env.LUAJIT, "luajit"].filter(Boolean);
const luajit = candidates.find((exe) => spawnSync(exe, ["-v"], { stdio: "ignore" }).status === 0);

if (!luajit) {
  console.log("[lua] SKIPPED: no LuaJIT (set LUAJIT to luajit.exe) — the Pit Box app's bench did not run.");
  process.exit(0);
}

const run = spawnSync(luajit, ["scripts/referee-bench.lua", "src-tauri/resources/csp/pitbox_referee/pitbox_referee.lua"], {
  stdio: "inherit",
});
process.exit(run.status ?? 1);
