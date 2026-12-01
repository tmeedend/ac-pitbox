<script lang="ts">
  // "The mod changed under your correction" on the fiche (§6.6): one line per
  // field, with what was corrected, what the mod said then and what it says
  // now, and the two answers. A strip with the fiche's other notices (the
  // update, the showcase), on every tab: whoever opens the fiche should see
  // it, whatever tab they land on — the corrected field may be on another.
  import { t } from "$lib/i18n/index.svelte";
  import {
    correctionFieldLabel,
    correctionValue,
    correctionsOf,
    settle,
  } from "$lib/detail/correctionsState.svelte";
  import type { Review } from "$lib/detail/corrections";

  const { id }: { id: string } = $props();

  const list = $derived(correctionsOf(id));
  let busy = $state<string | null>(null);
  let error = $state<string | null>(null);

  async function answer(r: Review, keep: boolean) {
    busy = r.field;
    error = await settle(r, keep);
    busy = null;
  }
</script>

{#if list.length}
  <div class="corr warnbox">
    <div class="head">{t("corrections.title")}</div>
    {#each list as r (r.field)}
      <div class="line">
        <span class="field">{correctionFieldLabel(r.field)}</span>
        <span class="vals">
          <span class="mine">{t("corrections.yours", { value: correctionValue(r.field, r.user) })}</span>
          <span class="mod">
            {t("corrections.modNow", { value: correctionValue(r.field, r.now) })}
            <span class="was">{t("corrections.modWas", { value: correctionValue(r.field, r.was) })}</span>
          </span>
        </span>
        <span class="acts">
          <button class="btn btn-ghost" type="button" disabled={busy !== null} onclick={() => void answer(r, true)}>
            {t("corrections.keep")}
          </button>
          <button class="btn" type="button" disabled={busy !== null} onclick={() => void answer(r, false)}>
            {t("corrections.take")}
          </button>
        </span>
      </div>
    {/each}
    {#if error}<div class="errbox">{error}</div>{/if}
  </div>
{/if}

<style>
  .corr {
    margin: 10px 18px 0;
    padding: 8px 10px;
    font-size: 11.5px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .head {
    font-weight: 600;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }
  .field {
    min-width: 90px;
    font-weight: 600;
  }
  .vals {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    color: var(--txt2);
  }
  .was {
    color: var(--muted);
    margin-left: 6px;
  }
  .acts {
    display: flex;
    gap: 6px;
  }
</style>
