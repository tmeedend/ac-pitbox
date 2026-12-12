<script lang="ts">
  // The shape of the field at a glance (CHAMP§4): a bar per car, grouped by
  // team in its colour, the cars without a team and the guests after; the
  // figures; who scores for a team under the ruleset; and the ways to add a
  // team, or a car without one — one per driver category of the ruleset;
  // and the real season's field beside it, where the ruleset has it sourced.
  import { t } from "$lib/i18n/index.svelte";
  import type { DriverCategory, Ruleset } from "$lib/championship/championship";
  import { fieldShape, type FieldGroup } from "$lib/championship/field";
  import { categoryName, realFieldText, teamScoringText } from "$lib/championship/labels";

  let {
    groups,
    ruleset,
    onaddteam,
    onaddcar,
  }: {
    groups: FieldGroup[];
    ruleset: Ruleset;
    onaddteam: () => void;
    /** Adds a car without a team, of `category` when the ruleset has them. */
    onaddcar: (category: DriverCategory | null) => void;
  } = $props();

  const shape = $derived(fieldShape(groups));
  const figures = $derived(
    [
      t("championship.field.cars", { count: shape.cars }),
      shape.teams
        ? shape.teamSize
          ? t("championship.field.teamsOf", { count: shape.teams, size: shape.teamSize })
          : t("championship.field.teams", { count: shape.teams })
        : null,
      shape.alone ? t("championship.field.alone", { count: shape.alone }) : null,
      shape.guests ? t("championship.field.guests", { count: shape.guests }) : null,
    ]
      .filter(Boolean)
      .join(" · "),
  );
</script>

<section class="banner">
  <div class="bars" aria-hidden="true">
    {#each groups as g, i (g.kind === "team" ? g.team.id : g.kind)}
      {#if g.entries.length}
        <span class="group" class:first={i === 0}>
          {#each g.entries as e (e.id)}
            <span
              class="bar {g.kind}"
              class:me={e.is_player}
              style:background={g.kind === "team" ? g.team.color : null}
            ></span>
          {/each}
        </span>
      {/if}
    {/each}
  </div>
  <div class="text">
    <b>{figures}</b>
    <span class="rule">{teamScoringText(ruleset)}</span>
    <!-- The real season's shape, where sourced; a real season without it says so (CHAMP§7). -->
    {#if ruleset.real?.field}
      <span class="rule">{t("championship.field.realShape", { shape: realFieldText(ruleset.real.field, ruleset) })}</span>
    {:else if ruleset.season != null}
      <span class="rule">{t("championship.field.realUnknown")}</span>
    {/if}
  </div>
  <div class="adds">
    <button class="btn" type="button" onclick={onaddteam}>+ {t("championship.field.addTeam")}</button>
    {#if ruleset.categories.length}
      {#each ruleset.categories as k (k.id)}
        <button class="btn" type="button" onclick={() => onaddcar(k)}>+ {categoryName(k)}</button>
      {/each}
    {:else}
      <button class="btn" type="button" onclick={() => onaddcar(null)}>+ {t("championship.entries.add")}</button>
    {/if}
  </div>
</section>

<style>
  .banner {
    display: flex;
    align-items: center;
    gap: 18px;
    flex-wrap: wrap;
    padding: 12px 16px;
    border: 1px solid var(--line);
    background: var(--panel2);
  }
  .bars {
    display: flex;
    align-items: flex-end;
    gap: 8px;
    flex-wrap: wrap;
    max-width: 50%;
  }
  .group {
    display: flex;
    align-items: flex-end;
    gap: 2px;
  }
  .bar {
    width: 8px;
    height: 20px;
    background: var(--txt2);
  }
  .bar.alone {
    height: 14px;
    background: var(--muted);
  }
  .bar.guests {
    height: 14px;
    background: var(--faint);
  }
  .bar.me {
    outline: 1px solid var(--rosso);
    outline-offset: 1px;
  }
  .text {
    flex: 1;
    min-width: 200px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .text b {
    font-weight: 600;
    color: var(--txt);
  }
  .rule {
    font-size: 12px;
    color: var(--muted);
  }
  .adds {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
</style>
