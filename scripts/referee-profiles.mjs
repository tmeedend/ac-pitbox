// What `npm run referee:race` and `npm run referee:live` share: the profiles
// of the built-in rulesets, and the LuaJIT that runs the Pit Box app on them.

import { spawnSync } from "node:child_process";
import { readdirSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";

export const dir = resolve("docs", "essais-championnats");
export const profiles = join(dir, "apercu", "profiles");
export const appScript = "src-tauri/resources/csp/pitbox_referee/pitbox_referee.lua";

// `referee_profiles` (crates/championship/examples) groups the rulesets that
// send the app the same job into profiles: it writes `matrice.md` (versioned:
// a ruleset change that changes the app's job shows there) and one file per
// profile (not versioned). Returns the profiles' ids, sorted.
export function buildProfiles() {
  // Profiles of a previous run would be raced as if they still were.
  rmSync(profiles, { recursive: true, force: true });
  const cargo = spawnSync(
    "cargo",
    ["run", "-q", "-p", "pitbox-championship", "--example", "referee_profiles", "--", join(dir, "matrice.md"), profiles],
    { cwd: "src-tauri", stdio: "inherit" },
  );
  if (cargo.status !== 0) process.exit(cargo.status ?? 1);
  return readdirSync(profiles)
    .filter((f) => f.endsWith(".lua"))
    .map((f) => f.slice(0, -4))
    .sort();
}

// As test-lua.mjs: LuaJIT from the LUAJIT variable, else the PATH; null without.
export function findLuajit() {
  const candidates = [process.env.LUAJIT, "luajit"].filter(Boolean);
  return candidates.find((exe) => spawnSync(exe, ["-v"], { stdio: "ignore" }).status === 0) ?? null;
}
