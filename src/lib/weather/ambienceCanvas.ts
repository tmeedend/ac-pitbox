// What the canvas of the ambience banner draws (SESSION§3.3), apart from the
// component that runs it: `WeatherAmbience.svelte` owns the loop, the size and
// the visibility; this module owns the scene — the clouds, what falls, the
// lightning, the stars, the sun and the moon.
//
// A scene is drawn into a *region* of the canvas, so that several can stand
// side by side; each keeps its own particles. Nothing here reads the session:
// an `Ambience` comes in, pixels come out.
import type { Ambience } from "./ambience";

/** A horizontal slice of the canvas, in CSS pixels. */
export interface Region {
  x: number;
  w: number;
  h: number;
}

/** A deterministic pseudo-random in 0..1: the same stars on each visit, and
 * the same cloud shape each time its sprite is redrawn in another tone. */
function seeded(i: number, n: number): number {
  const x = Math.sin(i * 12.9898 + n * 78.233) * 43758.5453;
  return x - Math.floor(x);
}

// Fixed stars: the same sky each time, not a new one per frame or per visit.
// Bright enough to survive the banner's opacity: at under a pixel and
// half-transparent, the first ones were drawn and never seen.
const STARS = Array.from({ length: 80 }, (_, i) => ({
  x: seeded(i, 1),
  y: seeded(i, 2) * 0.62,
  a: 0.45 + seeded(i, 3) * 0.55,
  r: seeded(i, 4) < 0.12 ? 1.5 : seeded(i, 5) < 0.4 ? 1 : 0.7,
}));

const CLOUD_W = 260;
// Tall enough for every puff: the lowest ones used to run past the sprite's
// bottom edge, and the cut showed as a straight line under each cloud.
const CLOUD_H = 170;
const SHAPES = 3;

// A cloud is a sprite drawn once per tone into an offscreen canvas, then only
// copied each frame: a dozen blurred blobs per cloud per frame would cost more
// than all the rain together. Shared by every scene.
const sprites = new Map<string, HTMLCanvasElement[]>();

/** One soft cloud: overlapping round puffs, rounder on top than below. */
function makeSprite(tone: string, shape: number): HTMLCanvasElement {
  const c = document.createElement("canvas");
  c.width = CLOUD_W;
  c.height = CLOUD_H;
  const ctx = c.getContext("2d");
  if (!ctx) return c;
  const color = tone.replace("rgb(", "").replace(")", "");
  const puffs = 6 + shape;
  for (let i = 0; i < puffs; i++) {
    const t = (i + 0.5) / puffs;
    const x = 40 + t * (CLOUD_W - 80) + (seeded(shape, i) - 0.5) * 20;
    // Taller in the middle, like a cumulus.
    const r = 24 + Math.sin(t * Math.PI) * 26 + seeded(shape, i + 9) * 10;
    const y = 100 - Math.sin(t * Math.PI) * 22;
    const g = ctx.createRadialGradient(x, y, 0, x, y, r);
    g.addColorStop(0, `rgb(${color} / 0.55)`);
    g.addColorStop(0.6, `rgb(${color} / 0.3)`);
    g.addColorStop(1, `rgb(${color} / 0)`);
    ctx.fillStyle = g;
    ctx.fillRect(x - r, y - r, r * 2, r * 2);
  }
  return c;
}

function spritesFor(tone: string): HTMLCanvasElement[] {
  let s = sprites.get(tone);
  if (!s) {
    // Tones change with the hour slider: keep the cache from growing.
    if (sprites.size > 24) sprites.clear();
    s = Array.from({ length: SHAPES }, (_, i) => makeSprite(tone, i));
    sprites.set(tone, s);
  }
  return s;
}

interface Drop {
  x: number;
  y: number;
  /** Speed factor, 0.6..1: depth, the far ones slower and fainter. */
  z: number;
  phase: number;
}

interface Cloud {
  /** Relative to its region. */
  x: number;
  /** Fraction of the banner's height. */
  y: number;
  scale: number;
  /** 0.5..1: the far ones smaller, fainter and slower. */
  depth: number;
  shape: number;
}

