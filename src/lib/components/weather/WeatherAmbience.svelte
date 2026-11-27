<script lang="ts">
  // The ambience behind the Conditions block (SESSION§3.3): a sky gradient in
  // CSS, and a small canvas for what moves — sun, clouds, rain, snow, fog,
  // lightning. It only paints what `ambienceOf` decided; it reads nothing of
  // the session.
  //
  // Sober by construction:
  // - a still scene (a clear night) draws one frame and stops — no
  //   `requestAnimationFrame` runs at all;
  // - a cloud is a sprite drawn once per tone into an offscreen canvas, then
  //   only copied each frame: a dozen blurred blobs per cloud per frame would
  //   cost more than all the rain together;
  // - the loop stops as soon as the block leaves the screen (another screen,
  //   scrolled away) or the window is hidden, and resumes on return;
  // - "reduce motion" gets the same picture, frozen.
  // Purely decorative: `aria-hidden`, no pointer events, behind the content.
  import { onMount, untrack } from "svelte";

  import type { Ambience } from "$lib/weather/ambience";
  import { zoomFactor } from "$lib/shell/zoom.svelte";

  let { ambience }: { ambience: Ambience } = $props();

  let host: HTMLDivElement;
  let canvas: HTMLCanvasElement;
  let width = $state(0);
  let height = $state(0);
  /** On screen and in a visible window. */
  let shown = $state(false);
  let reducedMotion = $state(false);

  interface Drop {
    x: number;
    y: number;
    /** Speed factor, 0.6..1: depth, the far ones slower and fainter. */
    z: number;
    phase: number;
  }
  let drops: Drop[] = [];
  let dropsKind: Ambience["precip"] = "none";
  let flash = 0;
  let nextFlash = 0;
  let clock = 0;
  let frame = 0;
  let last = 0;

  /** A deterministic pseudo-random in 0..1: the same stars on each visit, and
   * the same cloud shape each time its sprite is redrawn in another tone. */
  function seeded(i: number, n: number): number {
    const x = Math.sin(i * 12.9898 + n * 78.233) * 43758.5453;
    return x - Math.floor(x);
  }

  // Fixed stars: the same sky each time, not a new one per frame or per visit.
  const STARS = Array.from({ length: 46 }, (_, i) => ({
    x: seeded(i, 1),
    y: seeded(i, 2) * 0.55,
    a: 0.25 + seeded(i, 3) * 0.55,
    s: seeded(i, 4) < 0.15 ? 1.4 : 0.9,
  }));

  interface Cloud {
    x: number;
    /** Fraction of the banner's height. */
    y: number;
    scale: number;
    /** 0.5..1: the far ones smaller, fainter and slower. */
    depth: number;
    shape: number;
  }
  let clouds: Cloud[] = [];
  const CLOUD_W = 260;
  const CLOUD_H = 120;
  const SHAPES = 3;
  let sprites: HTMLCanvasElement[] = [];
  let spritesTone = "";

  /** One soft cloud: overlapping round puffs, flat at the base. */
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
      const y = CLOUD_H - 28 - Math.sin(t * Math.PI) * 18;
      const g = ctx.createRadialGradient(x, y, 0, x, y, r);
      g.addColorStop(0, `rgb(${color} / 0.55)`);
      g.addColorStop(0.6, `rgb(${color} / 0.3)`);
      g.addColorStop(1, `rgb(${color} / 0)`);
      ctx.fillStyle = g;
      ctx.fillRect(x - r, y - r, r * 2, r * 2);
    }
    return c;
  }

  function spawnCloud(i: number, anywhere: boolean, dir: number): Cloud {
    const depth = 0.5 + Math.random() * 0.5;
    const scale = 0.6 + depth * 0.7;
    const w = CLOUD_W * scale;
    return {
      x: anywhere ? Math.random() * (width + w) - w : dir >= 0 ? -w : width,
      y: 0.02 + Math.random() * 0.42,
      scale,
      depth,
      shape: i % SHAPES,
    };
  }

  function targetCount(a: Ambience): number {
    if (a.precip === "none") return 0;
    // By area, so a narrow block is not a downpour and a wide one not a drizzle.
    const perArea = (width * height) / (a.precip === "rain" ? 1400 : 2600);
    return Math.round(Math.min(a.precip === "rain" ? 260 : 160, perArea * a.intensity));
  }

  function spawn(top: boolean): Drop {
    return {
      x: Math.random() * (width + 80) - 40,
      y: top ? -20 - Math.random() * 40 : Math.random() * height,
      z: 0.6 + Math.random() * 0.4,
      phase: Math.random() * Math.PI * 2,
    };
  }

  function step(a: Ambience, dt: number) {
    clock += dt;
    if (dropsKind !== a.precip) {
      drops = [];
      dropsKind = a.precip;
    }
    const want = targetCount(a);
    while (drops.length < want) drops.push(spawn(drops.length > 0));
    if (drops.length > want) drops.length = want;

    // Clouds go with the wind, and drift slowly to the right without any —
    // a sky that never moves reads as a picture, not as weather.
    const dir = a.drift < 0 ? -1 : 1;
    const breeze = (7 + Math.abs(a.drift) * 45) * dir;
    while (clouds.length < a.clouds) clouds.push(spawnCloud(clouds.length, true, dir));
    if (clouds.length > a.clouds) clouds.length = a.clouds;
    for (const [i, c] of clouds.entries()) {
      c.x += breeze * c.depth * dt;
      const w = CLOUD_W * c.scale;
      if (c.x > width + 10 || c.x < -w - 10) clouds[i] = spawnCloud(i, false, dir);
    }

    const rain = a.precip === "rain";
    const fall = rain ? 720 : 42;
    const side = a.drift * (rain ? 320 : 70);
    for (const d of drops) {
      d.y += fall * d.z * dt;
      d.x += side * d.z * dt + (rain ? 0 : Math.sin(clock * 1.3 + d.phase) * 12 * dt);
      if (d.y > height + 20 || d.x < -60 || d.x > width + 60) Object.assign(d, spawn(true));
    }

    if (a.lightning) {
      if (clock >= nextFlash) {
        // A double flicker, then a pause of a few seconds.
        flash = 0.32 + Math.random() * 0.18;
        nextFlash = clock + 3 + Math.random() * 6;
      }
      flash = Math.max(0, flash - dt * 1.6);
    } else {
      flash = 0;
    }
  }

  function draw(a: Ambience) {
    const ctx = canvas?.getContext("2d");
    if (!ctx || !width || !height) return;
    ctx.clearRect(0, 0, width, height);

    if (a.stars) {
      for (const s of STARS) {
        ctx.fillStyle = `rgba(230, 236, 255, ${s.a})`;
        ctx.fillRect(s.x * width, s.y * height, s.s, s.s);
      }
    }

    if (a.sunDisc) {
      const { x, y, strength } = a.sunDisc;
      const cx = x * width;
      const cy = y * height;
      // Warmer as it nears the horizon (the same glow that warms the sky).
      const core = `255 ${Math.round(240 - 70 * a.glow)} ${Math.round(200 - 110 * a.glow)}`;
      // A slow breath of the halo and a slow turn of the rays: enough to feel
      // alive, never enough to pull the eye from the controls.
      const halo = 120 * (1 + 0.06 * Math.sin(clock * 0.7));
      const g = ctx.createRadialGradient(cx, cy, 0, cx, cy, halo);
      g.addColorStop(0, `rgb(${core} / ${0.7 * strength})`);
      g.addColorStop(0.25, `rgb(${core} / ${0.25 * strength})`);
      g.addColorStop(1, `rgb(${core} / 0)`);
      ctx.fillStyle = g;
      ctx.fillRect(cx - halo, cy - halo, halo * 2, halo * 2);

      ctx.save();
      ctx.translate(cx, cy);
      ctx.rotate(clock * 0.04);
      ctx.fillStyle = `rgb(${core} / ${0.07 * strength})`;
      for (let i = 0; i < 12; i++) {
        ctx.rotate((Math.PI * 2) / 12);
        ctx.beginPath();
        ctx.moveTo(0, -4);
        ctx.lineTo(190, -13);
        ctx.lineTo(190, 13);
        ctx.lineTo(0, 4);
        ctx.fill();
      }
      ctx.restore();

      ctx.fillStyle = `rgb(${core} / ${0.95 * strength})`;
      ctx.beginPath();
      ctx.arc(cx, cy, 13, 0, Math.PI * 2);
      ctx.fill();
    }

    if (clouds.length > 0) {
      if (spritesTone !== a.cloudTone) {
        sprites = Array.from({ length: SHAPES }, (_, i) => makeSprite(a.cloudTone, i));
        spritesTone = a.cloudTone;
      }
      // Far clouds first, so the near ones pass in front.
      const ordered = [...clouds].sort((p, q) => p.depth - q.depth);
      for (const c of ordered) {
        ctx.globalAlpha = (0.45 + a.cover * 0.4) * (0.55 + c.depth * 0.45);
        ctx.drawImage(sprites[c.shape], c.x, c.y * height, CLOUD_W * c.scale, CLOUD_H * c.scale);
      }
      ctx.globalAlpha = 1;
    }

    if (a.fog > 0) {
      // Three wide, soft banks drifting with the wind (and a little without).
      for (let i = 0; i < 3; i++) {
        const speed = 6 + i * 3 + a.drift * 14;
        const span = width + 600;
        const x = ((((clock * speed + i * 340) % span) + span) % span) - 300;
        const y = height * (0.18 + i * 0.16);
        const r = 220 + i * 60;
        const g = ctx.createRadialGradient(x, y, 0, x, y, r);
        const alpha = 0.16 * a.fog;
        g.addColorStop(0, `rgba(170, 176, 186, ${alpha})`);
        g.addColorStop(1, "rgba(170, 176, 186, 0)");
        ctx.fillStyle = g;
        ctx.fillRect(x - r, y - r, r * 2, r * 2);
      }
    }

    if (a.precip === "rain") {
      const len = 9 + a.intensity * 9;
      const dx = a.drift * 0.45 * len;
      ctx.lineCap = "round";
      ctx.lineWidth = 1;
      for (const d of drops) {
        ctx.strokeStyle = `rgba(160, 190, 220, ${0.18 + d.z * 0.22})`;
        ctx.beginPath();
        ctx.moveTo(d.x, d.y);
        ctx.lineTo(d.x - dx * d.z, d.y - len * d.z);
        ctx.stroke();
      }
    } else if (a.precip === "snow") {
      for (const d of drops) {
        ctx.fillStyle = `rgba(235, 240, 248, ${0.3 + d.z * 0.4})`;
        ctx.beginPath();
        ctx.arc(d.x, d.y, 0.8 + d.z * 1.4, 0, Math.PI * 2);
        ctx.fill();
      }
    }

    if (flash > 0) {
      // The flicker: on, off, on — read from the decay of `flash`.
      const on = flash > 0.22 || (flash > 0.08 && flash < 0.16);
      if (on) {
        ctx.fillStyle = `rgba(210, 220, 255, ${flash * 0.5})`;
        ctx.fillRect(0, 0, width, height);
      }
    }
  }

  function tick(now: number) {
    const dt = Math.min(0.05, (now - last) / 1000);
    last = now;
    step(ambience, dt);
    draw(ambience);
    frame = requestAnimationFrame(tick);
  }

  function stop() {
    if (frame) cancelAnimationFrame(frame);
    frame = 0;
  }

  // Start, stop or redraw. Everything it depends on is read first (an effect
  // only follows what it read before leaving — CLAUDE.md, `$effect`).
  $effect(() => {
    const a = ambience;
    const run = a.animated && shown && !reducedMotion;
    void [width, height, a.top, a.precip, a.intensity, a.stars, a.fog, a.drift];
    untrack(() => {
      if (run) {
        if (!frame) {
          last = performance.now();
          frame = requestAnimationFrame(tick);
        }
        return;
      }
      stop();
      // One still frame: a calm sky, or rain frozen for "reduce motion".
      if (reducedMotion || !a.animated) {
        step(a, 0);
        flash = 0;
      }
      draw(a);
    });
  });

  onMount(() => {
    const motion = window.matchMedia("(prefers-reduced-motion: reduce)");
    reducedMotion = motion.matches;
    const onMotion = () => (reducedMotion = motion.matches);
    motion.addEventListener("change", onMotion);

    let inView = false;
    const refresh = () => (shown = inView && document.visibilityState === "visible");
    const io = new IntersectionObserver((entries) => {
      inView = entries.some((e) => e.isIntersecting);
      refresh();
    });
    io.observe(host);
    document.addEventListener("visibilitychange", refresh);

    const ro = new ResizeObserver(() => {
      // Layout size, in CSS pixels — the backing store is scaled by the device
      // ratio *and* the interface zoom, or the drops would blur at 125 %.
      width = host.clientWidth;
      height = host.clientHeight;
      const scale = window.devicePixelRatio * zoomFactor();
      canvas.width = Math.round(width * scale);
      canvas.height = Math.round(height * scale);
      canvas.getContext("2d")?.setTransform(scale, 0, 0, scale, 0, 0);
    });
    ro.observe(host);

    return () => {
      stop();
      io.disconnect();
      ro.disconnect();
      document.removeEventListener("visibilitychange", refresh);
      motion.removeEventListener("change", onMotion);
    };
  });
