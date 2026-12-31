<script lang="ts">
  // The wizard's first step (CHAMP§14.1bis): what one drives, each discipline
  // with the rulesets it ships. A double click goes on to its seasons.
  import { t } from "$lib/i18n/index.svelte";
  import type { Ruleset } from "$lib/championship/championship";
  import { counted, disciplineName } from "$lib/championship/labels";
  import { DISCIPLINES, MINE } from "$lib/championship/wizard";
  import DisciplineCar from "./DisciplineCar.svelte";

  let {
    picked,
    ofDiscipline,
    onpick,
    onopen,
    onimport,
  }: {
    picked: string;
    ofDiscipline: (id: string) => Ruleset[];
    onpick: (id: string) => void;
    onopen: (id: string) => void;
    onimport: () => void;
  } = $props();

  function shipped(id: string): string {
    const all = ofDiscipline(id);
    const seasons = all.filter((r) => r.season != null).length;
    const formats = all.length - seasons;
    const real = all.filter((r) => r.real).length;
    return [
      seasons ? counted("seasons", seasons) : null,
      real ? counted("realSeasons", real) : null,
      formats ? counted("formats", formats) : null,
    ]
      .filter(Boolean)
      .join(" · ");
  }
</script>

<div class="tiles">
  {#each DISCIPLINES as d (d)}
    <button class="tile" class:on={picked === d} type="button" onclick={() => onpick(d)} ondblclick={() => onopen(d)}>
      <DisciplineCar discipline={d} />
      <span class="tname">{disciplineName(d)}</span>
      <span class="tline">{t(`championship.wizard.about.${d}`)}</span>
      <span class="tcount mono">{shipped(d)}</span>
    </button>
  {/each}
  <button class="tile dashed" class:on={picked === MINE} type="button" disabled={!ofDiscipline(MINE).length} onclick={() => onpick(MINE)} ondblclick={() => onopen(MINE)}>
    <span class="tname">{t("disciplines.sheet.mine")}</span>
    <span class="tcount mono">{counted("formats", ofDiscipline(MINE).length)}</span>
  </button>
  <button class="tile dashed" type="button" onclick={onimport}>
    <span class="tname">{t("championship.wizard.importChamp")}</span>
  </button>
</div>

<style>
  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
    gap: 10px;
  }
  .tile {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px;
    border: 1px solid var(--line);
    border-radius: 8px;
    background: var(--card);
    color: var(--txt);
    text-align: left;
    cursor: pointer;
  }
  .tile.dashed {
    border-style: dashed;
    background: none;
    justify-content: center;
  }
  .tile.on {
    border-color: var(--rosso-border);
    background: var(--rosso-dim);
  }
  .tile:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .tname {
    font-weight: 600;
  }
  .tline {
    color: var(--muted);
    font-size: 12px;
  }
  .tcount {
    color: var(--faint);
    font-size: 11px;
  }
</style>
