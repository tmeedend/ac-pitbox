<script lang="ts">
  // A driver's category (CHAMP§7.3): a small badge wherever a driver appears,
  // its meaning and AI band in the tooltip.
  import type { DriverCategory } from "$lib/championship/championship";
  import { categoryHint, categoryName } from "$lib/championship/labels";

  let { category }: { category: DriverCategory | undefined } = $props();
</script>

{#if category}
  <span class="cat mono cat-{category.id}" title={categoryHint(category)}>{categoryName(category)}</span>
{/if}

<style>
  .cat {
    display: inline-block;
    font-size: 9px;
    letter-spacing: 1px;
    text-transform: uppercase;
    padding: 1px 5px;
    border: 1px solid var(--line);
    color: var(--muted);
    white-space: nowrap;
    vertical-align: middle;
  }
  .cat-pro {
    color: var(--txt);
    border-color: var(--txt2);
  }
  .cat-gold {
    color: var(--yellow);
    border-color: var(--yellow);
  }
</style>
