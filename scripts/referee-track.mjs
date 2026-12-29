// The tracks of the user's Assetto Corsa install, for the live bench of the
// in-game app (referee-live.mjs): which are installed with an AI line, which
// one a season's real calendar ran on, and a track's shape — its AI line,
// its width, its pit lane — read from its `ai/*.ai` files. Read only: nothing
// in the game's folder is written, and nothing of it leaves the machine (the
// page gets points, never the files).

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { preferredLayout, sameTrackName, yearInName } from "../src/lib/championship/trackNames.ts";

// AC's folder: the AC_DIR variable, else the one Pit Box was given (its
// config.json, `ac_install_path` in `config.rs`).
export function acDir() {
  if (process.env.AC_DIR) return process.env.AC_DIR;
  try {
    const config = JSON.parse(readFileSync(join(process.env.APPDATA ?? "", "com.pitbox.app", "config.json"), "utf8"));
    return config.ac_install_path || null;
  } catch {
    return null;
  }
}

// A `ui_track.json`'s name. Some are not strict JSON (comments, trailing
// commas, a BOM): the name is then looked for as text.
function uiName(file) {
  try {
    const text = readFileSync(file, "utf8").replace(/^﻿/, "");
    try {
      return JSON.parse(text).name || null;
    } catch {
      const m = /"name"\s*:\s*"([^"]*)"/.exec(text);
      return m ? m[1] : null;
    }
  } catch {
    return null;
  }
}

// The installed tracks that have an AI line: `{ id, name, layouts: [{ layout, name }] }`,
// `layout` "" for a track without layouts.
export function installedTracks(ac) {
  const root = join(ac, "content", "tracks");
  if (!existsSync(root)) return [];
  const tracks = [];
  for (const id of readdirSync(root)) {
    const dir = join(root, id);
    const layouts = [];
    if (existsSync(join(dir, "ai", "fast_lane.ai"))) {
      layouts.push({ layout: "", name: uiName(join(dir, "ui", "ui_track.json")) ?? id });
    }
    let subs = [];
    try {
      subs = readdirSync(dir, { withFileTypes: true }).filter((d) => d.isDirectory());
    } catch {
      continue;
    }
    for (const sub of subs) {
      if (existsSync(join(dir, sub.name, "ai", "fast_lane.ai"))) {
        layouts.push({ layout: sub.name, name: uiName(join(dir, "ui", sub.name, "ui_track.json")) ?? `${id} ${sub.name}` });
      }
    }
    if (layouts.length) tracks.push({ id, name: (layouts.find((l) => !l.layout) ?? layouts[0]).name, layouts });
  }
  return tracks.sort((a, b) => a.name.localeCompare(b.name));
}

// The installed track and layout a real round ran on, as the creation
// wizard finds it (`matchTrack` of wizard.ts, without the library's years:
// the year a name carries only); null when none is installed.
export function matchRound(round, tracks, season, aliases) {
  const wants = [round.track, ...(aliases[round.track] ?? [])];
  const gap = (t) => {
    const year = yearInName(t.name);
    return season == null ? 0 : year == null ? 10.5 : Math.abs(year - season);
  };
  const track = [...tracks]
    .sort((a, b) => gap(a) - gap(b))
    .find((t) => [t.name, t.id.replace(/^ks_/, "")].some((n) => wants.some((w) => sameTrackName(n, w))));
  if (!track) return null;
  const norm = (s) => s.toLowerCase().replace(/[^a-z0-9]/g, "");
  const ids = track.layouts.map((l) => l.layout);
  const facts = track.layouts.map((l) => ({ id: l.layout, name: l.name }));
  const named = round.layout ? ids.find((l) => norm(l).includes(norm(round.layout))) : undefined;
  return { track: track.id, layout: named ?? preferredLayout(ids, facts) ?? "" };
}

// An `.ai` file: its points (x, y, z: AC's left-handed axes, y up), and for
// each, when the file has them, its distances to the track's left and right
// edges. The layout, checked on Monza's files (2026-12-14): four int32
// (version 7, count, two zeros), `count` points of x, y, z, distance and id
// (20 bytes), then an int32 count and 18 floats a point, the 6th and 7th the
// edges (Monza's line: 3 m and 9 m at the line, ~10 m wide down the lap);
// what follows is not read. A pit lane's edges are 0.
export function readAi(file) {
  const b = readFileSync(file);
  const count = b.readInt32LE(4);
  if (b.readInt32LE(0) !== 7 || count < 10 || 16 + count * 20 > b.length) throw new Error(`${file}: not an AI line this bench reads`);
  const points = [];
  for (let k = 0; k < count; k++) {
    const o = 16 + k * 20;
    points.push({ x: b.readFloatLE(o), y: b.readFloatLE(o + 4), z: b.readFloatLE(o + 8) });
  }
  let o = 16 + count * 20;
  if (o + 4 + count * 72 <= b.length && b.readInt32LE(o) === count) {
    o += 4;
    for (let k = 0; k < count; k++) {
      points[k].left = b.readFloatLE(o + k * 72 + 20);
      points[k].right = b.readFloatLE(o + k * 72 + 24);
    }
  }
  return points;
}

