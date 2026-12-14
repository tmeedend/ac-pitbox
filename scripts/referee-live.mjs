// The live bench of the Pit Box app (`npm run referee:live`, then
// http://localhost:4173): the app's own script runs in LuaJIT — CSP's
// runtime — against the stand-in game (referee-live.lua), and this server
// carries the page's commands to it and its frames to the page. Nothing is
// recorded: the race runs as it is watched, driven from the keyboard or a
// controller. A development tool, never shipped (not in `src-tauri/`).
//
//   GET  /        the page (referee-live.html)
//   GET  /events  the engine's lines, as server-sent events
//   POST /cmd     command lines for the engine (referee-live.lua says which)

import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { createInterface } from "node:readline";
import { appScript, buildProfiles, findLuajit, profiles } from "./referee-profiles.mjs";

const PORT = Number(process.env.PORT) || 4173;
const luajit = findLuajit();
if (!luajit) {
  console.error("[referee] no LuaJIT (set LUAJIT to luajit.exe, or put it on the PATH).");
  process.exit(1);
}
const ids = buildProfiles();

const pages = new Set();
let engine = null;
// Its first line (the profiles, the windows): every page that connects needs it.
let hello = null;

function send(line) {
  for (const res of pages) res.write(`data: ${line}\n\n`);
}

// The engine, started on the first need and again after it stops: a failing
// script ends the process, not the bench.
function start() {
  engine = spawn(luajit, ["scripts/referee-live.lua", appScript, profiles, ...ids], { stdio: ["pipe", "pipe", "pipe"] });
  createInterface({ input: engine.stdout }).on("line", (line) => {
    if (!hello && line.includes('"type":"hello"')) hello = line;
    send(line);
  });
  createInterface({ input: engine.stderr }).on("line", (line) => {
    console.error(`[lua] ${line}`);
    send(JSON.stringify({ type: "error", message: line }));
  });
  engine.on("exit", (code) => {
    console.error(`[referee] the engine stopped (${code}); started again on the next command.`);
    send(JSON.stringify({ type: "error", message: `the engine stopped (${code})` }));
    engine = null;
    hello = null;
  });
}

createServer((req, res) => {
  if (req.method === "GET" && req.url === "/") {
    res.setHeader("content-type", "text/html; charset=utf-8");
    // Read at each load: a change to the page shows on a reload.
    res.end(readFileSync(new URL("referee-live.html", import.meta.url)));
  } else if (req.method === "GET" && req.url === "/events") {
    res.writeHead(200, { "content-type": "text/event-stream", "cache-control": "no-store" });
    pages.add(res);
    req.on("close", () => pages.delete(res));
    if (!engine) start();
    if (hello) res.write(`data: ${hello}\n\n`);
  } else if (req.method === "POST" && req.url === "/cmd") {
    let body = "";
    req.setEncoding("utf8");
    req.on("data", (chunk) => (body += chunk));
    req.on("end", () => {
      if (!engine) start();
      // One command per line: no line of the page ends one early.
      const lines = body.split("\n").filter((l) => l.trim());
      for (const line of lines) engine.stdin.write(line.replace(/\r/g, "") + "\n");
      res.end();
    });
  } else {
    res.statusCode = 404;
    res.end();
  }
}).listen(PORT, "127.0.0.1", () => console.log(`[referee] live bench: http://localhost:${PORT}`));