/** One weather in one region: its own clouds, drops and lightning. */
export class SceneLayer {
  private drops: Drop[] = [];
  private dropsKind: Ambience["precip"] = "none";
  private clouds: Cloud[] = [];
  private flash = 0;
  private nextFlash = 0;
  private clock = 0;

  private targetCount(a: Ambience, r: Region): number {
    if (a.precip === "none") return 0;
    // By area, so a narrow block is not a downpour and a wide one not a drizzle.
    const perArea = (r.w * r.h) / (a.precip === "rain" ? 1400 : 2600);
    return Math.round(Math.min(a.precip === "rain" ? 260 : 160, perArea * a.intensity));
  }

  private spawnDrop(r: Region, top: boolean): Drop {
    return {
      x: Math.random() * (r.w + 80) - 40,
      y: top ? -20 - Math.random() * 40 : Math.random() * r.h,
      z: 0.6 + Math.random() * 0.4,
      phase: Math.random() * Math.PI * 2,
    };
  }

  private spawnCloud(r: Region, i: number, anywhere: boolean, dir: number): Cloud {
    const depth = 0.5 + Math.random() * 0.5;
    const scale = 0.6 + depth * 0.7;
    const w = CLOUD_W * scale;
    return {
      x: anywhere ? Math.random() * (r.w + w) - w : dir >= 0 ? -w : r.w,
      y: 0.02 + Math.random() * 0.42,
      scale,
      depth,
      shape: i % SHAPES,
    };
  }

  /** Advances the scene by `dt` seconds; `dt = 0` only settles the particle
   * counts, for a still frame. */
  step(a: Ambience, r: Region, dt: number): void {
    this.clock += dt;
    if (this.dropsKind !== a.precip) {
      this.drops = [];
      this.dropsKind = a.precip;
    }
    const want = this.targetCount(a, r);
    while (this.drops.length < want) this.drops.push(this.spawnDrop(r, this.drops.length > 0));
    if (this.drops.length > want) this.drops.length = want;

    // Clouds go with the wind, and drift slowly to the right without any —
    // a sky that never moves reads as a picture, not as weather.
    const dir = a.drift < 0 ? -1 : 1;
    const breeze = (7 + Math.abs(a.drift) * 45) * dir;
    while (this.clouds.length < a.clouds) this.clouds.push(this.spawnCloud(r, this.clouds.length, true, dir));
    if (this.clouds.length > a.clouds) this.clouds.length = a.clouds;
    for (const [i, c] of this.clouds.entries()) {
      c.x += breeze * c.depth * dt;
      const w = CLOUD_W * c.scale;
      if (c.x > r.w + 10 || c.x < -w - 10) this.clouds[i] = this.spawnCloud(r, i, false, dir);
    }

    const rain = a.precip === "rain";
    const fall = rain ? 720 : 42;
    const side = a.drift * (rain ? 320 : 70);
    for (const d of this.drops) {
      d.y += fall * d.z * dt;
      d.x += side * d.z * dt + (rain ? 0 : Math.sin(this.clock * 1.3 + d.phase) * 12 * dt);
      if (d.y > r.h + 20 || d.x < -60 || d.x > r.w + 60) Object.assign(d, this.spawnDrop(r, true));
    }

    if (a.lightning && dt > 0) {
      if (this.clock >= this.nextFlash) {
        // A double flicker, then a pause of a few seconds.
        this.flash = 0.32 + Math.random() * 0.18;
        this.nextFlash = this.clock + 3 + Math.random() * 6;
      }
      this.flash = Math.max(0, this.flash - dt * 1.6);
    } else {
      this.flash = 0;
    }
  }

