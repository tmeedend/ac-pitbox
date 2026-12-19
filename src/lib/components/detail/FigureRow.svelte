<script lang="ts">
  // The key figures row under the scene (REFONTE§7.2): one line of values in
  // mono, larger than the body, each under its label. Shared by the car's and
  // the track's figures, which put their own cells in it: `.lbl-key` for the
  // label, `.fig-v` for the value, `.fig-v.absent` for a value nobody knows —
  // greyed, never left out, so the row keeps the same shape from one mod to
  // the next.
  import type { Snippet } from "svelte";

  let { children }: { children: Snippet } = $props();
</script>

<div class="fig-row">{@render children()}</div>

<style>
  .fig-row {
    display: flex;
    flex-wrap: wrap;
    gap: 10px 44px;
    padding: 12px 32px 20px;
  }
  /* `:global`: the cells are the caller's markup. */
  .fig-row > :global(*) {
    min-width: 0;
  }
  .fig-row :global(.lbl-key) {
    text-transform: uppercase;
    margin-bottom: 4px;
  }
  .fig-row :global(.fig-v) {
    font-family: var(--mono);
    font-size: 20px;
    color: var(--txt);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .fig-row :global(.fig-v small) {
    font-size: 11px;
    color: var(--muted);
    margin-left: 3px;
  }
  .fig-row :global(.fig-v.absent) {
    color: var(--faint);
  }
</style>
