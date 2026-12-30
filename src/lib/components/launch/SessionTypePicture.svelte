<script lang="ts">
  // The picture of a session type, whole, in a 16:9 box that keeps its height
  // whether the image exists or not. Without one: the mat of the library's
  // cards and a line icon, never an empty frame.
  import type { SessionType } from "$lib/launch/launch";
  import { sessionTypeImage } from "$lib/launch/sessionTypeImages";

  let { type }: { type: SessionType } = $props();
  const image = $derived(sessionTypeImage(type));
</script>

<span class="picture">
  {#if image}
    <img src={image} alt="" />
  {:else}
    <svg viewBox="0 0 20 20" aria-hidden="true">
      {#if type === "practice"}
        <!-- A steering wheel: driving, and nothing else. -->
        <circle cx="10" cy="10" r="7.4" />
        <circle cx="10" cy="10" r="1.9" />
        <path d="M2.7 9.2 8.1 10M17.3 9.2 11.9 10M10 11.9v5.5" />
      {:else if type === "hotlap"}
        <!-- A stopwatch: one lap against the clock. -->
        <circle cx="10" cy="11.4" r="6.2" />
        <path d="M10 5.2V2.6M7.8 2.6h4.4M10 11.4l2.6-2.6M15 5.6l1.2 1.2" />
      {:else if type === "race"}
        <!-- The chequered flag. -->
        <path d="M4.5 17.5V2.8M4.5 3.3h11.5v8.4H4.5M8.3 3.3v8.4M12.2 3.3v8.4M4.5 7.5h11.5" />
      {:else}
        <!-- A circuit: the track, open. -->
        <rect x="2" y="4.6" width="16" height="10.8" rx="5.4" />
        <rect x="5.4" y="8" width="9.2" height="4" rx="2" />
        <path d="M10 12v3.4" />
      {/if}
    </svg>
  {/if}
</span>

<style>
  .picture {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    aspect-ratio: 16 / 9;
    overflow: hidden;
    border: 1px solid var(--mat-line);
    background: radial-gradient(ellipse at 50% 44%, var(--mat-hi) 0%, var(--mat-lo) 76%);
  }
  img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  svg {
    height: 42%;
    fill: none;
    stroke: var(--muted);
    /* The same stroke on a card and in the column, whose sizes are far apart. */
    stroke-width: 1.8px;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  svg > * {
    vector-effect: non-scaling-stroke;
  }
</style>
