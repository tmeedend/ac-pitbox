<script lang="ts">
  // What can be done with the mod's files, at the head of the Installation tab
  // (REFONTE§7.1): each gesture with what it does, then what one risks by
  // touching the folders by hand. These were a ⋮ menu, which had no room to
  // say either.
  import type { ModDetail } from "$lib/library/library";
  import type { DetailActions } from "$lib/detail/actions.svelte";
  import { openContentExport } from "$lib/share/pending.svelte";
  import { t } from "$lib/i18n/index.svelte";

  let { detail: d, actions }: { detail: ModDetail; actions: DetailActions } = $props();

  /** In Pit Box's hands, and with its files: a mod in the showcase only gets
   * them back, from its banner (ESPACE§6). */
  const managed = $derived(!d.is_stock && !d.showcase);
</script>

{#snippet row(label: string, what: string, onclick: () => void, disabled = false)}
  <div class="row">
    <button class="btn" type="button" {onclick} {disabled}>{label}</button>
    <p>{what}</p>
  </div>
{/snippet}

<section class="blk">
  <header class="blk-h"><span class="blk-t">{t("detail.filesTitle")}</span></header>
  <div class="blk-b">
    {#if managed}
      {#if d.active}
        {@render row(t("common.deactivate"), t("detail.deactivateWhat"), () => void actions.deactivate(), actions.busy)}
      {:else}
        {@render row(t("common.activate"), t("detail.activateWhat"), () => void actions.activate(), actions.busy)}
      {/if}
      {@render row(t("share.export"), t("detail.exportWhat"), () => openContentExport("MOD", d.id_interne))}
    {/if}
    {@render row(t("detail.showInGameFolder"), t("detail.showInGameFolderWhat"), () => actions.showInGameFolder())}
    {@render row(
      t("detail.openFolder"),
      d.is_stock ? t("detail.openFolderGameWhat") : t("detail.openFolderWhat"),
      () => void actions.openFolder(),
    )}
    {#if managed && actions.keptArchive}
      {@render row(
        actions.reinstallBusy ? t("detail.reinstalling") : t("detail.reinstallFromArchive"),
        t("detail.reinstallWhat"),
        () => void actions.reinstall(),
        actions.reinstallBusy,
      )}
    {/if}
    <!-- Not for a mod installed outside Pit Box: its folder is the player's to
         remove, as its origin card says. -->
    {#if !d.is_unmanaged}
      <div class="warnbox">
        <strong>{t("detail.byHandTitle")}</strong>
        <p>{d.is_stock ? t("detail.byHandGame") : t("detail.byHandMod")}</p>
      </div>
    {/if}
  </div>
</section>

<style>
  .row {
    display: grid;
    grid-template-columns: 210px 1fr;
    align-items: center;
    gap: 14px;
    padding: 6px 0;
  }
  p {
    margin: 0;
    color: var(--muted);
    font-size: 12px;
    line-height: 1.5;
  }
  .warnbox {
    margin-top: 10px;
  }
  .warnbox p {
    margin-top: 4px;
    color: inherit;
  }
  @container detail (max-width: 900px) {
    .row {
      grid-template-columns: 1fr;
      gap: 4px;
    }
    .row .btn {
      justify-self: start;
    }
  }
</style>
