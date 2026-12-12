<script lang="ts">
  // The library's teams the season does not enter (CHAMP§4), under each
  // season entering them: where a team comes from is said, and « Reprendre »
  // enters it in this one — its name, colour and logo, not its drivers.
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView } from "$lib/championship/championship";
  import { savedTeams } from "$lib/championship/field";
  import { edit } from "$lib/championship/open.svelte";

  let { view }: { view: ChampionshipView } = $props();

  const groups = $derived(savedTeams(view.teams, view.championship.team_ids, view.team_seasons));
</script>

{#if groups.length}
  <aside class="saved">
    <p class="lbl">{t("championship.field.savedTeams")}</p>
    {#each groups as g (g.season ?? "")}
      <p class="season">{g.season ? t("championship.field.fromSeason", { name: g.season }) : t("championship.field.noSeason")}</p>
      {#each g.teams as tm (tm.id)}
        <div class="team">
          <span class="swatch" style:background={tm.color}></span>
          <span class="name">{tm.name}</span>
          <button
            class="btn btn-ghost"
            type="button"
            onclick={() =>
              void edit((x) => {
                if (!x.team_ids.includes(tm.id)) x.team_ids.push(tm.id);
              })}
            >{t("championship.field.takeTeam")}</button
          >
        </div>
      {/each}
    {/each}
  </aside>
{/if}

<style>
  .saved {
    padding: 12px 14px;
    border: 1px solid var(--line);
    background: var(--panel2);
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .season {
    margin: 10px 0 2px;
    font-size: 12px;
    color: var(--txt2);
  }
  .team {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
  }
  .swatch {
    flex: none;
    width: 10px;
    height: 10px;
  }
  .name {
    flex: 1;
    color: var(--txt2);
  }
</style>
