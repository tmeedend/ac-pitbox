<script lang="ts" module>
  export type TeamsMode = "create" | "saved" | "none";
</script>

<script lang="ts">
  // The wizard's teams (CHAMP§14.1bis): made for the season, taken from the
  // saved ones - those of the discipline, or all -, or none.
  import { t } from "$lib/i18n/index.svelte";
  import type { Team } from "$lib/championship/championship";
  import { savedTeams, teamsOfDiscipline } from "$lib/championship/field";
  import Seg from "$lib/components/ui/Seg.svelte";
  import Switch from "$lib/components/ui/Switch.svelte";

  let {
    teams,
    discipline,
    disciplinesOfTeam,
    seasonsOfTeam,
    mode = $bindable(),
    picked = $bindable(),
    allTeams = $bindable(),
  }: {
    teams: Team[];
    discipline: string | null;
    disciplinesOfTeam: Record<string, string[]>;
    seasonsOfTeam: Record<string, string[]>;
    mode: TeamsMode;
    /** The saved teams taken, in the order picked. */
    picked: string[];
    /** Every discipline's saved teams offered. */
    allTeams: boolean;
  } = $props();

  const saved = $derived(savedTeams(teamsOfDiscipline(teams, discipline, disciplinesOfTeam, allTeams), [], seasonsOfTeam));
</script>

<div class="lbl">{t("championship.wizard.teamsTitle")}</div>
<Seg
  items={[
    { value: "create", label: t("championship.wizard.teams.create") },
    { value: "saved", label: t("championship.wizard.teams.saved"), disabled: !teams.length },
    { value: "none", label: t("championship.wizard.teams.none") },
  ]}
  value={mode}
  onselect={(v) => (mode = v as TeamsMode)}
/>
{#if mode === "saved"}
  <div class="follows">
    <span class="lbl">{t("championship.wizard.allTeams")}</span>
    <Switch on={allTeams} label={t("championship.wizard.allTeams")} onclick={() => (allTeams = !allTeams)} />
  </div>
  <div class="saved">
    {#each saved as g (g.season ?? "")}
      <div class="lbl-key">{g.season ?? t("championship.field.noSeason")}</div>
      <div class="chips">
        {#each g.teams as tm (tm.id)}
          <button
            class="chip"
            class:on={picked.includes(tm.id)}
            type="button"
            onclick={() => (picked = picked.includes(tm.id) ? picked.filter((x) => x !== tm.id) : [...picked, tm.id])}
          ><i class="sw" style:background={tm.color}></i>{tm.name}</button>
        {/each}
      </div>
    {/each}
  </div>
{/if}

<style>
  .follows {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 8px 12px;
    align-items: center;
  }
  .saved {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 10px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: var(--card);
    color: var(--txt);
    cursor: pointer;
  }
  .chip.on {
    border-color: var(--rosso-border);
    background: var(--rosso-dim);
  }
  .sw {
    width: 10px;
    height: 10px;
    border-radius: 2px;
  }
</style>
