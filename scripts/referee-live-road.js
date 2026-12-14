// The live bench's view of the race (referee-live.html): the track seen from
// behind car 0, in 3D with flat colours, and the track from above. A decor to
// drive by and to see where the cars are — the pit lane above all —, not a
// game: the race is the engine's (referee-live.lua).
//
// A track's shape comes from the server (referee-track.mjs): its line every
// 4 m with its edges, its pit lane with the share of the lap each point runs
// beside. AC's axes: y up, and the right of a heading (fx, fz) is (-fz, fx).

const Road = (() => {
  const FOCAL = 1000, HORIZON = 430, CAM_BACK = 10, CAM_H = 2.6, FAR = 650;
  const LANE_HALF = 3.6, WALL_H = 1.1;
  const COLOURS = ["#f2f2f2", "#e3342f", "#3490dc", "#38c172", "#ffed4a", "#9561e2", "#f6993f", "#4dc0b5"];
  let shape = null;
  // The pit lane's limit, as the game gives it (`sim.speedLimitKmh`).
  let pitKmh = 80;

  const sub = (a, b) => ({ x: a.x - b.x, y: a.y - b.y, z: a.z - b.z });
  const add = (a, b, k = 1) => ({ x: a.x + b.x * k, y: a.y + b.y * k, z: a.z + b.z * k });
  const flat = (v) => { const n = Math.hypot(v.x, v.z) || 1; return { x: v.x / n, y: 0, z: v.z / n }; };
  const rightOf = (f) => ({ x: -f.z, y: 0, z: f.x });
  const lerp = (a, b, t) => ({ x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t, z: a.z + (b.z - a.z) * t });
  // A share of the lap ahead of another, -0.5 to 0.5.
  const ahead = (s, from) => ((s - from + 1.5) % 1) - 0.5;

  // Deterministic: the same track, the same trees.
  function rng(seed) {
    let a = seed >>> 0;
    return () => {
      a = (a + 0x6d2b79f5) >>> 0;
      let t = Math.imul(a ^ (a >>> 15), 1 | a);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }

  // The toy's own track when no AC track is chosen: a 4 km ring, its pit
  // lane on the right from 95 % of the lap to 5 %.
  function toyShape() {
    const length = 4000, R = length / (2 * Math.PI), line = [];
    for (let s = 0; s < length; s += 4) {
      const a = s / R;
      line.push({ x: R * Math.sin(a), y: 0, z: R * Math.cos(a), l: 6, r: 6 });
    }
    return withPit({ id: "toy", layout: "", length, line, pit: null, toy: true });
  }

  // A pit lane for a track whose AI has none: beside the line, on the
  // right, where the toy has its own.
  function withPit(s) {
    if (s.pit) return s;
    const n = s.line.length, from = Math.round(0.95 * n), to = Math.round(0.05 * n), lane = [];
    for (let k = from, j = 0; ; k = (k + 1) % n, j++) {
      const p = s.line[k], q = s.line[(k + 1) % n];
      const r = rightOf(flat(sub(q, p)));
      const span = (to - from + n) % n;
      const ramp = Math.min(1, j / 12, (span - j) / 12);
      lane.push({ ...add(p, r, p.r + 2 + 12 * ramp), s: k / n });
      if (k === to) break;
    }
    s.pit = { side: 1, lane_in: from / n, lane_out: to / n, line: lane };
    return s;
  }

  // What a track's drawing needs once: each point's heading, the scenery.
  function prepare(s) {
    s = withPit(s);
    const n = s.line.length;
    s.line.forEach((p, k) => {
      const a = s.line[(k - 2 + n) % n], b = s.line[(k + 2) % n];
      p.f = flat(sub(b, a));
      p.R = rightOf(p.f);
    });
    const lane = s.pit.line;
    lane.forEach((p, j) => {
      const a = lane[Math.max(0, j - 2)], b = lane[Math.min(lane.length - 1, j + 2)];
      p.f = flat(sub(b, a));
      p.R = rightOf(p.f);
      p.u = j / (lane.length - 1);
    });
    // The garages: in the lane's middle, on its far side.
    s.pit.garages = lane.filter((p) => p.u > 0.22 && p.u < 0.78);
    s.scenery = scenery(s);
    let min = { x: Infinity, z: Infinity }, max = { x: -Infinity, z: -Infinity };
    for (const p of s.line) {
      min = { x: Math.min(min.x, p.x), z: Math.min(min.z, p.z) };
      max = { x: Math.max(max.x, p.x), z: Math.max(max.z, p.z) };
    }
    s.box = { min, max };
    return s;
  }

  // Trees and grandstands, at random but never on the track: trees down the
  // lap, grandstands on the outside of corners and facing the pits.
  function scenery(s) {
    const n = s.line.length, out = [];
    let seed = 7;
    for (const c of s.id + s.layout) seed = (seed * 31 + c.charCodeAt(0)) | 0;
    const rand = rng(seed);
    const pitSide = s.pit.side;
    const inPits = (share) => ahead(share, s.pit.lane_in) >= -0.01 && ahead(share, s.pit.lane_in) <= ((s.pit.lane_out - s.pit.lane_in + 1) % 1) + 0.01;
    // Clear of every part of the track (a tree in an infield, not on the next straight).
    const clear = (q, margin) => {
      for (let k = 0; k < n; k += 2) {
        const p = s.line[k];
        if ((p.x - q.x) ** 2 + (p.z - q.z) ** 2 < (Math.max(p.l, p.r) + margin) ** 2) return false;
      }
      for (const p of s.pit.line) if ((p.x - q.x) ** 2 + (p.z - q.z) ** 2 < (LANE_HALF + 14) ** 2) return false;
      return true;
    };
    for (let k = 0; k < n; k += 4) {
      const p = s.line[k], share = k / n;
      const a = s.line[(k - 10 + n) % n].f, b = s.line[(k + 10) % n].f;
      const turn = a.x * b.z - a.z * b.x; // > 0: turning right (towards the heading's right)
      const bend = Math.abs(Math.asin(Math.max(-1, Math.min(1, turn))));
      for (const side of [-1, 1]) {
        if (pitSide === side && inPits(share)) continue;
        const edge = side < 0 ? p.l : p.r;
        // Opposite the pits: the main grandstand, all along.
        const main = pitSide !== side && inPits(share) && k % 12 === 0;
        // A corner's outside: its left when it turns right.
        const outside = bend > 0.35 && (turn > 0 ? side < 0 : side > 0);
        if (main || (outside && rand() < 0.3)) {
          const q = add(p, p.R, side * (edge + 16));
          if (clear(q, 12)) out.push({ kind: "stand", at: { ...q, y: p.y }, w: main ? 46 : 34, h: main ? 11 : 8, hue: rand() });
          continue;
        }
        if (rand() < 0.55) {
          const q = add(p, p.R, side * (edge + 9 + rand() * 40));
          if (clear(q, 7)) out.push({ kind: "tree", at: { ...q, y: p.y }, h: 7 + rand() * 7, w: 4 + rand() * 3, shade: rand() });
        }
      }
    }
    return out;
  }

  // Where a share of the lap is on the line, and its heading.
  function onLine(f) {
    const n = shape.line.length, x = ((f % 1) + 1) % 1 * n, k = Math.floor(x) % n, t = x - Math.floor(x);
    const a = shape.line[k], b = shape.line[(k + 1) % n];
    return { p: lerp(a, b, t), f: flat(lerp(a.f, b.f, t)), l: a.l, r: a.r };
  }
  // Where a car in the pit lane is: the lane's point beside its share.
  function onLane(f) {
    const lane = shape.pit.line;
    let best = 0, bestD = Infinity;
    for (let j = 0; j < lane.length; j++) {
      const d = Math.abs(ahead(lane[j].s, f));
      if (d < bestD) (bestD = d), (best = j);
    }
    const j = Math.min(best, lane.length - 2), a = lane[j], b = lane[j + 1];
    const span = ahead(b.s, a.s);
    const t = span > 0 ? Math.max(0, Math.min(1, ahead(f, a.s) / span)) : 0;
    return { p: lerp(a, b, t), f: flat(lerp(a.f, b.f, t)) };
  }
  // A car's place in the world: on its lap's point, across the track by `x`
  // (-1 to 1 from edge to edge), or in the pit lane.
  function carAt(c) {
    const f = c.p % 1;
    if (c.lane) return onLane(f);
    const o = onLine(f);
    return { p: add(o.p, rightOf(o.f), c.x < 0 ? c.x * o.l : c.x * o.r), f: o.f };
  }

  // `lamps`: the start's red lights lit, 0 to 5; none drawn at 0.
  function draw(g, cars, lamps = 0) {
    const sky = g.createLinearGradient(0, 0, 0, HORIZON);
    sky.addColorStop(0, "#3a78c2"); sky.addColorStop(1, "#b9dbf4");
    g.fillStyle = sky; g.fillRect(0, 0, 1920, HORIZON);
    g.fillStyle = "#5a8f45"; g.fillRect(0, HORIZON, 1920, 1080 - HORIZON);
    if (!shape || !cars) return;
    const me = carAt(cars[0]);
    const F = me.f, R = rightOf(F);
    const C = { ...add(me.p, F, -CAM_BACK), y: me.p.y + CAM_H };
    const project = (q) => {
      const d = sub(q, C);
      const z = d.x * F.x + d.z * F.z;
      if (z < 0.8) return null;
      const s = FOCAL / z;
      return { x: 960 + (d.x * R.x + d.z * R.z) * s, y: HORIZON - d.y * s, s, z };
    };
    const ground = [], things = [];
    const quad = (pts, colour, layer = 0) => {
      const q = pts.map(project);
      if (q.some((v) => !v)) return;
      ground.push({ z: Math.max(...q.map((v) => v.z)) - layer * 0.01, q, colour });
    };
    // A vertical face from a to b, `h` high.
    const wall = (a, b, h, colour, extra) => {
      const q = [a, b, { ...b, y: b.y + h }, { ...a, y: a.y + h }].map(project);
      if (q.some((v) => !v)) return;
      things.push({ z: (q[0].z + q[1].z) / 2, draw: () => { poly(q, colour); if (extra) extra(q); } });
    };
    const poly = (q, colour) => {
      g.fillStyle = colour;
      g.beginPath(); g.moveTo(q[0].x, q[0].y);
      for (let i = 1; i < q.length; i++) g.lineTo(q[i].x, q[i].y);
      g.closePath(); g.fill();
    };

    // The track ahead, from just behind the camera.
    const n = shape.line.length, f0 = cars[0].p % 1;
    const k0 = Math.floor(f0 * n) - 4;
    for (let i = 0; i < FAR / 4; i++) {
      const a = shape.line[(k0 + i + n) % n], b = shape.line[(k0 + i + 1 + n) % n];
      const k = (k0 + i + n) % n, stripe = Math.floor(k / 3) % 2 === 0;
      const at = (p, side, m) => add(p, p.R, side * m);
      quad([at(a, -1, a.l + 60), at(a, 1, a.r + 60), at(b, 1, b.r + 60), at(b, -1, b.l + 60)], stripe ? "#5a8f45" : "#54873f");
      quad([at(a, -1, a.l + 1.2), at(a, 1, a.r + 1.2), at(b, 1, b.r + 1.2), at(b, -1, b.l + 1.2)], stripe ? "#d9302b" : "#f2f2f2", 1);
      quad([at(a, -1, a.l), at(a, 1, a.r), at(b, 1, b.r), at(b, -1, b.l)], stripe ? "#6d6d72" : "#69696e", 2);
      // The line: the start and finish, across the track.
      if (k === 0) quad([at(a, -1, a.l), at(a, 1, a.r), at(b, 1, b.r), at(b, -1, b.l)], "#f4f4f4", 3);
      // The pit lane's sign, 150 m before it leaves the track.
      if (k === Math.round(((shape.pit.lane_in * shape.length - 150) / 4 + n) % n)) {
        const side = shape.pit.side, pole = at(a, side, (side > 0 ? a.r : a.l) + 3);
        sign(pole, 4.2, 3.2, 1.8, "#1f4fa8", side > 0 ? "PIT →" : "← PIT", "#fff");
      }
    }

    // The pit lane: its tarmac and lines, the hatched gore where it leaves
    // and joins the track, the limit lines, the pit wall, the garages.
    const lane = shape.pit.line, side = shape.pit.side, lanes = lane.length;
    for (let j = 0; j < lanes - 1; j++) {
      const a = lane[j], b = lane[j + 1];
      const d = ahead(a.s, f0) * shape.length;
      if (d < -CAM_BACK - 8 || d > FAR) continue;
      const at = (p, s, m) => add(p, p.R, s * m);
      quad([at(a, -1, LANE_HALF), at(a, 1, LANE_HALF), at(b, 1, LANE_HALF), at(b, -1, LANE_HALF)], "#5b5b60", 4);
      for (const s of [-1, 1]) quad([at(a, s, LANE_HALF), at(a, s, LANE_HALF - 0.25), at(b, s, LANE_HALF - 0.25), at(b, s, LANE_HALF)], "#f4f4f4", 5);
      // The gore: white chevrons between the lane and the track, where they part.
      if (a.u < 0.07 || a.u > 0.93) {
        const t = onLine(a.s), edge = add(t.p, rightOf(t.f), side * ((side > 0 ? t.r : t.l) + 0.3));
        const inner = at(a, -side, LANE_HALF);
        const tn = onLine(b.s), edgeB = add(tn.p, rightOf(tn.f), side * ((side > 0 ? tn.r : tn.l) + 0.3));
        quad([edge, inner, at(b, -side, LANE_HALF), edgeB], j % 2 ? "#f4f4f4" : "#5b5b60", 4);
      }
      // The pit limiter's lines, and their boards.
      if (Math.abs(a.u - 0.08) < 0.5 / lanes || Math.abs(a.u - 0.92) < 0.5 / lanes) {
        quad([at(a, -1, LANE_HALF), at(a, 1, LANE_HALF), at(lane[j + 1], 1, LANE_HALF), at(lane[j + 1], -1, LANE_HALF)], "#ffd23f", 6);
        sign(at(a, side, LANE_HALF + 1.2), 2.6, 1.6, 1.6, "#fff", a.u < 0.5 ? String(pitKmh) : "END", "#c00", true);
      }
      // The pit wall, between the lane and the track, but where the lane parts.
      if (a.u > 0.09 && a.u < 0.91) wall(at(a, -side, LANE_HALF + 0.6), at(b, -side, LANE_HALF + 0.6), WALL_H, j % 2 ? "#cfcfcf" : "#bdbdbd");
    }
    // The garages: a building on the lane's far side, a door and a box each.
    const garages = shape.pit.garages;
    for (let j = 0; j < garages.length - 1; j += 3) {
      const a = garages[j], b = garages[Math.min(j + 3, garages.length - 1)];
      const d = ahead(a.s, f0) * shape.length;
      if (d < -CAM_BACK - 8 || d > FAR) continue;
      // Across the lane by the box's own heading: a point between two has none.
      const at = (p, m) => add(p, a.R, side * m);
      const box = (j / 3) % COLOURS.length;
      quad([at(a, LANE_HALF + 0.2), at(a, LANE_HALF + 5.5), at(b, LANE_HALF + 5.5), at(b, LANE_HALF + 0.2)], box % 2 ? "#4b4b50" : "#47474c", 4);
      quad([at(a, LANE_HALF + 0.2), at(a, LANE_HALF + 5.5), at(lerp(a, b, 0.08), LANE_HALF + 5.5), at(lerp(a, b, 0.08), LANE_HALF + 0.2)], "#ffd23f", 5);
      wall(at(a, LANE_HALF + 6), at(b, LANE_HALF + 6), 6.5, "#d8d8dc", (q) => {
        // The door, and the team's colour above it.
        const m = (u, v) => ({ x: q[0].x + (q[1].x - q[0].x) * u + (q[3].x - q[0].x) * v, y: q[0].y + (q[1].y - q[0].y) * u + (q[3].y - q[0].y) * v });
        poly([m(0.12, 0), m(0.88, 0), m(0.88, 0.6), m(0.12, 0.6)], "#2a2a2e");
        poly([m(0, 0.72), m(1, 0.72), m(1, 0.9), m(0, 0.9)], COLOURS[box]);
      });
    }
    // A board on a pole: a sign at `p`, `h` up, `w` wide.
    function sign(p, h, w, bh, colour, label, ink, round) {
      const q = project(p);
      if (!q) return;
      things.push({ z: q.z, draw: () => {
        g.fillStyle = "#777"; g.fillRect(q.x - 0.08 * q.s, q.y - h * q.s, 0.16 * q.s, h * q.s);
        g.fillStyle = colour;
        if (round) { g.beginPath(); g.arc(q.x, q.y - h * q.s, (w / 2) * q.s, 0, 7); g.fill(); g.strokeStyle = "#c00"; g.lineWidth = 0.2 * q.s; g.stroke(); }
        else g.fillRect(q.x - (w / 2) * q.s, q.y - (h + bh / 2) * q.s, w * q.s, bh * q.s);
        g.fillStyle = ink; g.font = `800 ${Math.max(6, 0.7 * q.s)}px system-ui`; g.textAlign = "center"; g.textBaseline = "middle";
        g.fillText(label, q.x, q.y - h * q.s);
      } });
    }

    // Trees and grandstands near enough.
    for (const o of shape.scenery) {
      const d = sub(o.at, C);
      const z = d.x * F.x + d.z * F.z;
      if (z < 2 || z > FAR) continue;
      const q = project(o.at);
      if (!q) continue;
      if (o.kind === "tree") {
        things.push({ z: q.z, draw: () => {
          const w = o.w * q.s, h = o.h * q.s;
          g.fillStyle = "#5b3a1f"; g.fillRect(q.x - w * 0.08, q.y - h * 0.35, w * 0.16, h * 0.35);
          g.fillStyle = o.shade < 0.5 ? "#2f6b2a" : "#3a7d33";
          for (const [y0, k] of [[0.25, 1], [0.5, 0.8], [0.72, 0.55]]) {
            g.beginPath(); g.moveTo(q.x - (w / 2) * k, q.y - h * y0); g.lineTo(q.x + (w / 2) * k, q.y - h * y0); g.lineTo(q.x, q.y - h * Math.min(1, y0 + 0.4)); g.fill();
          }
        } });
      } else {
        things.push({ z: q.z, draw: () => {
          const w = o.w * q.s, h = o.h * q.s, x = q.x - w / 2;
          g.fillStyle = "#8d8d92"; g.fillRect(x, q.y - h, w, h);
          // The crowd, row by row.
          const rows = 6;
          for (let r = 0; r < rows; r++) {
            g.fillStyle = `hsl(${Math.round(o.hue * 360 + r * 40)}, 45%, ${r % 2 ? 55 : 45}%)`;
            g.fillRect(x + w * 0.03, q.y - h * (0.15 + r * 0.12), w * 0.94, h * 0.07);
          }
          g.fillStyle = "#e9e9ec"; g.fillRect(x - w * 0.02, q.y - h * 1.05, w * 1.04, h * 0.08);
        } });
      }
    }

    // The cars, as seen from behind.
    cars.forEach((c, i) => {
      const at = carAt(c);
      const q = project({ ...at.p, y: at.p.y + 0.05 });
      if (!q || q.z > FAR) return;
      things.push({ z: q.z, draw: () => {
        const w = 1.9 * q.s, h = 1.15 * q.s;
        g.fillStyle = "rgba(0,0,0,.3)"; g.fillRect(q.x - w * 0.55, q.y - 0.12 * q.s, w * 1.1, 0.24 * q.s);
        g.fillStyle = "#1c1c1c"; g.fillRect(q.x - w / 2, q.y - h * 0.35, w * 0.24, h * 0.35); g.fillRect(q.x + w / 2 - w * 0.24, q.y - h * 0.35, w * 0.24, h * 0.35);
        g.fillStyle = COLOURS[i % COLOURS.length]; g.fillRect(q.x - w * 0.44, q.y - h, w * 0.88, h * 0.72);
        g.fillStyle = "#222"; g.fillRect(q.x - w * 0.3, q.y - h * 0.98, w * 0.6, h * 0.22);
        g.fillStyle = "#c00"; g.fillRect(q.x - w * 0.4, q.y - h * 0.55, w * 0.14, h * 0.09); g.fillRect(q.x + w * 0.26, q.y - h * 0.55, w * 0.14, h * 0.09);
        if (i !== 0 && q.z > 9) {
          g.fillStyle = "#fff"; g.font = `600 ${Math.max(11, 0.5 * q.s)}px system-ui`; g.textAlign = "center"; g.textBaseline = "alphabetic";
          g.fillText(`P${c.pos}`, q.x, q.y - h - 0.25 * q.s);
        }
      } });
    });

    // Each piece of ground outlined in its own colour: filled alone, two
    // neighbours leave a pixel's seam between them, through which the kerb
    // drawn below showed as a line across the road.
    g.lineWidth = 1.5;
    g.lineJoin = "round";
    ground.sort((a, b) => b.z - a.z).forEach((o) => { poly(o.q, o.colour); g.strokeStyle = o.colour; g.stroke(); });
    things.sort((a, b) => b.z - a.z).forEach((o) => o.draw());
    if (lamps > 0) startLights(g, lamps);
  }

  // The start's lights, above the track: five pairs, lit one a second, all
  // out at the start.
  function startLights(g, lit) {
    // Under the race control window, which the app puts at the top.
    const r = 26, gap = 70, x0 = 960 - 2 * gap, y = 270;
    g.fillStyle = "#111";
    g.fillRect(x0 - 45, y - 45, 4 * gap + 90, 4 * r + 60);
    for (let k = 0; k < 5; k++) {
      for (const dy of [0, 2 * r + 12]) {
        g.fillStyle = k < lit ? "#ff2a1a" : "#3a1512";
        g.beginPath(); g.arc(x0 + k * gap, y + dy, r, 0, 7); g.fill();
      }
    }
  }

  // The track from above: its line, its pit lane, the cars, car 0 larger.
  // Above, AC's x is to the right and its z down: a heading's right is then
  // on the right.
  function map(g, cars) {
    const W = g.canvas.width, H = g.canvas.height;
    g.clearRect(0, 0, W, H);
    if (!shape) return;
    const { min, max } = shape.box;
    const k = Math.min((W - 24) / (max.x - min.x || 1), (H - 24) / (max.z - min.z || 1));
    const ox = (W - (max.x - min.x) * k) / 2, oz = (H - (max.z - min.z) * k) / 2;
    const P = (p) => [ox + (p.x - min.x) * k, oz + (p.z - min.z) * k];
    const path = (pts, closed) => { g.beginPath(); pts.forEach((p, i) => g[i ? "lineTo" : "moveTo"](...P(p))); if (closed) g.closePath(); g.stroke(); };
    g.lineJoin = "round";
    g.strokeStyle = "#444"; g.lineWidth = 7; path(shape.line, true);
    g.strokeStyle = "#8a8a8a"; g.lineWidth = 3; path(shape.line, true);
    g.strokeStyle = "#d9b72b"; g.lineWidth = 2; path(shape.pit.line, false);
    const s0 = onLine(0), [lx, lz] = P(s0.p);
    g.fillStyle = "#fff"; g.fillRect(lx - 2, lz - 2, 4, 4);
    if (!cars) return;
    [...cars.keys()].reverse().forEach((i) => {
      const [x, z] = P(carAt(cars[i]).p);
      g.fillStyle = COLOURS[i % COLOURS.length];
      g.strokeStyle = "#000"; g.lineWidth = 1.5;
      g.beginPath(); g.arc(x, z, i === 0 ? 7 : 4.5, 0, 7); g.fill(); g.stroke();
    });
  }

  return {
    // A track from the server, or the toy's ring when none (`null`).
    use(s) { shape = prepare(s ?? toyShape()); return shape; },
    get shape() { return shape; },
    set pitKmh(v) { pitKmh = v > 0 ? v : 80; },
    draw,
    map,
  };
})();
