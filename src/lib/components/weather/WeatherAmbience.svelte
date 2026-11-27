<script lang="ts">
  // The ambience behind the Conditions block (SESSION§3.3): a sky gradient in
  // CSS, and a small canvas for what moves — rain, snow, fog, lightning. It
  // only paints what `ambienceOf` decided; it reads nothing of the session.
  //
  // Sober by construction:
  // - a calm scene (sun, clouds, a clear night) draws one frame and stops —
  //   no `requestAnimationFrame` runs at all;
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

  // Fixed stars: the same sky each time, not a new one per frame or per visit.
  const STARS = Array.from({ length: 46 }, (_, i) => {
    const r = (n: number) => {
      const x = Math.sin(i * 12.9898 + n * 78.233) * 43758.5453;
      return x - Math.floor(x);
    };
    return { x: r(1), y: r(2) * 0.55, a: 0.25 + r(3) * 0.55, s: r(4) < 0.15 ? 1.4 : 0.9 };
  });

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
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    /* The banner's height, not the block's: no drop is computed, let alone
       drawn, where the fade has already hidden it. */
    height: min(100%, 360px);
    z-index: -1;
    overflow: hidden;
    pointer-events: none;
    opacity: 0.42;
    background: linear-gradient(to bottom, var(--amb-top), var(--amb-horizon) 50%, var(--panel2));
    transition:
      --amb-top 0.6s ease,
      --amb-horizon 0.6s ease;
    -webkit-mask-image: linear-gradient(to bottom, #000 0, #000 55%, transparent);
    mask-image: linear-gradient(to bottom, #000 0, #000 55%, transparent);
  }
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
</style>
