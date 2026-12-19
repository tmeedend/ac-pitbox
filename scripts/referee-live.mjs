// The live bench of the Pit Box app (`npm run referee:live`, then
// http://localhost:4173): the app's own script runs in LuaJIT — CSP's
// runtime — against the stand-in game (referee-live.lua), and this server
// carries the page's commands to it and its frames to the page. Nothing is
// recorded: the race runs as it is watched, driven from the keyboard or a
// controller, on a track of the user's AC install. A development tool, never
// shipped (not in `src-tauri/`).
//
//   GET  /        the page (referee-live.html), and /road.js its view of the race
//   GET  /fonts/  the app's own fonts, which the page draws its windows in
//   GET  /events  the engine's lines, as server-sent events
//   POST /cmd     command lines for the engine (referee-live.lua says which)
//   GET  /setup   the rulesets (discipline, season, profile, weekend, the
//                 installed tracks of their real calendar) and the installed tracks
//   GET  /track?id=&layout=  a track's shape (referee-track.mjs)
//   GET|POST /prefs          the page's own settings, kept between runs

import { spawn } from "node:child_process";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { appScript, buildProfiles, findLuajit, profiles } from "./referee-profiles.mjs";
import { acDir, installedTracks, matchRound, trackShape } from "./referee-track.mjs";

const PORT = Number(process.env.PORT) || 4173;
// Next to the profiles, generated and not versioned (.gitignore): what the
// game keeps between sessions, and the page's settings.
const STATE = join(profiles, "..", "bench-state.lua");
const PREFS = join(profiles, "..", "bench-prefs.json");
const FONTS = "src-tauri/resources/csp/pitbox_referee/fonts";

const luajit = findLuajit();
if (!luajit) {
  console.error("[referee] no LuaJIT (set LUAJIT to luajit.exe, or put it on the PATH).");
  process.exit(1);
}
const ids = buildProfiles();

// The rulesets with the installed tracks of their calendar, once: the
// install does not change while the bench runs.
const ac = acDir();
const tracks = ac ? installedTracks(ac) : [];
if (!ac) console.log("[referee] no AC folder (AC_DIR, or Pit Box's settings): the toy's ring only.");
const aliases = JSON.parse(readFileSync("src-tauri/crates/championship/data/track_aliases.json", "utf8")).aliases;
const rulesets = JSON.parse(readFileSync(join(profiles, "rulesets.json"), "utf8")).map((r) => ({
  label: r.label,
  discipline: r.discipline,
  season: r.season,
  profile: r.profile,
  weekend: r.weekend,
  points: r.points ?? [],
  rounds: r.calendar
    .map((round) => {
      const hit = matchRound(round, tracks, r.season, aliases);
      return hit && { ...hit, real: round.track, date: round.date };
    })
    .filter(Boolean),
}));
const setup = JSON.stringify({
  rulesets,
  tracks: tracks.flatMap((t) => t.layouts.map((l) => ({ id: t.id, layout: l.layout, name: l.name }))),
});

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
  engine = spawn(luajit, ["scripts/referee-live.lua", appScript, profiles, STATE, ...ids], {
    stdio: ["pipe", "pipe", "pipe"],
  });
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

function body(req) {
  return new Promise((resolve) => {
    let text = "";
    req.setEncoding("utf8");
    req.on("data", (chunk) => (text += chunk));
    req.on("end", () => resolve(text));
  });
}

function json(res, text, status = 200) {
  res.writeHead(status, { "content-type": "application/json; charset=utf-8" });
  res.end(text);
}

createServer(async (req, res) => {
  const url = new URL(req.url, "http://localhost");
  if (req.method === "GET" && url.pathname === "/") {
    res.setHeader("content-type", "text/html; charset=utf-8");
    // Read at each load: a change to the page shows on a reload.
    res.end(readFileSync(new URL("referee-live.html", import.meta.url)));
  } else if (req.method === "GET" && url.pathname.startsWith("/fonts/")) {
    // The app's own fonts, which the page draws its windows in: those
    // shipped with it only, by name.
    const name = url.pathname.slice("/fonts/".length);
    if (!readdirSync(FONTS).includes(name) || !name.endsWith(".ttf")) return res.writeHead(404).end();
    res.setHeader("content-type", "font/ttf");
    res.end(readFileSync(join(FONTS, name)));
  } else if (req.method === "GET" && url.pathname === "/road.js") {
    res.setHeader("content-type", "text/javascript; charset=utf-8");
    res.end(readFileSync(new URL("referee-live-road.js", import.meta.url)));
  } else if (req.method === "GET" && url.pathname === "/events") {
    res.writeHead(200, { "content-type": "text/event-stream", "cache-control": "no-store" });
    // One page drives the race: each asks for its frames on its own clock,
    // and two made it run at twice its speed, by fits and starts. The newest
    // takes it; the others are told, and stop.
    for (const page of pages) page.end('data: {"type":"taken"}\n\n');
    pages.clear();
    pages.add(res);
    req.on("close", () => pages.delete(res));
    if (!engine) start();
    if (hello) res.write(`data: ${hello}\n\n`);
  } else if (req.method === "POST" && url.pathname === "/cmd") {
    const text = await body(req);
    if (!engine) start();
    // One command per line: no line of the page ends one early.
    for (const line of text.split("\n").filter((l) => l.trim())) engine.stdin.write(line.replace(/\r/g, "") + "\n");
    res.end();
  } else if (req.method === "GET" && url.pathname === "/setup") {
    json(res, setup);
  } else if (req.method === "GET" && url.pathname === "/track") {
    const id = url.searchParams.get("id") ?? "";
    const layout = url.searchParams.get("layout") ?? "";
    // Only a track of the list: no path of the page's choosing is read.
    if (!tracks.some((t) => t.id === id && t.layouts.some((l) => l.layout === layout))) return json(res, "null", 404);
    try {
      json(res, JSON.stringify(trackShape(ac, id, layout)));
    } catch (e) {
      json(res, JSON.stringify({ error: String(e.message ?? e) }), 500);
    }
  } else if (url.pathname === "/prefs") {
    if (req.method === "POST") {
      const text = await body(req);
      try {
        JSON.parse(text);
        writeFileSync(PREFS, text);
        res.end();
      } catch (e) {
        json(res, JSON.stringify({ error: String(e.message ?? e) }), 400);
      }
    } else {
      let text = "{}";
      try {
        text = readFileSync(PREFS, "utf8");
      } catch {
        // None yet: the page's defaults.
      }
      json(res, text);
    }
  } else {
    res.statusCode = 404;
    res.end();
  }
}).listen(PORT, "127.0.0.1", () => console.log(`[referee] live bench: http://localhost:${PORT}`));
