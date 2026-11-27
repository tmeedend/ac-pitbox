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
  // Several scenes can stand side by side — the slots of a plan, each its own
  // column of sky, clouds and rain; a single weather is one scene.
  // Purely decorative: `aria-hidden`, no pointer events, behind the content.
  import { onMount, untrack } from "svelte";

  import type { Ambience, AmbienceScene as Scene } from "$lib/weather/ambience";
  import { SceneLayer, drawMoon, drawSun, type Region } from "$lib/weather/ambienceCanvas";
  import { zoomFactor } from "$lib/shell/zoom.svelte";
  import { peekUiPref } from "$lib/uiPrefs.svelte";
  import { StorageKey } from "$lib/storage";

  let { scenes }: { scenes: Scene[] } = $props();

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

  /** One layer per scene, kept across redraws so particles keep moving. */
  let layers: SceneLayer[] = [];
  let clock = 0;
  let frame = 0;
  let last = 0;

  function regionOf(s: Scene): Region {
    return { x: s.from * width, w: (s.to - s.from) * width, h: height };
  }

  function syncLayers(list: Scene[]) {
    while (layers.length < list.length) layers.push(new SceneLayer());
    if (layers.length > list.length) layers.length = list.length;
  }

  /** One sun and one moon for the whole banner, where the first scene — the
   * start of the session — puts them, each shining as much as the sky of the
   * slot it stands in lets it. */
  function skyOf(list: Scene[]): Ambience | null {
    const first = list[0]?.ambience;
    if (!first) return null;
    const under = (x: number) => list.find((s) => x >= s.from && x < s.to)?.ambience ?? first;
    const sunUnder = first.sunDisc ? under(first.sunDisc.x).sunDisc : null;
    const moonUnder = first.moon ? under(first.moon.x).moon : null;
    return {
      ...first,
      sunDisc: first.sunDisc && sunUnder ? { ...first.sunDisc, strength: sunUnder.strength } : null,
      moon: first.moon && moonUnder ? { ...first.moon, strength: moonUnder.strength } : null,
    };
  }

  function clipped(ctx: CanvasRenderingContext2D, r: Region, paint: () => void) {
    ctx.save();
    ctx.beginPath();
    ctx.rect(r.x, 0, r.w, r.h);
    ctx.clip();
    paint();
    ctx.restore();
  }

  function draw(list: Scene[]) {
    const ctx = canvas?.getContext("2d");
    if (!ctx || !width || !height) return;
    ctx.clearRect(0, 0, width, height);
    list.forEach((s, i) => clipped(ctx, regionOf(s), () => layers[i].drawBack(ctx, s.ambience, regionOf(s))));
    const sky = skyOf(list);
    if (sky) {
      drawMoon(ctx, sky, width, height);
      drawSun(ctx, sky, width, height, clock);
    }
    list.forEach((s, i) => clipped(ctx, regionOf(s), () => layers[i].drawFront(ctx, s.ambience, regionOf(s))));
    // Where one slot gives way to the next: a hairline, so the cut between
    // two skies reads as a boundary and not as a glitch.
    ctx.fillStyle = "rgb(255 255 255 / 0.1)";
    for (const s of list.slice(1)) ctx.fillRect(Math.round(s.from * width), 0, 1, height);
  }

  function step(list: Scene[], dt: number) {
    syncLayers(list);
    list.forEach((s, i) => layers[i].step(s.ambience, regionOf(s), dt));
  }

  function tick(now: number) {
    const dt = Math.min(0.05, (now - last) / 1000);
    last = now;
    clock += dt;
    step(scenes, dt);
    draw(scenes);
    frame = requestAnimationFrame(tick);
  }

  function stop() {
    if (frame) cancelAnimationFrame(frame);
    frame = 0;
  }

  // Start, stop or redraw. Everything it depends on is read first (an effect
  // only follows what it read before leaving — CLAUDE.md, `$effect`).
  $effect(() => {
    const list = scenes;
    const animated = list.some((s) => s.ambience.animated);
    const run = animated && shown && !reducedMotion;
    void [width, height];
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
      step(list, 0);
      draw(list);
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
  style:--amb-top={scenes[0]?.ambience.top}
  style:--amb-horizon={scenes[0]?.ambience.horizon}
>
  <!-- Beyond one scene, a column of sky per slot over the first one. -->
  {#if scenes.length > 1}
    {#each scenes as s, i (i)}
      <div
        class="col"
        style:left="{s.from * 100}%"
        style:width="{(s.to - s.from) * 100}%"
        style:--amb-top={s.ambience.top}
        style:--amb-horizon={s.ambience.horizon}
      ></div>
    {/each}
  {/if}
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
  /* A slot's sky: the same gradient as the banner's, its own colours. Sharp
     sides — the canvas draws the hairline between two slots. */
  .col {
    position: absolute;
    top: 0;
    bottom: 0;
    background: linear-gradient(to bottom, var(--amb-top), var(--amb-horizon) 60%, var(--panel2) 130%);
    transition:
      --amb-top 0.6s ease,
      --amb-horizon 0.6s ease;
  }
</style>
