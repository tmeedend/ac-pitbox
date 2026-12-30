<script lang="ts">
  // Why a mod shows in the library and in the game, and that it takes up its
  // space once (§2): several users read the two folders as two copies. Said
  // where the link type is chosen, and folded in Files › Game folder.
  import { t } from "$lib/i18n/index.svelte";

  let { folded = false }: { folded?: boolean } = $props();
</script>

{#snippet text()}
  <p><strong>{t("settings.twoFoldersOnce")}</strong> {t("settings.twoFoldersHow")}</p>
  <p>{t("settings.twoFoldersWhy")}</p>
{/snippet}

{#if folded}
  <details class="note">
    <summary>{t("settings.twoFoldersTitle")}</summary>
    {@render text()}
  </details>
{:else}
  <div class="note boxed">
    <div class="title">{t("settings.twoFoldersTitle")}</div>
    {@render text()}
  </div>
{/if}

<style>
  .note {
    max-width: 75ch;
    font-size: 12px;
    line-height: 1.5;
    color: var(--txt2);
  }
  .boxed {
    margin: 4px 0 8px;
    padding: 10px 12px;
    background: var(--panel2);
    border: 1px solid var(--line);
  }
  .title {
    color: var(--txt);
    font-weight: 600;
  }
  summary {
    cursor: pointer;
    color: var(--blue);
  }
  p {
    margin: 6px 0 0;
  }
  strong {
    color: var(--txt);
    font-weight: 700;
  }
</style>
