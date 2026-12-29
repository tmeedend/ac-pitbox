<script lang="ts">
  // One of the round screen's three blocks (CHAMP§14.3): what it is in a few
  // lines, and its settings in place of them once « Modifier » is pressed —
  // on the whole width, above the two others.
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n/index.svelte";

  let {
    title,
    note = null,
    rows,
    readOnly = false,
    children,
    alert,
  }: {
    title: string;
    note?: string | null;
    /** What it says closed: a label and its value. */
    rows: [string, string][];
    /** Its settings show without changing. */
    readOnly?: boolean;
    /** Its settings. */
    children: Snippet;
    /** Under the lines: what the player must know without opening it. */
    alert?: Snippet;
  } = $props();

  let open = $state(false);
</script>

<section class="blk" class:open>
  <div class="blk-h">
    <span class="blk-t">{title}</span>
    <span class="right">
      {#if note}<span class="blk-n">{note}</span>{/if}
      <button class="edit" type="button" aria-expanded={open} onclick={() => (open = !open)}>
        {t(open ? "championship.round.done" : readOnly ? "championship.round.see" : "championship.round.edit")}
      </button>
    </span>
  </div>
  {#if open}
    {@render children()}
  {:else}
    <div class="blk-b">
      <dl>
        {#each rows as [label, value] (label)}
          <dt>{label}</dt>
          <dd>{value}</dd>
        {/each}
      </dl>
      {@render alert?.()}
    </div>
  {/if}
</section>

<style>
  .blk {
    flex: 1 1 280px;
    min-width: 0;
  }
  .blk.open {
    flex-basis: 100%;
    order: -1;
  }
  .right {
    display: flex;
    align-items: baseline;
    gap: 12px;
  }
  .edit {
    background: none;
    border: none;
    padding: 0;
    font-size: 12px;
    color: var(--txt2);
    text-decoration: underline;
    cursor: pointer;
  }
  dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 6px 14px;
    margin: 0;
    font-size: 12px;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
    color: var(--txt);
    text-align: right;
  }
</style>
