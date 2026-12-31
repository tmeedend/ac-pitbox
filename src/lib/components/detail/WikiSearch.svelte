<script lang="ts">
  // The free search that pairs a mod with an article by hand (WIKI§7.6): the
  // field, the candidates with their short Wikidata description, and the way
  // to unlink. Prefilled with what was searched: one corrects keywords, one
  // does not start over from an empty box.
  import { untrack, type Snippet } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import {
    clearWikiLink,
    searchWikiCandidates,
    setWikiLink,
    type WikiPanel,
    type WikiSuggestion,
  } from "$lib/wiki/wiki";

  interface Props {
    modKey: string;
    panel: WikiPanel;
    /** The pairing changed: an article was picked, or unlinked. */
    onlinked: () => void;
    /** A search found something: Wikipedia is reachable. An empty answer does
     * not say so, a failure looks the same. */
    onanswered?: () => void;
    /** Beside the search button: the way out, where there is one. */
    trailing?: Snippet;
  }
  let { modKey, panel, onlinked, onanswered, trailing }: Props = $props();

  let query = $state(untrack(() => panel.query));
  let results = $state<WikiSuggestion[] | null>(null);
  let busy = $state(false);

  async function runSearch() {
    if (!query.trim()) return;
    busy = true;
    results = await searchWikiCandidates(query);
    busy = false;
    if (results.length) onanswered?.();
  }

  async function choose(entityId: string) {
    busy = true;
    await setWikiLink(modKey, entityId);
    results = null;
    busy = false;
    onlinked();
  }

  async function detach() {
    busy = true;
    await clearWikiLink(modKey);
    results = null;
    busy = false;
    onlinked();
  }
</script>

<div class="search">
  <div class="row">
    <input
      class="input"
      bind:value={query}
      placeholder={t("wiki.searchPlaceholder")}
      onkeydown={(e) => e.key === "Enter" && runSearch()}
    />
    <button class="btn" type="button" onclick={runSearch} disabled={busy}>{t("wiki.searchAction")}</button>
    {@render trailing?.()}
  </div>

  {#if panel.entityId}
    <!-- « Aucun de ceux-ci » (WIKI§7.6). Il manquait ici : depuis un article
         affiché, on ne pouvait que **remplacer** l'appariement, jamais le
         retirer — alors qu'un mod sans article est une réponse valable
         (WIKI§1), et que c'est la seule façon de dire « celui-ci est faux et
         je n'en connais pas de bon ». -->
    <button class="btn link detach" type="button" onclick={detach} disabled={busy}>{t("wiki.detach")}</button>
  {/if}

  {#if busy}
    <p class="muted">{t("wiki.searching")}</p>
  {:else if results && results.length === 0}
    <p class="muted">{t("wiki.noResults")}</p>
  {:else if results}
    <!-- La description courte de Wikidata est ce qui lève l'ambiguïté d'un
         coup d'œil (WIKI§7.6) : « modèle d'automobile Toyota, 1983-1987 » en
         dit plus qu'un score. -->
    <ul class="results">
      {#each results as r (r.entityId)}
        <li>
          <button class="hit" type="button" onclick={() => choose(r.entityId)} disabled={busy}>
            <span class="hit-label">{r.label}</span>
            {#if r.description}<span class="hit-desc">{r.description}</span>{/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .search {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .row {
    display: flex;
    gap: 6px;
  }
  .detach {
    align-self: flex-start;
  }
  .row .input {
    flex: 1;
  }
  .results {
    list-style: none;
    margin: 0;
    padding: 0;
    /* Le seul ascenseur restant du bloc, et il est borné : une liste de dix
       candidats ne doit pas allonger la page de la fiche. */
    max-height: 320px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .hit {
    width: 100%;
    text-align: left;
    background: none;
    border: 1px solid transparent;
    border-radius: 6px;
    padding: 5px 7px;
    cursor: pointer;
    color: inherit;
    font: inherit;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }
  .hit:hover {
    border-color: var(--line);
    background: var(--hover, rgba(255, 255, 255, 0.04));
  }
  .hit-label {
    font-size: 13px;
  }
  .hit-desc {
    font-size: 11px;
    color: var(--muted);
  }
  /* A secondary action: it is there, it does not fight for attention. */
  .btn.link {
    background: none;
    border-color: transparent;
    color: var(--muted);
  }
  .muted {
    margin: 0;
    font-size: 12px;
    color: var(--muted);
  }
</style>
