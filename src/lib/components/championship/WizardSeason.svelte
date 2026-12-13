<script lang="ts">
  // The wizard's Season step (CHAMP§14.1bis): the frieze of the discipline's
  // seasons, the chips of the chosen era, and the chosen ruleset's sheet.
  import { openUrl } from "@tauri-apps/plugin-opener";
  import Calendar from "@lucide/svelte/icons/calendar";
  import { t } from "$lib/i18n/index.svelte";
  import type { Ruleset } from "$lib/championship/championship";
  import {
    JUDGED_KEYS,
    UNJUDGED_KEYS,
    bonusOf,
    categoryName,
    eraTextKey,
    realCalendarLabel,
    retainedText,
    rulesetName,
    seasonNoteKey,
    teamScoringText,
    type JudgedRule,
  } from "$lib/championship/labels";
  import { seasonBands } from "$lib/championship/wizard";

  let {
    rulesets,
    mine,
    rulesetId,
    onpick,
  }: {
    /** The discipline's rulesets, or the user's own. */
    rulesets: Ruleset[];
    /** The user's own rulesets: no frieze. */
    mine: boolean;
    rulesetId: string;
    onpick: (id: string) => void;
  } = $props();

  let fullSheet = $state(false);
  let showSources = $state(false);

  const ruleset = $derived(rulesets.find((r) => r.id === rulesetId) ?? null);
  const isReal = (id: string) => !!rulesets.find((r) => r.id === id)?.real;
  const bands = $derived(seasonBands(rulesets));
  const span = $derived(bands.length ? { from: Math.min(...bands.map((b) => b.from)), to: Math.max(...bands.map((b) => b.to)) } : null);
  const at = (year: number) => (span ? ((year - span.from) / Math.max(1, span.to - span.from)) * 100 : 0);
  const chosenBand = $derived(bands.find((b) => b.seasons.some((s) => s.id === rulesetId)) ?? null);
  const formats = $derived(rulesets.filter((r) => r.season == null));
  const judged = $derived(ruleset ? (Object.keys(JUDGED_KEYS) as JudgedRule[]).filter((k) => ruleset!.judged[k]) : []);
</script>

