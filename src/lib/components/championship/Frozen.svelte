<script lang="ts">
  // A control the season's time fixes (CHAMP§3.2): it stays shown, disabled
  // by its caller, with its reason on hover — never hidden. Without a reason,
  // just the control.
  import type { Snippet } from "svelte";
  import Tooltip from "$lib/components/ui/Tooltip.svelte";

  let { reason, children }: { reason: string | null; children: Snippet } = $props();
</script>

{#if reason}
  <Tooltip text={reason} align="left">{@render children()}</Tooltip>
{:else}
  {@render children()}
{/if}
