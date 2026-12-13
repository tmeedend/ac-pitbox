<script lang="ts">
  // What a driver category is (CHAMP§14.1bis), under the wizard's choice: in
  // reality, then in Pit Box. The lines per category are the badge's
  // tooltip's (CHAMP§7.3); what a class imposes comes from the ruleset.
  import { t } from "$lib/i18n/index.svelte";
  import type { CarClass, DriverCategory } from "$lib/championship/championship";
  import { carClassName, categoryHint, categoryName } from "$lib/championship/labels";

  let {
    categories,
    classes,
    player,
  }: {
    categories: DriverCategory[];
    classes: CarClass[];
    /** The player's category id. */
    player: string | null;
  } = $props();

  const nameOf = (id: string) => categoryName(categories.find((c) => c.id === id) ?? { id });
  // The class rules the ruleset itself states (DISC§12).
  const imposed = $derived(
    classes.flatMap((k) => [
      ...(k.crew_requires ? [t("championship.wizard.cat.crewRequires", { cls: carClassName(k), cat: nameOf(k.crew_requires) })] : []),
      ...(k.qualifying_category
        ? [t("championship.wizard.cat.qualifies", { cls: carClassName(k), cat: nameOf(k.qualifying_category) })]
        : []),
    ]),
  );
  const mine = $derived(categories.find((c) => c.id === player) ?? null);
</script>

<div class="explain">
  <div>
    <div class="lbl-key">{t("championship.wizard.cat.real")}</div>
    <p>{t("championship.wizard.cat.realText")}{#each imposed as line (line)} {line}{/each}</p>
    <ul>
      {#each categories as c (c.id)}
        <li><b>{categoryName(c)}</b> {categoryHint(c).split("\n")[0]}</li>
      {/each}
    </ul>
  </div>
  <div>
    <div class="lbl-key">{t("championship.wizard.cat.pitbox")}</div>
    <p>{t("championship.wizard.cat.pitboxText")}</p>
    {#if mine}<p>{t("championship.wizard.cat.yours", { cat: categoryName(mine) })}</p>{/if}
  </div>
</div>

<style>
  .explain {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px;
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 10px 12px;
    background: var(--panel);
  }
  p {
    margin: 6px 0 0;
    color: var(--txt2);
  }
  ul {
    list-style: none;
    margin: 6px 0 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
    color: var(--muted);
    font-size: 12px;
  }
  b {
    color: var(--txt);
    margin-right: 6px;
  }
</style>