const dist = (a, b) => Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z);

// One point every `step` metres of a line, each with its distance from the first.
function resample(points, step, closed) {
  const out = [];
  let run = 0, next = 0;
  const n = closed ? points.length : points.length - 1;
  for (let k = 0; k < n; k++) {
    const a = points[k], b = points[(k + 1) % points.length];
    const d = dist(a, b);
    while (next <= run + d && d > 0) {
      const t = (next - run) / d;
      const mix = (p, q) => (p ?? 0) + ((q ?? 0) - (p ?? 0)) * t;
      out.push({ x: mix(a.x, b.x), y: mix(a.y, b.y), z: mix(a.z, b.z), left: mix(a.left, b.left), right: mix(a.right, b.right), s: next });
      next += step;
    }
    run += d;
  }
  return { points: out, length: run };
}

// An edge read as nonsense — absent, 0, or wider than any track — is a
// width this bench chooses: 6 m.
const edge = (v) => (v > 1.5 && v < 40 ? Math.round(v * 10) / 10 : 6);

// A track's shape for the page and the race: its line every 4 m (x, y, z,
// edges), its length, and its pit lane every 4 m with, for each point, the
// share of the lap it runs beside; where the lane leaves and joins the track
// as shares of the lap; its side (1 right, -1 left, in the direction of the
// race). The right of a heading (fx, fz) is (-fz, fx) in AC's axes: with it,
// Monza's line, run clockwise, turns 360° to the right (checked 2026-12-14);
// the other way round, every track would be drawn as in a mirror.
export function trackShape(ac, id, layout) {
  const dir = join(ac, "content", "tracks", id, layout || "");
  const fast = resample(readAi(join(dir, "ai", "fast_lane.ai")), 4, true);
  const line = fast.points.map((p) => ({
    x: +p.x.toFixed(2), y: +p.y.toFixed(2), z: +p.z.toFixed(2), l: edge(p.left), r: edge(p.right),
  }));
  const shape = { id, layout: layout || "", length: Math.round(fast.length), line, pit: null };
  const pitFile = join(dir, "ai", "pit_lane.ai");
  if (!existsSync(pitFile)) return shape;
  const lane = resample(readAi(pitFile), 4, false).points;
  // Each point of the lane beside its nearest point of the line.
  const beside = lane.map((p) => {
    let best = 0, bestD = Infinity;
    for (let k = 0; k < line.length; k++) {
      const d = (line[k].x - p.x) ** 2 + (line[k].z - p.z) ** 2;
      if (d < bestD) (bestD = d), (best = k);
    }
    return best;
  });
  const mid = Math.floor(lane.length / 2);
  const k = beside[mid];
  const a = line[k], b = line[(k + 1) % line.length];
  const fx = b.x - a.x, fz = b.z - a.z;
  const side = (lane[mid].x - a.x) * -fz + (lane[mid].z - a.z) * fx > 0 ? 1 : -1;
  // A pit lane's file starts and ends on the racing line (Monza's follows it
  // through the Parabolica, within a metre): the lane is where its centre is
  // past the track's edge, drawn with 24 m either side to join the track.
  const off = lane.map((p, j) => {
    const k = beside[j], q = line[k], r = line[(k + 1) % line.length];
    const hx = r.x - q.x, hz = r.z - q.z, h = Math.hypot(hx, hz) || 1;
    return (((p.x - q.x) * -hz + (p.z - q.z) * hx) / h) * side - (side > 0 ? q.r : q.l);
  });
  let first = off.findIndex((o) => o > 0);
  let last = off.length - 1 - [...off].reverse().findIndex((o) => o > 0);
  if (first < 0) (first = 0), (last = lane.length - 1);
  const from = Math.max(0, first - 6), to = Math.min(lane.length - 1, last + 6);
  shape.pit = {
    side,
    lane_in: beside[first] / line.length,
    lane_out: beside[last] / line.length,
    line: lane.slice(from, to + 1).map((p, j) => ({
      x: +p.x.toFixed(2), y: +p.y.toFixed(2), z: +p.z.toFixed(2), s: +(beside[from + j] / line.length).toFixed(5),
    })),
  };
  return shape;
}
