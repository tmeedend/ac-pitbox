// Runs the bench of the Pit Box app (scripts/referee-bench.lua) with LuaJIT,
// the Lua CSP runs. Part of `npm run verify`.
//
// LuaJIT is found in the LUAJIT environment variable, else on the PATH.
// Without it the bench is skipped on a developer's machine, and says so; in
// the CI (CI set, .github/workflows/ci.yml installs LuaJIT) it fails: a
// broken install must not pass for a green bench.

import { spawnSync } from "node:child_process";
import { checkLiveBench } from "./referee-live-check.mjs";

const candidates = [process.env.LUAJIT, "luajit"].filter(Boolean);
const luajit = candidates.find((exe) => spawnSync(exe, ["-v"], { stdio: "ignore" }).status === 0);

if (!luajit) {
  const verdict = process.env.CI ? "FAILED" : "SKIPPED";
  console.log(`[lua] ${verdict}: no LuaJIT (set LUAJIT to luajit.exe) — the Pit Box app's bench did not run.`);
  process.exit(process.env.CI ? 1 : 0);
}

const run = spawnSync(luajit, ["scripts/referee-bench.lua", "src-tauri/resources/csp/pitbox_referee/pitbox_referee.lua"], {
  stdio: "inherit",
});
if (run.status !== 0) process.exit(run.status ?? 1);
// The live bench's engine, through its commands (referee-live-check.mjs).
const failed = checkLiveBench(luajit);
console.log(failed ? `[lua] live bench: ${failed} failed` : "[lua] live bench: passed");
process.exit(failed ? 1 : 0);
