<script lang="ts">
  // The ambience behind the Conditions block (SESSION§3.3): a sky gradient in
  // CSS, and a small canvas for what moves — sun, clouds, rain, snow, fog,
  // lightning. It only paints what `ambienceOf` decided; it reads nothing of
  // the session. What a scene looks like is `ambienceCanvas.ts`; this
  // component owns when it is drawn.
  //
  // Sober by construction:
  // - a still scene (a clear night) draws one frame and stops — no
  //   `requestAnimationFrame` runs at all;
  // - the loop stops as soon as the block leaves the screen (another screen,
  //   scrolled away) or the window is hidden, and resumes on return;
  // - "reduce motion", or animations turned off in Settings, get the same
  //   picture, frozen.
  // Purely decorative: `aria-hidden`, no pointer events, behind the content.
  import { onMount, untrack } from "svelte";

  import type { Ambience } from "$lib/weather/ambience";
  import { SceneLayer, drawSun, type Region } from "$lib/weather/ambienceCanvas";
  import { zoomFactor } from "$lib/shell/zoom.svelte";
  import { peekUiPref } from "$lib/uiPrefs.svelte";
  import { StorageKey } from "$lib/storage";

  let { ambience }: { ambience: Ambience } = $props();

  let host: HTMLDivElement;
  let canvas: HTMLCanvasElement;
  let width = $state(0);
  let height = $state(0);
  /** On screen and in a visible window. */
  let shown = $state(false);
  let systemReducedMotion = $state(false);
  // Settings › General can stop the animation too (SESSION§3.3). A derived,
  // not a read inside the effect: `peekUiPref` reads a cache every pref write
  // replaces, and only a change of *this* value should re-run the effect.
  const animationsOff = $derived(peekUiPref(StorageKey.weatherAnimations) === "0");
  const reducedMotion = $derived(systemReducedMotion || animationsOff);

  const layer = new SceneLayer();
  let clock = 0;
  let frame = 0;
  let last = 0;

  function region(): Region {
    return { x: 0, w: width, h: height };
  }

  function draw(a: Ambience) {
    const ctx = canvas?.getContext("2d");
    if (!ctx || !width || !height) return;
    ctx.clearRect(0, 0, width, height);
    const r = region();
    layer.drawBack(ctx, a, r);
    drawSun(ctx, a, width, height, clock);
    layer.drawFront(ctx, a, r);
  }

  function tick(now: number) {
    const dt = Math.min(0.05, (now - last) / 1000);
    last = now;
    clock += dt;
    layer.step(ambience, region(), dt);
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
      if (reducedMotion || !a.animated) layer.step(a, region(), 0);
      draw(a);
    });
  });

  onMount(() => {
    const motion = window.matchMedia("(prefers-reduced-motion: reduce)");
    systemReducedMotion = motion.matches;
    const onMotion = () => (systemReducedMotion = motion.matches);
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
