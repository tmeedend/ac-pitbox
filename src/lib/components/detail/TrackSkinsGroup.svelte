<script lang="ts">
  // The skins of a track (§8), a group of its band (REFONTE§7.2): a switch
  // each, several can be on at once. Nothing at all for a track without any;
  // the first ones when there are many, then a window with them all.
  //
  // The page owns the list and the toggle (`SheetTrackSkins`): it reloads them
  // when the library changes, which this group, unmounted on every tab switch,
  // could not do.
  import type { SubModRow } from "$lib/inventory/submods";
  import type { SheetTrackSkins } from "$lib/detail/sheetTrackSkins.svelte";
  import Modal from "$lib/components/ui/Modal.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import BandGroup from "./BandGroup.svelte";

  let { skins }: { skins: SheetTrackSkins } = $props();

  /** As many lines as the other groups have. */
  const SHOWN = 4;
  const active = $derived(new Set(skins.active));
  let open = $state(false);
</script>

{#snippet list(items: SubModRow[])}
  <ul>
    {#each items as sk (sk.id)}
      {@const on = active.has(sk.name)}
      {@const freed = sk.content_state === "skeleton"}
      <li class:off={!on} title={freed ? t("showcase.explainAddon") : on ? t("detail.trackSkinActiveOn") : t("detail.trackSkinActiveOff")}>
        <Switch {on} label={sk.name} disabled={skins.busy || freed} onclick={() => skins.toggle(sk.name)} />
        <span class="name">{sk.name}</span>
        {#if freed}<span class="freed">{t("showcase.state")}</span>{/if}
        {#if sk.source_archive}<span class="src mono" title={sk.source_archive}>{sk.source_archive}</span>{/if}
      </li>
    {/each}
  </ul>
{/snippet}

{#if skins.list.length}
  <BandGroup title={t("detail.trackSkinsLabelPlain")}>
    {@render list(skins.list.slice(0, SHOWN))}
    {#if skins.list.length > SHOWN}
      <button class="all" type="button" onclick={() => (open = true)}
        >{t("detail.seeAll", { count: skins.list.length })}</button
      >
    {/if}
  </BandGroup>
{/if}

{#if open}
  <Modal title={t("detail.trackSkinsLabelPlain")} width="560px" trapFocus onclose={() => (open = false)}>
    {@render list(skins.list)}
    {#snippet footer()}
      <button class="btn" type="button" onclick={() => (open = false)}>{t("common.close")}</button>
    {/snippet}
  </Modal>
{/if}

<style>
  ul {
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 13px;
  }
  li.off .name {
    color: var(--muted);
  }
  .name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .freed {
    flex: none;
    font-size: 11px;
    color: var(--muted);
  }
  .src {
    max-width: 180px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 10px;
    color: var(--muted2);
  }
  .all {
    margin-top: 8px;
    padding: 0;
    background: none;
    color: var(--txt2);
    font-size: 12px;
    text-decoration: underline;
  }
  .all:hover {
    color: var(--txt);
  }
</style>