</script>

<div
  class="amb"
  bind:this={host}
  aria-hidden="true"
  style:--amb-top={ambience.top}
  style:--amb-horizon={ambience.horizon}
>
  <canvas bind:this={canvas}></canvas>
</div>

<style>
  /* Animated colour stops: a gradient itself does not transition, but two
     registered colours do — moving the hour slider then fades the sky instead
     of jumping. */
  @property --amb-top {
    syntax: "<color>";
    inherits: false;
    initial-value: #0a0a0f;
  }
  @property --amb-horizon {
    syntax: "<color>";
    inherits: false;
    initial-value: #0a0a0f;
  }
  /* Behind everything in the block, and faded into the block's own background
     (`--panel2`) well before the controls of the lower rows: the sky is a
     banner over the top of the block, never a backdrop the eye must read
     through. The opacity keeps the brightest noon sky darker than any text. */
  .amb {
    /* The whole block, time and season included: the sky is the scene the
       settings describe, not a strip above them. It fades a little towards
       the bottom, never out — the horizon colour carries down. */
    position: absolute;
    inset: 0;
    z-index: -1;
    overflow: hidden;
    pointer-events: none;
    /* Raised from 0.42, where a clear noon read as a dull dusk: the tiles and
       fields have opaque grounds, and the loose text its shadow. */
    opacity: 0.62;
    background: linear-gradient(to bottom, var(--amb-top), var(--amb-horizon) 60%, var(--panel2) 130%);
    transition:
      --amb-top 0.6s ease,
      --amb-horizon 0.6s ease;
    -webkit-mask-image: linear-gradient(to bottom, #000 0, #000 45%, rgb(0 0 0 / 0.55));
    mask-image: linear-gradient(to bottom, #000 0, #000 45%, rgb(0 0 0 / 0.55));
  }
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
</style>
