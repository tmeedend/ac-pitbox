<script lang="ts">
  // The mod in one line, on the tabs that do not show the scene: which sheet
  // this is (REFONTE§7.1).
  import type { ModDetail } from "$lib/library/library";
  import { countryLabel, flagFor } from "$lib/flags.svelte";
  import { t } from "$lib/i18n/index.svelte";

  let { detail: d }: { detail: ModDetail } = $props();

  const flag = $derived(flagFor(d.country));
  const from = $derived(
    [d.year, d.author ? t("detail.byAuthor", { author: d.author }) : null].filter(Boolean).join(", "),
  );
</script>

<div class="line">
  {#if flag}<img src={flag} alt="" title={d.country ? countryLabel(d.country) : undefined} />{/if}
  <h1>{d.display_name ?? d.id_interne}</h1>
  {#if from}<span>{from}</span>{/if}
</div>

<style>
  .line {
    display: flex;
    align-items: baseline;
    gap: 12px;
    padding: 20px 32px 4px;
  }
  img {
    width: 27px;
    height: 18px;
    object-fit: contain;
    align-self: center;
  }
  h1 {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 20px;
    line-height: 1.3;
  }
  span {
    flex: none;
    color: var(--muted);
    font-size: 13px;
  }
</style>
