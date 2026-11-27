<script lang="ts">
  // The YouTube mini-player (§16.11): the video, its title, and ✕ — which
  // stops the music. Nothing else: the player's own controls serve the user,
  // and the engine drives the rest (`youtubePlayer.svelte.ts`).
  //
  // **Shown for exactly as long as YouTube plays**, and never hidden then:
  // YouTube's terms allow the embedded player only visible, at least 200×200.
  // It cannot fold, unlike the other toasts.
  //
  // **Its own floating card, outside the stack** (`ShellToasts`): it covered
  // what lay under its corner, so it is moved by its header. Moving it within
  // the stack would mean moving the iframe to another parent, and a moved
  // iframe reloads — the video starts over. In its corner, the stack rises
  // above it (`stackLift`); dropped near an edge, it sticks to it; dropped
  // back in its corner, or double-clicked, it is in its place again.
  import Toast from "./Toast.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { zoomFactor } from "$lib/shell/zoom.svelte";
  import { attachHost, closeYoutube, youtube } from "$lib/music/youtubePlayer.svelte";
  import { clampBox, placeAfterDrop, placeStyle, type Box } from "$lib/music/miniPlayerPlace";
  import { miniPlayerPlace, setMiniPlayerHeight, setMiniPlayerPlace } from "$lib/music/miniPlayer.svelte";

  /** Hands the player's place over, and takes it back when the card goes. */
  function playerHost(el: HTMLElement) {
    attachHost(el);
    return { destroy: () => attachHost(null) };
  }

  let card = $state<HTMLDivElement | null>(null);
  let height = $state(0);
  $effect(() => setMiniPlayerHeight(height));

  /** A drag under way: where it started, in CSS px (window pixels divided by
   * the zoom — never written to a style as they come, CLAUDE.md). */
  let drag = $state<{ x: number; y: number; from: Box } | null>(null);
  /** Where the card is while dragged. */
  let live = $state<Box | null>(null);

  function viewport() {
    const z = zoomFactor();
    return { vw: window.innerWidth / z, vh: window.innerHeight / z };
  }

  function down(e: PointerEvent) {
    // The ✕ is in the header too: a click on it is no drag.
    if (e.button !== 0 || (e.target as Element).closest("button") || !card) return;
    const z = zoomFactor();
    const r = card.getBoundingClientRect();
    const from = { left: r.left / z, top: r.top / z, width: r.width / z, height: r.height / z };
    drag = { x: e.clientX, y: e.clientY, from };
    live = from;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    e.preventDefault();
  }

  function move(e: PointerEvent) {
    if (!drag) return;
    const z = zoomFactor();
    const { vw, vh } = viewport();
    live = clampBox(
      { ...drag.from, left: drag.from.left + (e.clientX - drag.x) / z, top: drag.from.top + (e.clientY - drag.y) / z },
      vw,
      vh,
    );
  }

  function up() {
    if (!drag || !live) return;
    const moved = Math.abs(live.left - drag.from.left) + Math.abs(live.top - drag.from.top) > 3;
    if (moved) {
      const { vw, vh } = viewport();
      setMiniPlayerPlace(placeAfterDrop(live, vw, vh));
    }
    drag = null;
    live = null;
  }

  const style = $derived.by(() => {
    if (live) return `left: ${live.left}px; top: ${live.top}px;`;
    const place = miniPlayerPlace();
    return place ? placeStyle(place) : "";
  });
</script>

{#if youtube.active}
  <div
    class="mini"
    class:dragging={drag != null}
    class:docked={!live && !miniPlayerPlace()}
    {style}
    bind:this={card}
    bind:clientHeight={height}
  >
    <Toast
      title={youtube.title || t("music.youtube.player")}
      icon="▶"
      truncate
      onclose={closeYoutube}
      closeLabel={t("music.youtube.stop")}
      head={{
        class: "grab",
        title: t("music.youtube.moveHint"),
        onpointerdown: down,
        onpointermove: move,
        onpointerup: up,
        onpointercancel: up,
        ondblclick: (e) => {
          if (!(e.target as Element).closest("button")) setMiniPlayerPlace(null);
        },
      }}
    >
      <div class="player" use:playerHost></div>
      {#if youtube.unavailable}<p class="unavailable">{t("music.youtube.unavailable")}</p>{/if}
    </Toast>
  </div>
{/if}

<style>
  /* Its own card above the screens, like the stack (z-index of `ToastStack`). */
  .mini {
    position: fixed;
    z-index: 80;
  }
  /* Its place in the corner, where the stack's column ends. */
  .mini.docked {
    right: 22px;
    bottom: 22px;
  }
  .mini :global(.grab) {
    cursor: grab;
    user-select: none;
  }
  .mini.dragging :global(.grab) {
    cursor: grabbing;
  }
  /* The iframe would swallow the pointer as it passes over it. */
  .mini.dragging .player {
    pointer-events: none;
  }
  /* 16:9 within the toast's 380 px; the minimum YouTube allows is 200×200. */
  .player {
    width: 356px;
    height: 200px;
    background: #000;
  }
  .unavailable {
    margin: 8px 0 0;
    font-size: 11px;
    color: var(--yellow);
  }
</style>
