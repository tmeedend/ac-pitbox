<script lang="ts">
  // What the season lacks from the library, in one place (CHAMP§5.2): each
  // missing track, layout, car and livery once, with how much of the season
  // needs it, and a web search for it — the archive found is dropped on Pit
  // Box like any other, and the season finds it at the next reading.
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { t } from "$lib/i18n/index.svelte";
  import { webSearchUrl } from "$lib/online/outside";
  import type { ChampionshipIssue } from "$lib/championship/championship";
  import { hasMissing, missingContent, type Missing } from "$lib/championship/missing";

  let { issues }: { issues: ChampionshipIssue[] } = $props();

  const m = $derived(missingContent(issues));
  /** A few lines, then the rest behind a click: a season of another era can
   * miss twenty cars. */
  const SHOWN = 6;
  let all = $state(false);

  const groups = $derived(
    [
      { key: "tracks", label: t("championship.missing.tracks"), items: m.tracks, uses: "championship.missing.rounds" },
      { key: "layouts", label: t("championship.missing.layouts"), items: m.layouts, uses: "championship.missing.rounds" },
      { key: "cars", label: t("championship.missing.cars"), items: m.cars, uses: "championship.missing.entries" },
      { key: "skins", label: t("championship.missing.skins"), items: m.skins, uses: "championship.missing.entries" },
    ].filter((g) => g.items.length > 0),
  );

  function search(item: Missing) {
    openUrl(webSearchUrl(item.id)).catch((e) => console.error("openUrl", e));
  }
</script>

{#if hasMissing(m)}
  <section class="blk">
    <div class="blk-h">
      <span class="blk-t">{t("championship.missing.title")}</span>
      <span class="blk-n">
        {t("championship.missing.count", { count: m.tracks.length + m.layouts.length + m.cars.length + m.skins.length })}
      </span>
    </div>
    <div class="blk-b groups">
      {#each groups as g (g.key)}
        <div class="group">
          <div class="lbl">{g.label}</div>
          <ul>
            {#each all ? g.items : g.items.slice(0, SHOWN) as item (item.id)}
              <li>
                <span class="id mono" class:warn={g.key !== "skins"}>{item.id}</span>
                <span class="uses mono">{t(g.uses, { count: item.uses })}</span>
                {#if g.key !== "skins" && g.key !== "layouts"}
                  <button class="btn" type="button" onclick={() => search(item)}>{t("championship.missing.search")}</button>
                {/if}
              </li>
            {/each}
          </ul>
          {#if !all && g.items.length > SHOWN}
            <button class="more" type="button" onclick={() => (all = true)}>
              {t("championship.missing.more", { count: g.items.length - SHOWN })}
            </button>
          {/if}
        </div>
      {/each}
    </div>
  </section>
{/if}

<style>
  .groups {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
    gap: 16px 24px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  li {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .id {
    flex: 1;
    min-width: 0;
    font-size: 11px;
    color: var(--txt2);
    overflow-wrap: anywhere;
  }
  .id.warn {
    color: var(--yellow);
  }
  .uses {
    font-size: 10px;
    color: var(--muted);
    white-space: nowrap;
  }
  li .btn {
    padding: 3px 9px;
    font-size: 11px;
  }
  .more {
    margin-top: 6px;
    background: none;
    border: none;
    padding: 0;
    font-size: 11px;
    color: var(--muted);
    cursor: pointer;
    text-decoration: underline;
  }
</style>
