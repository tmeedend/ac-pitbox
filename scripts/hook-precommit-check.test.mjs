// The commit hook, run as Claude Code runs it, in a project whose check always
// fails: blocked (exit 2) means the command was seen as a commit.
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterAll, beforeAll, expect, it } from "vitest";

const hook = resolve("scripts/hook-precommit-check.mjs");
let project;
beforeAll(() => {
  project = mkdtempSync(join(tmpdir(), "pitbox-hook-"));
  writeFileSync(join(project, "package.json"), JSON.stringify({ scripts: { check: "exit 1" } }));
});
afterAll(() => rmSync(project, { recursive: true, force: true }));

const exitOf = (command) =>
  spawnSync(process.execPath, [hook], {
    input: JSON.stringify({ tool_input: { command } }),
    env: { ...process.env, CLAUDE_PROJECT_DIR: project },
  }).status;

it.each([
  "git commit -m x",
  "git add -A && git commit -m x",
  "git -C some/folder commit -m x",
  'git -C "C:/a folder" commit -m x',
  "git -c gc.auto=0 -c maintenance.auto=false commit -q -F -",
  'git -c user.name="A B" commit -m x',
  "git --no-pager commit -m x",
  "git --git-dir .git --work-tree=. commit -m x",
])("a commit is checked, whatever git's options: %s", (command) => {
  expect(exitOf(command)).toBe(2);
});

it.each(["git log --oneline", "git show commit", "git commit-graph write", "git -c a=b status", "npm run check"])(
  "anything else goes through: %s",
  (command) => {
    expect(exitOf(command)).toBe(0);
  },
);
