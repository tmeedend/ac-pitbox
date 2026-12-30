<script lang="ts">
  // A control the season's time fixes (CHAMP§3.2): it stays shown, disabled
  // by its caller, with its reason on hover — never hidden. Without a reason,
  // just the control.
  import type { Snippet } from "svelte";
  import Tooltip from "$lib/components/ui/Tooltip.svelte";

  let {
    reason,
    fill = false,
    align = "left",
    children,
  }: {
    reason: string | null;
    /** The control takes the whole width it is given. */
    fill?: boolean;
    /** `"right"` for a control against the right edge: the bubble grows inwards. */
    align?: "left" | "right";
    children: Snippet;
  } = $props();
</script>

{#if reason}
  <span class="frozen"><Tooltip text={reason} {align} {fill}>{@render children()}</Tooltip></span>
{:else}
  {@render children()}
{/if}

<style>
  /* `.input` has no disabled look of its own: a frozen select read exactly
     like a live one. Same dimming as `.btn:disabled`, here only. */
  .frozen {
    display: contents;
  }
  .frozen :global(:is(select, input):disabled) {
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