  /** What lies behind the sun: the stars. */
  drawBack(ctx: CanvasRenderingContext2D, a: Ambience, r: Region): void {
    if (a.stars <= 0) return;
    for (const s of STARS) {
      ctx.fillStyle = `rgb(232 238 255 / ${s.a * a.stars})`;
      ctx.beginPath();
      ctx.arc(r.x + s.x * r.w, s.y * r.h, s.r, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  /** What passes in front of the sun: clouds, fog, what falls, lightning. */
  drawFront(ctx: CanvasRenderingContext2D, a: Ambience, r: Region): void {
    if (this.clouds.length > 0) {
      const tiles = spritesFor(a.cloudTone);
      // Far clouds first, so the near ones pass in front.
      const ordered = [...this.clouds].sort((p, q) => p.depth - q.depth);
      for (const c of ordered) {
        ctx.globalAlpha = (0.45 + a.cover * 0.4) * (0.55 + c.depth * 0.45);
        ctx.drawImage(tiles[c.shape], r.x + c.x, c.y * r.h, CLOUD_W * c.scale, CLOUD_H * c.scale);
      }
      ctx.globalAlpha = 1;
    }

    if (a.fog > 0) {
      // Three wide, soft banks drifting with the wind (and a little without).
      for (let i = 0; i < 3; i++) {
        const speed = 6 + i * 3 + a.drift * 14;
        const span = r.w + 600;
        const x = r.x + ((((this.clock * speed + i * 340) % span) + span) % span) - 300;
        const y = r.h * (0.18 + i * 0.16);
        const rad = 220 + i * 60;
        const g = ctx.createRadialGradient(x, y, 0, x, y, rad);
        const alpha = 0.16 * a.fog;
        g.addColorStop(0, `rgba(170, 176, 186, ${alpha})`);
        g.addColorStop(1, "rgba(170, 176, 186, 0)");
        ctx.fillStyle = g;
        ctx.fillRect(x - rad, y - rad, rad * 2, rad * 2);
      }
    }

    if (a.precip === "rain") {
      const len = 9 + a.intensity * 9;
      const dx = a.drift * 0.45 * len;
      ctx.lineCap = "round";
      ctx.lineWidth = 1;
      for (const d of this.drops) {
        ctx.strokeStyle = `rgba(160, 190, 220, ${0.18 + d.z * 0.22})`;
        ctx.beginPath();
        ctx.moveTo(r.x + d.x, d.y);
        ctx.lineTo(r.x + d.x - dx * d.z, d.y - len * d.z);
        ctx.stroke();
      }
    } else if (a.precip === "snow") {
      for (const d of this.drops) {
        ctx.fillStyle = `rgba(235, 240, 248, ${0.3 + d.z * 0.4})`;
        ctx.beginPath();
        ctx.arc(r.x + d.x, d.y, 0.8 + d.z * 1.4, 0, Math.PI * 2);
        ctx.fill();
      }
    }

    if (this.flash > 0) {
      // The flicker: on, off, on — read from the decay of `flash`.
      const on = this.flash > 0.22 || (this.flash > 0.08 && this.flash < 0.16);
      if (on) {
        ctx.fillStyle = `rgba(210, 220, 255, ${this.flash * 0.5})`;
        ctx.fillRect(r.x, 0, r.w, r.h);
      }
    }
  }
}

/** A radial glow whose alpha falls off smoothly (ease-out), so no ring marks
 * where it ends: a linear falloff reads as a disc with a visible rim. */
function glowAt(ctx: CanvasRenderingContext2D, cx: number, cy: number, r: number, rgb: string, alpha: number): void {
  const g = ctx.createRadialGradient(cx, cy, 0, cx, cy, r);
  for (const t of [0, 0.1, 0.2, 0.35, 0.5, 0.7, 0.85, 1]) {
    g.addColorStop(t, `rgb(${rgb} / ${alpha * (1 - t) ** 2.4})`);
  }
  ctx.fillStyle = g;
  ctx.fillRect(cx - r, cy - r, r * 2, r * 2);
}

/** The sun of a scene, over the whole canvas. `clock` drives its slow
 * shimmer, in seconds.
 *
 * Three layers of light, as a lens sees it, and no rays: drawn rays had hard
 * edges that showed as straight lines on the sky. A wide, faint scatter in
 * the air; a tighter corona; a bright disc whose rim is blurred, white at the
 * centre and warmer outwards — and redder near the horizon. */
export function drawSun(ctx: CanvasRenderingContext2D, a: Ambience, w: number, h: number, clock: number): void {
  if (!a.sunDisc) return;
  const { x, y, strength } = a.sunDisc;
  const cx = x * w;
  const cy = y * h;
  const warm = `255 ${Math.round(226 - 80 * a.glow)} ${Math.round(170 - 110 * a.glow)}`;
  const hot = `255 ${Math.round(250 - 40 * a.glow)} ${Math.round(235 - 90 * a.glow)}`;
  // A shimmer of a few percent, as through warm air.
  const breath = 1 + 0.035 * Math.sin(clock * 0.9) + 0.015 * Math.sin(clock * 2.3);

  ctx.save();
  ctx.globalCompositeOperation = "lighter";
  glowAt(ctx, cx, cy, 200, warm, 0.22 * strength);
  glowAt(ctx, cx, cy, 90 * breath, warm, 0.45 * strength);
  glowAt(ctx, cx, cy, 34, hot, 0.85 * strength);
  ctx.restore();

  // The disc: opaque in its middle, its rim blurred over a few pixels.
  const disc = ctx.createRadialGradient(cx, cy, 0, cx, cy, 14);
  disc.addColorStop(0, `rgb(255 255 250 / ${strength})`);
  disc.addColorStop(0.6, `rgb(${hot} / ${strength})`);
  disc.addColorStop(1, `rgb(${hot} / 0)`);
  ctx.fillStyle = disc;
  ctx.fillRect(cx - 14, cy - 14, 28, 28);
}

/** The moon at its phase, over the whole canvas: the lit part bounded by the
 * terminator (an ellipse whose width follows the phase), a faint earthshine
 * on the rest, a few grey seas, and a cool halo. Waxing lit on the right, as
 * seen from the northern hemisphere. */
export function drawMoon(ctx: CanvasRenderingContext2D, a: Ambience, w: number, h: number): void {
  if (!a.moon) return;
  const { x, y, strength, phase } = a.moon;
  const cx = x * w;
  const cy = y * h;
  const R = 12;
  const lit = (1 - Math.cos(2 * Math.PI * phase)) / 2;

  const halo = ctx.createRadialGradient(cx, cy, R, cx, cy, R * 6);
  halo.addColorStop(0, `rgb(200 214 240 / ${0.22 * strength * lit})`);
  halo.addColorStop(1, "rgb(200 214 240 / 0)");
  ctx.fillStyle = halo;
  ctx.fillRect(cx - R * 6, cy - R * 6, R * 12, R * 12);

  // Earthshine: the dark side faintly there, so a crescent is a moon and not
  // a fingernail.
  ctx.fillStyle = `rgb(170 182 204 / ${0.1 * strength})`;
  ctx.beginPath();
  ctx.arc(cx, cy, R, 0, Math.PI * 2);
  ctx.fill();

  const waxing = phase < 0.5;
  const k = Math.cos(2 * Math.PI * phase); // 1 new, 0 quarter, -1 full
  ctx.save();
  ctx.beginPath();
  // The lit limb: the right half when waxing, the left one when waning…
  ctx.arc(cx, cy, R, -Math.PI / 2, Math.PI / 2, !waxing);
  // …closed by the terminator, bulging towards the light for a crescent and
  // away from it past the quarter.
  ctx.ellipse(cx, cy, R * Math.abs(k), R, 0, Math.PI / 2, -Math.PI / 2, waxing ? k > 0 : k <= 0);
  ctx.closePath();
  ctx.fillStyle = `rgb(238 238 226 / ${0.95 * strength})`;
  ctx.fill();
  ctx.clip();
  ctx.fillStyle = `rgb(150 152 150 / ${0.22 * strength})`;
  for (const [dx, dy, r] of [
    [-3, -4, 3.5],
    [3, -1, 2.5],
    [-1, 4, 3],
    [5, 5, 1.8],
  ]) {
    ctx.beginPath();
    ctx.arc(cx + dx, cy + dy, r, 0, Math.PI * 2);
    ctx.fill();
  }
  ctx.restore();
}