{#if span && !mine}
  <div class="frieze" style:height="{(Math.max(...bands.map((b) => b.lane)) + 1) * 30 + 18}px">
    {#each bands as b (b.key)}
      <button
        class="band"
        class:on={chosenBand?.key === b.key}
        type="button"
        style:left="{at(b.from)}%"
        style:width="max({at(b.to) - at(b.from)}%, 14px)"
        style:top="{b.lane * 30}px"
        title="{b.from}–{b.to}"
        onclick={() => onpick(b.seasons[b.seasons.length - 1].id)}
      >
        {#each b.seasons as s (s.id)}
          <i class:on={s.id === rulesetId} class:real={isReal(s.id)} style:left="{b.to === b.from ? 50 : ((s.year - b.from) / (b.to - b.from)) * 100}%"></i>
        {/each}
      </button>
    {/each}
    <span class="axis mono"><span>{span.from}</span><span>{span.to}</span></span>
  </div>
  {#if bands.some((b) => b.seasons.some((s) => isReal(s.id)))}
    <p class="legend"><i class="real"></i>{t("championship.wizard.realLegend")}</p>
  {/if}
{/if}
<div class="chips">
  {#each chosenBand ? chosenBand.seasons.map((s) => rulesets.find((r) => r.id === s.id)!) : mine ? rulesets : formats as r (r.id)}
    <button class="chip" class:on={r.id === rulesetId} type="button" onclick={() => onpick(r.id)}>
      {#if r.real}<Calendar size={12} />{/if}
      {r.season ?? rulesetName(r)}
    </button>
  {/each}
  {#if chosenBand && formats.length}
    {#each formats as r (r.id)}
      <button class="chip" class:on={r.id === rulesetId} type="button" onclick={() => onpick(r.id)}>{rulesetName(r)}</button>
    {/each}
  {/if}
</div>
{#if ruleset}
  {@const era = eraTextKey(ruleset)}
  {@const note = seasonNoteKey(ruleset)}
  <div class="sheet">
    <div class="sname">
      {rulesetName(ruleset)}
      {#if realCalendarLabel(ruleset)}<span class="pill">{realCalendarLabel(ruleset)}</span>{/if}
    </div>
    {#if era}<p>{t(era)}</p>{/if}
    {#if note}<p>{t(note)}</p>{/if}
    <dl>
      <dt>{t("disciplines.sheet.points")}</dt>
      <dd class="mono">{ruleset.points.join(" · ")}</dd>
      {#if bonusOf(ruleset, "pole") || bonusOf(ruleset, "fastest_lap")}
        <dt>{t("championship.wizard.bonuses")}</dt>
        <dd>{t("disciplines.sheet.raceBonus", { pole: bonusOf(ruleset, "pole"), fastestLap: bonusOf(ruleset, "fastest_lap") })}</dd>
      {/if}
      {#if ruleset.categories.length}
        <dt>{t("championship.wizard.categories")}</dt>
        <dd>{ruleset.categories.map(categoryName).join(" · ")}</dd>
      {/if}
      <dt>{t("disciplines.sheet.teams")}</dt>
      <dd>{teamScoringText(ruleset)}</dd>
      {#if judged.length}
        <dt>{t("disciplines.sheet.judged")}</dt>
        <dd>{judged.map((k) => t(JUDGED_KEYS[k])).join(" · ")}</dd>
      {/if}
      {#if fullSheet}
        <dt>{t("disciplines.sheet.retained")}</dt>
        <dd>{retainedText(ruleset.retained)}</dd>
        {#if ruleset.unjudged.length}
          <dt>{t("disciplines.sheet.unjudged")}</dt>
          <dd>{ruleset.unjudged.map((u) => t(UNJUDGED_KEYS[u] ?? u)).join(" · ")}</dd>
        {/if}
        {#if ruleset.sources.length}
          <dt>{t("disciplines.sheet.sources")}</dt>
          <dd class="sources">
            {#if showSources}
              {#each ruleset.sources as src (src)}<button class="link" type="button" onclick={() => void openUrl(src)}>{src}</button>{/each}
            {:else}
              <button class="link" type="button" onclick={() => (showSources = true)}>{t("championship.wizard.showSources", { count: ruleset.sources.length })}</button>
            {/if}
          </dd>
        {/if}
      {/if}
    </dl>
    {#if !fullSheet}
      <button class="link" type="button" onclick={() => (fullSheet = true)}>{t("championship.wizard.fullSheet")}</button>
    {/if}
  </div>
{/if}

<style>
  .frieze {
    position: relative;
    margin: 4px 0 6px;
  }
  .band {
    position: absolute;
    height: 22px;
    border: 1px solid var(--line);
    border-radius: 11px;
    background: var(--raised);
    cursor: pointer;
    padding: 0;
  }
  .band.on {
    border-color: var(--rosso-border);
    background: var(--rosso-dim);
  }
  .band i {
    position: absolute;
    top: 8px;
    width: 4px;
    height: 4px;
    margin-left: -2px;
    border-radius: 50%;
    background: var(--muted);
  }
  .legend {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0 0 6px;
    color: var(--faint);
    font-size: 11px;
  }
  .legend i {
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: var(--muted);
  }
  .band i.on {
    background: var(--rosso);
    width: 8px;
    height: 8px;
    top: 6px;
    margin-left: -4px;
  }
  /* A season without its real data: a hollow dot (CHAMP§14.1bis). */
  .band i:not(.real) {
    background: none;
    box-shadow: inset 0 0 0 1px var(--muted);
  }
  .band i.on:not(.real) {
    box-shadow: inset 0 0 0 1.5px var(--rosso);
  }
  .axis {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    display: flex;
    justify-content: space-between;
    color: var(--faint);
    font-size: 11px;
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
  .sheet {
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 10px 12px;
    background: var(--panel);
  }
  .sheet p {
    color: var(--txt2);
    margin: 6px 0;
  }
  .sname {
    font-weight: 600;
  }
  dl {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: 4px 12px;
    margin: 8px 0;
  }
  dt {
    color: var(--muted);
  }
  dd {
    margin: 0;
  }
  .sources {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
  }
  .link {
    background: none;
    border: none;
    padding: 0;
    color: var(--blue);
    cursor: pointer;
    text-align: left;
  }
</style>
