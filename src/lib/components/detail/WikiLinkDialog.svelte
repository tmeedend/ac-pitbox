<script lang="ts">
  // « Link a Wikipedia article… », from the ⋮ menu of a sheet that has none
  // (WIKI§7.1): why there is none, in a sentence, and the search that pairs one
  // by hand. The way out when the automatic pairing failed, since the tab only
  // exists with an article.
  //
  // None of these states is an error (WIKI§1): a sentence, no alert.
  import Modal from "$lib/components/ui/Modal.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import type { SheetWiki } from "$lib/wiki/sheetWiki.svelte";
  import WikiSearch from "./WikiSearch.svelte";

  interface Props {
    modKey: string;
    wiki: SheetWiki;
    onlinked: () => void;
    onclose: () => void;
  }
  let { modKey, wiki, onlinked, onclose }: Props = $props();

  const explanation = $derived.by(() => {
    const panel = wiki.panel;
    switch (panel?.state) {
      case "ambiguous":
        return t("wiki.stateAmbiguous");
      case "noArticle":
        return t("wiki.stateNoArticle");
      case "offline":
        return t("wiki.stateOffline");
      case "unavailable":
        return t("wiki.stateUnavailable");
      default:
        return panel?.query ? t("wiki.stateNoneFound", { query: panel.query }) : t("wiki.stateNoneFoundPlain");
    }
  });
</script>

<Modal title={t("wiki.linkArticle")} {onclose}>
  {#if wiki.loading || !wiki.panel}
    <p>{t("wiki.searching")}</p>
  {:else}
    <p>{explanation}</p>
    <WikiSearch {modKey} panel={wiki.panel} {onlinked} />
  {/if}
  {#snippet footer()}
    <button class="btn" type="button" onclick={onclose}>{t("common.close")}</button>
  {/snippet}
</Modal>

<style>
  p {
    font-size: 12px;
    color: var(--txt2);
  }
</style>
