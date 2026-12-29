<script lang="ts">
  // The library's teams the season does not enter (CHAMP§4), under each
  // season entering them: where a team comes from is said, and « Reprendre »
  // enters it in this one — its name, colour and logo, not its drivers.
  import { t } from "$lib/i18n/index.svelte";
  import type { ChampionshipView } from "$lib/championship/championship";
  import { savedTeams, teamsOfDiscipline } from "$lib/championship/field";
  import Modal from "$lib/components/ui/Modal.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";
  import { edit } from "$lib/championship/open.svelte";

  let { view, onclose }: { view: ChampionshipView; onclose: () => void } = $props();

  // Those of seasons of the same discipline, unless all are asked (CHAMP§14.1bis).
  let all = $state(false);
  const groups = $derived(
    savedTeams(teamsOfDiscipline(view.teams, view.ruleset.discipline, view.team_disciplines, all), view.championship.team_ids, view.team_seasons),
  );
</script>

<Modal title={t("championship.field.savedTeams")} {onclose} width="460px">
  <div class="head">
    <span class="all">{t("championship.wizard.allTeams")}</span>
    <Switch on={all} label={t("championship.wizard.allTeams")} onclick={() => (all = !all)} />
  </div>
  {#if !groups.length}<p class="season">{t("championship.field.noSavedTeam")}</p>{/if}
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
  {#snippet footer()}
    <button class="btn" type="button" onclick={onclose}>{t("common.close")}</button>
  {/snippet}
</Modal>

<style>
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .all {
    font-size: 12px;
    color: var(--muted);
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
