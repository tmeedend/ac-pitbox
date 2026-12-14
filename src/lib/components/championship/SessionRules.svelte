<script lang="ts">
  // What a session's rules say, under it on the round page (DISC§7.5): what
  // counts, what it pays, what Pit Box judges in it. Nothing for a practice.
  import { i18n, t } from "$lib/i18n/index.svelte";
  import type { SessionRules } from "$lib/championship/championship";
  import { localParams, ruleLines } from "$lib/championship/sessionRules";

  let { rules }: { rules: SessionRules | undefined } = $props();

  const lines = $derived(ruleLines(rules));

  const text = (key: string, params?: Record<string, number>) => t(key, localParams(params, i18n.locale));
</script>

{#if lines.length > 0}
  <ul class="rules">
    {#each lines as l (l.key)}<li>{text(l.key, l.params)}</li>{/each}
  </ul>
{/if}

<style>
  .rules {
    margin: 2px 0 0;
    padding: 4px 0 0;
    list-style: none;
    border-top: 1px solid var(--line);
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 11px;
    line-height: 1.35;
    color: var(--muted);
  }
</style>
