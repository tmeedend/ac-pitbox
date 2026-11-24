<script lang="ts">
  // The picture of a simple weather, by its intent (`weatherIntents.ts`): the
  // tiles of the session screen, and every other place that names a simple
  // weather. An intent without a picture draws nothing.
  let { id, size = 34 }: { id: string; size?: number } = $props();

  const sunRays = Array.from({ length: 8 }, (_, i) => {
    const a = (i * Math.PI) / 4;
    return {
      x1: 19 + Math.cos(a) * 11,
      y1: 19 + Math.sin(a) * 11,
      x2: 19 + Math.cos(a) * 14,
      y2: 19 + Math.sin(a) * 14,
    };
  });
</script>

<svg viewBox="0 0 38 38" width={size} height={size} aria-hidden="true">
  {#if id === "clear"}
    <circle cx="19" cy="19" r="8" fill="none" stroke="var(--yellow)" stroke-width="2" />
    {#each sunRays as r, i (i)}
      <line x1={r.x1} y1={r.y1} x2={r.x2} y2={r.y2} stroke="var(--yellow)" stroke-width="1.6" stroke-linecap="round" />
    {/each}
  {:else if id === "few_clouds"}
    <circle cx="14" cy="14" r="6" fill="none" stroke="var(--yellow)" stroke-width="1.8" />
    <path d="M12 26 a5 5 0 0 1 0-10 a6 6 0 0 1 11 2 a4 4 0 0 1 1 8 z" fill="none" stroke="var(--txt2)" stroke-width="1.8" />
  {:else if id === "overcast"}
    <path d="M11 27 a6 6 0 0 1 0-12 a7 7 0 0 1 13 2 a5 5 0 0 1 1 10 z" fill="none" stroke="var(--muted)" stroke-width="1.8" />
  {:else if id === "fog"}
    <path d="M8 15 h22 M6 20 h26 M9 25 h20 M11 30 h16" fill="none" stroke="var(--muted)" stroke-width="1.8" stroke-linecap="round" />
  {:else if id === "light_rain"}
    <path d="M11 22 a6 6 0 0 1 0-12 a7 7 0 0 1 13 2 a5 5 0 0 1 1 10 z" fill="none" stroke="var(--muted)" stroke-width="1.8" />
    <path d="M14 27 l-1 4 M20 27 l-1 4" stroke="var(--blue)" stroke-width="1.8" stroke-linecap="round" />
  {:else if id === "rain"}
    <path d="M11 20 a6 6 0 0 1 0-12 a7 7 0 0 1 13 2 a5 5 0 0 1 1 10 z" fill="none" stroke="var(--muted)" stroke-width="1.8" />
    <path d="M12 25 l-1.5 6 M18 25 l-1.5 6 M24 25 l-1.5 6" stroke="var(--blue)" stroke-width="1.8" stroke-linecap="round" />
  {:else if id === "storm"}
    <path d="M11 19 a6 6 0 0 1 0-12 a7 7 0 0 1 13 2 a5 5 0 0 1 1 10 z" fill="none" stroke="var(--muted)" stroke-width="1.8" />
    <path d="M18 24 l-5 7 h4 l-2 6 6-8 h-4 z" fill="var(--yellow)" stroke="none" />
  {:else if id === "snow"}
    <path d="M11 18 a6 6 0 0 1 0-12 a7 7 0 0 1 13 2 a5 5 0 0 1 1 10 z" fill="none" stroke="var(--muted)" stroke-width="1.8" />
    <g stroke="var(--blue)" stroke-width="1.6" stroke-linecap="round">
      <line x1="13" y1="24" x2="13" y2="32" /><line x1="9.5" y1="26" x2="16.5" y2="30" /><line x1="16.5" y1="26" x2="9.5" y2="30" />
      <line x1="25" y1="24" x2="25" y2="32" /><line x1="21.5" y1="26" x2="28.5" y2="30" /><line x1="28.5" y1="26" x2="21.5" y2="30" />
    </g>
  {/if}
</svg>

<style>
  svg {
    flex: none;
    display: block;
  }
</style>
