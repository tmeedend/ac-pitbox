<script lang="ts">
  // What a session's rules say, under it on the round page (DISC§7.5): what
  // counts, what it pays, what Pit Box judges in it. Nothing for a practice.
  // A race says the first — what it pays — and folds the rest.
  import { i18n, t } from "$lib/i18n/index.svelte";
  import type { SessionRules } from "$lib/championship/championship";
  import { localParams, ruleLines } from "$lib/championship/sessionRules";

  let { rules, fold = false }: { rules: SessionRules | undefined; fold?: boolean } = $props();

  const lines = $derived(ruleLines(rules));
  /** Two lines or fewer have nothing to fold. */
  const folds = $derived(fold && lines.length > 2);
  let open = $state(false);

  const text = (key: string, params?: Record<string, number>) => t(key, localParams(params, i18n.locale));
</script>

{#if lines.length > 0}
  <ul class="rules">
    {#each folds && !open ? lines.slice(0, 1) : lines as l (l.key)}<li>{text(l.key, l.params)}</li>{/each}
  </ul>
{/if}
{#if folds}
  <button class="all" type="button" aria-expanded={open} onclick={() => (open = !open)}>
    {t("championship.agenda.allRules", { n: lines.length })} <span aria-hidden="true">{open ? "▴" : "▾"}</span>
  </button>
{/if}

<style>
  .rules {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 11px;
    line-height: 1.35;
    color: var(--muted);
  }
  .all {
    align-self: flex-start;
    padding: 0;
    background: none;
    border: none;
    font-size: 11px;
    color: var(--txt2);
    text-decoration: underline;
    text-shadow: inherit;
    cursor: pointer;
  }
</style>
